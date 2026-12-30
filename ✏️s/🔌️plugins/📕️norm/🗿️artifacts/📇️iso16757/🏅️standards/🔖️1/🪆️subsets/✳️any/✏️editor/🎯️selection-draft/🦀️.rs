//! 🎯️ Revision-owned authoring of decimal selection conditions.

use crate::drafts::{DraftCause, DraftFault, entries};
use semio_framework_pack_json::to_json_string;
use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_iso16757_model::{CatalogueValue, Iso16757Snapshot, part_1::{ConstraintOperator, SelectionConstraint}};
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, render_text, ui_value_text};
use semio_ui_locale::Locale;

pub const PATH: &str = "selection.conditionDraft";

pub fn render(tree: BuiltNode, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let localized = |en, de| chrome(en, de, locale).into();
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id: "iso16757-selection-condition".into(),
        text: if locale == Locale::De { "ID = \nEigenschafts-ID = \nOperator = gleich\nWert = ".into() } else { "ID = \nProperty ID = \nOperator = equal\nValue = ".into() },
        language: None,
        action_id: "setField".into(),
        argument: "valueJson".into(),
        arguments: Some(action_args_map(vec![("path", ui_value_text(PATH)?)])?),
        publication_revision: revision,
        apply_label: localized("Add condition", "Bedingung hinzufügen"),
        discard_label: localized("Discard", "Verwerfen"),
        conflict_label: localized("The document changed. Copy or discard the draft before saving.", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen."),
        applying_label: localized("Adding…", "Hinzufügen läuft …"),
        cancel_label: localized("Cancel", "Abbrechen"),
        failed_label: localized("Adding failed. The draft is retained.", "Hinzufügen fehlgeschlagen. Der Entwurf bleibt erhalten."),
        syntax_error_label: localized("Use the labels in the draft.", "Die Feldbezeichnungen im Entwurf verwenden."),
        validation_error_label: localized("Check the unique ID, decimal property, operator and finite value.", "Eindeutige ID, Dezimal-Eigenschaft, Operator und endlichen Wert prüfen."),
        path_label: localized("Path", "Pfad"), line_label: localized("Line", "Zeile"), column_label: localized("Column", "Spalte"),
    }, locale, "Add selection condition", "Auswahlbedingung hinzufügen")?;
    let guidance = render_text(chrome("Enter an existing decimal property ID and equal, not equal, less than or greater than. Use a decimal point.", "Eine vorhandene Dezimal-Eigenschafts-ID und gleich, ungleich, kleiner als oder größer als eingeben. Einen Dezimalpunkt verwenden.", locale))?;
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(vec![tree, crate::keyed("iso16757-selection-condition.guidance", guidance)?, editor]).and_then(semio_s_plugin_norm_app_surface::fit_surface)
}

const LABELS_EN: [&str; 4] = ["ID", "Property ID", "Operator", "Value"];
const LABELS_DE: [&str; 4] = ["ID", "Eigenschafts-ID", "Operator", "Wert"];

/// 🎯️ The condition of a draft as JSON, or the first cause that refuses it.
pub fn resolve(doc: &Iso16757Snapshot, text: &str) -> Result<String, DraftFault> {
    let [id, property, operator, value] = entries(text, &LABELS_EN, &LABELS_DE)?;
    if id.is_empty() || id.chars().any(char::is_control) { return Err(DraftFault::at(DraftCause::ConditionId, 1, id)); }
    if doc.selection.constraints.iter().any(|entry| entry.id == id) { return Err(DraftFault::at(DraftCause::ConditionIdTaken, 1, id)); }
    let mut definitions = doc.catalogue.property_definitions.iter().filter(|entry| entry.id == property);
    let definition = definitions.next().ok_or_else(|| DraftFault::at(DraftCause::PropertyMissing, 2, property))?;
    if definitions.next().is_some() { return Err(DraftFault::at(DraftCause::PropertyTwice, 2, property)); }
    if definition.data_type != "decimal" { return Err(DraftFault::at(DraftCause::PropertyKind, 2, property)); }
    let operator = match operator.to_lowercase().as_str() {
        "equal" | "gleich" => ConstraintOperator::Equal,
        "not equal" | "ungleich" => ConstraintOperator::NotEqual,
        "less than" | "kleiner als" => ConstraintOperator::LessThan,
        "greater than" | "größer als" => ConstraintOperator::GreaterThan,
        _ => return Err(DraftFault::at(DraftCause::Operator, 3, operator)),
    };
    let value = value.parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| DraftFault::at(DraftCause::Number, 4, value))?;
    Ok(to_json_string(&SelectionConstraint { id: id.into(), property_id: property.into(), operator, value: CatalogueValue::Decimal { value } }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_decimal_drafts_match_neutral_cases_and_refuse_duplicate_ids() {
        let mut document = Iso16757Snapshot::reference_fixture();
        let property = document.catalogue.property_definitions.iter().find(|entry| entry.data_type == "decimal").unwrap().id.clone();
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
        for case in cases {
            let text = case["text"].as_str().unwrap().replace("{property}", &property);
            let result = resolve(&document, &text);
            assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
            if let Ok(json) = result {
                let value = semio_framework_pack_json::from_json_str::<SelectionConstraint>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
                assert_eq!(value.property_id, property);
            }
        }
        let text = format!("ID = duplicate\nProperty ID = {property}\nOperator = equal\nValue = 2");
        let json = resolve(&document, &text).unwrap();
        document.selection.constraints.push(semio_framework_pack_json::from_json_str::<SelectionConstraint>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        assert_eq!(resolve(&document, &text), Err(DraftFault::at(DraftCause::ConditionIdTaken, 1, "duplicate")));
    }
}
