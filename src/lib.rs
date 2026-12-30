#[derive(Debug, PartialEq)]
pub struct Summary {
    pub total: u64,
    pub present: u64,
    pub absent: u64,
    pub percent: f64,
}

/// Každý řádek obsahuje počet žáků ve třídě a počet přítomných.
pub fn summarize(rows: &[(u32, u32)]) -> Result<Summary, &'static str> {
    if rows.is_empty() {
        return Err("Přidejte alespoň jednu třídu.");
    }

    let mut total = 0_u64;
    let mut present = 0_u64;
    for &(capacity, attending) in rows {
        if capacity == 0 {
            return Err("Třída musí mít alespoň jednoho žáka.");
        }
        if attending > capacity {
            return Err("Počet přítomných nesmí překročit počet žáků ve třídě.");
        }
        total = total
            .checked_add(u64::from(capacity))
            .ok_or("Celkový počet žáků je příliš vysoký.")?;
        present += u64::from(attending);
    }

    Ok(Summary {
        total,
        present,
        absent: total - present,
        percent: 100.0 * present as f64 / total as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_classes_by_size() {
        let summary = summarize(&[(10, 5), (30, 30)]).unwrap();
        assert_eq!(summary.total, 40);
        assert_eq!(summary.present, 35);
        assert_eq!(summary.absent, 5);
        assert_eq!(summary.percent, 87.5);
    }

    #[test]
    fn validates_each_class_even_when_totals_look_valid() {
        assert!(summarize(&[]).is_err());
        assert!(summarize(&[(20, 10), (0, 0)]).is_err());
        assert!(summarize(&[(20, 10), (5, 6)]).is_err());
    }

    #[test]
    fn accepts_zero_attendance() {
        let summary = summarize(&[(25, 0)]).unwrap();
        assert_eq!(summary.absent, 25);
        assert_eq!(summary.percent, 0.0);
    }

    #[test]
    fn full_attendance_can_exceed_u32_total() {
        let summary = summarize(&[(u32::MAX, u32::MAX), (1, 1)]).unwrap();
        assert_eq!(summary.present, u64::from(u32::MAX) + 1);
        assert_eq!(summary.absent, 0);
        assert_eq!(summary.percent, 100.0);
    }
}
