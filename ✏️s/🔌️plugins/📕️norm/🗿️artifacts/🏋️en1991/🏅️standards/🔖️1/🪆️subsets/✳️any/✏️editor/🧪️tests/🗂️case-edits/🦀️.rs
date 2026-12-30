use super::*;

/// 🗂️ Every case editing path of EN1991 (add from the catalogue, set a number, typed unit row, set a choice, clear with the null set, duplicate, remove) resolves to the artifact's own mutations, and after each step the live report equals the full evaluation.
#[test]
fn every_case_editing_path_resolves_to_mutations_and_keeps_the_live_report_exact() {
    semio_s_plugin_norm_app_surface::assert_case_edit_paths::<En1991Family, semio_s_artifact_norm_en1991_checks::catalogue::En1991Cases>(En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), |document| document.cases.clone(), |document, edit| semio_s_artifact_norm_en1991_mutations::resolve_edit(document, edit));
}

use semio_framework_value::{DslValue, ToValue};
use semio_s_plugin_norm_app_surface::{get_value_at_path, NormEdit};
use std::collections::BTreeSet;

/// 🧭️ The path of every scalar leaf of a document tree, a row addressed by its id.
fn leaves(value: &DslValue, path: &str, out: &mut Vec<String>) {
    match value {
        DslValue::Object(entries) => entries.iter().for_each(|(key, child)| leaves(child, &if path.is_empty() { key.clone() } else { format!("{path}.{key}") }, out)),
        DslValue::Array(rows) => rows.iter().enumerate().for_each(|(index, row)| leaves(row, &row.get("id").and_then(DslValue::as_str).map_or_else(|| format!("{path}[{index}]"), |id| format!("{path}[id={id}]")), out)),
        _ => out.push(path.to_owned()),
    }
}

/// 🔤️ The text a picker compares its choices with.
fn token(value: &DslValue) -> String {
    match value {
        DslValue::String(text) => text.clone(),
        DslValue::Bool(on) => on.to_string(),
        DslValue::Number(number) => number.as_f64().to_string(),
        other => panic!("a picker never edits {other:?}"),
    }
}

