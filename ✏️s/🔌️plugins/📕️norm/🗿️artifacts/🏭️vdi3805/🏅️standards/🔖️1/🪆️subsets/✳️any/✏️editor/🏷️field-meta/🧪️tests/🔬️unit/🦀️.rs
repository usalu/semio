//! 🏷️ The field table against the stored rows: every picker is reached by a row of an example, and the pickers of the generic attributes appear and store each choice.

use super::*;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, Vdi3805Snapshot, SHEET_ENTRIES};
use semio_s_plugin_norm_app_surface::{described_path, get_value_at_path, resolve_row_meta, NormEdit};
use std::collections::BTreeSet;

/// ✏️ `document` after `choice` is picked at `path`.
fn picked(document: &Vdi3805Snapshot, path: &str, choice: &str) -> Vdi3805Snapshot {
    let edits = semio_s_artifact_norm_vdi3805_mutations::resolve_edit(document, &NormEdit::SetField { path: path.to_owned(), value: DslValue::String(choice.to_owned()) }).unwrap_or_else(|error| panic!("{path} refuses {choice}: {error}"));
    edits.iter().fold(document.clone(), |held, edit| semio_s_artifact_norm_vdi3805_mutations::apply_vdi3805_mutation(&held, edit).expect("applies").0)
}

/// 📚️ One conforming document per sheet of the registry, the first with an entered edition choice, which no example holds.
fn documents() -> Vec<Vdi3805Snapshot> {
    let mut documents: Vec<_> = SHEET_ENTRIES.iter().filter_map(|entry| entry.id.part_str().parse().ok()).map(conforming_blatt_dataset).collect();
    documents[0] = picked(&documents[0], "editionProfile.2", "current");
    documents
}

/// 🍃️ Every value of a document tree at the path the properties window uses; map rows by their key.
fn leaves(value: &DslValue, path: &str, out: &mut Vec<String>) {
    match value {
        DslValue::Object(fields) => fields.iter().for_each(|(name, child)| leaves(child, &if path.is_empty() { name.clone() } else { format!("{path}.{name}") }, out)),
        DslValue::Array(rows) => rows.iter().enumerate().for_each(|(index, row)| leaves(row, &semio_s_plugin_norm_app_surface::list_element_path(path, row, index), out)),
        _ => out.push(path.to_owned()),
    }
}

/// 🃏️ The table entry that describes `path` of `root` itself, not the one of an enclosing field.
fn entry(root: &DslValue, path: &str) -> Option<&'static str> {
    let described = table_path(&described_path(root, path));
    let template = |keep: bool| described.split('[').enumerate().map(|(at, part)| match part.split_once(']') {
        Some((selector, rest)) if at > 0 => if keep && selector.starts_with("key=") { format!("[{selector}]{rest}") } else { format!("[]{rest}") },
        _ => part.to_owned(),
    }).collect::<String>();
    [template(true), template(false)].iter().find_map(|template| TABLE.iter().find(|(key, _)| key == template).map(|(key, _)| *key))
}

#[test]
fn every_picker_of_the_table_describes_a_stored_field_of_an_example() {
    let mut reached = BTreeSet::new();
    for document in documents() {
        let (root, mut paths) = (document.to_value(), Vec::new());
        leaves(&root, "", &mut paths);
        reached.extend(paths.iter().filter_map(|path| entry(&root, path)));
    }
    let unreached: Vec<&str> = TABLE.iter().filter(|(key, spec)| spec.choices().is_some() && !reached.contains(key)).map(|(key, _)| *key).collect();
    assert!(unreached.is_empty(), "no example holds a field for the pickers {unreached:?}");
}

/// 🏷️ A report names a stored choice exactly as the picker of the editor does.
#[test]
fn the_pickers_and_the_reports_share_the_name_of_every_choice() {
    use semio_s_artifact_norm_vdi3805_checks::names::{connection_medium_name, connection_type_name, fuel_type_name, pressure_class_name, attribute_value_name};
    let type_code_name = |code: &str| attribute_value_name("type_code", code);
    let named: [(&[NormFieldChoice], &dyn Fn(&str) -> semio_s_plugin_norm_compliance::LocalizedCopy); 5] = [(FUEL, &fuel_type_name), (MEDIUM, &connection_medium_name), (CONNECTION, &connection_type_name), (PN, &pressure_class_name), (TYPE_CODE, &type_code_name)];
    for (choices, name) in named {
        for choice in choices {
            let told = name(choice.value);
            assert_eq!((told.en.as_str(), told.de.as_str()), (choice.label_en, choice.label_de), "{}", choice.value);
        }
    }
}

/// 🏷️ A report names a typed attribute by the label and the unit of its field in the editor.
#[test]
fn the_attributes_of_a_report_carry_the_label_and_the_unit_of_the_editor() {
    use semio_s_artifact_norm_vdi3805_checks::names::ATTRIBUTE_NAMES;
    for row in ATTRIBUTE_NAMES.iter().filter(|row| !row.field.is_empty()) {
        let path = format!("catalog.products[].configuration.attributes.{}", row.field);
        let (_, spec) = TABLE.iter().find(|(key, _)| *key == path).expect(row.field);
        let unit = if let semio_s_plugin_norm_app_surface::FieldKind::Quantity { stored, .. } = spec.kind { stored.symbol() } else { "" };
        assert_eq!((row.en, row.de, row.field_unit), (spec.label.en, spec.label.de, unit), "{path}");
    }
}

#[test]
fn the_pickers_of_generic_attributes_appear_and_store_each_choice() {
    for (sheet, key, choices) in [(5, "type_code", TYPE_CODE), (10, "filter_class", FILTER)] {
        let document = conforming_blatt_dataset(sheet);
        let (root, mut paths) = (document.to_value(), Vec::new());
        leaves(&root, "", &mut paths);
        let path = paths.iter().find(|path| described_path(&root, path).ends_with(&format!("entries[key={key}].value"))).expect("the product holds the attribute");
        let spec = resolve_row_meta(path, &root, Some(vdi3805_field_meta)).expect("field");
        assert!(!spec.read_only);
        assert_eq!(spec.choices(), Some(choices), "{path}");
        assert!(!spec.label.en.is_empty() && !spec.label.de.is_empty());
        for choice in choices {
            let stored = picked(&document, path, choice.value);
            assert_eq!(get_value_at_path(&stored.to_value(), path).ok().and_then(DslValue::as_str), Some(choice.value));
        }
        let other = paths.iter().find(|path| path.ends_with("].value") && !described_path(&root, path).contains(&format!("[key={key}]"))).expect("another attribute");
        assert!(resolve_row_meta(other, &root, Some(vdi3805_field_meta)).and_then(|spec| spec.choices()).is_none(), "{other} stays free text");
    }
}
