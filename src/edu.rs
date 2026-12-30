mod access;
mod review;
mod vault;
use crate::{
    history::{self, Class},
    model::school_year,
    native::{message, today},
    App,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    process::{Command, Stdio},
    sync::mpsc::{channel, Receiver, Sender, TryRecvError},
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::EnableWindow, WindowsAndMessaging::*};
use zeroize::Zeroize;

#[derive(Deserialize, Clone)]
pub struct Count {
    pub name: String,
    pub total: u32,
}
#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    children: Vec<review::Pupil>,
    state: String,
    #[serde(default)]
    rows: Vec<Count>,
    #[serde(default)]
    message: String,
}
struct Pipe {
    tx: Sender<Value>,
    rx: Receiver<Reply>,
    last: Instant,
}
impl Pipe {
    fn open() -> Result<Self, String> {
        let path = std::env::current_exe()
            .map_err(|_| "Chybí cesta programu.")?
            .with_file_name("zzu-edupage.exe");
        if !path.is_file() {
            return Err("Vedle aplikace chybí zzu-edupage.exe.".into());
        }
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .map_err(|_| "Nelze načíst doplněk EduPage.")?;
        let mut hash = Sha256::new();
        std::io::copy(&mut file, &mut hash).map_err(|_| "Nelze ověřit doplněk EduPage.")?;
        if format!("{:X}", hash.finalize()) != include_str!("../bridge/adapter.sha256").trim() {
            return Err("Doplněk EduPage neodpovídá této verzi ŽZU. Rozbalte celý balíček.".into());
        }
        let (tx, requests) = channel::<Value>();
        let (responses, rx) = channel::<Reply>();
        std::thread::spawn(move || {
            let Ok(mut child) = Command::new(path)
                .creation_flags(0x08000000)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };
            drop(file);
            let mut input = child.stdin.take().unwrap();
            let mut output = BufReader::new(child.stdout.take().unwrap());
            while let Ok(mut req) = requests.recv_timeout(Duration::from_secs(900)) {
                let failed = serde_json::to_writer(&mut input, &req).is_err()
                    || input.write_all(b"\n").and_then(|_| input.flush()).is_err();
                for key in ["password", "code"] {
                    if let Some(Value::String(secret)) = req.get_mut(key) {
                        secret.zeroize()
                    }
                }
                if failed {
                    break;
                }
                drop(req);
                let mut line = String::new();
                if output.read_line(&mut line).is_err() {
                    break;
                }
                let Ok(reply) = serde_json::from_str::<Reply>(&line) else {
                    break;
                };
                if responses.send(reply).is_err() {
                    break;
                }
            }
            drop(input);
            let _ = child.wait();
        });
        Ok(Self {
            tx,
            rx,
            last: Instant::now(),
        })
    }
}