/// 🎛️ Every choice every picker offers is accepted by the mutation of its field and is what the document then holds; a token that is no choice of a number field is refused.
#[test]
fn every_offered_choice_of_every_picker_is_stored_by_its_mutation() {
    use semio_s_artifact_norm_en1991_mutations::{apply_en1991_mutation, resolve_edit};
    let set = |document: &En1991Snapshot, path: &str, value: &str| -> Result<En1991Snapshot, String> {
        resolve_edit(document, &NormEdit::SetField { path: path.to_owned(), value: DslValue::String(value.to_owned()) })?.iter().try_fold(document.clone(), |held, mutation| apply_en1991_mutation(&held, mutation).map(|(next, _)| next))
    };
    let document = En1991Snapshot { cases: semio_s_artifact_norm_en1991_checks::catalogue::catalogue_demo_cases(), ..En1991Snapshot::full_showcase() };
    let mut paths = Vec::new();
    leaves(&document.to_value(), "", &mut paths);
    let (mut fields, mut inputs, mut faults) = (BTreeSet::new(), BTreeSet::new(), Vec::new());
    for path in paths {
        let Some(choices) = crate::field_meta::en1991_field_meta(&path).and_then(|spec| spec.choices()) else { continue };
        let first = match path.strip_prefix("cases[") {
            Some(rest) => inputs.insert(rest.split_once("].").map_or(rest, |(_, input)| input).to_owned()),
            None => fields.insert(path.split('[').map(|part| part.split_once(']').map_or(part, |(_, rest)| rest)).collect::<Vec<_>>().join("[]")),
        };
        if !first {
            continue;
        }
        for choice in choices {
            match set(&document, &path, choice.value).and_then(|next| get_value_at_path(&next.to_value(), &path).map(token)) {
                Ok(held) if held == choice.value => {}
                Ok(held) => faults.push(format!("{path} = {}: the document holds {held}", choice.value)),
                Err(error) => faults.push(format!("{path} = {}: {error}", choice.value)),
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert_eq!(fields.len(), include_str!("../../🏷️field-meta/🦀️.rs").matches("FieldSpec::choice(").count(), "every picker of the field table is reached: {fields:?}");
    assert!(!inputs.is_empty(), "the pickers of the design case inputs are reached");
    for token in ["2.5", "-1", "300", "two", ""] {
        assert!(set(&document, "windZone", token).is_err(), "windZone refuses {token:?}");
    }
}

/// 🧾️ What a report says about one picked value: every row with its status, its utilisation and its explanation without the values that are compared, so that a value which happens to occur in a number is no difference.
fn verdict(document: &En1991Snapshot, values: [&str; 2]) -> Vec<(String, String, u64, String)> {
    let strip = |text: &str| values.iter().filter(|value| !value.is_empty()).fold(text.to_owned(), |text, value| text.replace(value, "·"));
    semio_s_artifact_norm_en1991_inferences::evaluate(document).checks.into_iter().map(|check| (check.id, format!("{:?}", check.status), check.utilization.to_bits(), strip(&check.explanation.en))).collect()
}

/// 🎛️ Every choice a picker of the document offers reaches a branch of its own or is refused: a value no picker offers is refused by the mutation, reported as an input error of its field, or gives a report unlike that of every offered choice.
#[test]
fn every_offered_choice_of_the_document_reaches_its_own_branch_or_is_refused() {
    use semio_s_artifact_norm_en1991_model::{FireMode, StructureKind, WindFace};
    use semio_s_artifact_norm_en1991_mutations::{apply_en1991_mutation, resolve_edit};
    use semio_s_plugin_norm_compliance::AnnexChoice;
    const UNKNOWN: &str = "unheard-of";
    let set = |document: &En1991Snapshot, path: &str, value: &str| -> Result<En1991Snapshot, String> {
        resolve_edit(document, &NormEdit::SetField { path: path.to_owned(), value: DslValue::String(value.to_owned()) })?.iter().try_fold(document.clone(), |held, mutation| apply_en1991_mutation(&held, mutation).map(|(next, _)| next))
    };
    let showcase = En1991Snapshot::full_showcase();
    let roof_face = WindFace { id: format!("{}-f", showcase.roofs[0].id), zone: "F".into(), ..showcase.wind_faces[0].clone() };
    let showcase = En1991Snapshot { wind_faces: showcase.wind_faces.iter().cloned().chain([roof_face]).collect(), cases: Vec::new(), ..showcase };
    let documents = [
        En1991Snapshot { annex: AnnexChoice::De, structure_kind: StructureKind::Bridge, fire_mode: FireMode::Nominal, ..showcase.clone() },
        En1991Snapshot { annex: AnnexChoice::En, structure_kind: StructureKind::Building, fire_mode: FireMode::Parametric, ..showcase },
    ];
    let (mut offered, mut read, mut faults) = (BTreeSet::new(), BTreeSet::new(), Vec::new());
    for document in &documents {
        let mut paths = Vec::new();
        leaves(&document.to_value(), "", &mut paths);
        let mut seen = BTreeSet::new();
        for path in paths {
            let Some(choices) = crate::field_meta::en1991_field_meta(&path).and_then(|spec| spec.choices()) else { continue };
            let field = path.split('[').map(|part| part.split_once(']').map_or(part, |(_, rest)| rest)).collect::<Vec<_>>().join("[]");
            if !seen.insert(field.clone()) {
                continue;
            }
            offered.insert(field.clone());
            let Ok(stranger) = set(document, &path, UNKNOWN) else {
                read.insert(field);
                continue;
            };
            let unknown = |value: &str| verdict(&stranger, [UNKNOWN, value]);
            let leaf = path.rsplit('.').next().unwrap_or(&path);
            if unknown("").iter().any(|(id, ..)| id.contains(".input.") && id.ends_with(leaf)) {
                read.insert(field);
                continue;
            }
            let known: Vec<_> = choices.iter().map(|choice| (choice.value, set(document, &path, choice.value).is_ok_and(|next| verdict(&next, [UNKNOWN, choice.value]) == unknown(choice.value)))).collect();
            if known.iter().all(|(_, alike)| !alike) {
                read.insert(field);
            } else if known.iter().any(|(_, alike)| !alike) {
                faults.extend(known.iter().filter(|(_, alike)| *alike).map(|(value, _)| format!("{path} = {value} is calculated like a value nobody offers")));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    assert_eq!(offered, read, "every picker of the document is read in one of the two documents");
}
