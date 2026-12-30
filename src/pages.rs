use crate::native::*;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Controls::*, WindowsAndMessaging::*},
};
pub const W: i32 = 1020;
pub const H: i32 = 680;
pub const TITLES: [&str; 5] = ["Přehled", "Akce", "Třídy", "Výkazy", "EduPage"];
impl Window {
    pub fn layout(&mut self) {
        let mut items = vec![];
        let mut page = 0;
        macro_rules! put {
            ($id:expr,$k:expr,$t:expr,$x:expr,$y:expr,$w:expr,$h:expr,$f:expr) => {{
                let h = self.control($id, $k, $t, [$x, $y, $w, $h], $f);
                items.push((h, page));
            }};
        }
        macro_rules! label {
            ($s:expr,$x:expr,$y:expr,$w:expr) => {
                put!(0, "", $s, $x, $y, $w, 22, 3)
            };
        }
        macro_rules! button {
            ($n:expr,$s:expr,$x:expr,$y:expr,$w:expr) => {
                put!($n, "button", $s, $x, $y, $w, 40, 4)
            };
        }
        for (i, t) in TITLES.iter().enumerate() {
            put!(
                if i == 4 { 47 } else { 40 + i as i32 },
                "button",
                t,
                12,
                79 + 48 * i as i32,
                166,
                42,
                4
            );
        }
        put!(30, "", "Přehled", 218, 16, 280, 44, 2);
        put!(136, "", "Motiv", 507, 28, 47, 22, 3);
        put!(135, "combo", "", 557, 20, 164, 230, 0);
        for p in crate::motiv::THEMES {
            self.add(135, CB_ADDSTRING, p.name)
        }
        self.send(135, CB_SETCURSEL, crate::motiv::index());
        put!(31, "", "Školní rok", 744, 28, 90, 22, 3);
        put!(1, "combo", "", 834, 20, 156, 240, 0);
        put!(25, "", "", 228, 638, 754, 30, 0);
        put!(
            130,
            "",
            concat!("ŽZU ", env!("CARGO_PKG_VERSION")),
            24,
            363,
            152,
            25,
            4
        );
        put!(131, "", "Aktualizace", 24, 397, 156, 25, 4);
        put!(132, "", "Přenosná verze", 24, 427, 152, 72, 3);
        put!(134, "button", "Zkontrolovat", 12, 500, 166, 40, 0);
        put!(133, "button", "O aktualizacích", 12, 548, 166, 40, 0);
        put!(114, "", "Místní režim", 45, 622, 135, 28, 3);
        page = 1;
        put!(53, "", "", 218, 85, 390, 40, 1);
        button!(48, "Zapsat akci", 808, 85, 182);
        button!(49, "Z EduPage", 672, 85, 124);
        for (i, title) in ["Uložené akce", "Celková účast", "Splněné cíle tříd"]
            .iter()
            .enumerate()
        {
            let x = 234 + i as i32 * 263;
            put!(54 + i as i32, "", title, x, 169, 210, 20, 3);
            put!(50 + i as i32, "", "", x, 190, 210, 41, 2);
        }
        put!(0, "", "Cíle tříd", 234, 279, 168, 28, 1);
        put!(0, "", "Poslední akce", 629, 279, 176, 28, 1);
        button!(44, "Všechny třídy", 430, 273, 140);
        button!(45, "Všechny výkazy", 820, 273, 152);
        for i in 0..5 {
            put!(60 + i, "", "", 235, 332 + i * 59, 328, 21, 4);
            put!(70 + i, "", "", 629, 330 + i * 59, 340, 21, 4);
            put!(80 + i, "", "", 629, 353 + i * 59, 340, 20, 3);
        }
        page = 2;
        put!(8, "", "Nová akce", 228, 104, 500, 28, 1);
        label!("Název akce", 228, 148, 340);
        put!(9, "edit", "", 239, 182, 339, 22, 0);
        label!("Datum", 610, 148, 176);
        put!(10, "edit", &today(), 621, 182, 166, 22, 0);
        label!("Vyučovací hodiny", 818, 148, 164);
        put!(26, "edit", "", 829, 182, 142, 22, 0);

        put!(0, "", "Účast tříd", 228, 243, 350, 28, 1);
        label!("Počet přítomných", 590, 268, 202);
        label!("Třída", 228, 268, 160);
        put!(27, "combo", "", 228, 296, 216, 240, 0);
        put!(11, "", "Celkem –", 460, 304, 120, 23, 0);
        put!(12, "num", "", 601, 304, 184, 22, 0);
        button!(13, "Přidat třídu", 816, 294, 166);
        put!(14, "list", "", 228, 384, 754, 122, 0);
        put!(18, "", "", 228, 519, 572, 28, 4);
        button!(15, "Odebrat řádek", 826, 511, 156);
        button!(16, "Vyčistit", 690, 579, 112);
        button!(17, "Uložit akci", 816, 579, 166);
        button!(120, "Docházka z EduPage", 746, 229, 236);
        button!(46, "Nastavit třídy", 228, 579, 156);
        page = 3;
        put!(0, "", "Třídy ve školním roce", 246, 120, 340, 30, 1);
        put!(7, "list", "", 236, 194, 392, 356, 0);
        put!(
            0,
            "",
            "Nový název vytvoří další třídu.",
            246,
            567,
            380,
            28,
            0
        );
        put!(0, "", "Nastavení třídy", 695, 120, 260, 32, 1);
        label!("Název třídy", 695, 178, 236);
        put!(2, "edit", "", 695, 210, 256, 24, 0);
        label!("Počet žáků", 695, 268, 236);
        put!(3, "num", "", 695, 300, 256, 24, 0);
        label!("Roční cíl akcí", 695, 358, 236);
        put!(4, "num", "5", 695, 390, 256, 24, 0);
        button!(5, "Uložit třídu", 695, 468, 266);
        button!(6, "Nová třída", 695, 524, 266);
        page = 4;
        put!(0, "", "Historie akcí", 246, 115, 465, 32, 1);
        button!(19, "Upravit akci", 788, 108, 174);
        put!(22, "list", "", 232, 195, 740, 166, 0);
        put!(0, "", "Export do Excelu", 246, 416, 420, 32, 1);
        label!("Záhlaví výkazu", 246, 454, 390);
        put!(23, "edit", "ŽZU – Přehled účasti", 246, 490, 416, 24, 0);
        label!("Barevný styl", 695, 454, 244);
        put!(24, "combo", "", 695, 486, 267, 150, 0);
        for s in ["Modrá", "Zelená", "Černobílá"] {
            self.add(24, CB_ADDSTRING, s)
        }
        self.send(24, CB_SETCURSEL, 0);
        button!(20, "Exportovat vybranou akci", 424, 553, 260);
        button!(21, "Exportovat celý rok", 700, 553, 262);
        page = 5;
        put!(0, "", "Připojení školy", 228, 100, 294, 30, 1);
        label!("Škola (část před .edupage.org)", 228, 138, 275);
        put!(100, "edit", "", 238, 170, 255, 22, 0);
        label!("Uživatelské jméno", 228, 206, 265);
        put!(101, "edit", "", 238, 238, 255, 22, 0);
        label!("Heslo", 228, 274, 265);
        put!(102, "password", "", 238, 306, 255, 22, 0);
        put!(112, "check", "Zapamatovat přihlášení", 228, 339, 275, 24, 0);
        put!(115, "", "", 228, 367, 279, 40, 3);
        label!("Ověřovací kód (při výzvě)", 228, 412, 265);
        put!(105, "password", "", 238, 444, 255, 22, 0);
        button!(103, "Načíst třídy", 228, 487, 166);
        button!(104, "Odpojit", 404, 487, 100);
        button!(113, "Zapomenout účet", 228, 535, 276);
        put!(0, "", "Třídy a počty žáků", 551, 106, 300, 30, 1);
        button!(109, "Vybrat vše", 858, 102, 124);
        put!(106, "multi", "", 551, 158, 431, 242, 0);
        button!(107, "Uložit vybrané třídy", 551, 415, 431);
        put!(
            0,
            "",
            "Podle data a hodin z formuláře akce označíte třídy z rozvrhu učitele.",
            551,
            475,
            426,
            54,
            0
        );
        button!(108, "Označit podle rozvrhu", 551, 531, 238);
        button!(110, "Zpět na akci", 799, 531, 183);
        put!(
            111,
            "",
            "Přihlaste se školním účtem učitele.",
            228,
            594,
            754,
            36,
            4
        );
        page = 6;
        put!(121, "", "", 228, 104, 550, 30, 1);
        button!(127, "Načíst znovu", 814, 97, 168);
        put!(
            0,
            "",
            "Vyberte žáka a potvrďte účast. Otazník znamená chybějící nebo rozporný údaj.",
            228,
            145,
            754,
            25,
            0
        );
        put!(122, "list", "", 228, 210, 754, 204, 0);
        put!(129, "", "", 228, 424, 754, 63, 0);
        put!(128, "", "", 228, 498, 407, 29, 4);
        button!(123, "Přítomen", 648, 490, 156);
        button!(124, "Chybí", 816, 490, 166);
        button!(126, "Zrušit", 228, 578, 122);
        button!(125, "Potvrdit účast třídy", 714, 578, 268);
        self.pages = items;
        self.page(1);
    }
    pub fn context_actions(&self) {
        unsafe {
            let page = GetWindowLongPtrW(self.h, GWLP_USERDATA);
            let event = page == 2;
            if page == 1 {
                let first = self.send(27, CB_GETCOUNT, 0) == 0;
                let empty = self.send(22, LB_GETCOUNT, 0) == 0;
                ShowWindow(self.get(49), if first { SW_SHOWNA } else { SW_HIDE });
                for id in 60..=84 {
                    if (65..70).contains(&id) || (75..80).contains(&id) {
                        continue;
                    }
                    ShowWindow(
                        self.get(id),
                        if (id < 70 && first) || (id >= 70 && empty) {
                            SW_HIDE
                        } else {
                            SW_SHOWNA
                        },
                    );
                }
            }
            let rows = self.send(14, LB_GETCOUNT, 0) > 0;
            let classes = self.send(27, CB_GETCOUNT, 0) > 0;
            for (id, visible) in [(15, rows), (14, rows), (46, !classes), (18, rows)] {
                ShowWindow(
                    self.get(id),
                    if event && visible { SW_SHOWNA } else { SW_HIDE },
                );
            }
            for (id, enabled) in [
                (13, classes),
                (17, rows),
                (12, classes),
                (27, classes),
                (15, self.selected(14).is_ok()),
                (19, self.selected(22).is_ok()),
                (20, self.selected(22).is_ok()),
                (21, self.send(22, LB_GETCOUNT, 0) > 0),
            ] {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                    self.get(id),
                    enabled as i32,
                );
            }
            InvalidateRect(self.h, null(), 0);
        }
    }
    pub fn page(&self, n: i32) {
        self.set(
            30,
            if n == 6 {
                "Kontrola docházky"
            } else {
                TITLES[(n - 1) as usize]
            },
        );
        unsafe {
            SetWindowLongPtrW(self.h, GWLP_USERDATA, n as isize);
            for &(child, p) in &self.pages {
                if p != 0 {
                    ShowWindow(child, if p == n { SW_SHOWNA } else { SW_HIDE });
                }
            }
            self.context_actions();
            RedrawWindow(
                self.h,
                null(),
                std::ptr::null_mut(),
                RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_ERASE,
            );
        }
    }
}
unsafe fn fill(dc: HDC, r: RECT, color: u32, radius: i32) {
    let b = CreateSolidBrush(color);
    let old = SelectObject(dc, b);
    let pen = SelectObject(dc, GetStockObject(NULL_PEN));
    RoundRect(dc, r.left, r.top, r.right + 1, r.bottom + 1, radius, radius);
    SelectObject(dc, pen);
    SelectObject(dc, old);
    DeleteObject(b);
}
unsafe fn text(dc: HDC, mut r: RECT, s: &str, color: u32, center: bool) {
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, color);
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut r,
        DT_VCENTER
            | DT_SINGLELINE
            | DT_NOPREFIX
            | DT_END_ELLIPSIS
            | if center { DT_CENTER } else { DT_LEFT },
    );
}
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::{GetFocus, IsWindowEnabled},
    Shell::{DefSubclassProc, SetWindowSubclass},
};

