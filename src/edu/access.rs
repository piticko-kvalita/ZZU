use super::*;
use vault::{Login, Vault};
use windows_sys::Win32::UI::Controls::BST_CHECKED;

#[derive(Default)]
pub(super) struct Access {
    pub vault: Vault,
    pub saved: bool,
    pub paused: bool,
    unavailable: bool,
    #[cfg(test)]
    next: Option<Pipe>,
}
impl App {
    pub fn init_account(&mut self) {
        match self.edu.access.vault.load() {
            Ok(Some(account)) => {
                self.edu.access.saved = true;
                self.ui.set(100, &account.school);
                self.ui.set(101, &account.user);
                self.ui.set(
                    111,
                    "Účet je uložený ve Windows. ŽZU se připojí při prvním dotazu.",
                );
            }
            Ok(None) => {}
            Err(e) => {
                self.ui.set(111, &e);
                self.edu.access.unavailable = true;
            }
        }
        self.edu_controls();
    }
    pub(super) fn account_controls(&self) {
        let e = &self.edu;
        let saved = e.access.saved;
        if saved {
            self.ui.send(112, BM_SETCHECK, BST_CHECKED as usize);
        }
        for id in [100, 101, 102, 112] {
            unsafe {
                EnableWindow(self.ui.get(id), (e.pipe.is_none() && !saved) as i32);
            }
        }
        unsafe {
            EnableWindow(self.ui.get(113), (saved || e.access.unavailable) as i32);
            EnableWindow(
                self.ui.get(108),
                (!e.busy && (e.ready || (saved && !e.access.paused && e.pipe.is_none()))) as i32,
            );
            EnableWindow(self.ui.get(127), (!e.busy) as i32);
            EnableWindow(
                self.ui.get(125),
                (!e.busy
                    && !e.review.choices.is_empty()
                    && e.review.choices.iter().all(Option::is_some)) as i32,
            );
        }
        let (state, label) = if e.factor {
            (2, "Ověřit přihlášení")
        } else if e.ready {
            (1, "Připojeno")
        } else if e.busy {
            (3, "Připojuji…")
        } else {
            (0, "Místní režim")
        };
        unsafe {
            SetWindowLongPtrW(self.ui.get(114), GWLP_USERDATA, state);
            windows_sys::Win32::Graphics::Gdi::InvalidateRect(self.ui.h, std::ptr::null(), 0);
        }
        self.ui.set(114, label);
        self.ui.set(
            115,
            if saved {
                "Přihlášení je uložené v tomto profilu Windows."
            } else {
                "Na sdíleném účtu Windows přihlášení neukládejte."
            },
        );
        if e.ready {
            self.ui.set(103, "Připojeno");
        } else if saved && !e.factor {
            self.ui.set(103, "Připojit účet");
        }
    }
    pub(super) fn forget_account(&mut self) -> Result<(), String> {
        self.edu.access.vault.forget()?;
        self.edu.access.unavailable = false;
        self.edu.access.saved = false;
        self.edu.access.paused = true;
        self.ui.send(112, BM_SETCHECK, 0);
        self.disconnect("Účet byl odebrán z tohoto profilu Windows.");
        Ok(())
    }
    pub(super) fn persist_login(&mut self) -> Result<(), String> {
        if let Some(login) = self.edu.pending.take() {
            self.edu.access.vault.save(&login)?;
            self.edu.access.saved = true;
        }
        Ok(())
    }
    pub(super) fn start_login(&mut self) -> Result<Value, String> {
        let saved = self.edu.access.saved;
        let login = if saved {
            self.edu.access.vault.load()?.ok_or_else(|| {
                self.edu.access.saved = false;
                self.ui.send(112, BM_SETCHECK, 0);
                self.edu_controls();
                "Uložený účet již není dostupný.".to_owned()
            })?
        } else {
            let password = self.ui.raw_text(102);
            self.ui.set(102, "");
            Login {
                school: self.ui.text(100),
                user: self.ui.text(101),
                password,
            }
        };
        if login.user.is_empty() || login.school.is_empty() || login.password.is_empty() {
            return Err("Vyplňte školu, uživatelské jméno a heslo.".into());
        }
        if saved && (login.user != self.ui.text(101) || login.school != self.ui.text(100)) {
            return Err("Uložený účet se změnil. Znovu spusťte ŽZU.".into());
        }
        if self.edu.pipe.is_none() {
            #[cfg(not(test))]
            {
                self.edu.pipe = Some(Pipe::open()?);
            }
            #[cfg(test)]
            {
                self.edu.pipe = Some(self.edu.access.next.take().expect("offline test adapter"));
            }
        }
        let req = json!({"action":"login","year":self.year,"school":login.school,"user":login.user,"password":login.password});
        if !saved && self.ui.send(112, BM_GETCHECK, 0) == BST_CHECKED as isize {
            self.edu.pending = Some(login);
        }
        self.edu.access.paused = false;
        Ok(req)
    }
    pub(super) fn send_request(&mut self, req: Value) -> Result<(), String> {
        let action = req["action"].as_str().unwrap_or_default();
        let read = matches!(action, "attendance" | "plan");
        self.edu.flight = read.then(|| req.clone());
        if action == "plan" || !read {
            self.ui.set(111, "Načítám z EduPage…");
        }
        let pipe = self.edu.pipe.as_mut().ok_or("Spojení není dostupné.")?;
        if pipe.tx.send(req).is_err() {
            self.disconnect("Relace skončila.");
            return Err("Relace skončila.".into());
        }
        pipe.last = Instant::now();
        self.edu.busy = true;
        self.edu_controls();
        Ok(())
    }
    pub(super) fn reconnect(&mut self, req: Value) -> Result<(), String> {
        if !self.edu.access.saved || self.edu.access.paused || self.edu.retried {
            return Err("Relace vypršela. Připojte účet znovu.".into());
        }
        self.edu.retried = true;
        self.edu.ready = false;
        self.edu.factor = false;
        self.edu.rows.clear();
        self.ui.send(106, LB_RESETCONTENT, 0);
        let login = self.start_login()?;
        self.edu.resume = Some(req);
        self.ui.set(25, "Obnovuji připojení k EduPage…");
        self.send_request(login)
    }
    pub(super) fn resume_read(&mut self) -> Result<(), String> {
        let Some(req) = self.edu.resume.take() else {
            return Ok(());
        };
        if req["date"] != self.ui.text(10)
            || req["periods"] != self.ui.text(26)
            || (req["action"] == "attendance"
                && (!self.review_matches() || req["class"] != self.ui.text(27)))
        {
            self.dismiss_review();
            self.ui.set(25, "Výběr se změnil. Načtěte údaje znovu.");
            return Ok(());
        }
        if req["action"] == "attendance" {
            self.ui.page(2);
            self.ui.set(25, "Načítám docházku…");
        }
        self.send_request(req)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn adapter(a: &mut App) -> (Receiver<Value>, Sender<Reply>) {
        let (tx, requests) = channel();
        let (answers, rx) = channel();
        a.edu.access.next = Some(Pipe {
            tx,
            rx,
            last: Instant::now(),
        });
        (requests, answers)
    }
    fn reply(a: &mut App, answers: &Sender<Reply>, state: &str) {
        answers
            .send(Reply {
                state: state.into(),
                children: vec![],
                rows: vec![],
                message: String::new(),
            })
            .unwrap();
        a.poll_edu();
    }
    #[test]
    fn remember_after_factor_resume_once_and_forget() {
        let mut a = App::open(
            unsafe { crate::create().unwrap() },
            vec![Class {
                name: "6.A".into(),
                total: 1,
                year: school_year(&today()).unwrap(),
                target: 5,
            }],
            vec![],
        );
        a.edu.access.vault = Vault::isolated();
        a.init_account();
        assert_eq!(a.ui.send(112, BM_GETCHECK, 0), 0);
        let (requests, answers) = adapter(&mut a);
        a.ui.set(100, "demo");
        a.ui.set(101, "test");
        a.ui.set(102, "synthetic");
        a.ui.send(112, BM_SETCHECK, 1);
        a.act(103).unwrap();
        assert_eq!(requests.try_recv().unwrap()["action"], "login");
        reply(&mut a, &answers, "factor");
        assert!(a.edu.access.vault.load().unwrap().is_none());
        assert_eq!(a.ui.text(102), "");
        a.ui.set(105, "123456");
        a.act(103).unwrap();
        assert_eq!(requests.try_recv().unwrap()["action"], "verify");
        reply(&mut a, &answers, "ready");
        assert_eq!(a.ui.text(114), "Připojeno");
        assert!(a.edu.access.vault.load().unwrap().unwrap().password == "synthetic");
        a.act(104).unwrap();
        assert!(a.edu.access.paused);
        a.act(120).unwrap();
        assert!(a.edu.pipe.is_none());
        a.edu.access.paused = false;
        a.init_account();
        a.act(41).unwrap();
        a.ui.set(26, "2");
        a.ui.send(27, CB_SETCURSEL, 0);
        a.act(27).unwrap();
        let (requests, answers) = adapter(&mut a);
        a.act(120).unwrap();
        assert_eq!(requests.try_recv().unwrap()["action"], "login");
        reply(&mut a, &answers, "factor");
        a.act(103).unwrap();
        assert_eq!(requests.try_recv().unwrap()["action"], "verify");
        reply(&mut a, &answers, "ready");
        assert_eq!(requests.try_recv().unwrap()["action"], "attendance");
        reply(&mut a, &answers, "expired");
        assert!(a.edu.pipe.is_none() && a.edu.access.paused);
        a.act(113).unwrap();
        assert!(a.edu.access.vault.load().unwrap().is_none());
        assert_eq!(a.ui.text(101), "");
        unsafe {
            DestroyWindow(a.ui.h);
        }
    }
}
