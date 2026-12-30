use crate::FormsSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::mutations::change_block_field::mutation::{BlockField, ChangeBlockField};
use crate::mutations::{change_form_title, change_step_description, create_block, create_step, delete_block, delete_step, move_block_to_step, rename_step, reorder_step, replace_block};
use crate::{FormQuestion, FormStep, FORMS_DOCUMENT_SCHEMA};
use protocol::os_spr::protocol_laws::{assert_fatal_never_applies, assert_missing_target_is_error};
use protocol::{ColdMutation, SemanticMutation};
use crate::mutations::apply::{apply_form_edit_mutation};
use semio_framework_test_fixtures::fixture_text;

fn sample_step(id: &str) -> FormStep {
    FormStep { id: id.into(), title: format!("Step {id}"), description: None, blocks: Vec::new(), condition: None }
}

fn sample_block(id: &str) -> FormQuestion {
    FormQuestion {
        id: id.into(),
        label: format!("Block {id}"),
        kind: "text".into(),
        description: None,
        required: None,
        placeholder: None,
        default: None,
        min: None,
        max: None,
        step: None,
        unit: None,
        text: None,
        options: None,
        fields: None,
        schema: None,
        src: None,
        accept: None,
        example_id: None,
        params: None,
        condition: None,
        rules: None,
        appearance: None,
        allow_other: None,
        rows: None,
        alt: None,
        expression: None,
        score: None,
    }
}

fn base_snapshot() -> FormsSnapshot {
    base_snapshot_with_steps(vec![sample_step("s1"), sample_step("s2")])
}

fn base_snapshot_with_steps(steps: Vec<FormStep>) -> FormsSnapshot {
    crate::forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), None, &steps)
}

fn steps_of(snapshot: &FormsSnapshot) -> Vec<FormStep> {
    crate::forms_steps(snapshot).to_vec()
}

#[semio_framework_async_macros::async_test]
async fn create_then_delete_step_round_trips() {
    let base = base_snapshot();
    let create = FormMutation::CreateStep(create_step::mutation::CreateStep { step: sample_step("s3"), index: None });
    let after_create = protocol::apply_diff_cold(create.diff(&base).diff(), &base).expect("valid mutation diff");
    assert!(steps_of(&after_create).iter().any(|step| step.id == "s3"));

    let undo = create.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo, vec![FormMutation::DeleteStep(delete_step::mutation::DeleteStep { id: "s3".into() })]);
    let mut state = after_create;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn delete_step_inverse_recreates_step_with_its_blocks_at_original_index() {
    let mut step1 = sample_step("s1");
    step1.blocks.push(sample_block("b1"));
    let base = base_snapshot_with_steps(vec![step1, sample_step("s2")]);
    let delete = FormMutation::DeleteStep(delete_step::mutation::DeleteStep { id: "s1".into() });
    let after_delete = protocol::apply_diff_cold(delete.diff(&base).diff(), &base).expect("valid mutation diff");
    assert!(!steps_of(&after_delete).iter().any(|step| step.id == "s1"));

    let undo = delete.inverse(&base).expect("valid retained mutation inverse fixture");
    match undo.first() {
        Some(FormMutation::CreateStep(payload)) => {
            assert_eq!(payload.index, Some(0));
            assert_eq!(payload.step.blocks.len(), 1);
        }
        other => panic!("expected CreateStep as delete-step's inverse, got {other:?}"),
    }
    let mut state = after_delete;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base), "delete-step's inverse must restore the step and its blocks");
}