pub unsafe fn static_color(dc: HDC, h: HWND) -> isize {
    let theme = crate::motiv::current();
    let id = GetDlgCtrlID(h);
    let font = SendMessageW(h, WM_GETFONT, 0, 0);
    let small = SendMessageW(GetDlgItem(GetParent(h), 31), WM_GETFONT, 0, 0);
    SetTextColor(
        dc,
        if id == 25 {
            theme.accent
        } else if font == small || id == 11 {
            theme.muted
        } else {
            theme.ink
        },
    );
    let bg = match id {
        114 | 130..=132 => theme.nav,
        25 | 30 | 31 | 136 | 50..=56 => theme.bg,
        _ => theme.panel,
    };
    SetBkColor(dc, bg);
    SetDCBrushColor(dc, bg);
    GetStockObject(DC_BRUSH) as isize
}
unsafe fn inset(mut r: RECT, n: i32) -> RECT {
    InflateRect(&mut r, -n, -n);
    r
}
unsafe fn frame(dc: HDC, r: RECT, bg: u32, edge: u32, width: i32) {
    fill(dc, r, edge, 12);
    fill(dc, inset(r, width), bg, 10);
}
unsafe fn symbol(dc: HDC, r: RECT, s: &str, color: u32, size: i32) {
    let f = CreateFontW(
        -size,
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe MDL2 Assets").as_ptr(),
    );
    let old = SelectObject(dc, f);
    text(dc, r, s, color, true);
    SelectObject(dc, old);
    DeleteObject(f);
}
pub unsafe fn install_combo(h: HWND) {
    SetWindowSubclass(h, Some(combo), 1, 0);
}
unsafe extern "system" fn combo(h: HWND, m: u32, w: usize, l: isize, _: usize, _: usize) -> isize {
    let theme = crate::motiv::current();
    match m {
        WM_PAINT | WM_PRINTCLIENT | WM_PRINT => {
            let mut ps = std::mem::zeroed();
            let dc = if m == WM_PAINT {
                BeginPaint(h, &mut ps)
            } else {
                w as HDC
            };
            let mut r: RECT = std::mem::zeroed();
            GetClientRect(h, &mut r);
            let focused = GetFocus() == h
                && SendMessageW(h, WM_QUERYUISTATE, 0, 0) & UISF_HIDEFOCUS as isize == 0;
            let enabled = IsWindowEnabled(h) != 0;
            let u = (r.bottom / 3).max(5);
            fill(
                dc,
                r,
                if matches!(GetDlgCtrlID(h), 1 | 135) {
                    theme.bg
                } else {
                    theme.panel
                },
                0,
            );
            frame(
                dc,
                r,
                if enabled { theme.panel } else { theme.nav },
                if focused { theme.accent } else { theme.border },
                if focused { 2 } else { 1 },
            );
            let mut arrow = r;
            arrow.left = r.right - u * 3;
            symbol(dc, arrow, "\u{e70d}", theme.muted, u);
            let mut buf = [0; 160];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), 160);
            let title = if n == 0 {
                "Vybrat třídu".into()
            } else {
                String::from_utf16_lossy(&buf[..n as usize])
            };
            let old = SelectObject(dc, SendMessageW(h, WM_GETFONT, 0, 0) as _);
            r.left += u;
            if GetDlgCtrlID(h) == 135 {
                let size = u.max(6);
                let top = (r.bottom - size) / 2;
                fill(
                    dc,
                    RECT {
                        left: r.left,
                        top,
                        right: r.left + size,
                        bottom: top + size,
                    },
                    theme.accent,
                    size,
                );
                r.left += size + u / 2;
            }
            r.right = arrow.left;
            text(
                dc,
                r,
                &title,
                if n == 0 { theme.muted } else { theme.ink },
                false,
            );
            SelectObject(dc, old);
            if m == WM_PAINT {
                EndPaint(h, &ps);
            }
            0
        }
        WM_ERASEBKGND => 1,
        _ => {
            let v = DefSubclassProc(h, m, w, l);
            if matches!(
                m,
                WM_SETFOCUS
                    | WM_KILLFOCUS
                    | CB_SETCURSEL
                    | WM_ENABLE
                    | WM_LBUTTONUP
                    | WM_KEYUP
                    | WM_UPDATEUISTATE
            ) {
                InvalidateRect(h, null(), 0);
            }
            v
        }
    }
}
unsafe fn row(d: &DRAWITEMSTRUCT) {
    let theme = crate::motiv::current();
    if d.itemID == u32::MAX {
        return;
    }
    let dc = d.hDC;
    let r = d.rcItem;
    let len = SendMessageW(d.hwndItem, LB_GETTEXTLEN, d.itemID as usize, 0);
    if len < 0 {
        return;
    }
    let mut buf = vec![0u16; len as usize + 1];
    SendMessageW(
        d.hwndItem,
        LB_GETTEXT,
        d.itemID as usize,
        buf.as_mut_ptr() as isize,
    );
    let line = String::from_utf16_lossy(&buf[..len as usize]);
    let selected = d.itemState & ODS_SELECTED != 0;
    fill(dc, r, if selected { theme.wash } else { theme.panel }, 0);
    let cols: &[i32] = match d.CtlID {
        122 => &[0, 30, 80, 100],
        14 => &[0, 25, 44, 64, 83, 100],
        7 => &[0, 27, 52, 70, 100],
        _ => &[0, 16, 48, 69, 87, 100],
    };
    let old = SelectObject(dc, SendMessageW(d.hwndItem, WM_GETFONT, 0, 0) as _);
    let fields: Vec<_> = line.split('\t').collect();
    for (i, pair) in cols.windows(2).enumerate() {
        let Some(value) = fields.get(i) else { break };
        let mut cell = r;
        cell.left += r.right * pair[0] / 100 + 10;
        cell.right = r.right * pair[1] / 100 - 4;
        text(
            dc,
            cell,
            value,
            if d.CtlID == 122 && i == 1 && value.starts_with("Změna") {
                theme.warn
            } else if d.CtlID == 122 && i == 2 {
                match *value {
                    "Chybí" => theme.danger,
                    "Ověřit" => theme.warn,
                    _ => theme.success,
                }
            } else if selected {
                theme.accent
            } else if i == 0 || i == 1 {
                theme.ink
            } else {
                theme.muted
            },
            false,
        );
    }
    if d.itemState & ODS_FOCUS != 0 && d.itemState & ODS_NOFOCUSRECT == 0 {
        let b = CreateSolidBrush(theme.accent);
        FrameRect(dc, &r, b);
        DeleteObject(b);
    }
    SelectObject(dc, old);
}
pub unsafe fn draw(h: HWND, l: LPARAM) {
    let theme = crate::motiv::current();
    let d = &*(l as *const DRAWITEMSTRUCT);
    if d.CtlType == ODT_LISTBOX {
        return row(d);
    }
    let id = d.CtlID as i32;
    let nav = (40..44).contains(&id) || id == 47;
    let idx = if id == 47 { 4 } else { id - 40 };
    let active = nav && GetWindowLongPtrW(h, GWLP_USERDATA) == (idx + 1) as isize;
    let primary = matches!(id, 5 | 17 | 21 | 48 | 46 | 103 | 107 | 125);
    let dc = d.hDC;
    let mut r = d.rcItem;
    let mut buf = [0u16; 96];
    let n = GetWindowTextW(d.hwndItem, buf.as_mut_ptr(), 96);
    let title = String::from_utf16_lossy(&buf[..n as usize]);
    let old = SelectObject(dc, SendMessageW(d.hwndItem, WM_GETFONT, 0, 0) as _);
    let pressed = d.itemState & ODS_SELECTED != 0;
    let disabled = d.itemState & ODS_DISABLED != 0;
    let focus = d.itemState & ODS_FOCUS != 0 && d.itemState & ODS_NOFOCUSRECT == 0;
    let surface = if nav || matches!(id, 133 | 134) {
        theme.nav
    } else if matches!(id, 48 | 49) {
        theme.bg
    } else {
        theme.panel
    };

    let bg = if disabled {
        theme.nav
    } else if pressed && primary {
        theme.pressed
    } else if pressed || active {
        theme.wash
    } else if id == 49 {
        theme.panel
    } else if id == 13 {
        theme.wash
    } else if primary {
        theme.accent
    } else {
        surface
    };
    let fg = if disabled {
        theme.disabled
    } else if primary {
        theme.on_accent
    } else if active || id == 13 {
        theme.accent
    } else if matches!(id, 15 | 113) {
        theme.danger
    } else {
        theme.ink
    };
    let border = if !nav && !primary && !disabled && !matches!(id, 13 | 15 | 16 | 44 | 45) {
        theme.border
    } else {
        bg
    };

    let edge = if focus {
        if primary {
            theme.ink
        } else {
            theme.accent
        }
    } else {
        border
    };
    fill(dc, r, surface, 0);
    frame(dc, r, bg, edge, if focus { 2 } else { 1 });
    if nav {
        r.left += r.bottom / 3;
    }
    text(dc, r, &title, fg, !nav);
    SelectObject(dc, old);
}

