//! 🧪️ Keyed-diff algebra of Iso16757: id-keyed row coalescing and position tracking, positional constraint rows, map entries and the negative diff.

use semio_s_artifact_norm_iso16757_diff::Iso16757Diff;
use semio_s_artifact_norm_iso16757_mut_selection::add_selection_constraint::mutation::AddSelectionConstraint;
use semio_s_artifact_norm_iso16757_mut_selection::change_part_number_input::mutation::ChangePartNumberInput;
use semio_s_artifact_norm_iso16757_mut_products::introduce_product_group::mutation::IntroduceProductGroup;
use semio_s_artifact_norm_iso16757_mut_selection::remove_selection_constraint::mutation::RemoveSelectionConstraint;
use semio_s_artifact_norm_iso16757_mut_products::rename_product_group::mutation::RenameProductGroup;
use semio_s_artifact_norm_iso16757_mut_products::retire_product_group::mutation::RetireProductGroup;
use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use protocol::{ColdDiffAlgebra as _, ColdMutation as _, DiffAlgebra as _, MutationDiff as _};
use protocol::ColdMutationDiff;

fn diff_of(mutation: &Iso16757Mutation, base: &Iso16757Snapshot) -> Iso16757Diff {
    let raised = mutation.diff(base);
    assert!(raised.messages().is_empty(), "{mutation:?} raised {:?}", raised.messages());
    raised.diff().clone()
}

async fn law(base: &Iso16757Snapshot, first: &Iso16757Mutation, second: impl Fn(&Iso16757Snapshot) -> Iso16757Mutation) -> Iso16757Diff {
    let d1 = diff_of(first, base);
    let mid = protocol::apply_diff_cold(&d1, base).expect("first");
    let d2 = diff_of(&second(&mid), &mid);
    let mut sum = d1.clone();
    sum.absorb(d2.clone());
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(base, d1, d2).await;
    sum
}

fn group(base: &Iso16757Snapshot) -> semio_s_artifact_norm_iso16757_model::part_1::ProductGroup {
    let mut group = base.catalogue.product_groups[0].clone();
    group.id = "group-created".into();
    group
}

#[semio_framework_async_macros::async_test]
async fn renames_of_one_group_coalesce_to_the_last_name() {
    let base = Iso16757Snapshot::default();
    let id = base.catalogue.product_groups[0].id.clone();
    let rename = |name: &str| Iso16757Mutation::RenameProductGroup(RenameProductGroup { id: id.clone(), new_name: name.into() });
    let sum = law(&base, &rename("Alpha"), |_| rename("Beta")).await;
    let rows = sum.product_groups.expect("groups");
    assert_eq!(rows.modified.len(), 1);
    assert_eq!(rows.modified[0].patch.name.as_deref(), Some("Beta"));
}

#[semio_framework_async_macros::async_test]
async fn introduce_then_retire_cancels_and_retire_then_introduce_replaces() {
    let base = Iso16757Snapshot::default();
    let created = group(&base);
    let sum = law(&base, &Iso16757Mutation::IntroduceProductGroup(IntroduceProductGroup { product_group: created.clone(), index: Some(0) }), |_| Iso16757Mutation::RetireProductGroup(RetireProductGroup { id: created.id.clone() })).await;
    assert!(sum.is_empty(), "create∘delete must cancel: {sum:?}");
    let existing = base.catalogue.product_groups[0].clone();
    let sum = law(&base, &Iso16757Mutation::RetireProductGroup(RetireProductGroup { id: existing.id.clone() }), |_| Iso16757Mutation::IntroduceProductGroup(IntroduceProductGroup { product_group: existing.clone(), index: Some(0) })).await;
    assert_eq!(protocol::apply_diff_cold(&sum, &base).expect("replace"), base);
}

