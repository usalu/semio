//! 📤️ The nesting report → JSON: stable keys, millimetres, localized labels for the objective and notes.
//! 📎 https://www.rfc-editor.org/rfc/rfc8259

use super::error::Language;
use super::report::{common_line_note, objective_label, rounded, Report};
use crate::schema::snapshot::Nest2dInstanceKey;

/// 🧼️ A JSON string literal.
pub fn string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn object(fields: &[(&str, String)]) -> String {
    format!("{{{}}}", fields.iter().map(|(k, v)| format!("{}:{v}", string(k))).collect::<Vec<_>>().join(","))
}

fn array(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(","))
}

fn number(value: f64) -> String {
    if value.is_finite() { rounded(value, 6) } else { "null".into() }
}

fn optional(value: Option<&String>) -> String {
    value.map_or_else(|| "null".into(), |v| string(v))
}

fn instances(keys: &[Nest2dInstanceKey]) -> String {
    array(keys.iter().map(|k| object(&[("partId", string(&k.part_id)), ("copy", k.copy.to_string())])))
}

/// 🛫️ The report as one JSON document.
pub fn serialize(report: &Report, language: Language) -> String {
    let sheets = array(report.sheets.iter().map(|s| {
        object(&[("stockId", string(&s.stock_id)), ("label", optional(s.label.as_ref())), ("stockCopy", s.copy.to_string()), ("placedCount", s.placed.to_string()), ("areaMm2", number(s.area)), ("partAreaMm2", number(s.part_area)), ("utilisation", number(s.utilisation)), ("usedWidthMm", number(s.used_width)), ("usedHeightMm", number(s.used_height)), ("cost", number(s.cost))])
    }));
    let parts = array(report.parts.iter().map(|p| {
        object(&[("partId", string(&p.id)), ("label", optional(p.label.as_ref())), ("quantity", p.required.to_string()), ("placed", p.placed.to_string()), ("unplaced", p.unplaced.to_string()), ("areaMm2", number(p.area)), ("minimumGrade", p.minimum_grade.map_or_else(|| "null".into(), |g| g.to_string()))])
    }));
    let violations = array(report.violations.iter().map(|v| object(&[("kind", string(&v.kind)), ("instances", instances(&v.instances))])));
    let notes = array(report.common_line.then(|| string(common_line_note(language))).into_iter());
    object(&[
        ("schema", string("s.nest.nest2d.report")),
        ("language", string(match language { Language::En => "en", Language::De => "de" })),
        ("objective", object(&[("key", string(report.objective.as_str())), ("label", string(objective_label(report.objective, language)))])),
        ("metrics", object(&[("utilisation", number(report.utilisation)), ("usedStockCount", report.sheets.len().to_string()), ("usedLength", number(report.used_length)), ("placedCount", report.placed_count.to_string()), ("unplacedCount", report.unplaced.len().to_string()), ("cutLength", number(report.cut_length)), ("pierceCount", report.pierce_count.to_string()), ("cost", number(report.cost))])),
        ("sheets", sheets),
        ("parts", parts),
        ("unplaced", instances(&report.unplaced)),
        ("violations", violations),
        ("notes", notes),
    ]) + "\n"
}

/// 📏️ The stock-independent linear report as one JSON document.
pub fn serialize_linear(report: &super::report::LinearReport, language: Language) -> String {
    let placements = array(report.placements.iter().map(|p| object(&[("partId", string(&p.instance.part_id)), ("copy", p.instance.copy.to_string()), ("distanceMm", number(p.distance)), ("translationMm", array(p.translation.iter().map(|v| number(*v)))), ("angleRadians", number(p.angle))])));
    object(&[
        ("schema", string("s.nest.nest2d.report")),
        ("mode", string("linear")),
        ("language", string(match language { Language::En => "en", Language::De => "de" })),
        ("metrics", object(&[("placedCount", report.placements.len().to_string()), ("unplacedCount", report.unplaced.len().to_string()), ("targetLengthMm", number(report.target_length)), ("materialLengthMm", number(report.material_length)), ("utilisation", number(report.utilisation))])),
        ("placements", placements),
        ("unplaced", instances(&report.unplaced)),
    ]) + "\n"
}