#[semio_framework_async_macros::async_test]
async fn reorder_step_round_trips() {
    let base = base_snapshot();
    let mutation = FormMutation::ReorderStep(reorder_step::mutation::ReorderStep { id: "s2".into(), before_id: Some("s1".into()) });
    let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(steps_of(&after)[0].id, "s2");

    let undo = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn rename_step_and_change_description_round_trip() {
    let base = base_snapshot();
    let rename = FormMutation::RenameStep(rename_step::mutation::RenameStep { id: "s1".into(), new_title: "Renamed".into(), expected: None });
    let after_rename = protocol::apply_diff_cold(rename.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(steps_of(&after_rename)[0].title, "Renamed");
    let undo = rename.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after_rename;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));

    let change = FormMutation::ChangeStepDescription(change_step_description::mutation::ChangeStepDescription { id: "s1".into(), new_description: Some("desc".into()), expected: None });
    let after_change = protocol::apply_diff_cold(change.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(steps_of(&after_change)[0].description.as_deref(), Some("desc"));
    let undo = change.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after_change;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn create_then_delete_block_round_trips() {
    let base = base_snapshot();
    let create = FormMutation::CreateBlock(create_block::mutation::CreateBlock { step_id: "s1".into(), block: sample_block("b1"), index: None });
    let after_create = protocol::apply_diff_cold(create.diff(&base).diff(), &base).expect("valid mutation diff");
    assert!(steps_of(&after_create)[0].blocks.iter().any(|block| block.id == "b1"));

    let undo = create.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo, vec![FormMutation::DeleteBlock(delete_block::mutation::DeleteBlock { step_id: "s1".into(), id: "b1".into() })]);
    let mut state = after_create;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn delete_block_inverse_recreates_block_at_original_index() {
    let mut step1 = sample_step("s1");
    step1.blocks = vec![sample_block("b1"), sample_block("b2")];
    let base = base_snapshot_with_steps(vec![step1, sample_step("s2")]);
    let delete = FormMutation::DeleteBlock(delete_block::mutation::DeleteBlock { step_id: "s1".into(), id: "b1".into() });
    let after_delete = protocol::apply_diff_cold(delete.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(steps_of(&after_delete)[0].blocks.len(), 1);

    let undo = delete.inverse(&base).expect("valid retained mutation inverse fixture");
    match undo.first() {
        Some(FormMutation::CreateBlock(payload)) => assert_eq!(payload.index, Some(0)),
        other => panic!("expected CreateBlock as delete-block's inverse, got {other:?}"),
    }
    let mut state = after_delete;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn move_block_to_step_round_trips_across_steps() {
    let mut step1 = sample_step("s1");
    step1.blocks = vec![sample_block("b1")];
    let base = base_snapshot_with_steps(vec![step1, sample_step("s2")]);
    let mutation = FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: "s1".into(), block_id: "b1".into(), to_step_id: "s2".into(), before_id: None });
    let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("valid mutation diff");
    assert!(steps_of(&after)[0].blocks.is_empty());
    assert!(steps_of(&after)[1].blocks.iter().any(|block| block.id == "b1"));

    let undo = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn move_block_to_step_reorders_within_the_same_step() {
    let mut step1 = sample_step("s1");
    step1.blocks = vec![sample_block("b1"), sample_block("b2")];
    let base = base_snapshot_with_steps(vec![step1, sample_step("s2")]);
    let mutation = FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: "s1".into(), block_id: "b2".into(), to_step_id: "s1".into(), before_id: Some("b1".into()) });
    let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(steps_of(&after)[0].blocks.iter().map(|block| block.id.clone()).collect::<Vec<_>>(), vec!["b2".to_string(), "b1".to_string()]);

    let undo = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

#[semio_framework_async_macros::async_test]
async fn replace_block_round_trips() {
    let mut step1 = sample_step("s1");
    step1.blocks = vec![sample_block("b1")];
    let base = base_snapshot_with_steps(vec![step1, sample_step("s2")]);
    let mut replacement = sample_block("b1");
    replacement.label = "Renamed block".into();
    let mutation = FormMutation::ReplaceBlock(replace_block::mutation::ReplaceBlock { step_id: "s1".into(), block: replacement, expected: None });
    let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(steps_of(&after)[0].blocks[0].label, "Renamed block");

    let undo = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after;
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(steps_of(&state), steps_of(&base));
}

//#region 🎛️ChangeBlockField
fn number_block(id: &str) -> FormQuestion {
    FormQuestion { kind: "number".into(), min: Some(0.0), max: Some(100.0), step: Some(1.0), ..sample_block(id) }
}

fn applied(base: &FormsSnapshot, mutation: &FormMutation) -> FormsSnapshot {
    protocol::apply_diff_cold(mutation.diff(base).diff(), base).expect("valid mutation diff")
}

/// ⚖️ LAW: `change-block-field` sets exactly its field of the question in whichever step holds it (absolute: the value is
/// the edit) and its base-derived inverse restores the step; clearing an optional field drops it.
#[semio_framework_async_macros::async_test]
async fn change_block_field_sets_one_field_and_round_trips() {
    let mut step2 = sample_step("s2");
    step2.blocks = vec![number_block("b2")];
    let base = base_snapshot_with_steps(vec![sample_step("s1"), step2]);
    for change in [BlockField::Max(Some(40.0)), BlockField::Label("Area".into()), BlockField::Unit(Some("m²".into())), BlockField::Step(None), BlockField::Options(Some(vec![crate::FormQuestionOption { value: "a".into(), label: "A".into(), src: None }]))] {
        let mutation = FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b2".into(), change: change.clone(), expected: None });
        let outcome = mutation.diff(&base);
        assert!(outcome.messages().is_empty(), "{change:?}: {:?}", outcome.messages());
        let after = applied(&base, &mutation);
        let question = &steps_of(&after)[1].blocks[0];
        assert_eq!(change.read(question), change, "the question holds exactly the set value");
        let mut moved = steps_of(&base)[1].blocks[0].clone();
        change.set_on(&mut moved);
        assert_eq!(&moved, question, "nothing but the field moved");
        let mut state = after;
        for step in &mutation.inverse(&base).expect("valid retained mutation inverse fixture") {
            state = applied(&state, step);
        }
        assert_eq!(steps_of(&state), steps_of(&base), "{change:?}: the inverse restores the base question");
    }
}

/// ⚖️ LAW: an edit breaking the question's own invariants is Fatal and never applies — an inverted range, a step that is
/// not positive, a default the kind cannot answer, a repeated option value (`duplicate-id`).
#[semio_framework_async_macros::async_test]
async fn change_block_field_refuses_broken_invariants_as_fatal() {
    let mut step1 = sample_step("s1");
    step1.blocks = vec![number_block("b1")];
    let base = base_snapshot_with_steps(vec![step1]);
    let repeated = vec![crate::FormQuestionOption { value: "a".into(), label: "A".into(), src: None }, crate::FormQuestionOption { value: "a".into(), label: "B".into(), src: None }];
    for (change, code) in [
        (BlockField::Min(Some(150.0)), "mutation.invariant"),
        (BlockField::Max(Some(-1.0)), "mutation.invariant"),
        (BlockField::Step(Some(0.0)), "mutation.invariant"),
        (BlockField::Default(Some(semio_framework_value::DslValue::String("ten".into()))), "mutation.invariant"),
        (BlockField::Params(Some(semio_framework_value::DslValue::Bool(true))), "mutation.invariant"),
        (BlockField::Options(Some(repeated)), "mutation.duplicate-id"),
    ] {
        let outcome = FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b1".into(), change: change.clone(), expected: None }).diff(&base);
        assert_eq!((outcome.worst_level(), outcome.messages().first().map(|message| message.code.0.clone())), (Some(semio_framework_diagnostic::Severity::Fatal), Some(code.to_string())), "{change:?}");
        assert_fatal_never_applies(&outcome).await;
    }
}

/// ⚖️ LAW: an edit of a question no step holds is an Error-level `target-missing`, and the same value twice is a no-op.
#[semio_framework_async_macros::async_test]
async fn change_block_field_missing_target_is_error_and_a_repeat_is_a_no_op() {
    let mut step1 = sample_step("s1");
    step1.blocks = vec![number_block("b1")];
    let base = base_snapshot_with_steps(vec![step1]);
    assert_missing_target_is_error(&base, &FormMutation::ChangeBlockField(ChangeBlockField { block_id: "missing".into(), change: BlockField::Min(Some(1.0)), expected: None })).await;
    let repeat = FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b1".into(), change: BlockField::Min(Some(0.0)), expected: None }).diff(&base);
    assert_eq!(repeat.messages().first().map(|message| (message.code.0.as_str(), message.level)), Some(("mutation.no-op", semio_framework_diagnostic::Severity::Warning)));
}

/// 🧮️ `BlockField::changes` names every field two versions of a question differ in, in declaration order.
#[test]
fn block_field_changes_name_every_differing_field_in_order() {
    let before = number_block("b1");
    let after = FormQuestion { label: "Area".into(), max: Some(50.0), unit: Some("m²".into()), step: None, ..before.clone() };
    assert_eq!(BlockField::changes(&before, &after), vec![BlockField::Label("Area".into()), BlockField::Unit(Some("m²".into())), BlockField::Max(Some(50.0)), BlockField::Step(None)]);
    assert!(BlockField::changes(&before, &before).is_empty());
}

/// 🏷️ A `change-block-field` row is labelled from its field in every locale.
#[test]
fn change_block_field_is_labelled_from_its_field() {
    let mutation = FormMutation::ChangeBlockField(ChangeBlockField { block_id: "q-area".into(), change: BlockField::Min(Some(1.0)), expected: None });
    let label = <FormMutation as SemanticMutation<FormsSnapshot>>::label(&mutation);
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Change minimum of question \"q-area\"");
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "Minimum der Frage \"q-area\" ändern");
    assert_eq!(<FormMutation as SemanticMutation<FormsSnapshot>>::target(&mutation), vec!["q-area".to_string()]);
}
//#endregion 🎛️ChangeBlockField

