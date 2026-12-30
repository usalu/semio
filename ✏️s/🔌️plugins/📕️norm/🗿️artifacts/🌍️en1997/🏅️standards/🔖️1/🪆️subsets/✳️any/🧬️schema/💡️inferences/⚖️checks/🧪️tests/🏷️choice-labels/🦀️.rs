//! 🏷️ Every choice of the document schema has a label in English and German. See [`super`].

use super::*;
use dsl::{DslValue, FromValue};
use semio_s_artifact_norm_en1997_model::{field_labels as tables, *};
use semio_s_plugin_norm_app_surface::NormFieldChoice;

type Labels = fn(&str) -> Option<NormFieldChoice>;

macro_rules! labelled {
    ($($choice:ident),+ $(,)?) => {
        [$((stringify!($choice), (|value| $choice::from_value(DslValue::String(value.to_owned())).ok().map($choice::labels)) as Labels)),+]
    };
}

fn listed(table: &[NormFieldChoice], value: &str) -> Option<NormFieldChoice> {
    table.iter().find(|row| row.value == value).copied()
}

/// 🏷️ The labels are found from the typed choice where a sentence uses them and in the table of the properties window for the other two; the count of the schema's lists keeps a new choice from being forgotten.
#[test]
fn every_choice_of_the_schema_has_a_label_in_both_languages() {
    let schema = include_str!("../../../../📸️snapshot/🔣️.json");
    let typed = labelled![
        ApproachChoice, SoilType, PileType, SituationChoice, VariableActionCategory, PrecautionConclusion, EarthPressureMode, WallMovement, TendonType, EmbeddedWallKind, LabTestKind, InvestigationKind, CharacteristicParameter, ParameterBasis,
    ];
    let tabled: [(&str, Labels); 2] = [("AnnexChoice", |value| listed(tables::ANNEX, value)), ("PileConcreteClass", |value| listed(tables::PILE_CONCRETE, value))];
    assert_eq!(schema.matches("\"enum\"").count(), typed.len() + tabled.len());
    for (name, labels) in typed.into_iter().chain(tabled) {
        let definition = schema.split(&format!("\"{name}\":")).nth(1).unwrap_or_else(|| panic!("no definition of {name}"));
        let list = definition.split("\"enum\"").nth(1).and_then(|rest| rest.split('[').nth(1)).and_then(|rest| rest.split(']').next()).expect("a list of choices");
        let values: Vec<&str> = list.split(',').map(|value| value.trim().trim_matches('"')).collect();
        assert!(values.len() > 1, "{name}: {values:?}");
        for value in values {
            let row = labels(value).unwrap_or_else(|| panic!("{name}.{value} has no label"));
            assert_eq!(row.value, value, "{name}");
            assert!([row.label_en, row.label_de].iter().all(|label| !label.is_empty() && *label != value), "{name}.{value}: {row:?}");
        }
    }
}
