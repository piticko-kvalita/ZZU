use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    #[serde(default)]
    pub periods: String,
    pub name: String,
    pub date: String,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub class_name: String,
    pub total: u32,
    pub present: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Class {
    pub year: u32,
    pub name: String,
    pub total: u32,
    pub target: u32,
}

const EVENTS: &str = "events-v1.json";
const REPORT: &str = "report-v1.json";
pub fn report() -> Result<Option<(String, usize)>, String> {
    Ok(load_at::<(String, usize)>(&directory()?, REPORT)?
        .into_iter()
        .next())
}
pub fn save_report(header: String, style: usize) -> Result<(), String> {
    replace_at(&directory()?, REPORT, &[(header, style)])
}
const CLASSES: &str = "classes-v1.json";

pub fn directory() -> Result<PathBuf, String> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .map(|root| root.join("ZZU"))
        .ok_or_else(|| "Nelze najít místní složku profilu Windows.".to_owned())
}

pub fn save(event: &Event) -> Result<(), String> {
    append_at(&directory()?, event)
}

pub fn load() -> Result<Vec<Event>, String> {
    load_at(&directory()?, EVENTS)
}

pub fn replace(events: &[Event]) -> Result<(), String> {
    replace_at(&directory()?, EVENTS, events)
}

pub fn save_classes(rows: &[Class]) -> Result<(), String> {
    replace_at(&directory()?, CLASSES, rows)
}

pub fn load_classes() -> Result<Vec<Class>, String> {
    load_at(&directory()?, CLASSES)
}

fn load_at<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<Vec<T>, String> {
    match fs::read(dir.join(name)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| {
            format!(
                "Soubor {name} má neplatný formát na řádku {}. Zkontrolujte zálohu.",
                e.line()
            )
        }),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(_) => Err(format!("Soubor {name} nelze načíst. Ověřte oprávnění.")),
    }
}

fn append_at(dir: &Path, event: &Event) -> Result<(), String> {
    let _lock = lock_dir(dir)?;
    let mut history = load_at(dir, EVENTS)?;
    history.push(event.clone());
    write_at(dir, EVENTS, &history)
}

fn replace_at<T: DeserializeOwned + Serialize>(
    dir: &Path,
    name: &str,
    rows: &[T],
) -> Result<(), String> {
    let _lock = lock_dir(dir)?;
    // Never overwrite an unreadable or damaged file with a new list.
    load_at::<T>(dir, name)?;
    write_at(dir, name, rows)
}

fn lock_dir(dir: &Path) -> Result<File, String> {
    let write_error = |_| "Data nelze uložit. Ověřte oprávnění.".to_owned();
    fs::create_dir_all(dir).map_err(write_error)?;
    // Lock a separate file because the history file is replaced on each commit.
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("events.lock"))
        .map_err(write_error)?;
    lock.try_lock()
        .map_err(|_| "Data nelze zamknout. Zkuste uložení znovu.".to_owned())?;
    Ok(lock)
}

fn write_at<T: Serialize>(dir: &Path, name: &str, rows: &[T]) -> Result<(), String> {
    let write_error = |_| format!("Soubor {name} nelze uložit. Ověřte oprávnění a volné místo.");
    let bytes = serde_json::to_vec(rows).map_err(|_| "Data nelze převést do formátu JSON.")?;
    let path = dir.join(name);
    if path.try_exists().map_err(write_error)? {
        let backup = dir.join(format!("{name}.bak"));
        let staged = backup.with_extension("bak.tmp");
        fs::copy(&path, &staged).map_err(write_error)?;
        File::options()
            .write(true)
            .open(&staged)
            .and_then(|f| f.sync_all())
            .map_err(write_error)?;
        fs::rename(staged, backup).map_err(write_error)?;
    }
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp).map_err(write_error)?;
    file.write_all(&bytes).map_err(write_error)?;
    file.sync_all().map_err(write_error)?;
    drop(file);
    fs::rename(temp, dir.join(name)).map_err(write_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_order_utf8_and_invalid_history() {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("zzu-{}-{id}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert!(load_at::<Event>(&dir, EVENTS).unwrap().is_empty());
        let event = |name: &str| Event {
            periods: String::new(),
            name: name.into(),
            date: "18.12.2026".into(),
            rows: vec![
                Row {
                    class_name: "6.A".into(),
                    total: 25,
                    present: 21,
                },
                Row {
                    class_name: "7.B".into(),
                    total: 22,
                    present: 19,
                },
            ],
        };
        let events = vec![event("Přednáška"), event("Soutěž")];
        for row in &events {
            append_at(&dir, row).unwrap();
        }
        assert_eq!(load_at::<Event>(&dir, EVENTS).unwrap(), events);
        let classes = vec![Class {
            year: 2026,
            name: "6.A".into(),
            total: 26,
            target: 3,
        }];
        replace_at(&dir, CLASSES, &classes).unwrap();
        replace_at(&dir, EVENTS, &events[1..]).unwrap();
        assert_eq!(load_at::<Event>(&dir, EVENTS).unwrap(), events[1..]);
        assert_eq!(load_at::<Class>(&dir, CLASSES).unwrap(), classes);
        let path = dir.join(EVENTS);
        fs::write(&path, b"[{").unwrap();
        assert!(append_at(&dir, &events[0]).is_err());
        assert!(replace_at(&dir, EVENTS, &events).is_err());
        assert_eq!(fs::read(path).unwrap(), b"[{");
        assert_eq!(
            load_at::<Event>(&dir, "events-v1.json.bak").unwrap(),
            events
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