#[semio_framework_async_macros::async_test]
async fn change_form_title_round_trips_including_clearing() {
    let base = base_snapshot();
    let mutation = FormMutation::ChangeFormTitle(change_form_title::mutation::ChangeFormTitle { new_title: Some("Renamed".into()), expected: None });
    let after = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("valid mutation diff");
    assert_eq!(after.title.as_deref(), Some("Renamed"));

    let undo = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    let mut state = after.clone();
    for step in &undo {
        state = protocol::apply_diff_cold(step.diff(&after).diff(), &state).expect("valid mutation diff");
    }
    assert_eq!(state, base);

    let clear = FormMutation::ChangeFormTitle(change_form_title::mutation::ChangeFormTitle { new_title: None, expected: None });
    assert_eq!(protocol::apply_diff_cold(clear.diff(&base).diff(), &base).expect("valid mutation diff").title, None);
}

#[semio_framework_async_macros::async_test]
async fn semantic_kinds_cover_every_variant() {
    assert_eq!(FormMutation::kinds().len(), 15);
    let mutation = FormMutation::RenameStep(rename_step::mutation::RenameStep { id: "s1".into(), new_title: "x".into(), expected: None });
    assert_eq!(mutation.semantics().kind, "rename-step");
    assert_eq!(mutation.semantics().record, "RenamedStep");
}

