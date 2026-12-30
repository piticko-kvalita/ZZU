use crate::history::{Class, Event, Row};
pub fn school_year(date: &str) -> Result<u32, String> {
    let parts: Vec<_> = date.split('.').collect();
    let err = "Zadejte platné datum ve tvaru DD.MM.RRRR.";
    if parts.len() != 3
        || parts[2].len() != 4
        || parts.iter().any(|p| !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(err.into());
    }
    let n = |i: usize| parts[i].parse::<u32>().unwrap_or(0);
    let (d, m, y) = (n(0), n(1), n(2));
    let days = match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    };
    if d == 0 || d > days || !(1900..=9999).contains(&y) {
        return Err(err.into());
    }
    Ok(y - u32::from(m < 9))
}
pub fn summary(rows: &[Row]) -> Result<String, String> {
    let s = zzu::summarize(
        &rows
            .iter()
            .map(|r| (r.total, r.present))
            .collect::<Vec<_>>(),
    )?;
    Ok(format!(
        "{} z {} žáků   •   chybělo {}   •   {:.1} %",
        s.present, s.total, s.absent, s.percent
    )
    .replace('.', ","))
}
pub fn progress(c: &Class, events: &[Event]) -> String {
    let n = events
        .iter()
        .filter(|e| {
            school_year(&e.date) == Ok(c.year) && e.rows.iter().any(|r| r.class_name == c.name)
        })
        .count();
    let left = (c.target as usize).saturating_sub(n);
    let status = if left == 0 {
        "splněno".into()
    } else {
        format!("zbývá {left}")
    };
    format!("{}\t{} žáků\t{n}/{}\t{status}", c.name, c.total, c.target)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        assert_eq!(school_year("31.08.2026"), Ok(2025));
        assert_eq!(school_year("01.09.2026"), Ok(2026));
        assert!(school_year("29.02.2026").is_err());
        assert!(school_year("29.02.2028").is_ok());
        assert!(school_year("31.04.2026").is_err());
    }
    #[test]
    fn snapshots() {
        let c = Class {
            year: 2026,
            name: "7.A".into(),
            total: 29,
            target: 2,
        };
        let mut e = Event {
            periods: String::new(),
            date: "01.09.2026".into(),
            name: "Den".into(),
            rows: vec![Row {
                class_name: c.name.clone(),
                total: 20,
                present: 10,
            }],
        };
        assert!(summary(&e.rows).unwrap().contains("10 z 20"));
        assert!(progress(&c, &[e.clone()]).contains("1/2"));
        e.date = "31.08.2026".into();
        assert!(progress(&c, &[e]).contains("0/2"));
    }
}
