//! 🧪️ The document mounts in an event-sourced store and an edit ladder inverts.

use crate::mutations::{inverse_nest2d_mutation, pin_placements::PinPlacements, unplace_placements::UnplacePlacements, Nest2dMutation};
use crate::schema::snapshot::*;

fn base() -> Nest2dSnapshot {
    semio_framework_pack_json::from_json_str(include_str!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📌️pin-placements/📌️pins-two-copies/📸️snapshot/⬅️before/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("document decodes")
}

#[test]
fn an_edit_ladder_applies_and_inverts() {
    let key = |part: &str, copy| Nest2dInstanceKey { part_id: part.into(), copy };
    let ladder: Vec<Nest2dMutation> = vec![Nest2dMutation::PinPlacements(PinPlacements { keys: vec![key("bracket", 0)] }), Nest2dMutation::UnplacePlacements(UnplacePlacements { keys: vec![key("bracket", 0), key("washer", 0)] })];
    let mut projection = base();
    let mut inverses = Vec::new();
    for mutation in &ladder {
        inverses.push(inverse_nest2d_mutation(&projection, mutation).expect("inverse"));
        projection = semio_os_kernel::apply_mutation(&projection, mutation).map(|(state, _)| state).expect("ladder step applies");
    }
    assert_ne!(projection, base());
    for steps in inverses.iter().rev() {
        for step in steps.iter().rev() {
            projection = semio_os_kernel::apply_mutation(&projection, step).map(|(state, _)| state).expect("inverse step applies");
        }
    }
    assert_eq!(projection, base());
}

#[semio_framework_async_macros::async_test]
async fn a_mounted_store_replays_edits_through_both_envelopes() {
    let envelope = store::os_store::document_materialize::create_document_envelope(NEST_2D_DOCUMENT_SCHEMA, "nest2d", base(), None, &store::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::<Nest2dSnapshot, Nest2dMutation>::new::<store::os_store::ArtifactSnapshotPublication>(envelope, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into())).await.expect("store opens");
    store.install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<Nest2dSnapshot, Nest2dMutation>().expect("funded owners")).unwrap_or_else(|(error, _)| panic!("owners refused: {error}"));
    let edit = Nest2dMutation::PinPlacements(PinPlacements { keys: vec![Nest2dInstanceKey { part_id: "bracket".into(), copy: 0 }] });
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![edit], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("edit applies");
    assert!(store.snapshot().expect("projection").placements[0].pinned);
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    let mut turns = 0;
    while !store.close_owned_terminal_is_empty() {
        store.close_owned_step_cold(semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 }).expect("store closes");
        turns += 1;
        assert!(turns < 100_000, "store retirement terminates");
    }
}
