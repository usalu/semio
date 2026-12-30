//! 🌉️ Localized editor draft for the DIN V 18599-2 extended thermal-bridge method.

use std::collections::BTreeSet;

use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence, ThermalBridgeEvidence};
use semio_s_plugin_norm_app_surface::{action_args_map, handcrafted_panels::stack, render_text, ui_value_text};
use semio_ui_locale::Locale;

pub(crate) const DRAFT_PATH: &str = "thermalBridgeCorrectionDraft";

const CATEGORY: [&str; 2] = ["Category", "Kategorie"];
const COVERAGE: [&str; 2] = ["Coverage confirmed", "Abdeckung bestätigt"];
const YES: [&str; 2] = ["yes", "ja"];
const NO: [&str; 2] = ["no", "nein"];
const UNLISTED: [&str; 2] = ["unlisted", "nicht gelistet"];

fn decimal(text: &str) -> Option<f64> {
    let value = text.replace(',', ".").parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn text_field(value: &str) -> Option<String> {
    let value = value.trim();
    if value.starts_with('"') {
        semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
    } else {
        Some(value.into())
    }
}

fn row_fields(line: &str) -> Option<Vec<&str>> {
    let mut fields = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if quoted {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { quoted = false; }
        } else if ch == '"' && line[start..index].trim().is_empty() {
            quoted = true;
        } else if ch == '|' && fields.len() < 4 {
            fields.push(&line[start..index]);
            start = index + 1;
        }
    }
    if quoted || fields.len() != 4 { return None; }
    fields.push(&line[start..]);
    Some(fields)
}

fn parse_row(line: &str) -> Option<ThermalBridgeEvidence> {
    let fields = row_fields(line)?;
    let id = text_field(fields[0])?;
    let length_m = decimal(fields[1].trim())?;
    let actual_psi_w_mk = decimal(fields[2].trim())?;
    let reference = fields[3].trim();
    let source = text_field(fields[4])?;
    if id.trim().is_empty() || source.trim().is_empty() || length_m < 0.0 { return None; }
    let reference_psi_w_mk = if UNLISTED.contains(&reference) { None } else { Some(decimal(reference)?) };
    Some(ThermalBridgeEvidence { id, source, length_m, actual_psi_w_mk, reference_psi_w_mk })
}

fn draft_field(value: &str) -> String {
    if value.trim() != value || value.chars().any(|ch| matches!(ch, '|' | '\\' | '"') || ch.is_control()) {
        semio_framework_pack_json::to_json_string(&value.to_owned())
    } else {
        value.into()
    }
}

fn header<'a>(line: &'a str, labels: &[&str]) -> Option<&'a str> {
    let (label, value) = line.split_once('=')?;
    labels.contains(&label.trim()).then(|| value.trim())
}

pub(crate) fn parse(text: &str) -> Option<String> {
    if matches!(text.trim(), "remove" | "entfernen") {
        return Some("null".into());
    }
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let category = match header(lines.next()?, &CATEGORY)? {
        "A" => ThermalBridgeCategory::A,
        "B" => ThermalBridgeCategory::B,
        _ => return None,
    };
    let confirmed = header(lines.next()?, &COVERAGE)?;
    let coverage_confirmed = match confirmed {
        value if YES.contains(&value) => true,
        value if NO.contains(&value) => false,
        _ => return None,
    };
    let bridges: Vec<_> = lines.map(parse_row).collect::<Option<_>>()?;
    let mut ids = BTreeSet::new();
    if !bridges.iter().all(|bridge| ids.insert(&bridge.id)) {
        return None;
    }
    Some(semio_framework_pack_json::to_json_string(&ThermalBridgeCorrectionEvidence { category, coverage_confirmed, bridges }))
}

fn draft(evidence: Option<&ThermalBridgeCorrectionEvidence>, locale: Locale) -> String {
    let language = usize::from(locale == Locale::De);
    let decimal = |value: f64| {
        let text = value.to_string();
        if locale == Locale::De { text.replace('.', ",") } else { text }
    };
    let category = match evidence.map(|evidence| evidence.category) {
        Some(ThermalBridgeCategory::A) => "A",
        Some(ThermalBridgeCategory::B) => "B",
        None => "",
    };
    let coverage = if evidence.is_some_and(|evidence| evidence.coverage_confirmed) { YES[language] } else { NO[language] };
    let mut lines = vec![format!("{} = {category}", CATEGORY[language]), format!("{} = {coverage}", COVERAGE[language])];
    if let Some(evidence) = evidence {
        lines.extend(evidence.bridges.iter().map(|bridge| format!("{} | {} | {} | {} | {}", draft_field(&bridge.id), decimal(bridge.length_m), decimal(bridge.actual_psi_w_mk), bridge.reference_psi_w_mk.map(decimal).unwrap_or_else(|| UNLISTED[language].into()), draft_field(&bridge.source))));
    }
    lines.join("\n")
}