#[semio_framework_async_macros::async_test]
async fn apply_form_edit_mutation_and_inverse_form_mutation_delegate_to_the_derive() {
    let base = base_snapshot();
    let mutation = FormMutation::ChangeFormTitle(change_form_title::mutation::ChangeFormTitle { new_title: Some("Delegated".into()), expected: None });
    assert_eq!(apply_form_edit_mutation(&base, &mutation).expect("valid mutation diff").title.as_deref(), Some("Delegated"));
    assert_eq!(inverse_form_mutation(&base, &mutation).expect("valid retained mutation inverse fixture"), mutation.inverse(&base).expect("valid retained mutation inverse fixture"));
}

//#region 🔖️OutcomeLaws
// 26/08/16 MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS — one law test per verb
// family present in this facet (`assert_missing_target_is_error`/`assert_fatal_never_applies`,
// landed in `📡️spr/🧪️tests/⚖️protocol-laws`). `assert_outcome_policy_matrix` is NOT landed under that name
// (only the generic closure-based `assert_policy_matrix` exists) — see this ticket's report.
#[semio_framework_async_macros::async_test]
async fn delete_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::DeleteStep(delete_step::mutation::DeleteStep { id: "missing".into() })).await;
    assert_missing_target_is_error(&base, &FormMutation::DeleteBlock(delete_block::mutation::DeleteBlock { step_id: "missing".into(), id: "b1".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::RenameStep(rename_step::mutation::RenameStep { id: "missing".into(), new_title: "x".into(), expected: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::ReorderStep(reorder_step::mutation::ReorderStep { id: "missing".into(), before_id: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn change_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::ChangeStepDescription(change_step_description::mutation::ChangeStepDescription { id: "missing".into(), new_description: None, expected: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn move_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: "missing".into(), block_id: "b1".into(), to_step_id: "s2".into(), before_id: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn replace_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::ReplaceBlock(replace_block::mutation::ReplaceBlock { step_id: "missing".into(), block: sample_block("b1"), expected: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn create_family_fatal_never_applies() {
    let base = base_snapshot();
    let outcome = FormMutation::CreateStep(create_step::mutation::CreateStep { step: sample_step("s1"), index: None }).diff(&base);
    assert_eq!(outcome.worst_level(), Some(semio_framework_diagnostic::Severity::Fatal));
    assert_fatal_never_applies(&outcome).await;
}

#[semio_framework_async_macros::async_test]
async fn create_family_missing_target_is_error() {
    let base = base_snapshot();
    assert_missing_target_is_error(&base, &FormMutation::CreateBlock(create_block::mutation::CreateBlock { step_id: "missing".into(), block: sample_block("b1"), index: None })).await;
}
//#endregion 🔖️OutcomeLaws

//#region 🧾️WireWitnesses
/// 🧾️ The committed payload-only wire witness of `create-block` (its only quintet is a refusal) decodes through `FormMutation`'s
/// `FromValue` and re-encodes to exactly the committed JSON.
#[test]
fn committed_wire_witnesses_are_the_canonical_wire() {
    semio_os_store_test_support::assert_wire_witness::<FormMutation>(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/➕create-block/🧾️wire-witness/🦠️mutation/🔣️.json"));
    semio_os_store_test_support::assert_wire_witness::<FormMutation>(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-block-field/🧾️wire-witness/🦠️mutation/🔣️.json"));
}
//#endregion 🧾️WireWitnesses

//#region 🧪️MiddleRowLaws
fn middle_row_base() -> FormsSnapshot {
    let mut s2 = sample_step("s2");
    s2.blocks = vec![sample_block("b1"), sample_block("b2"), sample_block("b3")];
    let mut base = base_snapshot_with_steps(vec![sample_step("s1"), s2, sample_step("s3"), sample_step("s4")]);
    let response = |id: &str| crate::schema::response::FormsResponse { id: id.into(), submitted_at: 1, definition_version: "1".into(), answers: Vec::new() };
    base.responses = vec![response("r1"), response("r2"), response("r3")];
    base.results = crate::forms_results_child(&base.responses);
    base
}

/// ⚖️ Every ordered-collection kind deletes, inserts or moves a MIDDLE row: the inverse restores the exact original index and
/// the inverse diffs sum to the negative of the forward diff.
#[semio_framework_async_macros::async_test]
async fn middle_row_edits_restore_their_original_index() {
    let base = middle_row_base();
    let mutations = vec![
        FormMutation::DeleteStep(delete_step::mutation::DeleteStep { id: "s2".into() }),
        FormMutation::CreateStep(create_step::mutation::CreateStep { step: sample_step("s9"), index: Some(2) }),
        FormMutation::ReorderStep(reorder_step::mutation::ReorderStep { id: "s2".into(), before_id: None }),
        FormMutation::DeleteBlock(delete_block::mutation::DeleteBlock { step_id: "s2".into(), id: "b2".into() }),
        FormMutation::CreateBlock(create_block::mutation::CreateBlock { step_id: "s2".into(), block: sample_block("b9"), index: Some(1) }),
        FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: "s2".into(), block_id: "b2".into(), to_step_id: "s2".into(), before_id: None }),
        FormMutation::MoveBlockToStep(move_block_to_step::mutation::MoveBlockToStep { step_id: "s2".into(), block_id: "b2".into(), to_step_id: "s3".into(), before_id: None }),
        FormMutation::ReplaceBlock(replace_block::mutation::ReplaceBlock { step_id: "s2".into(), block: FormQuestion { kind: "number".into(), label: "Changed".into(), ..sample_block("b2") }, expected: None }),
        FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b2".into(), change: BlockField::Label("Renamed".into()), expected: None }),
        FormMutation::DiscardResponse(crate::schema::mutations::discard_response::mutation::DiscardResponse { id: "r2".into() }),
        FormMutation::CommitResponse(crate::schema::mutations::commit_response::mutation::CommitResponse { response: crate::schema::response::FormsResponse { id: "r9".into(), submitted_at: 2, definition_version: "1".into(), answers: Vec::new() }, index: Some(1), restore: None }),
    ];
    for mutation in mutations {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}
//#endregion 🧪️MiddleRowLaws

//#region 🔧️FormFields
/// ⚖️ The page-condition and form-setting events against the shared, independently patched definitions.
#[semio_framework_async_macros::async_test]
async fn form_field_events_match_the_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔧form-fields/🔣️.json")).unwrap();
    let definition = |value: &serde_json::Value| -> crate::schema::definition::FormsDefinition { semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap() };
    let initial = definition(&fixture["definition"]);
    let mut base = crate::forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), None, &initial.steps);
    base.definition = initial;
    for case in fixture["cases"].as_array().unwrap() {
        let parse = |value: &serde_json::Value| -> FormMutation { semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap() };
        let mutation = parse(&case["mutation"]);
        if case["outcome"] == "mutation.target-mismatch" {
            let outcome = <FormMutation as ColdMutation<FormsSnapshot>>::diff(&mutation, &base);
            assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.target-mismatch"), "{}", case["name"]);
            continue;
        }
        let undo = mutation.inverse(&base).expect("inverse");
        let expected = if definition(&case["after"]) == base.definition { Vec::new() } else { vec![parse(&case["inverse"])] };
        assert_eq!(undo, expected, "{}", case["name"]);
        let after = apply_form_edit_mutation(&base, &mutation).expect("applies");
        assert_eq!(after.definition, definition(&case["after"]), "{}", case["name"]);
    }
}
//#endregion 🔧️FormFields

//#region 🔧️CollectionEdits
/// ⚖️ Every `forms-1-mutate` kind reaches the document fast-json-patch derives from the same vectors, and its inverse returns.
#[semio_framework_async_macros::async_test]
async fn collection_edits_match_the_third_party_patched_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔧collection-edits/🔣️.json")).unwrap();
    let document = |value: &serde_json::Value| -> (Option<String>, crate::schema::definition::FormsDefinition) {
        let mut members = value.clone();
        let title = members.as_object_mut().unwrap().remove("title").map(|title| title.as_str().unwrap().to_string());
        (title, semio_framework_pack_json::from_json_str(&members.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap())
    };
    let (title, initial) = document(&fixture["before"]);
    let mut base = crate::forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), title, &initial.steps);
    base.definition = initial;
    for case in fixture["cases"].as_array().unwrap() {
        let mutation: FormMutation = semio_framework_pack_json::from_json_str(&case["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let after = apply_form_edit_mutation(&base, &mutation).expect("applies");
        let (title, definition) = document(&case["after"]);
        assert_eq!((&after.title, &after.definition), (&title, &definition), "{}", case["name"]);
        let restored = mutation.inverse(&base).expect("inverse").iter().fold(after, |current, step| apply_form_edit_mutation(&current, step).expect("inverse applies"));
        assert_eq!((&restored.title, &restored.definition), (&base.title, &base.definition), "{}", case["name"]);
    }
}
//#endregion 🔧️CollectionEdits