#[derive(Default)]
pub struct Edu {
    access: access::Access,
    pending: Option<vault::Login>,
    flight: Option<Value>,
    resume: Option<Value>,
    retried: bool,
    pipe: Option<Pipe>,
    busy: bool,
    ready: bool,
    factor: bool,
    rows: Vec<Count>,
    plan: bool,
    review: review::Review,
    plan_scope: Option<(String, String)>,
}
pub fn merge(current: &[Class], year: u32, rows: &[Count]) -> Result<Vec<Class>, String> {
    let mut classes = current.to_vec();
    let mut keys = std::collections::HashSet::new();
    if rows.is_empty() {
        return Err("Označte alespoň jednu třídu.".into());
    }
    for r in rows {
        let key = r.name.to_lowercase();
        if r.total == 0
            || r.total > 99999
            || r.name.trim().is_empty()
            || r.name.chars().count() > 16
            || !keys.insert(key.clone())
        {
            return Err("Neplatné nebo duplicitní údaje třídy.".into());
        }
        if let Some(c) = classes
            .iter_mut()
            .find(|c| c.year == year && c.name.to_lowercase() == key)
        {
            c.total = r.total
        } else {
            classes.push(Class {
                year,
                name: r.name.clone(),
                total: r.total,
                target: 5,
            })
        }
    }
    Ok(classes)
}
impl App {
    pub fn edu_controls(&self) {
        let e = &self.edu;
        for (id, on) in [
            (103, !e.busy && !e.ready),
            (104, e.pipe.is_some()),
            (105, e.factor && !e.busy),
            (107, !e.rows.is_empty() && !e.busy),
            (108, e.ready && !e.busy),
            (109, !e.busy && !e.rows.is_empty()),
            (110, true),
            (120, !e.busy),
        ] {
            unsafe {
                EnableWindow(self.ui.get(id), on as i32);
            }
        }
        self.ui.set(
            103,
            if e.factor {
                "Ověřit přihlášení"
            } else {
                "Načíst třídy"
            },
        );
        self.account_controls();
    }
    pub fn disconnect(&mut self, status: &str) {
        self.dismiss_review();
        let access = std::mem::take(&mut self.edu.access);
        self.edu = Edu {
            access,
            ..Default::default()
        };
        if !self.edu.access.saved {
            self.ui.set(100, "");
            self.ui.set(101, "");
        }
        for id in [102, 105] {
            self.ui.set(id, "");
        }
        self.ui.send(106, LB_RESETCONTENT, 0);
        self.ui.set(111, status);
        self.ui.set(25, status);
        self.edu_controls();
    }
    pub fn poll_edu(&mut self) {
        let Some(p) = &self.edu.pipe else { return };
        if p.last.elapsed() > Duration::from_secs(if self.edu.busy { 90 } else { 900 }) {
            self.disconnect(if self.edu.access.saved {
                "Relace vypršela. Připojení se obnoví při dalším dotazu."
            } else {
                "Relace vypršela. Přihlaste se znovu."
            });
            return;
        }
        match p.rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.disconnect("Spojení bylo ukončeno. Přihlaste se znovu.");
                return;
            }
            Ok(r) => {
                self.edu.busy = false;
                let flight = self.edu.flight.take();
                match r.state.as_str() {
                    "expired" => {
                        self.edu.pipe = None;
                        if let Some(req) = flight {
                            if let Err(e) = self.reconnect(req) {
                                self.edu.access.paused = true;
                                self.disconnect(&e);
                            }
                        } else {
                            self.edu.access.paused = true;
                            self.disconnect("Přihlášení vypršelo. Připojte účet znovu.");
                        }
                        return;
                    }
                    "attendance" => {
                        if let Err(err) = self.show_review(r.children) {
                            self.dismiss_review();
                            self.ui.set(25, &err);
                        }
                    }
                    "factor" => {
                        self.edu.factor = true;
                        self.ui.page(5);
                        self.ui.set(25, "EduPage vyžaduje druhý faktor.");
                        self.ui.set(
                            111,
                            "Potvrďte v telefonu a klikněte na Ověřit přihlášení nebo zadejte kód.",
                        );
                    }
                    "ready" | "plan" => {
                        if r.state == "plan"
                            && self.edu.plan_scope.as_ref()
                                != Some(&(self.ui.text(10), self.ui.text(26)))
                        {
                            self.ui
                                .set(111, "Datum nebo hodiny se změnily. Načtěte rozvrh znovu.");
                            self.edu_controls();
                            return;
                        }
                        self.edu.ready = true;
                        self.edu.factor = false;
                        if r.state == "ready" {
                            self.edu.rows = r.rows.clone();
                            self.edu.plan = false;
                        } else {
                            self.edu.plan = true;
                        }
                        self.ui.send(106, LB_RESETCONTENT, 0);
                        for (i, c) in self.edu.rows.iter().enumerate() {
                            let prior = self.classes.iter().find(|x| {
                                x.year == self.year
                                    && x.name.to_lowercase() == c.name.to_lowercase()
                            });
                            let status = prior
                                .map(|x| format!("uloženo {}", x.total))
                                .unwrap_or_else(|| "nová třída".into());
                            self.ui.add(
                                106,
                                LB_ADDSTRING,
                                &format!(
                                    "{}     ·     {} žáků     ·     {}",
                                    c.name, c.total, status
                                ),
                            );
                            if self.edu.plan && r.rows.iter().any(|x| x.name == c.name) {
                                unsafe {
                                    SendMessageW(self.ui.get(106), LB_SETSEL, 1, i as isize);
                                }
                            }
                        }
                        self.ui.set(
                            111,
                            if !self.edu.plan {
                                "Označte třídy a ověřte počty. Účet může vidět jen část žáků."
                            } else if r.rows.is_empty() {
                                "Pro zadané hodiny nejsou v rozvrhu dostupné třídy."
                            } else {
                                "Označené třídy jsou z rozvrhu. Docházku ověřte v části Akce."
                            },
                        );
                    }
                    "invalid" => {
                        self.dismiss_review();
                        self.ui.set(111, &r.message);
                        self.ui.set(25, &r.message);
                    }
                    _ => {
                        if !self.edu.ready {
                            self.edu.access.paused = true;
                        }
                        self.disconnect(&r.message);
                        return;
                    }
                }
                if r.state == "ready" {
                    if let Err(e) = self.persist_login() {
                        self.ui.set(111, &e);
                        self.ui.set(25, &e);
                    }
                    if let Err(e) = self.resume_read() {
                        self.disconnect(&e);
                        return;
                    }
                }
            }
        }
        self.edu_controls();
    }
    pub fn edu_action(&mut self, id: i32) -> Result<(), String> {
        if id == 113 {
            return self.forget_account();
        }
        if id == 104 {
            self.edu.access.paused = true;
            self.disconnect("Odpojeno. Náhled byl vymazán.");
            return Ok(());
        }
        if self.edu.busy {
            return Err("Počkejte na dokončení načítání.".into());
        }
        let auto = self.edu.access.saved && !self.edu.access.paused && self.edu.pipe.is_none();
        if id == 120 && !self.edu.ready && !auto {
            self.ui.page(5);
            self.ui
                .set(25, "Přihlaste se, vraťte se na akci a zvolte třídu.");
            return Ok(());
        }
        if id == 109 {
            self.edu.plan = false;
            unsafe {
                SendMessageW(self.ui.get(106), LB_SETSEL, 1, -1);
            }
            return Ok(());
        }
        if matches!(id, 107 | 110)
            && self.edu.plan
            && self.edu.plan_scope.as_ref() != Some(&(self.ui.text(10), self.ui.text(26)))
        {
            unsafe {
                SendMessageW(self.ui.get(106), LB_SETSEL, 0, -1);
            }
            self.edu.plan = false;
            return Err("Čas akce se změnil. Znovu označte třídy.".into());
        }
        if id == 110 {
            self.ui.page(2);
            let selected: Vec<_> = self
                .edu
                .rows
                .iter()
                .enumerate()
                .filter(|(i, _)| self.ui.send(106, LB_GETSEL, *i) > 0)
                .map(|(_, r)| r.name.to_lowercase())
                .collect();
            if !selected.is_empty() {
                let class = self
                    .classes
                    .iter()
                    .filter(|c| c.year == self.year)
                    .position(|c| {
                        selected.contains(&c.name.to_lowercase())
                            && !self.draft.iter().any(|r| r.class_name == c.name)
                    });
                if let Some(i) = class {
                    if self.ui.text(12).is_empty() {
                        self.ui.send(27, CB_SETCURSEL, i);
                        self.attendance()?;
                    }
                    self.ui.set(
                        25,
                        "Návrh z EduPage. Ověřte třídu a zadejte skutečný počet přítomných.",
                    );
                } else {
                    self.ui.set(
                        25,
                        "Vybrané třídy už jsou v akci nebo ještě nejsou uložené v ŽZU.",
                    );
                }
            }
            return Ok(());
        }
        if school_year(&today())? != self.year {
            return Err("Pro EduPage vyberte aktuální školní rok.".into());
        }
        if id == 107 {
            self.guard_count()?;
            if self.class_dirty() {
                return Err("Nejprve uložte změny na stránce Třídy.".into());
            }
            let rows: Vec<_> = self
                .edu
                .rows
                .iter()
                .enumerate()
                .filter(|(i, _)| self.ui.send(106, LB_GETSEL, *i) > 0)
                .map(|(_, r)| r.clone())
                .collect();
            let classes = merge(&self.classes, self.year, &rows)?;
            if message(self.ui.h,&format!("Uložit vybrané třídy ({}) pro rok {}/{}? U tříd se stejným názvem se změní počet žáků. Nové třídy mají cíl 5 akcí.",rows.len(),self.year,self.year+1),MB_YESNO|MB_DEFBUTTON2)!=IDYES{return Ok(())}
            history::save_classes(&classes)?;
            self.classes = classes;
            self.refresh();
            self.act(6)?;
            self.ui.set(
                25,
                "Třídy byly uloženy. Roční cíle můžete upravit v části Třídy.",
            );
            return Ok(());
        }
        let req = match id {
            120 | 127 => self.request_attendance(id == 127)?,
            103 if self.edu.factor => {
                let code = self.ui.text(105);
                self.ui.set(105, "");
                json!({"action":"verify","code":code})
            }
            103 if self.edu.pipe.is_none() => self.start_login()?,
            108 if self.edu.ready || auto => {
                let date = self.ui.text(10);
                let periods = self.ui.text(26);
                if school_year(&date)? != self.year || periods.is_empty() {
                    return Err("Na stránce Akce zadejte datum a hodiny, například 2–4.".into());
                }
                self.edu.plan_scope = Some((date.clone(), periods.clone()));
                self.edu.plan = false;
                unsafe {
                    SendMessageW(self.ui.get(106), LB_SETSEL, 0, -1);
                }
                json!({"action":"plan","date":date,"periods":periods})
            }
            _ => return Err("Přihlaste se k EduPage.".into()),
        };
        if id != 103 {
            self.edu.retried = false;
        }
        if auto && matches!(id, 108 | 120 | 127) {
            return self.reconnect(req);
        }
        self.send_request(req)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_without_saving() {
        let mut a = App::open(
            unsafe { crate::create().unwrap() },
            vec![Class {
                name: "6.A".into(),
                total: 25,
                year: school_year(&today()).unwrap(),
                target: 6,
            }],
            vec![],
        );
        let (tx, _) = channel();
        let (answer, rx) = channel();
        a.edu.pipe = Some(Pipe {
            tx,
            rx,
            last: Instant::now(),
        });
        a.edu.plan_scope = Some((a.ui.text(10), a.ui.text(26)));
        for state in ["ready", "plan"] {
            answer
                .send(Reply {
                    children: vec![],
                    state: state.into(),
                    rows: vec![Count {
                        name: "6.A".into(),
                        total: 27,
                    }],
                    message: String::new(),
                })
                .unwrap();
            a.poll_edu();
        }
        assert_eq!(a.ui.send(106, LB_GETSEL, 0), 1);
        a.act(110).unwrap();
        assert_eq!(a.ui.text(27), "6.A");
        assert_eq!(a.ui.text(12), "");
        assert_eq!(a.classes[0].total, 25);
        assert!(a.draft.is_empty());
        a.ui.set(26, "2–4");
        assert!(a.act(110).is_err());
        assert_eq!(a.ui.send(106, LB_GETSEL, 0), 0);
        answer
            .send(Reply {
                state: "plan".into(),
                rows: vec![Count {
                    name: "6.A".into(),
                    total: 27,
                }],
                children: vec![],
                message: String::new(),
            })
            .unwrap();
        a.poll_edu();
        assert_eq!(a.ui.send(106, LB_GETSEL, 0), 0);
        assert!(a.ui.text(111).contains("změnily"));
        a.act(104).unwrap();
        assert_eq!(a.ui.send(106, LB_GETCOUNT, 0), 0);
        unsafe {
            DestroyWindow(a.ui.h);
        }
    }

    #[test]
    #[ignore = "requires packaged adapter alongside test executable"]
    fn packaged_adapter_offline() {
        let pipe = Pipe::open().unwrap();
        pipe.tx.send(json!({"action":"login","school":"invalid/path","year":2026,"user":"test","password":"dummy"})).unwrap();
        let result = pipe.rx.recv_timeout(Duration::from_secs(30)).unwrap();
        assert_eq!(result.state, "error");
        assert!(result.message.contains("subdoménu"));
    }
}