#[semio_framework_async_macros::async_test]
async fn constraint_rows_follow_positions() {
    let mut base = Iso16757Snapshot::default();
    let mut second = base.selection.constraints[0].clone();
    second.id = "constraint-second".into();
    base.selection.constraints.push(second);
    let mut constraint = base.selection.constraints[0].clone();
    constraint.id = "constraint-created".into();
    let sum = law(&base, &Iso16757Mutation::AddSelectionConstraint(AddSelectionConstraint { constraint: constraint.clone(), index: None }), |_| Iso16757Mutation::RemoveSelectionConstraint(RemoveSelectionConstraint { index: base.selection.constraints.len(), expected_id: constraint.id.clone() })).await;
    assert_eq!(protocol::apply_diff_cold(&sum, &base).expect("insert then remove"), base);
    let rows = sum.selection_constraints.expect("constraint journal");
    assert_eq!(rows.steps.len(), 2);
    assert_eq!(rows.steps[0].inserted.as_ref().expect("insert").row.id, constraint.id);
    assert_eq!(rows.steps[1].removed.as_ref().expect("remove").expected_id, constraint.id);
    let sum = law(&base, &Iso16757Mutation::RemoveSelectionConstraint(RemoveSelectionConstraint { index: 0, expected_id: base.selection.constraints[0].id.clone() }), |_| Iso16757Mutation::RemoveSelectionConstraint(RemoveSelectionConstraint { index: 0, expected_id: base.selection.constraints[1].id.clone() })).await;
    let rows = sum.selection_constraints.expect("constraints");
    let removals: Vec<_> = rows.steps.iter().map(|step| { let removed = step.removed.as_ref().expect("remove"); (removed.index, removed.expected_id.as_str()) }).collect();
    assert_eq!(removals, vec![(0, base.selection.constraints[0].id.as_str()), (0, base.selection.constraints[1].id.as_str())]);
}

#[semio_framework_async_macros::async_test]
async fn part_number_inputs_are_added_then_changed_in_place() {
    let base = Iso16757Snapshot::default();
    let value = base.part_number_inputs.values().next().expect("input").clone();
    let set = |value: semio_s_artifact_norm_iso16757_model::CatalogueValue| Iso16757Mutation::ChangePartNumberInput(ChangePartNumberInput { key: "input-created".into(), new_value: value });
    let changed = semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 80.0 };
    let sum = law(&base, &set(value.clone()), |_| set(changed.clone())).await;
    let rows = sum.part_number_inputs.expect("inputs");
    assert_eq!(rows.added.len(), 1);
    assert_eq!(rows.added[0].value, changed);
}

#[semio_framework_async_macros::async_test]
async fn inverse_follows_the_state() {
    let base = Iso16757Snapshot::default();
    let inserted = diff_of(&Iso16757Mutation::IntroduceProductGroup(IntroduceProductGroup { product_group: group(&base), index: Some(0) }), &base);
    let after = protocol::apply_diff_cold(&inserted, &base).expect("insert");
    assert_eq!(protocol::apply_diff_cold(&inserted.inverse(&base), &after).expect("inverse"), base);
}

fn without(value: &semio_framework_value::DslValue, field: &str) -> semio_framework_value::DslValue {
    let semio_framework_value::DslValue::Object(entries) = value else { panic!("{field}: record expected") };
    assert!(entries.iter().any(|(key, _)| key == field), "{field} is written");
    semio_framework_value::DslValue::object(entries.iter().filter(|(key, _)| key != field).cloned().collect::<Vec<_>>())
}

#[test]
fn product_patch_refuses_a_missing_variant_list() {
    use semio_framework_value::{FromValue, ToValue};
    use semio_s_artifact_norm_iso16757_diff::Iso16757ProductsPatch;
    let patch = Iso16757ProductsPatch { name: Some("Valve".into()), ..Default::default() };
    let written = patch.to_value();
    assert_eq!(Iso16757ProductsPatch::from_value(written.clone()).expect("complete patch"), patch);
    let error = Iso16757ProductsPatch::from_value(without(&written, "variantType5")).expect_err("missing list");
    assert!(error.to_string().contains("variantType5"), "{error}");
}

#[test]
fn type5_evidence_refuses_a_missing_recognition() {
    use semio_framework_value::{FromValue, ToValue};
    use semio_s_artifact_norm_iso16757_model::part_1::Type5Evidence;
    let evidence = Type5Evidence { geometry_id: "geometry".into(), recognition: None };
    let written = evidence.to_value();
    assert_eq!(Type5Evidence::from_value(written.clone()).expect("explicit null"), evidence);
    let error = Type5Evidence::from_value(without(&written, "recognition")).expect_err("missing recognition");
    assert!(error.to_string().contains("recognition"), "{error}");
}

/// 🌳️ The value tree of a shared JSON case.
fn tree(value: &serde_json::Value) -> semio_framework_value::DslValue {
    use semio_framework_value::{DslValue, ToValue};
    match value {
        serde_json::Value::Object(entries) => DslValue::object(entries.iter().map(|(key, value)| (key.clone(), tree(value)))),
        serde_json::Value::Array(items) => DslValue::Array(items.iter().map(tree).collect()),
        serde_json::Value::String(text) => DslValue::String(text.clone()),
        serde_json::Value::Number(number) => number.as_u64().map(|whole| whole.to_value()).or_else(|| number.as_i64().map(|whole| whole.to_value())).unwrap_or_else(|| number.as_f64().expect("number").to_value()),
        serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
        serde_json::Value::Null => DslValue::Null,
    }
}

