use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_model::diff::Generation2dDiff;
use semio_s_artifact_procedural_2d_model::widget_id;
use semio_framework_artifact_playbook_playbook::FormGeneration;
use semio_s_artifact_procedural_2d_mutations::*;
use semio_s_artifact_procedural_2d_model::empty_generation2d_snapshot;
use protocol::{ColdMutation, Mutation, MutationDiff, SemanticMutation};
use semio_framework_artifact_flow_flow::Widget;
use semio_framework_artifact_flow_flow::{CameraJson, SynapseSpec, WidgetLayout};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead;
use semio_os_kernel::os_spr::protocol_laws::{assert_mutation_diff_absorb_law, assert_mutation_inverse_law};
use semio_s_artifact_procedural_2d_mutations::central_apply::apply_generation2d_mutation;

/// 🧊️ Every owned projection this suite materialises is CLOSED, never dropped — `fixture.layout`
/// is an `OrderedMap` root and `generation` carries its own retirement ladder.
fn retire_snapshot(snapshot: Generation2dSnapshot) {
    snapshot.retire_cold();
}

/// 🧊️ The diff twin of [`retire_snapshot`] — a raised delta owns the projections it displaces.
fn retire_diff(diff: Generation2dDiff) {
    diff.retire_cold();
}

fn round_trip(projection: &Generation2dSnapshot, mutation: &Generation2dMutation) -> Generation2dSnapshotRead {
    let mut forward = Generation2dSnapshotRead::new(projection.clone());
    apply_generation2d_mutation(&mut forward, mutation).expect("valid mutation");
    let mut restored = Generation2dSnapshotRead::new((*forward).clone());
    for back in mutation.inverse(projection).expect("valid retained mutation inverse fixture") {
        apply_generation2d_mutation(&mut restored, &back).expect("valid inverse mutation");
    }
    assert_eq!(restored, *projection, "inverse() must restore the pre-mutation document");
    forward
}

#[test]
fn delete_and_recreate_widget_round_trips() {
    let base = empty_generation2d_snapshot();
    let removed_id = widget_id(&base.host_snapshot.widgets[0]).to_string();
    let after = round_trip(&base, &delete_widget::<Generation2dMutation>(removed_id.clone()));
    assert!(!after.host_snapshot.widgets.iter().any(|w| widget_id(w) == removed_id));
}

#[test]
fn generation_lifecycle_round_trips() {
    let before = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    let generation = FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values: Default::default() };
    let after = round_trip(&before, &create_generation::<Generation2dMutation>(generation));
    assert_eq!(after.generation.generations.len(), 1);
}