pub(crate) fn render(evidence: Option<&ThermalBridgeCorrectionEvidence>, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let (apply, discard, conflict, applying, cancel, failed, syntax, validation, path, line, column, instructions) = match locale {
        Locale::En => (
            "Save thermal-bridge evidence", "Discard", "The document changed. Copy or discard the draft before saving.", "Saving…", "Cancel",
            "Saving failed. The draft is retained.", "Invalid thermal-bridge evidence.", "Check the category, confirmation, unique IDs and bridge values.",
            "Path", "Line", "Column", [
                "Choose category A or B. Set coverage to yes once equivalence is documented for all bridges outside the correction list.",
                "Add one line per correction: ID | length (m) | actual Ψ (W/(m·K)) | reference Ψ (W/(m·K)) | evidence source. Enter unlisted when no reference detail applies. Use temperature-adjusted Ψ values.",
                "To clear the correction, replace the draft with remove and save.",
            ],
        ),
        Locale::De => (
            "Wärmebrückennachweis speichern", "Verwerfen", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen.", "Speichern läuft …", "Abbrechen",
            "Speichern fehlgeschlagen. Der Entwurf bleibt erhalten.", "Ungültiger Wärmebrückennachweis.", "Kategorie, Bestätigung, eindeutige IDs und Wärmebrückenwerte prüfen.",
            "Pfad", "Zeile", "Spalte", [
                "Kategorie A oder B wählen. Abdeckung mit ja bestätigen, sobald die Gleichwertigkeit für alle Wärmebrücken außerhalb der Korrekturliste nachgewiesen ist.",
                "Eine Zeile pro Korrektur eingeben: ID | Länge (m) | vorhandener Ψ-Wert (W/(m·K)) | Referenz-Ψ-Wert (W/(m·K)) | Nachweisquelle. Wenn kein Referenzdetail zutrifft, nicht gelistet eingeben. Temperaturgewichtete Ψ-Werte verwenden.",
                "Zum Löschen der Korrektur den Entwurf durch entfernen ersetzen und speichern.",
            ],
        ),
    };
    let args = action_args_map(vec![("path", ui_value_text(DRAFT_PATH)?)])?;
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id: "din18599-thermal-bridge-evidence".into(),
        text: draft(evidence, locale),
        language: None,
        action_id: "setField".into(),
        argument: "valueJson".into(),
        arguments: Some(args),
        publication_revision: revision,
        apply_label: apply.into(),
        discard_label: discard.into(),
        conflict_label: conflict.into(),
        applying_label: applying.into(),
        cancel_label: cancel.into(),
        failed_label: failed.into(),
        syntax_error_label: syntax.into(),
        validation_error_label: validation.into(),
        path_label: path.into(),
        line_label: line.into(),
        column_label: column.into(),
    }, locale, "Extended thermal-bridge correction", "Erweiterter Wärmebrückenzuschlag")?;
    let mut children = instructions.into_iter().enumerate().map(|(index, line)| crate::keyed(&format!("note-{index}"), render_text(line)?)).collect::<UiAssemblyResult<Vec<_>>>()?;
    children.push(editor);
    stack(children)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn localized_drafts_match_the_wire_fixture() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("bridge-draft.json")).unwrap();
        for case in cases {
            let text = case["draft"].as_str().unwrap();
            let wire = parse(text);
            if let Some(expected) = case.get("wire") {
                let wire = wire.unwrap_or_else(|| panic!("{text}"));
                if expected.is_null() {
                    assert_eq!(wire, "null");
                } else {
                    let evidence: ThermalBridgeCorrectionEvidence = semio_framework_pack_json::from_json_str(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
                    assert_eq!(evidence, serde_json::from_value::<ThermalBridgeCorrectionEvidence>(expected.clone()).unwrap(), "{text}");
                    for locale in [Locale::En, Locale::De] {
                        assert_eq!(parse(&draft(Some(&evidence), locale)).as_deref(), Some(wire.as_str()));
                    }
                }
            } else {
                assert!(wire.is_none(), "{text}");
            }
        }
        assert!(parse(&draft(None, Locale::En)).is_none());
    }
}