pub unsafe fn paint(h: HWND, dc: HDC) {
    let theme = crate::motiv::current();
    let mut bounds: RECT = std::mem::zeroed();
    GetClientRect(h, &mut bounds);
    let px = |v: i32| v * bounds.right / W;
    let rect = |x: i32, y: i32, w: i32, b: i32| RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + b),
    };
    fill(dc, bounds, theme.bg, 0);
    fill(dc, rect(0, 0, 190, H), theme.nav, 0);
    let rule = |x, y, w| fill(dc, rect(x, y, w, 1), theme.line, 0);
    fill(dc, rect(189, 0, 1, H), theme.line, 0);
    let page = GetWindowLongPtrW(h, GWLP_USERDATA);
    if page != 1 {
        fill(dc, rect(206, 79, 798, 554), theme.line, px(14));
        fill(dc, rect(207, 80, 796, 552), theme.panel, px(13));
    }
    let font = |id| SendMessageW(GetDlgItem(h, id), WM_GETFONT, 0, 0) as HGDIOBJ;
    let old = SelectObject(dc, font(40));
    text(
        dc,
        rect(26, 19, 158, 36),
        "Evidence účasti",
        theme.ink,
        false,
    );
    SelectObject(dc, font(31));
    rule(20, 605, 149);
    let connection = GetWindowLongPtrW(GetDlgItem(h, 114), GWLP_USERDATA);
    let dot = match connection {
        1 => theme.success,
        2 => theme.warn,
        3 => theme.accent,
        _ => theme.muted,
    };
    fill(dc, rect(22, 627, 12, 12), dot, px(12));
    let field = |id, x, y, w| {
        let focus = GetFocus() == GetDlgItem(h, id);
        frame(
            dc,
            rect(x, y, w, 38),
            theme.panel,
            if focus { theme.accent } else { theme.border },
            if focus { 2 } else { 1 },
        );
    };
    let headers = |x: i32, y: i32, width: i32, names: &[(&str, i32)]| {
        fill(dc, rect(x, y, width, 32), theme.nav, 8);
        for (s, start) in names {
            text(
                dc,
                rect(x + width * start / 100 + 10, y, width / 4, 32),
                s,
                theme.muted,
                false,
            );
        }
    };
    match GetWindowLongPtrW(h, GWLP_USERDATA) {
        1 => {
            rule(216, 145, 776);
            for x in [474, 737] {
                fill(dc, rect(x, 170, 1, 62), theme.line, 0);
            }
            for x in [216, 611] {
                fill(dc, rect(x, 264, 381, 368), theme.line, px(14));
                fill(dc, rect(x + 1, 265, 379, 366), theme.panel, px(13));
                rule(x + 18, 315, 342);
            }
            for (list, x, title, sub, extra) in [
                (
                    27,
                    216,
                    "Zatím žádné třídy",
                    "U každé třídy nastavte roční cíl.",
                    "Tady uvidíte, kolik akcí ještě zbývá.",
                ),
                (
                    22,
                    611,
                    "Zatím žádné akce",
                    "Po uložení tu najdete datum akce",
                    "a počet přítomných žáků.",
                ),
            ] {
                let count = if list == 27 { CB_GETCOUNT } else { LB_GETCOUNT };
                if SendMessageW(GetDlgItem(h, list), count, 0, 0) == 0 {
                    SelectObject(dc, font(40));
                    text(dc, rect(x + 10, 426, 361, 26), title, theme.ink, true);
                    SelectObject(dc, font(31));
                    text(dc, rect(x + 10, 458, 361, 23), sub, theme.muted, true);
                    text(dc, rect(x + 10, 480, 361, 23), extra, theme.muted, true);
                }
            }
            for i in 0..5 {
                let v = GetWindowLongPtrW(GetDlgItem(h, 60 + i), GWLP_USERDATA) as i32;
                if v > 0 {
                    let y = 360 + i * 59;
                    fill(dc, rect(236, y, 330, 6), theme.track, 6);
                    if v > 1 {
                        fill(
                            dc,
                            rect(236, y, 330 * (v - 1) / 100, 6),
                            if v == 101 {
                                theme.accent
                            } else {
                                theme.progress
                            },
                            6,
                        );
                    }
                }
            }
        }
        2 => {
            field(9, 228, 173, 361);
            field(10, 610, 173, 188);
            field(26, 818, 173, 164);
            rule(228, 224, 754);
            field(12, 590, 295, 206);
            rule(228, 562, 754);
            if SendMessageW(GetDlgItem(h, 14), LB_GETCOUNT, 0, 0) > 0 {
                headers(
                    228,
                    352,
                    754,
                    &[
                        ("Třída", 0),
                        ("Žáků", 25),
                        ("Přítomno", 44),
                        ("Chybí", 64),
                        ("Účast", 83),
                    ],
                );
            } else {
                let empty = SendMessageW(GetDlgItem(h, 27), CB_GETCOUNT, 0, 0) == 0;
                fill(dc, rect(228, 360, 754, 169), theme.nav, 14);
                SelectObject(dc, font(40));
                text(
                    dc,
                    rect(235, 431, 740, 25),
                    if empty {
                        "Nejdřív přidejte třídu"
                    } else {
                        "Zatím není přidaná žádná třída"
                    },
                    theme.ink,
                    true,
                );
                SelectObject(dc, font(31));
                text(
                    dc,
                    rect(235, 460, 740, 24),
                    if empty {
                        "V nastavení tříd vyplňte počet žáků a roční cíl. Rozepsaná akce tu zůstane."
                    } else {
                        "Vyberte třídu a zadejte počet přítomných žáků."
                    },
                    theme.muted,
                    true,
                );
            }
        }
        3 => {
            headers(
                236,
                162,
                392,
                &[("Třída", 0), ("Počet", 27), ("Cíl", 52), ("Stav", 70)],
            );
            fill(dc, rect(658, 120, 1, 480), theme.line, 0);
            for (i, y) in [210, 300, 390].into_iter().enumerate() {
                field(2 + i as i32, 685, y - 9, 276);
            }
        }
        6 => {
            headers(
                228,
                178,
                754,
                &[("Žák", 0), ("Záznamy EduPage", 30), ("Na akci", 80)],
            );
            rule(228, 553, 754);
        }
        5 => {
            for (id, y) in [(100, 161), (101, 229), (102, 297), (105, 435)] {
                field(id, 228, y, 276);
            }
            fill(dc, rect(527, 104, 1, 466), theme.line, 0);
            rule(531, 582, 451);
        }
        4 => {
            headers(
                232,
                163,
                740,
                &[
                    ("Datum", 0),
                    ("Akce", 16),
                    ("Třídy", 48),
                    ("Přítomno", 69),
                    ("Účast", 87),
                ],
            );
            rule(228, 382, 754);
            field(23, 236, 481, 436);
        }
        _ => {}
    }
    SelectObject(dc, old);
}
