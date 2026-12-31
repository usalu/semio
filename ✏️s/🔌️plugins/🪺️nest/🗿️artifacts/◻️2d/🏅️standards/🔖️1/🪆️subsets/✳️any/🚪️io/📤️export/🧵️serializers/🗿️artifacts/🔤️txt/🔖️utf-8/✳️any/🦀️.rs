//! 📤️ The nesting report → plain text in English or German, with the decimal mark of the language.

use super::error::Language;
use super::report::{common_line_note, objective_label, rounded, Report};

fn number(value: f64, digits: usize, language: Language) -> String {
    let text = rounded(value, digits);
    match language {
        Language::En => text,
        Language::De => text.replace('.', ","),
    }
}

fn name(id: &str, label: Option<&String>) -> String {
    match label {
        Some(label) => format!("{label} [{id}]"),
        None => id.to_string(),
    }
}

/// 🛫️ The report as readable text.
pub fn serialize(report: &Report, language: Language) -> String {
    let en = language == Language::En;
    let t = |e: &'static str, d: &'static str| if en { e } else { d };
    let n = |v: f64, digits: usize| number(v, digits, language);
    let percent = |v: f64| format!("{} %", number(v * 100.0, 1, language));
    let mut lines = vec![t("Nesting report", "Verschnittbericht").to_string(), String::new()];
    let mut row = |label: &str, value: String| lines.push(format!("{label}: {value}"));
    row(t("Objective", "Ziel"), objective_label(report.objective, language).to_string());
    row(t("Utilisation", "Ausnutzung"), percent(report.utilisation));
    row(t("Sheets used", "Genutzte Tafeln"), report.sheets.len().to_string());
    row(t("Used length", "Genutzte Länge"), format!("{} mm", n(report.used_length, 2)));
    row(t("Parts placed", "Platzierte Teile"), report.placed_count.to_string());
    row(t("Parts not placed", "Nicht platzierte Teile"), report.unplaced.len().to_string());
    row(t("Cut length", "Schnittlänge"), format!("{} mm", n(report.cut_length, 1)));
    row(t("Pierces", "Einstiche"), report.pierce_count.to_string());
    row(t("Material cost", "Materialkosten"), n(report.cost, 2));
    lines.extend([String::new(), t("Sheets", "Tafeln").to_string()]);
    for s in &report.sheets {
        lines.push(format!("- {} #{}: {} {}, {} {}, {} {} × {} mm", name(&s.stock_id, s.label.as_ref()), s.copy + 1, s.placed, t("parts", "Teile"), t("utilisation", "Ausnutzung"), percent(s.utilisation), t("used", "genutzt"), n(s.used_width, 2), n(s.used_height, 2)));
    }
    lines.extend([String::new(), t("Parts", "Teile").to_string()]);
    for p in &report.parts {
        let grade = p.minimum_grade.map(|g| format!(", {} {g}", t("minimum grade", "Mindestgüte"))).unwrap_or_default();
        lines.push(format!("- {}: {} {} {} {}{grade}", name(&p.id, p.label.as_ref()), p.placed, t("of", "von"), p.required, t("placed", "platziert")));
    }
    if !report.violations.is_empty() {
        lines.extend([String::new(), t("Violations", "Verstöße").to_string()]);
        for v in &report.violations {
            lines.push(format!("- {}: {}", v.kind, v.instances.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")));
        }
    }
    if report.common_line {
        lines.extend([String::new(), common_line_note(language).to_string()]);
    }
    lines.join("\n") + "\n"
}

/// 📏️ The stock-independent linear report as readable text.
pub fn serialize_linear(report: &super::report::LinearReport, language: Language) -> String {
    let t = |en: &'static str, de: &'static str| if language == Language::En { en } else { de };
    let n = |value| number(value, 2, language);
    let mut lines = vec![
        t("Linear nesting report", "Linearer Verschachtelungsbericht").to_string(), String::new(),
        format!("{}: {}", t("Placed elements", "Platzierte Elemente"), report.placements.len()),
        format!("{}: {}", t("Unplaced elements", "Nicht platzierte Elemente"), report.unplaced.len()),
        format!("{}: {} mm", t("Curve length", "Kurvenlänge"), n(report.target_length)),
        format!("{}: {} mm", t("Placed material length", "Länge des platzierten Materials"), n(report.material_length)),
        format!("{}: {} %", t("Curve utilisation", "Kurvenauslastung"), n(report.utilisation * 100.0)),
    ];
    if !report.unplaced.is_empty() {
        lines.extend([String::new(), t("Unplaced", "Nicht platziert").to_string()]);
        lines.extend(report.unplaced.iter().map(|key| format!("- {key}")));
    }
    lines.join("\n") + "\n"
}