#[test]
fn patch_absence_cases_match_the_shared_table() {
    use semio_framework_value::{DslValue, FromValue};
    use semio_s_artifact_norm_iso16757_diff::*;
    fn read<T: FromValue + Default + PartialEq>(value: DslValue) -> Result<bool, String> {
        T::from_value(value).map(|patch| patch == T::default()).map_err(|error| error.to_string())
    }
    let table: serde_json::Value = serde_json::from_str(include_str!("patch-absence.json")).expect("cases");
    for (group, unchanged) in [("unchanged", true), ("refused", false)] {
        for case in table[group].as_array().expect("group") {
            let value: DslValue = tree(&case["value"]);
            let outcome = match case["type"].as_str().expect("type") {
                "Iso16757ProductClassesPatch" => read::<Iso16757ProductClassesPatch>(value),
                "Iso16757ProductGroupsPatch" => read::<Iso16757ProductGroupsPatch>(value),
                "Iso16757ProductIndexesPatch" => read::<Iso16757ProductIndexesPatch>(value),
                "Iso16757ProductSeriesPatch" => read::<Iso16757ProductSeriesPatch>(value),
                "Iso16757ProductsPatch" => read::<Iso16757ProductsPatch>(value),
                "Iso16757PropertyDefinitionsPatch" => read::<Iso16757PropertyDefinitionsPatch>(value),
                "Iso16757ScriptLimitsPatch" => read::<Iso16757ScriptLimitsPatch>(value),
                "Iso16757SubjectsPatch" => read::<Iso16757SubjectsPatch>(value),
                "Iso16757SelectionSeriesIdValue" => read::<Iso16757SelectionSeriesIdValue>(value),
                other => panic!("unknown type {other}"),
            };
            if unchanged { assert_eq!(outcome, Ok(true), "{case}"); } else { assert!(outcome.is_err(), "{case}"); }
        }
    }
}

#[test]
fn variant_fields_are_read_as_the_shared_cases_state() {
    use semio_framework_value::FromValue;
    use semio_s_artifact_norm_iso16757_model::{part_2::GeometryNode, CatalogueValue};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../📸️snapshot/🧪️tests/variant-fields.json")).expect("cases");
    for case in cases.as_array().expect("cases") {
        let value = tree(&case["value"]);
        let read = match case["type"].as_str().expect("type") {
            "GeometryNode" => GeometryNode::from_value(value).is_ok(),
            _ => CatalogueValue::from_value(value).is_ok(),
        };
        assert_eq!(Some(read), case["valid"].as_bool(), "{}", case["id"]);
    }
}

#[test]
fn every_kind_of_schema_limit_is_refused() {
    use semio_framework_value::{DslValue, FromValue};
    use semio_s_artifact_norm_iso16757_model::{part_1::RecognitionAssessment, part_2::BoundingBox, part_5::ScriptLimits, DimensionSignature};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/limits.json")).expect("cases");
    let admits = |kind: &str, value: DslValue| match kind {
        "RecognitionAssessment" => RecognitionAssessment::from_value(value).is_ok(),
        "RemoveSelectionConstraint" => RemoveSelectionConstraint::from_value(value).is_ok(),
        "Iso16757SelectionConstraintsRemoved" => semio_s_artifact_norm_iso16757_diff::Iso16757SelectionConstraintsRemoved::from_value(value).is_ok(),
        "ScriptLimits" => ScriptLimits::from_value(value).is_ok(),
        "BoundingBox" => BoundingBox::from_value(value).is_ok(),
        "DimensionSignature" => DimensionSignature::from_value(value).is_ok(),
        other => panic!("unknown type {other}"),
    };
    for case in cases.as_array().expect("cases") {
        let kind = case["type"].as_str().expect("type");
        assert!(admits(kind, tree(&case["value"])), "{case}");
        let mut broken = case["value"].clone();
        broken[case["member"].as_str().expect("member")] = case["refused"].clone();
        assert!(!admits(kind, tree(&broken)), "{case}");
    }
}

#[test]
fn assessment_times_are_read_as_the_shared_table_states() {
    use semio_framework_value::FromValue;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/limits.json")).expect("cases");
    let mut value = cases[0]["value"].clone();
    for line in include_str!("../../../📸️snapshot/🧪️tests/🪪️capability/type5-time.tsv").lines() {
        let (time, admitted) = line.split_once('\t').expect("row");
        value["assessedAt"] = time.into();
        assert_eq!(semio_s_artifact_norm_iso16757_model::part_1::RecognitionAssessment::from_value(tree(&value)).is_ok(), admitted == "1", "{time}");
    }
}
