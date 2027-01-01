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
    use semio_plugin::{ArtifactEditor, ArtifactViewer};
    use crate::editor::nest2d::Nest2dEditor;
    use crate::viewer::nest2d::Nest2dViewer;
    let viewer_demand = Nest2dViewer::document_store_owners_source_demands().expect("viewer demand");
    let editor_demand = Nest2dEditor::document_store_owners_source_demands().expect("editor demand");
    assert_eq!(viewer_demand, editor_demand);
    assert!(Nest2dViewer::build_document_store_disposer().is_some());
    assert!(Nest2dEditor::build_document_store_disposer().is_some());
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 };
    for build in [Nest2dViewer::build_document_store_owners, Nest2dEditor::build_document_store_owners] {
        let envelope = store::os_store::document_materialize::create_document_envelope(NEST_2D_DOCUMENT_SCHEMA, "nest2d", base(), None, &store::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let mut store = store::ArtifactStore::<Nest2dSnapshot, Nest2dMutation>::new::<store::os_store::ArtifactSnapshotPublication>(envelope, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into())).await.expect("store opens");
        let (owners, receipt) = build(grant).expect("owner builder exists").unwrap_or_else(|_| panic!("owners refused"));
        assert!(receipt.fits(grant));
        store.install_document_store_owners_exact(owners).unwrap_or_else(|(error, _)| panic!("owners refused: {error}"));
        let edit = Nest2dMutation::PinPlacements(PinPlacements { keys: vec![Nest2dInstanceKey { part_id: "bracket".into(), copy: 0 }] });
        store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![edit], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("edit applies");
        assert!(store.snapshot().expect("projection").placements[0].pinned);
        semio_os_store_test_support::assert_document_text_round_trip(&store).await;
        semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
        let mut turns = 0;
        while !store.close_owned_terminal_is_empty() {
            store.close_owned_step_cold(grant).expect("store closes");
            turns += 1;
            assert!(turns < 100_000, "store retirement terminates");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn staged_stock_removal_is_one_guarded_undoable_and_replayable_edit() {
    use semio_plugin::ArtifactEditor;
    use crate::editor::nest2d::Nest2dEditor;
    use crate::mutations::{change_placement::ChangePlacement, change_placements::ChangePlacements, set_stock_quantity::SetStockQuantity};
    use store::os_store::store_schema::ArtifactCommand;

    let law: serde_json::Value = serde_json::from_str(include_str!("stock-history.json")).unwrap();
    assert_eq!(law["schema"], "semio.nest2d.staged-stock-history/v1");
    let stock_id = law["stockId"].as_str().unwrap();
    let expected = law["fromQuantity"].as_u64().unwrap() as u32;
    let quantity = law["toQuantity"].as_u64().unwrap() as u32;
    let mut before = base();
    let moved = &law["moveToRemovedStock"];
    let row = before.placements.iter_mut().find(|row| row.part_id == moved["partId"].as_str().unwrap() && row.copy == moved["copy"].as_u64().unwrap() as u32).unwrap();
    row.stock_copy = quantity;
    let removed: Vec<_> = before.placements.iter().filter(|row| row.stock_id == stock_id && row.stock_copy >= quantity).cloned().collect();
    let keys: Vec<_> = removed.iter().map(|row| serde_json::json!({"partId":row.part_id,"copy":row.copy})).collect();
    assert_eq!(keys, law["removedKeys"].as_array().unwrap().clone());
    let pin = &law["removedPinned"];
    assert!(removed.iter().any(|row| row.part_id == pin["partId"].as_str().unwrap() && row.copy == pin["copy"].as_u64().unwrap() as u32 && row.pinned));
    let mut operations: Vec<Nest2dMutation> = removed.iter().map(|row| Nest2dMutation::ChangePlacements(ChangePlacements { changes: vec![ChangePlacement { expected: Some(row.clone()), replacement: None }] })).collect();
    operations.push(Nest2dMutation::SetStockQuantity(SetStockQuantity { id: stock_id.into(), expected, quantity, restore: Vec::new(), expected_pruned: Some(Vec::new()) }));
    assert_eq!(operations.len(), law["expectedForwardCount"].as_u64().unwrap() as usize);

    let envelope = store::os_store::document_materialize::create_document_envelope(NEST_2D_DOCUMENT_SCHEMA, "staged-stock-history", before.clone(), None, &store::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::<Nest2dSnapshot, Nest2dMutation>::new::<store::os_store::ArtifactSnapshotPublication>(envelope, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into())).await.expect("store opens");
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 256 };
    let (owners, receipt) = Nest2dEditor::build_document_store_owners(grant).expect("owner builder exists").unwrap_or_else(|_| panic!("owners refused"));
    assert!(receipt.fits(grant));
    store.install_document_store_owners_exact(owners).unwrap_or_else(|(error, _)| panic!("owners refused: {error}"));
    let mut conflicting = operations.clone();
    if let Nest2dMutation::ChangePlacements(page) = &mut conflicting[1] {
        page.changes[0].expected.as_mut().unwrap().pose.x += 1.0;
    } else { panic!("the second page removes a placement"); }
    assert!(store.dispatch(ArtifactCommand::Apply { mutations: conflicting, transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.is_err(), "a later page conflict refuses the batch");
    assert_eq!(store.snapshot().unwrap(), before);
    assert!(store.envelope().vcs.edits.is_empty());
    store.dispatch(ArtifactCommand::Apply { mutations: operations.clone(), transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("one batch applies");
    let after = store.snapshot().expect("projection").clone();
    assert_eq!(after.stock.iter().find(|row| row.id == stock_id).unwrap().quantity, quantity);
    assert!(after.placements.iter().all(|row| row.stock_id != stock_id || row.stock_copy < quantity));
    assert_eq!(store.envelope().vcs.edits.len(), law["expectedEditCount"].as_u64().unwrap() as usize);
    let entry = store.envelope().vcs.edits.last().unwrap();
    assert_eq!(entry.forwards.len(), operations.len());
    assert_eq!(entry.inverse.len(), operations.len());
    assert!(matches!(entry.inverse.last(), Some(Nest2dMutation::SetStockQuantity(_))));
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    assert!(store.dispatch(ArtifactCommand::Apply { mutations: operations.clone(), transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.is_err(), "stale expected rows refuse the whole batch");
    assert_eq!(store.snapshot().unwrap(), after);
    assert_eq!(store.envelope().vcs.edits.len(), 1);
    store.dispatch(ArtifactCommand::Undo, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("one undo restores quantity then authored placements");
    assert_eq!(store.snapshot().unwrap(), before);
    store.dispatch(ArtifactCommand::Redo, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("one redo replays the batch");
    assert_eq!(store.snapshot().unwrap(), after);
    let mut turns = 0;
    while !store.close_owned_terminal_is_empty() {
        store.close_owned_step_cold(grant).expect("store closes");
        turns += 1;
        assert!(turns < 100_000, "store retirement terminates");
    }
}
