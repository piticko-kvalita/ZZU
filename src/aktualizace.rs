mod http;
use crate::native::Window;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::{Child, Command},
    ptr::null_mut,
    sync::mpsc::{channel, Receiver, TryRecvError},
};
use windows_sys::Win32::Security::Cryptography::*;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const DISABLED: &str = "bez-aktualizaci";
const FEED: &str = "latest/download/ZZU-aktualizace.bin";
const LIMIT: usize = 96 * 1024 * 1024;
const OFFLINE: &str = "Kontrola se nezdařila. Zkusím to při příštím spuštění.";
const INVALID: &str = "Ověření selhalo.";
const OFF: &str = "Aktualizace vypnuté";
fn version(v: &str) -> Option<[u32; 3]> {
    let mut nums = [0; 3];
    let mut parts = v.split('.');
    for n in &mut nums {
        let p = parts.next()?;
        *n = p.parse().ok()?;
        if n.to_string() != p {
            return None;
        }
    }
    parts.next().is_none().then_some(nums)
}
fn verify(payload: &[u8], sig: &[u8]) -> bool {
    let public = include_bytes!("aktualizace.pub");
    let digest = Sha256::digest(payload);
    let mut key = null_mut();
    unsafe {
        if sig.len() != 64
            || BCryptImportKeyPair(
                BCRYPT_ECDSA_P256_ALG_HANDLE,
                null_mut(),
                BCRYPT_ECCPUBLIC_BLOB,
                &mut key,
                public.as_ptr(),
                public.len() as u32,
                0,
            ) != 0
        {
            return false;
        }
        let ok = BCryptVerifySignature(
            key,
            std::ptr::null(),
            digest.as_ptr(),
            32,
            sig.as_ptr(),
            64,
            0,
        ) == 0;
        BCryptDestroyKey(key);
        ok
    }
}
struct Package {
    ver: String,
    hash: String,
    bytes: Vec<u8>,
}
type Check = Result<Option<Package>, &'static str>;
fn check(current: &str, get: impl Fn(&str, usize) -> Option<Vec<u8>>) -> Check {
    let raw = get(FEED, 256).ok_or(OFFLINE)?;
    let (payload, sig) = raw.split_at(raw.len().checked_sub(64).ok_or(INVALID)?);
    if !verify(payload, sig) {
        return Err(INVALID);
    }
    let txt = std::str::from_utf8(payload).map_err(|_| INVALID)?;
    let mut lines = txt.lines();
    if lines.next() != Some("ZZU-x64-v1") {
        return Err(INVALID);
    }
    let v = lines.next().ok_or(INVALID)?;
    let hash = lines.next().ok_or(INVALID)?;
    if lines.next().is_some() || hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(INVALID);
    }
    if version(v).ok_or(INVALID)? <= version(current).ok_or(INVALID)? {
        return Ok(None);
    }
    let file = format!("download/v{v}/ZZU-{v}-instalace-x64.exe");
    let bytes = get(&file, LIMIT).ok_or(OFFLINE)?;
    if bytes.is_empty() || bytes.len() > LIMIT || format!("{:x}", Sha256::digest(&bytes)) != hash {
        return Err(INVALID);
    }
    Ok(Some(Package {
        ver: v.into(),
        hash: hash.into(),
        bytes,
    }))
}
impl Package {
    fn launch(&self, dir: &Path, app: &Path) -> io::Result<Child> {
        fs::create_dir_all(dir)?;
        let exe = dir.join(format!("ZZU-{}.exe", self.ver));
        if exe.try_exists()? {
            fs::remove_file(&exe)?;
        }
        let mut writer = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .share_mode(0)
            .open(&exe)?;
        writer.write_all(&self.bytes)?;
        writer.sync_all()?;
        drop(writer);
        let mut locked = fs::OpenOptions::new().read(true).share_mode(1).open(&exe)?;
        let mut hasher = Sha256::new();
        io::copy(&mut (&mut locked).take(LIMIT as u64 + 1), &mut hasher)?;
        if format!("{:x}", hasher.finalize()) != self.hash {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let proc = Command::new(&exe)
            .current_dir(app)
            .args([
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/NOCLOSEAPPLICATIONS",
                "/NORESTARTAPPLICATIONS",
            ])
            .arg(format!("/DIR={}", app.display()))
            .spawn();
        drop(locked);
        proc
    }
}

#[derive(Default)]
pub struct Updates {
    paths: Option<(PathBuf, PathBuf)>,
    rx: Option<Receiver<Check>>,
    ready: Option<Package>,
    enabled: bool,
    previous_failed: bool,
}
impl Updates {
    #[cfg(test)]
    pub fn preview(&mut self, ui: &Window) {
        if std::env::var_os("ZZU_PREVIEW").is_none() {
            return;
        }
        self.enabled = true;
        self.refresh(ui, || Ok(None));
        for _ in 0..100 {
            self.poll(ui);
            if self.rx.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(ui.text(132), "Máte aktuální verzi.");
    }
    pub fn start(&mut self, ui: &Window, data: &Path) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let Some(app) = exe.parent() else { return };
        self.configure(ui, data, app, || check(CURRENT, http::get));
    }
    fn configure(
        &mut self,
        ui: &Window,
        data: &Path,
        app: &Path,
        work: impl FnOnce() -> Check + Send + 'static,
    ) {
        if !app.join("zzu-instalace.txt").is_file() {
            return;
        }
        let dir = data.join("aktualizace");
        self.previous_failed = fs::read_to_string(dir.join("cil.txt"))
            .ok()
            .and_then(|v| version(&v))
            .is_some_and(|v| Some(v) > version(CURRENT));
        if !self.previous_failed {
            let _ = fs::remove_file(dir.join("cil.txt"));
        }
        self.enabled = matches!(dir.join(DISABLED).try_exists(), Ok(false));
        self.paths = Some((dir.clone(), app.to_owned()));
        let _ = fs::remove_file(dir.join(format!("ZZU-{CURRENT}.exe")));
        self.refresh(ui, work)
    }
    fn refresh(&mut self, ui: &Window, work: impl FnOnce() -> Check + Send + 'static) {
        self.ready = None;
        self.rx = None;
        if !self.enabled {
            ui.set(132, OFF);
            ui.set(133, "Zapnout kontrolu");
            return;
        }
        ui.set(133, "Vypnout kontrolu");
        ui.set(
            132,
            if self.previous_failed {
                "Instalace se nezdařila. Zkouším to znovu…"
            } else {
                "Hledám aktualizace…"
            },
        );
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let _ = std::thread::Builder::new()
            .name("aktualizace".into())
            .spawn(move || {
                let _ = tx.send(work());
            });
    }
    pub fn toggle(&mut self, ui: &Window) -> Result<(), String> {
        let Some((dir, _)) = &self.paths else {
            return Err("Automatické aktualizace vyžadují instalaci ŽZU.".into());
        };
        let path = dir.join(DISABLED);
        if self.enabled {
            fs::create_dir_all(dir).and_then(|_| fs::write(path, []))
        } else {
            fs::remove_file(path)
        }
        .map_err(|_| "Nastavení aktualizací se nepodařilo uložit.")?;
        self.enabled = !self.enabled;
        self.refresh(ui, || check(CURRENT, http::get));
        Ok(())
    }
    pub fn poll(&mut self, ui: &Window) {
        let Some(rx) = &self.rx else { return };
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(_) => Err(OFFLINE),
            Ok(r) => r,
        };
        self.rx = None;
        match result {
            Ok(Some(pkg)) => {
                ui.set(
                    132,
                    &format!("Verze {} se nainstaluje po zavření ŽZU.", pkg.ver),
                );
                self.ready = Some(pkg);
            }
            Ok(None) => ui.set(132, "Máte aktuální verzi."),
            Err(s) => ui.set(
                132,
                if self.previous_failed {
                    "Aktualizace nebyla dokončena."
                } else {
                    s
                },
            ),
        }
    }
    pub fn finish(&mut self) -> io::Result<Option<Child>> {
        if let Some(rx) = self.rx.take() {
            if let Ok(Ok(Some(pkg))) = rx.try_recv() {
                self.ready = Some(pkg);
            }
        }
        if let (Some((dir, app)), Some(pkg)) = (&self.paths, self.ready.take()) {
            if self.enabled && !dir.join(DISABLED).try_exists()? {
                fs::create_dir_all(dir)?;
                fs::write(dir.join("cil.txt"), &pkg.ver)?;
                return pkg.launch(dir, app).map(Some);
            }
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn wait(u: &mut Updates, w: &Window) {
        for _ in 0..500 {
            u.poll(w);
            if u.rx.is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("Časový limit kontroly");
    }
    #[test]
    fn offline_and_disabled() {
        let root =
            std::env::temp_dir().join(format!("ZZU-test-aktualizace-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut app = crate::App::open(unsafe { crate::create().unwrap() }, vec![], vec![]);
        let u = &mut app.updates;
        let ui = &app.ui;
        u.configure(ui, &root, &root, || panic!());
        assert!(u.rx.is_none());
        fs::write(root.join("zzu-instalace.txt"), []).unwrap();
        u.configure(ui, &root, &root, || Err(OFFLINE));
        wait(u, ui);
        assert_eq!(ui.text(132), OFFLINE);
        u.configure(ui, &root, &root, || {
            Ok(Some(Package {
                ver: "1.2.3".into(),
                hash: String::new(),
                bytes: vec![],
            }))
        });
        wait(u, ui);
        assert!(ui.text(132).contains("po zavření"));
        u.toggle(ui).unwrap();
        assert!(u.finish().unwrap().is_none());
        u.configure(ui, &root, &root, || panic!());
        assert!(u.rx.is_none());
        assert_eq!(ui.text(132), OFF);
        app.act(42).unwrap();
        assert_eq!(app.ui.text(30), "Třídy");
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow(app.ui.h);
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[ignore = "Pouze pro izolovanou instalaci ve složce target."]
    fn upgrade_fixture() {
        let root = std::env::current_dir()
            .unwrap()
            .join("target")
            .join("prechod-091");
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(), root.as_os_str());
        let app_dir = root.join("Programs/ZZU");
        let data = root.join("ZZU");
        let ver = fs::read_to_string(data.join("zkouska.txt")).unwrap();
        assert_eq!(ver, "test-091");
        let mut app = crate::App::open(unsafe { crate::create().unwrap() }, vec![], vec![]);
        let u = &mut app.updates;
        let ui = &app.ui;
        u.configure(ui, &data, &app_dir, || {
            check("0.9.0", |s, _| {
                fs::read(Path::new("target/vydani").join(s.rsplit('/').next().unwrap())).ok()
            })
        });
        wait(u, ui);
        assert_eq!(u.ready.as_ref().unwrap().ver, CURRENT);
        assert!(u.finish().unwrap().unwrap().wait().unwrap().success());
        u.configure(ui, &data, &app_dir, || Ok(None));
        wait(u, ui);
        assert_eq!(ui.text(132), "Máte aktuální verzi.");
        assert!(!data.join("aktualizace/cil.txt").exists());
    }
    #[test]
    fn versions() {
        assert!(version("0.10.0").unwrap() > version("0.9.9").unwrap());
        for s in [
            "0.9",
            "0.9.1-beta",
            "1.2.3/",
            "v1.2.3",
            "00.9.2",
            "1.2.3.4",
            "+1.2.3",
        ] {
            assert!(version(s).is_none())
        }
    }
    #[test]
    fn errors() {
        assert!(matches!(check(CURRENT, |_, _| None), Err(OFFLINE)));
        for n in [0, 1, 63, 64, 100, 256] {
            assert!(matches!(
                check(CURRENT, |_, _| Some(vec![0; n])),
                Err(INVALID)
            ))
        }
    }
    #[test]
    #[ignore = "Vyžaduje podepsané vydání ve složce target/vydani."]
    fn signed_release() {
        let dir = Path::new("target/vydani");
        let feed = fs::read(dir.join("ZZU-aktualizace.bin")).unwrap();
        let local = |s: &str, _| fs::read(dir.join(s.rsplit('/').next().unwrap())).ok();
        let pkg = check("0.9.0", local).unwrap().unwrap();
        assert_eq!(pkg.ver, CURRENT);
        assert!(check(CURRENT, local).unwrap().is_none());
        assert!(check("10.0.0", local).unwrap().is_none());
        for i in [0, 13, feed.len() - 1] {
            let mut bad = feed.clone();
            bad[i] ^= 1;
            assert!(matches!(
                check("0.9.0", |_, _| Some(bad.clone())),
                Err(INVALID)
            ));
        }
        assert!(matches!(
            check("0.9.0", |s, _| if s == FEED {
                Some(feed.clone())
            } else {
                Some(vec![1])
            }),
            Err(INVALID)
        ));
    }
    #[test]
    #[ignore = "Ověří zveřejněný kanál na GitHubu, bez spuštění instalátoru."]
    fn published() {
        assert_eq!(check("0.9.0", http::get).unwrap().unwrap().ver, CURRENT)
    }
}
