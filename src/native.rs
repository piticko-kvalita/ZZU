use std::{
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetLocalTime},
    UI::{Controls::Dialogs::*, WindowsAndMessaging::*},
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn today() -> String {
    unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        format!("{:02}.{:02}.{}", t.wDay, t.wMonth, t.wYear)
    }
}
pub fn message(h: HWND, s: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(h, wide(s).as_ptr(), wide("ŽZU").as_ptr(), flags) }
}
pub fn path(h: HWND) -> Result<Option<PathBuf>, String> {
    unsafe {
        let mut buf = [0u16; 4096];
        let filter = wide("Sešit Excel (*.xlsx)\0*.xlsx\0");
        let ext = wide("xlsx");
        let mut of: OPENFILENAMEW = std::mem::zeroed();
        of.lStructSize = std::mem::size_of_val(&of) as u32;
        of.hwndOwner = h;
        of.lpstrFile = buf.as_mut_ptr();
        of.nMaxFile = buf.len() as u32;
        of.lpstrFilter = filter.as_ptr();
        of.lpstrDefExt = ext.as_ptr();
        of.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetSaveFileNameW(&mut of) == 0 {
            return if CommDlgExtendedError() == 0 {
                Ok(None)
            } else {
                Err("Nelze otevřít dialog pro uložení.".into())
            };
        }
        let p = PathBuf::from(String::from_utf16_lossy(
            &buf[..buf.iter().position(|&x| x == 0).unwrap_or(buf.len())],
        ));
        if !p
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("xlsx"))
        {
            return Err("Použijte koncovku .xlsx.".into());
        }
        Ok(Some(p))
    }
}
pub struct Window {
    pub h: HWND,
    pub scale: i32,
    fonts: [HFONT; 5],
    pub pages: Vec<(HWND, i32)>,
}
impl Window {
    pub fn new(h: HWND, scale: i32) -> Self {
        let font = |size: i32, weight| unsafe {
            CreateFontW(
                -size * scale / 96,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            )
        };
        Self {
            h,
            scale,
            pages: vec![],
            fonts: [
                font(15, 400),
                font(19, 600),
                font(27, 600),
                font(14, 400),
                font(16, 600),
            ],
        }
    }
    pub fn control(
        &self,
        id: i32,
        kind: &str,
        text: &str,
        [x, y, w, height]: [i32; 4],
        font: usize,
    ) -> HWND {
        let (class, style, ex) = match kind {
            "password" => (
                "EDIT",
                WS_TABSTOP | ES_PASSWORD as u32 | ES_AUTOHSCROLL as u32,
                0,
            ),
            "multi" => (
                "LISTBOX",
                WS_TABSTOP | WS_VSCROLL | LBS_MULTIPLESEL as u32 | LBS_NOINTEGRALHEIGHT as u32,
                0,
            ),
            "edit" => ("EDIT", WS_TABSTOP | ES_AUTOHSCROLL as u32, 0),
            "num" => ("EDIT", WS_TABSTOP | ES_NUMBER as u32, 0),
            "list" => (
                "LISTBOX",
                WS_TABSTOP
                    | WS_VSCROLL
                    | LBS_OWNERDRAWFIXED as u32
                    | LBS_HASSTRINGS as u32
                    | LBS_NOTIFY as u32
                    | LBS_NOINTEGRALHEIGHT as u32,
                0,
            ),
            "check" => ("BUTTON", WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0),
            "button" => ("BUTTON", WS_TABSTOP | BS_OWNERDRAW as u32, 0),
            "combo" => (
                "COMBOBOX",
                WS_TABSTOP | CBS_DROPDOWNLIST as u32 | WS_VSCROLL,
                0,
            ),
            _ => ("STATIC", 0x80, 0),
        };
        let px = |v: i32| v * self.scale / 96;
        unsafe {
            let child = CreateWindowExW(
                ex,
                wide(class).as_ptr(),
                wide(text).as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                px(x),
                px(y),
                px(w),
                px(height),
                self.h,
                id as usize as _,
                GetModuleHandleW(null()),
                null_mut(),
            );
            assert!(!child.is_null());
            SendMessageW(child, WM_SETFONT, self.fonts[font] as usize, 1);
            if class == "LISTBOX" {
                SendMessageW(child, LB_SETITEMHEIGHT, 0, px(40) as isize);
            }
            if class == "COMBOBOX" {
                crate::pages::install_combo(child);
                SendMessageW(child, CB_SETITEMHEIGHT, usize::MAX, px(30) as isize);
            }
            if class == "EDIT" {
                SendMessageW(child, 0xC5, if kind == "num" { 5 } else { 120 }, 0);
            }
            child
        }
    }
    pub fn get(&self, id: i32) -> HWND {
        unsafe { GetDlgItem(self.h, id) }
    }
    pub fn text(&self, id: i32) -> String {
        self.raw_text(id).trim().to_owned()
    }
    pub fn raw_text(&self, id: i32) -> String {
        unsafe {
            let mut buf = [0u16; 256];
            let n = GetWindowTextW(self.get(id), buf.as_mut_ptr(), 256);
            String::from_utf16_lossy(&buf[..n as usize])
        }
    }
    pub fn set(&self, id: i32, value: &str) {
        unsafe {
            SetWindowTextW(self.get(id), wide(value).as_ptr());
        }
    }
    pub fn send(&self, id: i32, msg: u32, index: usize) -> isize {
        unsafe { SendMessageW(self.get(id), msg, index, 0) }
    }
    pub fn add(&self, id: i32, msg: u32, value: &str) {
        unsafe {
            let h = self.get(id);
            let v = wide(value);
            SendMessageW(h, msg, 0, v.as_ptr() as isize);
        }
    }
    pub fn selected(&self, id: i32) -> Result<usize, String> {
        usize::try_from(self.send(id, LB_GETCURSEL, 0))
            .map_err(|_| "Nejdřív vyberte položku v seznamu.".into())
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        for f in self.fonts {
            unsafe {
                DeleteObject(f);
            }
        }
    }
}
