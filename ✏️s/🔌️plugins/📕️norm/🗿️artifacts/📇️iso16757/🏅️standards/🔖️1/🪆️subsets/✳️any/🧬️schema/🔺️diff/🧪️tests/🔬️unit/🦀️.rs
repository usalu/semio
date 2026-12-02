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
    let sum = law(&base, &Iso16757Mutation::AddSelectionConstraint(AddSelectionConstraint { constraint: constraint.clone(), index: None }), |_| Iso16757Mutation::RemoveSelectionConstraint(RemoveSelectionConstraint { index: base.selection.constraints.len() })).await;
    assert!(sum.is_empty(), "create∘delete must cancel: {sum:?}");
    let sum = law(&base, &Iso16757Mutation::RemoveSelectionConstraint(RemoveSelectionConstraint { index: 0 }), |_| Iso16757Mutation::RemoveSelectionConstraint(RemoveSelectionConstraint { index: 0 })).await;
    assert_eq!(sum.selection_constraints.expect("constraints").removed, vec![0, 1]);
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