//#region 🔖️MutationInverseLawTests
#[semio_framework_async_macros::async_test]
async fn create_widget_inverse_law() {
    let base = empty_generation2d_snapshot();
    let mutation = create_widget::<Generation2dMutation>(0, Widget::InputNote { id: "brand-new".into(), text: String::new() });
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn replace_widget_inverse_law() {
    let base = empty_generation2d_snapshot();
    let id = widget_id(&base.host_snapshot.widgets[1]).to_string();
    let mutation = replace_widget::<Generation2dMutation>(Widget::InputNote { id, text: "replaced".into() });
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[test]
fn replace_widget_on_unknown_id_is_a_noop_with_no_inverse() {
    let base = empty_generation2d_snapshot();
    let mutation = replace_widget::<Generation2dMutation>(Widget::InputNote { id: "does-not-exist".into(), text: String::new() });
    assert!(mutation.inverse(&base).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn delete_widget_inverse_law() {
    let base = empty_generation2d_snapshot();
    let id = widget_id(&base.host_snapshot.widgets[1]).to_string();
    let mutation = delete_widget::<Generation2dMutation>(id);
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[test]
fn delete_widget_on_unknown_id_is_rejected_with_no_inverse() {
    let base = empty_generation2d_snapshot();
    let mutation = delete_widget::<Generation2dMutation>("does-not-exist".into());
    assert!(mutation.inverse(&base).expect("valid retained mutation inverse fixture").is_empty());
    let mut projection = Generation2dSnapshotRead::new(base.clone());
    let refused = apply_generation2d_mutation(&mut projection, &mutation).expect_err("a missing delete target must be rejected");
    assert_eq!(refused.iter().map(|message| (message.code.0.as_str(), message.level)).collect::<Vec<_>>(), [("mutation.target-missing", semio_framework_diagnostic::Severity::Error)]);
    assert_eq!(*projection, base);
}

/// ⚖️ Law: a checked apply refuses with the diff's own outcome messages — code, level, target and text unchanged, every
/// code at the level the frozen vocabulary fixes — and never applies a refused diff's empty delta as a success.
#[test]
fn checked_apply_propagates_the_vocabulary_outcome_unchanged() {
    let base = empty_generation2d_snapshot();
    for mutation in [delete_widget::<Generation2dMutation>("ghost".into()), move_widget::<Generation2dMutation>("ghost".into(), WidgetLayout { x: 1.0, y: 2.0 }), move_widget::<Generation2dMutation>("slider".into(), WidgetLayout { x: f64::NAN, y: 2.0 }), disconnect_synapse::<Generation2dMutation>("ghost".into()), clear_widget_layout::<Generation2dMutation>("ghost".into())] {
        let (diff, expected) = mutation.diff(&base).into_parts();
        retire_diff(diff);
        let mut projection = Generation2dSnapshotRead::new(base.clone());
        match apply_generation2d_mutation(&mut projection, &mutation) {
            Err(refused) => {
                assert_eq!(refused, expected, "{mutation:?}");
                assert!(refused.iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)), "{refused:?}");
                assert!(refused.iter().all(|message| protocol::outcome_code_level(&message.code.0) == Some(message.level)), "{refused:?}");
                assert_eq!(*projection, base);
            }
            Ok(()) => assert!(expected.iter().all(|message| !matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)), "{mutation:?}"),
        }
    }
    retire_snapshot(base);
}

#[semio_framework_async_macros::async_test]
async fn connect_synapse_inverse_law() {
    let base = empty_generation2d_snapshot();
    let synapse = SynapseSpec { id: "brand-new-synapse".into(), from: "slider".into(), to: "add".into(), from_port: "number".into(), to_port: "b".into() };
    let mutation = connect_synapse::<Generation2dMutation>(0, synapse);
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn replace_synapse_inverse_law() {
    let base = empty_generation2d_snapshot();
    let id = base.host_snapshot.synapses[0].id.clone();
    let mutation = replace_synapse::<Generation2dMutation>(SynapseSpec { id, from: "add".into(), to: "preview".into(), from_port: "sum".into(), to_port: "changed".into() });
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn disconnect_synapse_inverse_law() {
    let base = empty_generation2d_snapshot();
    let id = base.host_snapshot.synapses[0].id.clone();
    let mutation = disconnect_synapse::<Generation2dMutation>(id);
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[test]
fn disconnect_synapse_on_unknown_id_is_a_noop_with_no_inverse() {
    let base = empty_generation2d_snapshot();
    let mutation = disconnect_synapse::<Generation2dMutation>("missing".into());
    assert!(mutation.inverse(&base).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn move_widget_inverse_law_over_prior_layout() {
    let mut base = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    let id = widget_id(&base.host_snapshot.widgets[0]).to_string();
    base.host_snapshot.layout.insert(id.clone(), WidgetLayout { x: 1.0, y: 1.0 });
    let mutation = move_widget::<Generation2dMutation>(id, WidgetLayout { x: 9.0, y: 9.0 });
    assert_mutation_inverse_law(&*base, &mutation).await;
}

#[test]
fn move_widget_creating_a_layout_entry_clears_on_undo() {
    let base = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    assert!(base.host_snapshot.layout.is_empty());
    let mutation = move_widget::<Generation2dMutation>("slider".into(), WidgetLayout { x: 2.0, y: 2.0 });
    let after = round_trip(&base, &mutation);
    assert!(after.host_snapshot.layout.contains_key("slider"));
}

#[semio_framework_async_macros::async_test]
async fn clear_widget_layout_inverse_law() {
    let mut base = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    base.host_snapshot.layout.insert("slider".into(), WidgetLayout { x: 4.0, y: 5.0 });
    let mutation = clear_widget_layout::<Generation2dMutation>("slider".into());
    assert_mutation_inverse_law(&*base, &mutation).await;
}

#[test]
fn clear_widget_layout_on_unknown_id_is_a_noop_with_no_inverse() {
    let base = empty_generation2d_snapshot();
    let mutation = clear_widget_layout::<Generation2dMutation>("missing".into());
    assert!(mutation.inverse(&base).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn update_camera_inverse_law() {
    let base = empty_generation2d_snapshot();
    let mutation = update_camera::<Generation2dMutation>(CameraJson { x: 42.0, y: -3.0, zoom: 5.0 });
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn change_schema_inverse_law() {
    let base = empty_generation2d_snapshot();
    let mutation = change_schema::<Generation2dMutation>("changed.schema".into());
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn create_generation_inverse_law() {
    let base = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    let generation = FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values: Default::default() };
    assert_mutation_inverse_law(&*base, &create_generation::<Generation2dMutation>(generation)).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_generation_inverse_law() {
    let mut base = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    base.generation.cold_builder_mut().expect("unique cold generation owner").generations.push(FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values: Default::default() });
    assert_mutation_inverse_law(&*base, &rename_generation::<Generation2dMutation>("generation-1".into(), "Renamed".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn change_generation_value_diff_absorb_law() {
    let mut base = Generation2dSnapshotRead::new(empty_generation2d_snapshot());
    base.generation.cold_builder_mut().expect("unique cold generation owner").generations.push(FormGeneration { id: "generation-1".into(), name: "Generation 1".into(), values: Default::default() });
    let d1 = change_generation_value::<Generation2dMutation>("generation-1".into(), "q1".into(), semio_framework_value::DslValue::float(1.0)).diff(&*base).into_parts().0;
    let mid = Generation2dSnapshotRead::new(protocol::apply_diff_cold(&d1, &*base).expect("valid mutation diff"));
    let d2 = change_generation_value::<Generation2dMutation>("generation-1".into(), "q1".into(), semio_framework_value::DslValue::float(2.0)).diff(&*mid).into_parts().0;
    assert_mutation_diff_absorb_law(&*base, d1, d2).await;
}
//#endregion 🔖️MutationInverseLawTests

#[test]
fn dispatch_registers_semantic_descriptors() {
    register_generation2d_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in Generation2dMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(Generation2dMutation::kinds().len(), KINDS.len());
}

//#region 🧪️KindsCatalog
/// 🏷️ [`KINDS`] must name every declared variant, in the exact order and spelling
/// `#[derive(dsl::Mutations)]` assigns, and every entry must also appear in the committed oracle
/// manifest's catalog — the framework never parses Rust, so this is the only thing that keeps the
/// declared vocabulary and the measured one from drifting apart.
#[test]
fn kinds_match_the_enum_and_the_catalog() {
    let descriptors = <Generation2dMutation as SemanticMutation<Generation2dSnapshot>>::kinds();
    assert_eq!(KINDS.len(), descriptors.len(), "KINDS must name exactly one entry per declared Generation2dMutation variant");
    for (kind, descriptor) in KINDS.iter().zip(descriptors.iter()) {
        assert_eq!(*kind, descriptor.kind, "KINDS must match #[derive(dsl::Mutations)]'s own declaration order and spelling");
    }
    let manifest = fixture_text!("../../../../🔮️oracles/🔣️.json");
    for kind in KINDS {
        assert!(manifest.contains(&format!("\"{kind}\"")), "KINDS entry {kind:?} must also appear in the committed oracle manifest's catalog");
    }
}
//#endregion 🧪️KindsCatalog
