use super::*;
#[derive(Deserialize, Clone)]
pub(super) struct Pupil {
    pub name: String,
    pub details: String,
    pub state: String,
}
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Scope {
    class: String,
    total: u32,
    date: String,
    hours: String,
}
#[derive(Default)]
pub(super) struct Review {
    scope: Option<Scope>,
    children: Vec<Pupil>,
    pub(super) choices: Vec<Option<bool>>,
    previous: Vec<Option<String>>,
}

impl App {
    fn scope(&self) -> Result<Scope, String> {
        let c = self.picked()?;
        let date = self.ui.text(10);
        let hours = self.ui.text(26);
        if school_year(&date)? != self.year || hours.is_empty() {
            return Err("Zadejte datum a hodiny akce, například 2–4.".into());
        }
        let total = self
            .draft
            .iter()
            .find(|r| r.class_name == c.name)
            .map_or(c.total, |r| r.total);
        Ok(Scope {
            class: c.name.clone(),
            total,
            date,
            hours,
        })
    }
    pub(super) fn request_attendance(&mut self, refresh: bool) -> Result<Value, String> {
        if !self.edu.ready && (!self.edu.access.saved || self.edu.access.paused || self.edu.factor)
        {
            return Err("Nejprve se přihlaste v části EduPage.".into());
        }
        let scope = self.scope()?;
        let req = json!({"action":"attendance","class":scope.class,"total":scope.total,"date":scope.date,"periods":scope.hours,"refresh":refresh});
        if !refresh || self.edu.review.scope.as_ref() != Some(&scope) {
            self.dismiss_review();
        }
        self.edu.review.scope = Some(scope);
        self.ui.set(25, "Načítám docházku z EduPage…");
        Ok(req)
    }
    pub(super) fn review_matches(&self) -> bool {
        self.edu.review.scope.is_some() && self.scope().ok() == self.edu.review.scope
    }
    pub fn dismiss_review(&mut self) {
        self.edu.review = Review::default();
        self.ui.send(122, LB_RESETCONTENT, 0);
        for id in [121, 128, 129] {
            self.ui.set(id, "");
        }
        if unsafe { GetWindowLongPtrW(self.ui.h, GWLP_USERDATA) } == 6 {
            self.ui.page(2);
        }
    }
    pub(super) fn show_review(&mut self, children: Vec<Pupil>) -> Result<(), String> {
        let Some(scope) = self.edu.review.scope.clone() else {
            return Ok(());
        };
        if self.scope().ok().as_ref() != Some(&scope)
            || children.len() != scope.total as usize
            || children.is_empty()
        {
            return Err("Údaje akce nebo počet žáků se změnily. Načtěte docházku znovu.".into());
        }
        let review = &mut self.edu.review;
        let mut previous = Vec::new();
        let mut choices = Vec::new();
        let updating = !review.children.is_empty();
        for pupil in &children {
            let prior = review.children.iter().position(|p| p.name == pupil.name);
            if let Some(i) = prior {
                let old = &review.children[i];
                if old.details == pupil.details && old.state == pupil.state {
                    choices.push(review.choices[i]);
                    previous.push(review.previous[i].clone());
                } else {
                    previous.push(Some(old.details.clone()));
                    choices.push(None);
                }
            } else if updating {
                previous.push(Some("Nový záznam".to_owned()));
                choices.push(None);
            } else {
                previous.push(None);
                choices.push(match pupil.state.as_str() {
                    "present" => Some(true),
                    "absent" => Some(false),
                    _ => None,
                });
            }
        }
        review.previous = previous;
        review.choices = choices;
        review.children = children;
        self.ui.set(
            121,
            &format!(
                "{}   ·   {}   ·   hodiny {}",
                scope.class, scope.date, scope.hours
            ),
        );
        self.ui.set(
            25,
            "Do akce se přenese jen celkový počet. Jména se neukládají.",
        );
        self.ui.page(6);
        let first = review
            .previous
            .iter()
            .position(Option::is_some)
            .unwrap_or(0);
        if updating {
            let count = review.previous.iter().filter(|v| v.is_some()).count();
            self.ui.set(
                25,
                &format!("Změněné záznamy: {count}. Ověřte změny a potvrďte účast třídy."),
            );
        } else if let Some(row) = self.draft.iter().find(|r| r.class_name == scope.class) {
            self.ui.set(
                25,
                &format!(
                    "V akci je zatím {} z {} žáků. Nový počet přenesete potvrzením.",
                    row.present, row.total
                ),
            );
        }
        self.draw_review(first);
        Ok(())
    }
    fn draw_review(&self, index: usize) {
        let u = &self.ui;
        let review = &self.edu.review;
        let top = u.send(122, LB_GETTOPINDEX, 0).max(0) as usize;
        u.send(122, LB_RESETCONTENT, 0);
        for (i, (c, decision)) in review.children.iter().zip(&review.choices).enumerate() {
            let label = match decision {
                Some(true) => "Přítomen",
                Some(false) => "Chybí",
                None => "Ověřit",
            };
            let mark = if review.previous[i].is_some() {
                "Změna • "
            } else {
                ""
            };
            u.add(
                122,
                LB_ADDSTRING,
                &format!("{}\t{mark}{}\t{}", c.name, c.details, label),
            );
        }
        u.send(122, LB_SETTOPINDEX, top);
        u.send(122, LB_SETCURSEL, index);
        let yes = review.choices.iter().filter(|v| **v == Some(true)).count();
        let no = review.choices.iter().filter(|v| **v == Some(false)).count();
        let unknown = review.choices.len() - yes - no;
        u.set(
            128,
            &format!("Přítomno {yes}     Chybí {no}     Ověřit {unknown}"),
        );
        unsafe {
            EnableWindow(u.get(125), (unknown == 0) as i32);
        }
        self.detail();
    }
    fn detail(&self) {
        if let Some(c) = self
            .ui
            .selected(122)
            .ok()
            .and_then(|i| self.edu.review.children.get(i))
        {
            let i = self.ui.selected(122).unwrap();
            let detail = match &self.edu.review.previous[i] {
                Some(old) => format!("{}   ·   Dříve: {}\r\nNyní: {}", c.name, old, c.details),
                None => format!("{}   ·   {}", c.name, c.details),
            };
            self.ui.set(129, &detail);
        }
    }
    pub fn review_action(&mut self, id: i32) -> Result<(), String> {
        if self.edu.busy && id != 126 {
            return Err("Počkejte na obnovení docházky.".into());
        }
        if id == 126 {
            self.dismiss_review();
            return Ok(());
        }
        if self.edu.review.scope.is_none() || self.scope().ok() != self.edu.review.scope {
            self.dismiss_review();
            return Err("Výběr se změnil. Načtěte docházku znovu.".into());
        }
        match id {
            122 => self.detail(),
            123 | 124 => {
                let i = self.ui.selected(122)?;
                let choices = &mut self.edu.review.choices;
                *choices.get_mut(i).ok_or("Vyberte žáka.")? = Some(id == 123);
                let next = choices
                    .iter()
                    .enumerate()
                    .skip(i + 1)
                    .find(|(_, d)| d.is_none())
                    .map(|(n, _)| n)
                    .or_else(|| choices.iter().position(Option::is_none))
                    .unwrap_or(i);
                self.draw_review(next);
            }
            125 => {
                let choices = &self.edu.review.choices;
                if choices.len() != self.scope()?.total as usize
                    || choices.iter().any(Option::is_none)
                {
                    return Err("Rozhodněte o účasti všech žáků označených Ověřit.".into());
                }
                let n = choices.iter().filter(|v| **v == Some(true)).count();
                let c = self.scope()?;
                self.ui.set(12, &n.to_string());
                self.act(13)?;
                self.confirmed.insert(c.class.clone(), (c.date, c.hours));
                self.dismiss_review();
                self.ui.set(
                    25,
                    &format!(
                        "{}: potvrzeno {} z {} žáků. Pro dokončení uložte akci.",
                        c.class, n, c.total
                    ),
                );
            }
            _ => {}
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> App {
        let mut a = App::open(
            unsafe { crate::create().unwrap() },
            vec![Class {
                name: "6.A".into(),
                total: 4,
                year: school_year(&today()).unwrap(),
                target: 5,
            }],
            vec![],
        );
        a.act(41).unwrap();
        a.ui.set(9, "Prevence");
        a.ui.set(26, "2–3");
        a.ui.send(27, CB_SETCURSEL, 0);
        a.act(27).unwrap();
        a.edu.ready = true;
        a
    }
    fn mock() -> Vec<Pupil> {
        [
            ("Žák A", "absent", "2. chybí, 3. chybí"),
            ("Žák B", "review", "2. pozdě, 3. přítomen"),
            ("Žák C", "review", "2. přítomen, 3. ?"),
            ("Žák D", "present", "2. přítomen, 3. přítomen"),
        ]
        .into_iter()
        .map(|(n, s, d)| Pupil {
            name: n.into(),
            state: s.into(),
            details: d.into(),
        })
        .collect()
    }
    #[test]
    fn refresh_tracks_changes_by_name() {
        let mut a = setup();
        a.request_attendance(false).unwrap();
        a.show_review(mock()).unwrap();
        a.act(123).unwrap();
        a.request_attendance(true).unwrap();
        let mut data = mock();
        data[3].state = "absent".into();
        data[3].details = "2. chybí, 3. chybí".into();
        data.swap(0, 3);
        a.show_review(data).unwrap();
        assert_eq!(a.edu.review.choices, vec![None, None, None, Some(true)]);
        assert!(a.ui.text(129).contains("Dříve"));
        assert!(a.act(125).is_err());
        assert!(a.draft.is_empty());
        unsafe {
            crate::tests::snapshot(a.ui.h, 11);
        }
        for id in [124, 123, 123, 125] {
            a.act(id).unwrap();
        }
        assert_eq!(a.draft[0].present, 3);
        assert!(a.events.is_empty());
        unsafe {
            DestroyWindow(a.ui.h);
        }
    }
    #[test]
    fn confirmation_and_overrides() {
        let mut a = setup();
        a.request_attendance(false).unwrap();
        a.show_review(mock()).unwrap();
        assert!(a.act(125).is_err());
        assert!(a.draft.is_empty());
        unsafe {
            crate::tests::snapshot(a.ui.h, 8);
            if std::env::var_os("ZZU_PREVIEW").is_some() {
                let dir =
                    std::env::temp_dir().join(format!("ZZU-test-vzhled-{}", std::process::id()));
                std::fs::create_dir(&dir).unwrap();
                for i in [3, 4, 0] {
                    a.ui.send(135, CB_SETCURSEL, i);
                    crate::motiv::select(&a.ui, &dir).unwrap();
                    crate::tests::snapshot(a.ui.h, 46 + i as i32 * 10);
                }
                std::fs::remove_dir_all(dir).unwrap();
            }
        }
        a.act(123).unwrap();
        assert_eq!(a.ui.selected(122).unwrap(), 1);
        a.act(124).unwrap();
        a.act(123).unwrap();
        a.act(125).unwrap();
        assert_eq!(a.draft[0].present, 3);
        assert_eq!(a.ui.send(122, LB_GETCOUNT, 0), 0);
        assert!(!serde_json::to_string(&a.draft).unwrap().contains("Žák"));
        assert!(a.events.is_empty());
        a.ui.set(26, "4");
        assert!(a.act(17).unwrap_err().contains("Čas akce"));
        a.ui.set(26, "2–3");
        a.ui.set(12, "4");
        assert!(a.act(17).unwrap_err().contains("změnu počtu"));
        unsafe {
            DestroyWindow(a.ui.h);
        }
    }
    #[test]
    fn cancel_disconnect_and_late_reply() {
        let mut a = setup();
        a.request_attendance(false).unwrap();
        a.ui.set(26, "1");
        assert!(a.show_review(mock()).is_err());
        a.request_attendance(false).unwrap();
        a.show_review(mock()).unwrap();
        a.act(126).unwrap();
        assert!(a.draft.is_empty());
        assert!(a.edu.review.children.is_empty());
        a.request_attendance(false).unwrap();
        a.act(40).unwrap();
        a.show_review(mock()).unwrap();
        assert!(a.edu.review.children.is_empty());
        a.act(41).unwrap();
        a.request_attendance(false).unwrap();
        a.show_review(mock()).unwrap();
        a.act(104).unwrap();
        assert_eq!(a.ui.text(129), "");
        assert!(a.draft.is_empty());
        unsafe {
            DestroyWindow(a.ui.h);
        }
    }
}
