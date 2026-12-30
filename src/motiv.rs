use crate::native::Window;
use std::{cell::Cell, fs, path::Path};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Všechny barvy v tabulce jsou v RGB. GDI přijímá COLORREF v opačném pořadí.
const fn rgb(n: u32) -> u32 {
    n.swap_bytes() >> 8
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub name: &'static str,
    pub key: &'static str,
    pub nav: u32,
    pub bg: u32,
    pub panel: u32,
    pub ink: u32,
    pub muted: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub wash: u32,
    pub line: u32,
    pub border: u32,
    pub pressed: u32,
    pub danger: u32,
    pub warn: u32,
    pub success: u32,
    pub progress: u32,
    pub track: u32,
    pub disabled: u32,
}
const fn palette(name: &'static str, key: &'static str, v: [u32; 17]) -> Palette {
    Palette {
        name,
        key,
        nav: rgb(v[0]),
        bg: rgb(v[1]),
        panel: rgb(v[2]),
        ink: rgb(v[3]),
        muted: rgb(v[4]),
        accent: rgb(v[5]),
        on_accent: rgb(v[6]),
        wash: rgb(v[7]),
        line: rgb(v[8]),
        border: rgb(v[9]),
        pressed: rgb(v[10]),
        danger: rgb(v[11]),
        warn: rgb(v[12]),
        success: rgb(v[13]),
        progress: rgb(v[14]),
        disabled: rgb(v[15]),
        track: rgb(v[16]),
    }
}
pub const THEMES: [Palette; 5] = [
    palette(
        "Klasika",
        "klasika",
        [
            0xf6f8fa, 0xffffff, 0xffffff, 0x1b2739, 0x47586c, 0x1557ac, 0xffffff, 0xdfefff,
            0xdee4eb, 0xb5c1d0, 0x0f4180, 0xa1273f, 0x854709, 0x11613d, 0x356fb4, 0x5c6878,
            0xdee4eb,
        ],
    ),
    palette(
        "Les",
        "les",
        [
            0xe1eee6, 0xf5f9f4, 0xffffff, 0x15382e, 0x405e51, 0x096048, 0xffffff, 0xc7e6d3,
            0xc3d8c9, 0x91ae9e, 0x054531, 0x992a38, 0x784305, 0x115337, 0x207256, 0x4a655b,
            0xc3d8c9,
        ],
    ),
    palette(
        "Levandule",
        "levandule",
        [
            0xeee8fb, 0xf9f7fe, 0xffffff, 0x2d2247, 0x574b6f, 0x6335a6, 0xffffff, 0xe3d5fa,
            0xded5ec, 0xb7a6ce, 0x442176, 0x99233d, 0x774108, 0x10573b, 0x8051b9, 0x67597c,
            0xded5ec,
        ],
    ),
    palette(
        "Půlnoc",
        "pulnoc",
        [
            0x101827, 0x151f31, 0x1e2b40, 0xf1f6ff, 0xb3c6de, 0x80dcf5, 0x092333, 0x21435b,
            0x354760, 0x607a99, 0x57bad8, 0xffa4b1, 0xffce81, 0x87e9bc, 0x58bbdb, 0x99aabc,
            0x354760,
        ],
    ),
    palette(
        "Kontrast",
        "kontrast",
        [
            0x000000, 0x000000, 0x000000, 0xffffff, 0xf5f5f5, 0xffe54d, 0x000000, 0x202c42,
            0xc7cfdf, 0xffffff, 0xffcd39, 0xffb7c1, 0xffdf8b, 0x77ffd0, 0xffe54d, 0xaaaaaa,
            0x535e75,
        ],
    ),
];
thread_local! {static ACTIVE:Cell<usize>=const{Cell::new(0)};}
pub fn current() -> Palette {
    THEMES[ACTIVE.get()]
}
pub fn index() -> usize {
    ACTIVE.get()
}
const FILE: &str = "motiv.txt";
pub fn restore(dir: &Path) {
    let i = fs::read_to_string(dir.join(FILE))
        .ok()
        .and_then(|s| THEMES.iter().position(|p| p.key == s.trim()))
        .unwrap_or(0);
    ACTIVE.set(i)
}
pub fn select(ui: &Window, dir: &Path) -> Result<(), String> {
    let i = ui.send(135, CB_GETCURSEL, 0) as usize;
    let p = THEMES.get(i).ok_or("Vyberte motiv.")?;
    if index() == i {
        return Ok(());
    }
    let tmp = dir.join("motiv.tmp");
    if fs::create_dir_all(dir)
        .and_then(|_| fs::write(&tmp, p.key))
        .and_then(|_| fs::rename(tmp, dir.join(FILE)))
        .is_err()
    {
        ui.send(135, CB_SETCURSEL, index());
        return Err("Motiv se nepodařilo uložit. Zkontrolujte oprávnění složky ŽZU.".into());
    }
    ACTIVE.set(i);
    unsafe {
        RedrawWindow(
            ui.h,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn light(v: u32) -> f64 {
        let ch = |x: u32| {
            let c = (x & 255) as f64 / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(v) + 0.7152 * ch(v >> 8) + 0.0722 * ch(v >> 16)
    }
    #[test]
    fn progress_contrast() {
        for p in THEMES {
            for fg in [p.progress, p.accent] {
                let (x, y) = (light(fg), light(p.track));
                let ratio = (x.max(y) + 0.05) / (x.min(y) + 0.05);
                assert!(ratio >= 3.0, "{} {ratio:.2}", p.name);
            }
        }
    }
    #[test]
    fn contrast() {
        for p in THEMES {
            let check = |a, b| {
                let (x, y) = (light(a), light(b));
                let ratio = (x.max(y) + 0.05) / (x.min(y) + 0.05);
                assert!(ratio >= 4.5, "{} {a:06x}/{b:06x} {ratio:.2}", p.name)
            };
            for bg in [p.bg, p.nav, p.panel, p.wash] {
                for fg in [p.ink, p.muted, p.accent, p.danger, p.warn, p.success] {
                    check(fg, bg)
                }
            }
            check(p.disabled, p.nav);
            check(p.on_accent, p.accent);
            check(p.on_accent, p.pressed);
        }
    }
}
