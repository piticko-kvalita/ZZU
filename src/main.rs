#![windows_subsystem = "windows"]
mod aktualizace;
mod edu;
mod export;
mod history;
mod model;
mod motiv;
mod native;
mod pages;
use history::{Class, Event, Row};
use model::*;
use native::*;
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, WindowsAndMessaging::*},
};
thread_local! {static STATE:RefCell<Option<App>>=const{RefCell::new(None)};}
struct App {
    ui: Window,
    updates: aktualizace::Updates,
    classes: Vec<Class>,
    events: Vec<Event>,
    draft: Vec<Row>,
    year: u32,
    editing: Option<usize>,
    edu: edu::Edu,
    confirmed: std::collections::HashMap<String, (String, String)>,
    calendar: String,
    automatic: bool,
    active_row: std::cell::Cell<isize>,
    active_class: std::cell::Cell<isize>,
}
impl App {
    fn open(mut ui: Window, classes: Vec<Class>, events: Vec<Event>) -> Self {
        let year = school_year(&today()).expect("Windows date");
        ui.layout();
        let mut years = vec![];
        years.extend(year - 3..=year + 1);
        years.extend(classes.iter().map(|x| x.year));
        years.extend(events.iter().filter_map(|e| school_year(&e.date).ok()));
        years.sort_unstable();
        years.dedup();
        for y in years {
            ui.add(1, CB_ADDSTRING, &format!("{y} / {}", y + 1));
            if y == year {
                ui.send(1, CB_SETCURSEL, ui.send(1, CB_GETCOUNT, 0) as usize - 1);
            }
        }
        let app = Self {
            ui,
            classes,
            events,
            draft: vec![],
            year,
            editing: None,
            updates: Default::default(),
            edu: edu::Edu::default(),
            confirmed: Default::default(),
            calendar: today(),
            automatic: true,
            active_row: (-1).into(),
            active_class: (-1).into(),
        };
        app.refresh();
        app.refresh_rows();
        app.edu_controls();
        app
    }
    fn calendar_tick(&mut self, day: &str) {
        if day == self.calendar {
            return;
        }
        let Ok(current) = school_year(day) else {
            return;
        };
        let previous = school_year(&self.calendar).ok();
        if previous != Some(current) {
            self.disconnect("Nový školní rok. Přihlaste se znovu.");
            for year in [current, current + 1] {
                let label = format!("{year} / {}", year + 1);
                if unsafe {
                    SendMessageW(
                        self.ui.get(1),
                        CB_FINDSTRINGEXACT,
                        usize::MAX,
                        wide(&label).as_ptr() as isize,
                    )
                } < 0
                {
                    self.ui.add(1, CB_ADDSTRING, &label);
                }
            }
        }
        let pristine = self.draft.is_empty()
            && self.editing.is_none()
            && [9, 12, 26].iter().all(|&id| self.ui.text(id).is_empty())
            && self.ui.text(10) == self.calendar;
        self.calendar = day.into();
        if !self.automatic {
            return;
        }
        if self.year == current {
            if pristine {
                self.ui.set(10, day);
            }
            return;
        }
        let class_dirty = self.class_dirty();
        if !pristine || class_dirty {
            self.automatic = false;
            self.ui.set(
                25,
                "Začal nový školní rok. Dokončete zápis a přepněte rok vpravo nahoře.",
            );
            return;
        }
        self.year = current;
        unsafe {
            SendMessageW(
                self.ui.get(1),
                CB_SELECTSTRING,
                usize::MAX,
                wide(&current.to_string()).as_ptr() as isize,
            );
        }
        self.refresh();
        self.clear();
        let _ = self.act(6);
        self.ui.set(10, day);
        self.ui.set(
            25,
            "Začal nový školní rok. Předchozí výkazy zůstaly uložené.",
        );
    }
    fn indices(&self) -> Vec<usize> {
        self.events
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, e)| school_year(&e.date) == Ok(self.year))
            .map(|(i, _)| i)
            .collect()
    }
    fn class(&self, index: usize) -> Result<&Class, String> {
        self.classes
            .iter()
            .filter(|x| x.year == self.year)
            .nth(index)
            .ok_or("Vyberte třídu.".into())
    }
    fn event_index(&self) -> Result<usize, String> {
        self.indices()
            .get(self.ui.selected(22)?)
            .copied()
            .ok_or("Vyberte akci.".into())
    }
    fn refresh(&self) {
        let u = &self.ui;
        self.active_row.set(-1);
        u.send(27, CB_RESETCONTENT, 0);
        for id in [7, 14, 22] {
            u.send(id, LB_SETHORIZONTALEXTENT, 0);
        }
        u.send(7, LB_RESETCONTENT, 0);
        u.send(22, LB_RESETCONTENT, 0);
        for c in self.classes.iter().filter(|x| x.year == self.year) {
            u.add(27, CB_ADDSTRING, &c.name);
            u.add(7, LB_ADDSTRING, &progress(c, &self.events))
        }
        for i in self.indices() {
            let e = &self.events[i];
            let n = e.rows.iter().map(|r| u64::from(r.total)).sum::<u64>();
            let p = e.rows.iter().map(|r| u64::from(r.present)).sum::<u64>();
            let ratio = format!("{:.1} %", 100. * p as f64 / n.max(1) as f64).replace('.', ",");
            u.add(
                22,
                LB_ADDSTRING,
                &format!(
                    "{}\t{}\t{}\t{p} z {n}\t{ratio}",
                    e.date,
                    e.name.replace('\t', " "),
                    e.rows
                        .iter()
                        .map(|r| r.class_name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
        }
        self.dashboard();
        u.set(11, "Celkem –");
        u.set(12, "");
        u.send(22, LB_SETCURSEL, 0);
        u.context_actions();
    }
    fn headline(&self) {
        let first = !self.classes.iter().any(|c| c.year == self.year);
        let draft = self.editing.is_some()
            || !self.draft.is_empty()
            || !self.ui.text(9).is_empty()
            || !self.ui.text(26).is_empty();
        let (title, action) = if first {
            ("Začněte první třídou", "Přidat třídu")
        } else if draft {
            ("Máte rozepsanou akci", "Pokračovat v zápisu")
        } else {
            ("Přehled školního roku", "Zapsat akci")
        };
        self.ui.set(53, title);
        self.ui.set(48, action);
        self.ui.set(45, "Všechny výkazy");
    }
    fn dashboard(&self) {
        self.headline();
        let u = &self.ui;
        let entries = self.indices();
        let all: Vec<_> = entries.iter().map(|&i| &self.events[i]).collect();
        let classes: Vec<_> = self
            .classes
            .iter()
            .filter(|c| c.year == self.year)
            .collect();
        let mut counts = std::collections::HashMap::new();
        let (mut n, mut present) = (0u64, 0u64);
        for e in &all {
            for r in &e.rows {
                n += u64::from(r.total);
                present += u64::from(r.present);
                *counts.entry(&r.class_name).or_insert(0usize) += 1;
            }
        }
        let mut goals: Vec<_> = classes
            .iter()
            .map(|c| (*c, counts.get(&c.name).copied().unwrap_or(0)))
            .collect();
        goals.sort_by_key(|(c, count)| 100 * count / (c.target.max(1) as usize));
        let done = goals
            .iter()
            .filter(|(c, n)| *n >= c.target as usize)
            .count();
        u.set(50, &all.len().to_string());
        u.set(
            51,
            &if n == 0 {
                "—".into()
            } else {
                format!("{:.1} %", 100. * present as f64 / n as f64).replace('.', ",")
            },
        );
        u.set(52, &format!("{done} / {}", classes.len()));
        for i in 0..5 {
            let id = i as i32;
            let mut value = 0;
            let goal = if let Some((c, count)) = goals.get(i) {
                value = 1 + (100 * count / c.target.max(1) as usize).min(100);
                format!("{}     ·     {} / {} akcí", c.name, count, c.target)
            } else if i == 0 {
                "Začněte přidáním první třídy.".into()
            } else {
                String::new()
            };
            u.set(60 + id, &goal);
            unsafe {
                SetWindowLongPtrW(u.get(60 + id), GWLP_USERDATA, value as isize);
            }
            let (name, info) = if let Some(e) = all.get(i) {
                let title: String = e.name.chars().take(31).collect();
                (
                    if title == e.name {
                        title
                    } else {
                        title + "…"
                    },
                    format!(
                        "{}   ·   {} přítomných",
                        e.date,
                        e.rows.iter().map(|r| u64::from(r.present)).sum::<u64>()
                    ),
                )
            } else if i == 0 {
                (
                    "Zatím žádné akce".into(),
                    "Po uložení se zobrazí zde.".into(),
                )
            } else {
                Default::default()
            };
            u.set(70 + id, &name);
            u.set(80 + id, &info);
        }
        unsafe {
            InvalidateRect(u.h, null(), 1);
        }
    }
    fn refresh_rows(&self) {
        let u = &self.ui;
        u.send(14, LB_RESETCONTENT, 0);
        for r in &self.draft {
            u.add(
                14,
                LB_ADDSTRING,
                &format!(
                    "{}\t{}\t{}\t{}\t{}",
                    r.class_name,
                    r.total,
                    r.present,
                    r.total.saturating_sub(r.present),
                    format!("{:.1} %", 100. * r.present as f64 / r.total.max(1) as f64)
                        .replace('.', ",")
                ),
            )
        }
        u.set(
            18,
            &summary(&self.draft).unwrap_or_else(|_| {
                "Vyberte třídu, zadejte počet přítomných a přidejte řádek.".into()
            }),
        );
        u.set(
            8,
            if self.editing.is_some() {
                "Úprava akce"
            } else {
                "Nová akce"
            },
        );
        u.context_actions();
        self.update_action();
    }
    fn update_action(&self) {
        let exists = self
            .picked()
            .is_ok_and(|c| self.draft.iter().any(|r| r.class_name == c.name));
        self.ui.set(
            13,
            if exists {
                "Změnit počet"
            } else {
                "Přidat třídu"
            },
        );
    }
    fn clear(&mut self) {
        self.confirmed.clear();
        self.draft.clear();
        self.editing = None;
        self.ui.set(9, "");
        self.ui.set(26, "");
        self.ui.set(
            10,
            if school_year(&today()) == Ok(self.year) {
                today()
            } else {
                format!("01.09.{}", self.year)
            }
            .as_str(),
        );
        self.ui.set(12, "");
        self.refresh_rows();
    }
    fn select(&self) -> Result<(), String> {
        let index = self.ui.selected(7)?;
        let c = self.class(index)?;
        self.active_class.set(index as isize);
        let u = &self.ui;

        u.set(2, &c.name);
        u.set(3, &c.total.to_string());
        u.set(4, &c.target.to_string());
        Ok(())
    }
    fn picked(&self) -> Result<&Class, String> {
        let index =
            usize::try_from(self.ui.send(27, CB_GETCURSEL, 0)).map_err(|_| "Vyberte třídu.")?;
        self.class(index)
    }
    fn attendance(&self) -> Result<(), String> {
        let u = &self.ui;
        let c = self.picked()?;
        self.active_row.set(u.send(27, CB_GETCURSEL, 0));
        self.update_action();
        let r = self.draft.iter().find(|r| r.class_name == c.name);
        u.set(11, &format!("Celkem {}", r.map_or(c.total, |r| r.total)));
        u.set(12, &r.map(|r| r.present.to_string()).unwrap_or_default());
        Ok(())
    }
    fn class_dirty(&self) -> bool {
        if let Ok(i) = usize::try_from(self.active_class.get()) {
            self.class(i).is_ok_and(|c| {
                self.ui.text(2) != c.name
                    || self.ui.text(3) != c.total.to_string()
                    || self.ui.text(4) != c.target.to_string()
            })
        } else {
            !self.ui.text(2).is_empty() || !self.ui.text(3).is_empty() || self.ui.text(4) != "5"
        }
    }
    fn discard_class(&self) -> bool {
        !self.class_dirty()
            || message(
                self.ui.h,
                "Zahodit neuložené změny třídy?",
                MB_YESNO | MB_DEFBUTTON2,
            ) == IDYES
    }
    fn discard_all(&self) -> bool {
        self.discard_class() && self.discard()
    }
    fn guard_count(&self) -> Result<(), String> {
        let old = self.active_row.get();
        let recorded = usize::try_from(old)
            .ok()
            .and_then(|i| self.class(i).ok())
            .and_then(|c| self.draft.iter().find(|r| r.class_name == c.name))
            .map(|r| r.present.to_string())
            .unwrap_or_default();
        if self.ui.text(12) != recorded && old >= 0 {
            self.ui.send(27, CB_SETCURSEL, old as usize);
            self.ui.send(14, LB_SETCURSEL, usize::MAX);
            self.ui.context_actions();
            return Err("Nejprve potvrďte počet přítomných nebo obnovte původní hodnotu.".into());
        }
        Ok(())
    }
    fn discard(&self) -> bool {
        (self.draft.is_empty() && [9, 12, 26].iter().all(|&id| self.ui.text(id).is_empty()))
            || message(
                self.ui.h,
                "Zahodit rozpracovanou akci?",
                MB_YESNO | MB_DEFBUTTON2,
            ) == IDYES
    }
    fn act(&mut self, id: i32) -> Result<(), String> {
        let u = &self.ui;
        let num = |id| {
            u.text(id)
                .parse::<u32>()
                .map_err(|_| "Zadejte celé nezáporné číslo.".to_string())
        };
        if id == 135 {
            return motiv::select(u, &history::directory()?);
        }
        u.set(25, "");
        match id {
            133 => return self.updates.toggle(u),
            134 => self.updates.retry(u),
            122..=126 => return self.review_action(id),
            103 | 104 | 107..=110 | 113 | 120 | 127 => return self.edu_action(id),
            49 => self.ui.page(5),
            48 => {
                let page = if self.classes.iter().any(|c| c.year == self.year) {
                    2
                } else {
                    3
                };
                self.ui.page(page);
            }
            40..=47 => {
                self.dismiss_review();
                self.headline();
                let page = match id {
                    44 | 46 => 3,
                    45 => 4,
                    47 => 5,
                    _ => id - 39,
                };
                self.ui.page(page);
            }
            27 => {
                self.guard_count()?;
                self.attendance()?;
            }
            1 => {
                if u.text(1).starts_with(&self.year.to_string()) {
                    return Ok(());
                }
                if !self.discard_all() {
                    unsafe {
                        SendMessageW(
                            u.get(1),
                            CB_SELECTSTRING,
                            usize::MAX,
                            wide(&self.year.to_string()).as_ptr() as isize,
                        );
                    }
                    return Ok(());
                }
                self.disconnect("Rok byl změněn. Přihlaste se znovu.");
                self.year = self
                    .ui
                    .text(1)
                    .get(..4)
                    .ok_or("Neplatný rok.")?
                    .parse()
                    .map_err(|_| "Neplatný rok.")?;
                self.automatic = school_year(&self.calendar) == Ok(self.year);
                self.refresh();
                self.clear();
                self.act(6)?;
            }
            5 => {
                let mut list = self.classes.clone();
                let name = u.text(2);
                let total = num(3)?;
                let target = num(4)?;
                if name.is_empty() || name.chars().count() > 16 || total == 0 || target == 0 {
                    return Err("Zadejte název třídy (1–16 znaků), kladný počet žáků a cíl.".into());
                }
                let key = name.to_lowercase();
                if let Some(c) = list
                    .iter_mut()
                    .find(|c| c.year == self.year && c.name.to_lowercase() == key)
                {
                    c.total = total;
                    c.target = target;
                } else {
                    list.push(Class {
                        year: self.year,
                        name,
                        total,
                        target,
                    });
                }
                history::save_classes(&list)?;
                let picked = u.send(27, CB_GETCURSEL, 0);
                let pending = u.text(12);
                self.classes = list;
                self.refresh();
                let pos = self
                    .classes
                    .iter()
                    .filter(|x| x.year == self.year)
                    .position(|x| x.name.to_lowercase() == key)
                    .unwrap();
                if picked >= 0 {
                    u.send(27, CB_SETCURSEL, picked as usize);
                    self.attendance()?;
                    u.set(12, &pending);
                }
                u.send(7, LB_SETCURSEL, pos);
                self.select()?;
                u.set(
                    25,
                    "Třída uložena. Změny počtu žáků platí pro nově přidané řádky.",
                );
            }
            6 => {
                self.active_class.set(-1);
                u.send(7, LB_SETCURSEL, usize::MAX);
                u.set(2, "");
                u.set(3, "");
                u.set(4, "5");
            }
            7 => {
                if self.discard_class() {
                    self.select()?;
                } else {
                    u.send(7, LB_SETCURSEL, self.active_class.get() as usize);
                }
            }
            13 => {
                let c = self.picked()?.clone();
                let present = num(12)?;
                let row = self.draft.iter_mut().find(|r| r.class_name == c.name);
                let total = row.as_ref().map_or(c.total, |r| r.total);
                zzu::summarize(&[(total, present)])?;
                u.set(12, &present.to_string());
                self.confirmed.remove(&c.name);
                if let Some(r) = row {
                    r.present = present
                } else {
                    self.draft.push(Row {
                        class_name: c.name,
                        total,
                        present,
                    })
                }
                self.refresh_rows();
            }
            14 => {
                self.guard_count()?;
                u.context_actions();
                let r = &self.draft[u.selected(14)?];
                if let Some(i) = self
                    .classes
                    .iter()
                    .filter(|c| c.year == self.year)
                    .position(|c| c.name == r.class_name)
                {
                    u.send(27, CB_SETCURSEL, i);
                    self.attendance()?;
                }
            }
            15 => {
                self.guard_count()?;
                let removed = self.draft.remove(u.selected(14)?);
                self.confirmed.remove(&removed.class_name);
                self.refresh_rows();
                let _ = self.attendance();
            }
            16 => {
                if self.discard() {
                    self.clear()
                }
            }
            17 => {
                if self
                    .confirmed
                    .values()
                    .any(|(date, hours)| *date != u.text(10) || *hours != u.text(26))
                {
                    return Err(
                        "Čas akce se změnil. Znovu ověřte docházku nebo potvrďte počty ručně."
                            .into(),
                    );
                }
                if let Ok(c) = self.picked() {
                    let recorded = self
                        .draft
                        .iter()
                        .find(|r| r.class_name == c.name)
                        .map(|r| r.present.to_string())
                        .unwrap_or_default();
                    if u.text(12) != recorded {
                        return Err(
                            "Nejprve přidejte třídu nebo potvrďte změnu počtu přítomných.".into(),
                        );
                    }
                }
                let e = Event {
                    periods: u.text(26),
                    name: u.text(9),
                    date: u.text(10),
                    rows: self.draft.clone(),
                };
                if e.name.is_empty() {
                    return Err("Doplňte název akce.".into());
                }
                if school_year(&e.date)? != self.year {
                    return Err("Datum akce nepatří do vybraného školního roku.".into());
                }
                summary(&e.rows)?;
                if let Some(i) = self.editing {
                    let mut events = self.events.clone();
                    events[i] = e;
                    history::replace(&events)?;
                    self.events = events;
                } else {
                    history::save(&e)?;
                    self.events.push(e);
                }
                self.clear();
                let selected = self.active_class.get();
                self.refresh();
                self.ui.send(7, LB_SETCURSEL, selected as usize);
                self.headline();
                self.ui.page(1);
                self.ui.set(
                    25,
                    "Akce je uložená. V části Výkazy ji můžete upravit nebo exportovat.",
                );
            }
            19 => {
                let i = self.event_index()?;
                if self.discard() {
                    let e = &self.events[i];
                    u.set(9, &e.name);
                    u.set(26, &e.periods);
                    u.set(10, &e.date);
                    self.confirmed.clear();
                    self.draft = e.rows.clone();
                    self.editing = Some(i);
                    u.page(2);
                    let _ = self.attendance();
                    self.refresh_rows();
                }
            }
            20 | 21 => {
                let annual = id == 21;
                let indices = if annual {
                    self.indices()
                } else {
                    vec![self.event_index()?]
                };
                let events: Vec<_> = indices
                    .iter()
                    .rev()
                    .map(|&i| self.events[i].clone())
                    .collect();
                if events.is_empty() {
                    return Err("V tomto roce zatím není žádná akce.".into());
                }
                let classes: Vec<_> = self
                    .classes
                    .iter()
                    .filter(|c| c.year == self.year)
                    .cloned()
                    .collect();
                if let Some(p) = path(u.h)? {
                    export::export(
                        &p,
                        &u.text(23),
                        u.send(24, CB_GETCURSEL, 0) as usize,
                        &events,
                        &classes,
                        annual,
                    )?;
                    if history::save_report(u.text(23), u.send(24, CB_GETCURSEL, 0) as usize)
                        .is_err()
                    {
                        u.set(
                            25,
                            "Výkaz je uložený. Nastavení stylu se nepodařilo uložit.",
                        );
                    } else {
                        u.set(25, "Výkaz byl uložen.");
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_TIMER if w == 81 => {
            STATE.with(|s| {
                if let Ok(mut state) = s.try_borrow_mut() {
                    if let Some(app) = state.as_mut() {
                        app.calendar_tick(&today());
                        app.poll_edu();
                        app.updates.poll(&app.ui);
                    }
                }
            });
            0
        }
        WM_COMMAND => {
            let id = (w & 65535) as i32;
            let code = w >> 16;
            if matches!(code, 0x100 | 0x200) {
                InvalidateRect(h, null(), 0);
            }
            if (matches!(id, 1 | 7 | 14 | 27 | 122 | 135) && code == 1)
                || (matches!(id, 5 | 6 | 13 | 15 | 16 | 17 | 19 | 20 | 21 | 40..=49|103|104|107..=110|113|120|123..=127|133|134)
                    && code == 0)
            {
                STATE.with(|s| {
                    if let Ok(mut state) = s.try_borrow_mut() {
                        if let Some(app) = state.as_mut() {
                            if id == 6 && !app.discard_class() {
                                return;
                            }
                            if let Err(err) = app.act(id) {
                                app.ui.set(25, &err);
                            }
                        }
                    }
                });
            }
            0
        }
        WM_CLOSE => {
            if STATE.with(|s| {
                s.try_borrow()
                    .is_ok_and(|v| v.as_ref().is_none_or(App::discard_all))
            }) {
                DestroyWindow(h);
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        WM_CTLCOLORBTN if GetDlgCtrlID(l as HWND) == 112 => {
            pages::static_color(w as HDC, l as HWND)
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => pages::static_color(w as HDC, l as HWND),
        WM_CTLCOLORSTATIC => pages::static_color(w as HDC, l as HWND),
        WM_DRAWITEM if w != 0 => {
            pages::draw(h, l);
            1
        }
        WM_ERASEBKGND => 1,
        WM_PRINTCLIENT => {
            pages::paint(h, w as HDC);
            0
        }
        WM_PAINT => {
            let mut p = std::mem::zeroed();
            let dc = BeginPaint(h, &mut p);
            pages::paint(h, dc);
            EndPaint(h, &p);
            0
        }
        _ => DefWindowProcW(h, msg, w, l),
    }
}
unsafe fn create() -> Result<Window, String> {
    let class = wide("ZZU_Desktop_v1");
    let instance = GetModuleHandleW(null());
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = instance;
    wc.lpszClassName = class.as_ptr();
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.hbrBackground = GetSysColorBrush(COLOR_WINDOW);
    RegisterClassW(&wc);
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut work: RECT = std::mem::zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as _, 0);
    let scale = (GetDpiForSystem() as i32)
        .min((work.right - work.left - 20) * 96 / pages::W)
        .min((work.bottom - work.top - 50) * 96 / pages::H)
        .max(64);
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: pages::W * scale / 96,
        bottom: pages::H * scale / 96,
    };
    AdjustWindowRectEx(&mut rect, style, 0, 0);
    let h = CreateWindowExW(
        0,
        class.as_ptr(),
        wide("ŽZU – Žákovské zaznamenávání účasti").as_ptr(),
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        rect.right - rect.left,
        rect.bottom - rect.top,
        null_mut(),
        null_mut(),
        instance,
        null_mut(),
    );
    if h.is_null() {
        return Err("Nelze otevřít okno ŽZU.".into());
    }
    Ok(Window::new(h, scale))
}
unsafe fn run() -> Result<(), String> {
    SetProcessDPIAware();
    let dir =
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Chybí složka profilu.")?)
            .join("ZZU");
    std::fs::create_dir_all(&dir)
        .map_err(|_| "Nelze otevřít složku dat ŽZU. Zkontrolujte oprávnění profilu Windows.")?;
    let lock = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("app.lock"))
        .map_err(|_| "Nelze otevřít složku dat ŽZU. Zkontrolujte oprávnění profilu Windows.")?;
    lock.try_lock()
        .map_err(|_| "ŽZU už je spuštěné. Přepněte do otevřeného okna.")?;
    if aktualizace::installing(&dir) {
        return Err("Probíhá aktualizace ŽZU. Otevřete aplikaci za chvíli.".into());
    }
    let mutex = windows_sys::Win32::System::Threading::CreateMutexW(
        null(),
        0,
        wide("Local\\ZZU_piticko_kvalita_running").as_ptr(),
    );
    if mutex.is_null() {
        return Err("Nelze zajistit bezpečné spuštění ŽZU.".into());
    }
    if aktualizace::installing(&dir) {
        CloseHandle(mutex);
        return Err("Právě probíhá aktualizace ŽZU. Otevřete aplikaci za chvíli.".into());
    }
    motiv::restore(&dir);
    let ui = create()?;
    let h = ui.h;
    let mut app = App::open(ui, history::load_classes()?, history::load()?);
    app.init_account();
    app.updates.start(&app.ui, &dir);
    if let Some((header, style)) = history::report()? {
        app.ui.set(23, &header);
        app.ui.send(24, CB_SETCURSEL, style.min(2));
    }
    STATE.with(|s| s.replace(Some(app)));
    SetTimer(h, 81, 500, None);
    ShowWindow(h, SW_SHOW);
    let mut msg = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if msg.message == WM_LBUTTONDOWN || msg.message == WM_KEYDOWN {
            let action = if msg.message == WM_LBUTTONDOWN {
                UIS_SET
            } else {
                UIS_CLEAR
            };
            SendMessageW(
                h,
                WM_CHANGEUISTATE,
                (action | (UISF_HIDEFOCUS << 16)) as usize,
                0,
            );
        }
        if IsDialogMessageW(h, &msg) == 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    CloseHandle(mutex);
    if msg.message == WM_QUIT && IsWindow(h) == 0 {
        if let Some(mut app) = STATE.with(|s| s.take()) {
            app.updates.finish().map_err(|_| {
                "Aktualizaci nelze spustit. ŽZU ji zkusí znovu při dalším spuštění."
            })?;
        }
    }
    Ok(())
}
fn main() {
    unsafe {
        if let Err(e) = run() {
            message(null_mut(), &e, MB_ICONERROR);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_rollover() {
        let mut a = App::open(unsafe { create().unwrap() }, vec![], vec![]);
        let y = a.year;
        let (old, new) = (format!("31.08.{}", y + 1), format!("01.09.{}", y + 1));
        a.calendar = old.clone();
        a.ui.set(10, &old);
        a.calendar_tick(&new);
        assert_eq!(a.year, y + 1);
        assert_eq!(a.ui.text(10), new);
        assert!(a.ui.text(1).starts_with(&(y + 1).to_string()));
        a.ui.set(9, "Rozepsaná akce");
        a.calendar_tick(&format!("01.09.{}", y + 2));
        assert_eq!(a.year, y + 1);
        assert_eq!(a.ui.text(9), "Rozepsaná akce");
        assert!(!a.automatic);
        a.ui.set(9, "");
        a.ui.send(1, CB_SETCURSEL, 0);
        a.act(1).unwrap();
        a.calendar_tick(&format!("01.09.{}", y + 3));
        assert_eq!(a.year, y - 3);
        unsafe {
            DestroyWindow(a.ui.h);
        }
    }
    #[test]
    fn import_keeps_goals_and_other_years() {
        let c = Class {
            year: 2025,
            name: "6.A".into(),
            total: 27,
            target: 9,
        };
        let mut newer = c.clone();
        newer.year = 2026;
        let before = vec![c.clone(), newer];
        let counts = [
            edu::Count {
                name: "6.a".into(),
                total: 25,
            },
            edu::Count {
                name: "7.B".into(),
                total: 24,
            },
        ];
        let after = edu::merge(&before, 2026, &counts).unwrap();
        assert_eq!(before[1].total, 27);
        assert_eq!(after[0], c);
        assert_eq!((after[1].total, after[1].target), (25, 9));
        assert_eq!(after[2].total, 24);
        assert!(edu::merge(&before, 2026, &[]).is_err());
        assert!(edu::merge(&before, 2026, &[counts[0].clone(), counts[0].clone()]).is_err());
    }
    #[test]
    fn focus_follows_input_method() {
        use windows_sys::Win32::UI::Controls::*;
        unsafe {
            let mut u = create().unwrap();
            u.layout();
            for id in [40, 41, 5, 13, 17, 20, 45] {
                let mut d: DRAWITEMSTRUCT = std::mem::zeroed();
                d.CtlID = id;
                d.hwndItem = u.get(id as i32);
                GetClientRect(d.hwndItem, &mut d.rcItem);
                let (w, h) = (d.rcItem.right, d.rcItem.bottom);
                let screen = GetDC(u.h);
                d.hDC = CreateCompatibleDC(screen);
                let bitmap = CreateCompatibleBitmap(screen, w, h);
                let old = SelectObject(d.hDC, bitmap);
                let mut render = |state| {
                    d.itemState = state;
                    pages::draw(u.h, &d as *const _ as isize);
                    (0..w)
                        .map(|x| GetPixel(d.hDC, x, h / 2))
                        .collect::<Vec<_>>()
                };
                let normal = render(0);
                let keyboard = render(ODS_FOCUS);
                let mouse = render(ODS_FOCUS | ODS_NOFOCUSRECT);
                assert!(normal == mouse, "mouse left an outline on button {id}");
                assert!(
                    normal[..6] != keyboard[..6],
                    "keyboard focus missing at left edge {id}"
                );
                assert!(normal == render(0));
                SelectObject(d.hDC, old);
                DeleteObject(bitmap);
                DeleteDC(d.hDC);
                ReleaseDC(u.h, screen);
            }
            DestroyWindow(u.h);
        }
    }
    pub(crate) unsafe fn snapshot(h: HWND, page: i32) {
        if std::env::var_os("ZZU_PREVIEW").is_none() {
            return;
        }
        let mut r: RECT = std::mem::zeroed();
        SetWindowPos(
            h,
            null_mut(),
            -25000,
            -25000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
        );
        UpdateWindow(h);
        GetClientRect(h, &mut r);
        let mut info: BITMAPINFO = std::mem::zeroed();
        let len = (r.right * r.bottom * 4) as usize;
        info.bmiHeader.biSize = 40;
        info.bmiHeader.biWidth = r.right;
        info.bmiHeader.biHeight = -r.bottom;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let dc = CreateCompatibleDC(null_mut());
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        assert!(!bits.is_null());
        let old = SelectObject(dc, bitmap);
        pages::paint(h, dc);
        let mut child = GetWindow(h, GW_CHILD);
        while !child.is_null() {
            if GetWindowLongW(child, GWL_STYLE) as u32 & WS_VISIBLE != 0 {
                let mut pos: RECT = std::mem::zeroed();
                GetWindowRect(child, &mut pos);
                let mut p = POINT {
                    x: pos.left,
                    y: pos.top,
                };
                ScreenToClient(h, &mut p);
                let saved = SaveDC(dc);
                SetViewportOrgEx(dc, p.x, p.y, null_mut());
                IntersectClipRect(dc, 0, 0, pos.right - pos.left, pos.bottom - pos.top);
                SendMessageW(
                    child,
                    WM_PRINT,
                    dc as usize,
                    (PRF_CLIENT | PRF_NONCLIENT | PRF_ERASEBKGND | PRF_CHILDREN) as isize,
                );
                RestoreDC(dc, saved);
            }
            child = GetWindow(child, GW_HWNDNEXT);
        }
        GdiFlush();
        let mut bmp = b"BM".to_vec();
        for n in [54 + len as u32, 0, 54] {
            bmp.extend(n.to_le_bytes());
        }
        bmp.extend(std::slice::from_raw_parts(
            &info.bmiHeader as *const _ as *const u8,
            40,
        ));
        bmp.extend(std::slice::from_raw_parts(bits as *const u8, len));
        std::fs::write(format!("target/page{page}.bmp"), bmp).unwrap();
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
    #[test]
    fn native_workflow() {
        let dir = std::env::temp_dir().join(format!("zzu-ui-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = std::env::var_os("LOCALAPPDATA");
        std::env::set_var("LOCALAPPDATA", &dir);
        let mut a = App::open(unsafe { create().unwrap() }, vec![], vec![]);
        unsafe {
            a.updates.preview(&a.ui);
            snapshot(a.ui.h, 9);
        }
        assert_eq!(a.ui.text(48), "Přidat třídu");
        a.act(49).unwrap();
        assert_eq!(a.ui.text(30), "EduPage");
        a.act(40).unwrap();
        a.act(48).unwrap();
        assert_eq!(a.ui.text(30), "Třídy");
        let nav = a.ui.get(41);
        STATE.with(|s| s.replace(Some(a)));
        unsafe {
            SendMessageW(nav, BM_CLICK, 0, 0);
        }
        let a = STATE.with(|s| s.take().unwrap());
        assert_eq!(a.ui.text(30), "Akce");
        unsafe {
            snapshot(a.ui.h, 5);
        }
        let setup = a.ui.get(46);
        STATE.with(|s| s.replace(Some(a)));
        unsafe {
            SendMessageW(setup, BM_CLICK, 0, 0);
        }
        let mut a = STATE.with(|s| s.take().unwrap());
        assert_eq!(a.ui.text(30), "Třídy");
        for (name, total, present) in [("6.A", "28", "25"), ("6.B", "26", "24")] {
            a.act(42).unwrap();
            a.ui.set(2, name);
            a.ui.set(3, total);
            a.act(5).unwrap();
            a.act(48).unwrap();
            assert_eq!(a.ui.text(30), "Akce");
            a.ui.send(27, CB_SETCURSEL, a.draft.len());
            a.act(27).unwrap();
            a.ui.set(12, "99");
            assert!(a.act(13).is_err());
            a.ui.set(12, &format!("0{present}"));
            a.act(13).unwrap();
            assert_eq!(a.ui.text(12), present);
        }
        assert!(a.ui.text(18).contains("49 z 54"));
        a.ui.set(9, "Prevence & bezpečí");
        a.ui.set(26, "2–4");
        a.ui.send(1, CB_SETCURSEL, 0);
        assert_eq!(
            a.ui.text(1).get(..4),
            Some((a.year - 3).to_string().as_str())
        );
        a.ui.send(1, CB_SETCURSEL, 3);
        let save_button = a.ui.get(17);
        STATE.with(|s| s.replace(Some(a)));
        unsafe {
            SendMessageW(save_button, BM_CLICK, 0, 0);
        }
        let mut a = STATE.with(|s| s.take().unwrap());
        assert_eq!(a.events.len(), 1);
        a.ui.set(2, "6.A");
        a.ui.set(3, "31");
        a.act(5).unwrap();
        let mut b = App::open(
            unsafe { create().unwrap() },
            history::load_classes().unwrap(),
            history::load().unwrap(),
        );
        unsafe {
            b.updates.preview(&b.ui);
            snapshot(b.ui.h, 10);
        }
        for i in [1, 2, 3, 4, 0] {
            b.ui.send(135, CB_SETCURSEL, i);
            let hwnd = b.ui.h;
            let selector = b.ui.get(135);
            STATE.with(|s| s.replace(Some(b)));
            unsafe {
                SendMessageW(hwnd, WM_COMMAND, 135 | (1 << 16), selector as isize);
            }
            b = STATE.with(|s| s.take().unwrap());
            assert_eq!(motiv::index(), i);
            unsafe {
                snapshot(b.ui.h, 20 + i as i32);
            }
        }
        b.act(19).unwrap();
        assert_eq!(b.ui.text(9), "Prevence & bezpečí");
        assert_eq!(b.ui.text(26), "2–4");
        assert_eq!(b.ui.text(50), "1");
        assert_eq!(b.ui.text(51), "90,7 %");
        assert_eq!(b.ui.text(52), "0 / 2");
        for page in [1, 3, 4, 5, 2] {
            b.act(if page == 5 { 47 } else { 39 + page }).unwrap();
            if page == 1 {
                assert_eq!(b.ui.text(48), "Pokračovat v zápisu");
            }
            assert_eq!(b.ui.text(30), pages::TITLES[(page - 1) as usize]);
            for &(h, p) in &b.ui.pages {
                assert_eq!(
                    unsafe { GetWindowLongW(h, GWL_STYLE) } as u32 & WS_VISIBLE != 0,
                    (p == 0 || p == page) && !matches!(unsafe { GetDlgCtrlID(h) }, 46 | 49)
                );
            }
            unsafe {
                snapshot(b.ui.h, if page == 5 { 7 } else { page });
                if std::env::var_os("ZZU_PREVIEW").is_some() {
                    for i in [3, 4, 0] {
                        b.ui.send(135, CB_SETCURSEL, i);
                        b.act(135).unwrap();
                        snapshot(b.ui.h, 40 + i as i32 * 10 + page);
                    }
                }
            }
        }
        assert_eq!(b.ui.text(9), "Prevence & bezpečí");
        assert_eq!(b.ui.text(26), "2–4");
        b.ui.send(27, CB_SETCURSEL, 1);
        b.act(27).unwrap();
        assert_eq!(b.ui.text(12), "24");
        b.ui.send(7, LB_SETCURSEL, 0);
        b.act(7).unwrap();
        assert_eq!(b.ui.text(12), "24");
        assert_eq!(b.ui.text(2), "6.A");
        b.ui.send(14, LB_SETCURSEL, 0);
        b.act(14).unwrap();
        assert_eq!(b.ui.text(12), "25");
        assert_eq!(b.ui.text(13), "Změnit počet");
        unsafe {
            snapshot(b.ui.h, 6);
        }
        assert!(b.ui.text(18).contains("49 z 54"));
        assert_eq!(b.classes[0].total, 31);
        assert_eq!(b.ui.send(22, LB_GETCOUNT, 0), 1);
        b.ui.set(12, "23");
        let path = history::directory().unwrap();
        let school_year = b.ui.text(1);
        b.ui.set(25, "Zkontrolujte účast.");
        for i in [1, 2, 3, 4, 0] {
            b.ui.send(135, CB_SETCURSEL, i);
            b.act(135).unwrap();
            assert_eq!(b.ui.text(12), "23");
            assert_eq!(b.ui.text(9), "Prevence & bezpečí");
            assert_eq!(b.ui.text(1), school_year);
            assert_eq!(b.ui.text(135), motiv::THEMES[i].name);
            assert_eq!(b.ui.text(25), "Zkontrolujte účast.");
            assert_eq!(b.ui.text(30), "Akce");
            motiv::restore(&dir);
            assert_eq!(motiv::index(), 0);
            motiv::restore(&path);
            assert_eq!(motiv::index(), i);
            let restored = App::open(unsafe { create().unwrap() }, vec![], vec![]);
            assert_eq!(restored.ui.text(135), motiv::THEMES[i].name);
            unsafe {
                DestroyWindow(restored.ui.h);
            }
            if i != 0 {
                b.ui.set(12, "25");
                unsafe {
                    snapshot(b.ui.h, 30 + i as i32);
                }
                b.ui.set(12, "23");
            }
        }
        std::fs::write(path.join("motiv.txt"), "neznámý").unwrap();
        motiv::restore(&path);
        assert_eq!(motiv::index(), 0);
        b.ui.send(27, CB_SETCURSEL, 1);
        assert!(b.act(27).is_err());
        assert_eq!(b.picked().unwrap().name, "6.A");
        assert_eq!(b.ui.text(12), "23");
        b.ui.send(14, LB_SETCURSEL, 1);
        assert!(b.act(14).is_err());
        assert!(b.ui.selected(14).is_err());
        b.ui.set(12, "25");
        assert!(!b.class_dirty());
        b.ui.set(3, "32");
        assert!(b.class_dirty());
        b.ui.set(9, "Upraveno");
        b.act(17).unwrap();
        assert_eq!(history::load().unwrap()[0].name, "Upraveno");
        assert_eq!(b.ui.text(3), "32");
        b.ui.set(3, "31");
        b.ui.send(1, CB_SETCURSEL, 0);
        b.act(1).unwrap();
        assert_eq!(b.ui.send(22, LB_GETCOUNT, 0), 0);
        assert_eq!(b.ui.send(7, LB_GETCOUNT, 0), 0);
        history::save_report("Naše škola".into(), 2).unwrap();
        assert_eq!(history::report().unwrap(), Some(("Naše škola".into(), 2)));
        unsafe {
            DestroyWindow(a.ui.h);
            DestroyWindow(b.ui.h);
        }
        if let Some(p) = old {
            std::env::set_var("LOCALAPPDATA", p);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
