//! Small, offline XLSX writer. The workbook contains only text and numeric cells.
use crate::history::{Class, Event};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

pub fn export(
    path: &Path,
    header: &str,
    style: usize,
    events: &[Event],
    classes: &[Class],
    annual: bool,
) -> Result<(), String> {
    let sheet = worksheet(header, events, classes, annual)?;
    let files = [
        ("[Content_Types].xml", TYPES.to_owned()),
        ("_rels/.rels", ROOT_RELS.to_owned()),
        ("xl/workbook.xml", WORKBOOK.to_owned()),
        ("xl/_rels/workbook.xml.rels", BOOK_RELS.to_owned()),
        ("xl/styles.xml", styles(style)),
        ("xl/worksheets/sheet1.xml", sheet),
    ];
    let bytes = zip(&files)?;
    // Keep an existing report intact if writing fails or Excel has it locked.
    let tmp = path.with_extension(format!("xlsx.{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&tmp)
        .map_err(|_| "Nelze vytvořit výkaz. Vyberte jinou složku.")?;
    let result = file.write_all(&bytes).and_then(|_| file.sync_all());
    drop(file);
    result
        .and_then(|_| std::fs::rename(&tmp, path))
        .map_err(|_| {
            let _ = std::fs::remove_file(tmp);
            "Výkaz nelze uložit. Zkontrolujte, zda není otevřený v Excelu.".to_owned()
        })
}

enum Cell<'a> {
    Text(&'a str),
    Number(u64),
    Ratio(u64, u64),
}
use Cell::*;

fn row(
    xml: &mut String,
    index: &mut usize,
    style: usize,
    cells: &[Cell<'_>],
) -> Result<(), String> {
    *index += 1;
    if *index > 1_048_576 {
        return Err("Počet řádků překračuje limit Excelu.".into());
    }
    let height = if style == 1 { 32 } else { 22 };
    write!(xml, r#"<row r="{index}" ht="{height}" customHeight="1">"#).unwrap();
    for (column, cell) in cells.iter().enumerate() {
        let col = (b'A' + column as u8) as char;
        write!(xml, r#"<c r="{col}{index}" "#).unwrap();
        match cell {
            Text(value) => {
                if value.encode_utf16().count() > 32767 {
                    return Err("Text buňky překračuje limit Excelu.".into());
                }
                // Inline strings cannot become formulas, even with a leading '='.
                write!(
                    xml,
                    r#"s="{style}" t="inlineStr"><is><t xml:space="preserve">"#
                )
                .unwrap();
                for ch in value.chars() {
                    match ch {
                        '&' => xml.push_str("&amp;"),
                        '<' => xml.push_str("&lt;"),
                        '>' => xml.push_str("&gt;"),
                        '\t' | '\r' | '\n' => xml.push(ch),
                        '\u{fffe}' | '\u{ffff}' | '\0'..='\u{1f}' => (),
                        _ => xml.push(ch),
                    }
                }
                xml.push_str("</t></is>");
            }
            Number(n) => write!(xml, r#"s="{style}"><v>{n}</v>"#).unwrap(),
            Ratio(_, 0) => write!(xml, r#"s="{style}">"#).unwrap(),
            Ratio(n, d) => {
                let percent_style = if style == 5 { 6 } else { 4 };
                let fraction = *n as f64 / *d as f64;
                write!(xml, r#"s="{percent_style}"><v>{fraction}</v>"#).unwrap();
            }
        }
        xml.push_str("</c>");
    }
    xml.push_str("</row>");
    Ok(())
}

#[derive(Default)]
struct Stats {
    target: Option<u64>,
    events: u64,
    total: u64,
    present: u64,
}

fn worksheet(
    header: &str,
    events: &[Event],
    classes: &[Class],
    annual: bool,
) -> Result<String, String> {
    if !annual && events.len() != 1 {
        return Err("Vyberte jednu akci.".into());
    }
    let title = if annual {
        match classes.first() {
            Some(c) => format!(
                "Školní rok {} / {}   •   Počet akcí: {}",
                c.year,
                c.year as u64 + 1,
                events.len()
            ),
            None => format!("Roční výkaz   •   Počet akcí: {}", events.len()),
        }
    } else {
        format!("{}   •   {}", events[0].name, events[0].date)
    };
    let mut xml = String::from(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<sheetPr><pageSetUpPr fitToPage="1"/></sheetPr>
<sheetViews><sheetView workbookViewId="0" showGridLines="0"><pane ySplit="3" topLeftCell="A4" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>
<cols><col min="1" max="1" width="17" customWidth="1"/><col min="2" max="2" width="42" customWidth="1"/><col min="3" max="7" width="16" customWidth="1"/></cols><sheetData>"#,
    );
    let mut i = 0;
    let header = if header.trim().is_empty() {
        "ŽZU • Evidence účasti"
    } else {
        header
    };
    row(&mut xml, &mut i, 1, &[Text(header)])?;
    row(&mut xml, &mut i, 2, &[Text(&title)])?;
    row(
        &mut xml,
        &mut i,
        3,
        &[
            Text("Datum"),
            Text("Akce"),
            Text("Třída"),
            Text("Celkem"),
            Text("Přítomno"),
            Text("Chybělo"),
            Text("Účast"),
        ],
    )?;
    let mut stats = BTreeMap::<&str, Stats>::new();
    for c in classes {
        stats.entry(&c.name).or_default().target = Some(c.target.into());
    }
    let (mut total, mut present) = (0, 0);
    for event in events {
        let label = if event.periods.is_empty() {
            event.name.clone()
        } else {
            format!("{} · {} h", event.name, event.periods)
        };
        let mut seen = BTreeSet::new();
        for r in &event.rows {
            if !seen.insert(&r.class_name) || r.total == 0 || r.present > r.total {
                return Err(format!(
                    "Neplatná nebo duplicitní třída v akci {}.",
                    event.name
                ));
            }
            let (n, p) = (u64::from(r.total), u64::from(r.present));
            let class = stats.entry(&r.class_name).or_default();
            class.events += 1;
            class.total += n;
            class.present += p;
            total += n;
            present += p;
            row(
                &mut xml,
                &mut i,
                0,
                &[
                    Text(&event.date),
                    Text(&label),
                    Text(&r.class_name),
                    Number(n),
                    Number(p),
                    Number(n - p),
                    Ratio(p, n),
                ],
            )?;
        }
    }
    row(
        &mut xml,
        &mut i,
        5,
        &[
            Text("Celkem"),
            Text(if annual {
                "Součet účastí za všechny akce"
            } else {
                ""
            }),
            Text(""),
            Number(total),
            Number(present),
            Number(total - present),
            Ratio(present, total),
        ],
    )?;
    if annual {
        i += 1;
        row(
            &mut xml,
            &mut i,
            3,
            &[
                Text("Třída"),
                Text("Roční cíl (akcí)"),
                Text("Akce"),
                Text("Zbývá"),
                Text("Plnění"),
                Text("Přítomno"),
                Text("Účast"),
            ],
        )?;
        for (name, s) in stats {
            row(
                &mut xml,
                &mut i,
                0,
                &[
                    Text(name),
                    s.target.map(Number).unwrap_or(Text("—")),
                    Number(s.events),
                    s.target
                        .map(|t| Number(t.saturating_sub(s.events)))
                        .unwrap_or(Text("—")),
                    Ratio(s.events, s.target.unwrap_or_default()),
                    Number(s.present),
                    Ratio(s.present, s.total),
                ],
            )?;
        }
    }
    xml.push_str(r#"</sheetData><mergeCells count="2"><mergeCell ref="A1:G1"/><mergeCell ref="A2:G2"/></mergeCells>
<pageMargins left="0.3" right="0.3" top="0.5" bottom="0.5" header="0.2" footer="0.2"/>
<pageSetup paperSize="9" orientation="landscape" fitToWidth="1" fitToHeight="0"/></worksheet>"#);
    Ok(xml)
}

fn styles(style: usize) -> String {
    let (dark, light) = match style {
        1 => ("FF12604C", "FFDEF4E8"),
        2 => ("FF242424", "FFECECEC"),
        _ => ("FF164479", "FFDEEDFF"),
    };
    format!(
        r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<numFmts count="1"><numFmt numFmtId="164" formatCode="0.0%"/></numFmts>
<fonts count="4">
<font><sz val="11"/><name val="Calibri"/></font>
<font><b/><sz val="16"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font>
<font><b/><sz val="11"/><color rgb="{dark}"/><name val="Calibri"/></font>
<font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font></fonts>
<fills count="4"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill>
<fill><patternFill patternType="solid"><fgColor rgb="{dark}"/></patternFill></fill>
<fill><patternFill patternType="solid"><fgColor rgb="{light}"/></patternFill></fill></fills>
<borders count="1"><border/></borders>
<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
<cellXfs count="7">
<xf xfId="0" numFmtId="0" fontId="0" fillId="0" borderId="0"/>
<xf xfId="0" numFmtId="0" fontId="1" fillId="2" borderId="0" applyFont="1" applyFill="1"/>
<xf xfId="0" numFmtId="0" fontId="2" fillId="3" borderId="0" applyFont="1" applyFill="1"/>
<xf xfId="0" numFmtId="0" fontId="3" fillId="2" borderId="0" applyFont="1" applyFill="1"/>
<xf xfId="0" numFmtId="164" fontId="0" fillId="0" borderId="0" applyNumberFormat="1"/>
<xf xfId="0" numFmtId="0" fontId="2" fillId="3" borderId="0" applyFont="1" applyFill="1"/>
<xf xfId="0" numFmtId="164" fontId="2" fillId="3" borderId="0" applyFont="1" applyFill="1" applyNumberFormat="1"/>
</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#
    )
}

const TYPES: &str = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#;
const ROOT_RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WORKBOOK: &str = r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Účast" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const BOOK_RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    !crc
}

// ZIP32, method 0 (stored). Entry paths are fixed ASCII workbook part names.
fn zip(files: &[(&str, String)]) -> Result<Vec<u8>, String> {
    const LIMIT: &str = "Výkaz je příliš velký pro ZIP32.";
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, data) in files {
        let offset = u32::try_from(out.len()).map_err(|_| LIMIT)?;
        let size = u32::try_from(data.len()).map_err(|_| LIMIT)?;
        let len = u16::try_from(name.len()).map_err(|_| LIMIT)?;
        out.extend_from_slice(b"PK\x03\x04");
        let start = out.len();
        // Version, flags, method, modification time and date (1980-01-01).
        for field in [20u16, 0, 0, 0, 33] {
            out.extend_from_slice(&field.to_le_bytes());
        }
        for field in [crc32(data.as_bytes()), size, size] {
            out.extend_from_slice(&field.to_le_bytes());
        }
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&[0; 2]);
        directory.extend_from_slice(b"PK\x01\x02\x14\x00");
        directory.extend_from_slice(&out[start..]);
        directory.extend_from_slice(&[0; 10]);
        directory.extend_from_slice(&offset.to_le_bytes());
        directory.extend_from_slice(name.as_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data.as_bytes());
    }
    let count = u16::try_from(files.len()).map_err(|_| LIMIT)?;
    let offset = u32::try_from(out.len()).map_err(|_| LIMIT)?;
    let size = u32::try_from(directory.len()).map_err(|_| LIMIT)?;
    offset
        .checked_add(size)
        .and_then(|n| n.checked_add(22))
        .ok_or(LIMIT)?;
    out.extend_from_slice(&directory);
    out.extend_from_slice(b"PK\x05\x06");
    for field in [0, 0, count, count] {
        out.extend_from_slice(&field.to_le_bytes());
    }
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&[0; 2]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Row;

    fn example() -> Event {
        Event {
            periods: String::new(),
            date: "18.12.2026".into(),
            name: "=Pokus & <test>".into(),
            rows: vec![
                Row {
                    class_name: "6.A".into(),
                    total: 10,
                    present: 5,
                },
                Row {
                    class_name: "6.B".into(),
                    total: 30,
                    present: 30,
                },
            ],
        }
    }

    #[test]
    fn summary_uses_numeric_weighted_ratios_and_literal_text() {
        let xml = worksheet("Škola & \u{1}škola", &[example()], &[], false).unwrap();
        assert!(xml.contains("Škola &amp; škola"));
        assert!(xml.contains("=Pokus &amp; &lt;test&gt;"));
        assert!(!xml.contains("<f>"));
        assert!(xml.contains(r#"<c r="G6" s="6"><v>0.875</v>"#));
        assert!(xml.contains(r#"<c r="F6" s="5"><v>5</v>"#));
        assert!(!xml.contains("Roční cíl"));
    }

    #[test]
    fn annual_report_keeps_history_and_includes_classes_without_events() {
        let classes = [
            Class {
                name: "6.A".into(),
                year: 2026,
                total: 50,
                target: 4,
            },
            Class {
                name: "6.C".into(),
                year: 2026,
                total: 25,
                target: 3,
            },
        ];
        let xml = worksheet("", &[example()], &classes, true).unwrap();
        assert!(xml.contains(r#"<c r="D4" s="0"><v>10</v>"#));
        assert!(xml.contains(r#"<c r="E9" s="4"><v>0.25</v>"#));
        assert!(xml.contains(r#"<c r="D11" s="0"><v>3</v>"#));
        assert!(xml.contains(r#"<c r="G11" s="0"></c>"#));
        assert!(!xml.contains("NaN"));
    }

    #[test]
    fn crc_and_archive_offsets() {
        assert_eq!(crc32(b"123456789"), 0xcbf43926);
        let zip = zip(&[("a", "123".into()), ("b", "456".into())]).unwrap();
        let end = zip.len() - 22;
        let read = |i| u32::from_le_bytes(zip[i..i + 4].try_into().unwrap()) as usize;
        let directory = read(end + 16);
        assert_eq!(&zip[directory..directory + 4], b"PK\x01\x02");
        assert_eq!(read(directory + 42), 0);
        assert_eq!(read(directory + 47 + 42), 34);
        assert_eq!(directory + read(end + 12), end);
    }
}
