//! 🧲️ Laws of the lowpoly gumball tool: one gumball gesture is ONE `ToolTransaction` of relative selection leaves —
//! one edit, one history row stamped with its `TransactionRef`, labelled from the leaf; a gesture that moves nothing
//! leaves zero trace; two gestures are two transactions; and a gesture edited in history replays its downstream exactly
//! like a fresh fold of the edited log.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use semio_s_artifact_lowpoly_lowpoly_commands::transform::*;
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::lowpoly_tool_emit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::try_build_doc;
use semio_s_artifact_lowpoly_lowpoly_mut_geometry::{move_selection::MoveSelection, rotate_selection::RotateSelection, scale_selection::ScaleSelection};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_framework_3d::mesh::VertexId;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use crate::context::{act, app, committed_edits, dispatch};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DOCUMENT_SCHEMA;
use semio_plugin::PluginApp;

/// 🧾️ The applied document rows of the session history, newest last.
async fn edit_rows(app: &mut crate::context::LowpolyApp) -> Vec<semio_framework::kernel::HistoryEntry> {
    app.0.history_snapshot().await.expect("history snapshot").upserts.into_iter().filter(|entry| entry.kind == "mutation" && entry.applied).collect()
}

/// 🧲️ One gumball translate is one edit and one history row stamped with the gumball's transaction, labelled from its
/// `move-selection` leaf in English and German; one undo reverts it.
#[semio_framework_async_macros::async_test]
async fn one_gumball_translate_is_one_edit_one_row_and_one_transaction() {
    let mut a = app().await;
    let before = a.snapshot().expect("projection").objects[0].clone();
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, LowpolyCommand::TranslateSelection(translate_selection::TranslateSelection { dx: 0.5, dy: 0.0, dz: 0.0, mode: None, ids: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before + 1, "one gesture is one document edit");
    let moved = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!(moved.mesh, before.mesh, "an object move never bakes vertices");
    assert_eq!(moved.transform.position[0], before.transform.position[0] + 0.5, "the object transform moved");
    let rows = edit_rows(&mut a).await;
    let row = rows.last().expect("the gesture's row");
    let transaction = row.transaction.as_ref().expect("the row is keyed by its tool transaction");
    assert!(transaction.id.starts_with("tx-") && transaction.tool == "s.lowpoly.lowpoly@1/*#editor#translateSelection", "the gumball tool authored it: {transaction:?}");
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string(), "Move object");
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De).to_string(), "Objekt verschieben");
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(a.snapshot().expect("projection").objects[0].transform, before.transform, "one undo reverts the whole gesture");
}

/// ⏸️ A gesture that moves nothing leaves zero trace; two gestures are two transactions.
#[semio_framework_async_macros::async_test]
async fn a_still_gesture_leaves_zero_trace_and_two_gestures_are_two_transactions() {
    let mut a = app().await;
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, LowpolyCommand::ScaleSelection(scale_selection::ScaleSelection { sx: 1.0, sy: 1.0, sz: 1.0, scale_frame: None, mode: None, ids: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before, "unit factors commit nothing");
    dispatch(&mut a, LowpolyCommand::RotateSelection(rotate_selection::RotateSelection { ax: 0.0, ay: 1.0, az: 0.0, angle: 0.5, mode: None, ids: None })).await;
    dispatch(&mut a, LowpolyCommand::ScaleSelection(scale_selection::ScaleSelection { sx: 2.0, sy: 1.0, sz: 1.0, scale_frame: None, mode: None, ids: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before + 2, "two gestures are two edits");
    let rows = edit_rows(&mut a).await;
    let ids: Vec<String> = rows.iter().rev().take(2).map(|row| row.transaction.as_ref().expect("stamped").id.clone()).collect();
    assert_ne!(ids[0], ids[1], "two gestures are two transactions");
}

/// ⏪️ A gumball move edited in history replays its downstream: the preview base is the state right before the move,
/// and the Report replay re-applies the downstream relative scale and vertex move onto the edited move — exactly the
/// fresh fold of the edited log; overwrite commits it.
#[semio_framework_async_macros::async_test]
async fn a_gumball_move_edited_in_history_replays_its_downstream() {
    use protocol::OpBinary;
    let base = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let object_id = base.objects[0].id.clone();
    let mut store = semio_os_store_test_support::plain_test_store(store::os_store::document_materialize::create_document_envelope::<LowpolySnapshot, LowpolyMutation>(LOWPOLY_DOCUMENT_SCHEMA, "gumball-time-travel", base.clone(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    let moved = |offset: [f32; 3]| LowpolyMutation::MoveSelection(MoveSelection { topology: None, object_id: object_id.clone(), vertex_ids: Vec::new(), offset });
    let log = [moved([1.0, 0.0, 0.0]), LowpolyMutation::ScaleSelection(ScaleSelection { topology: None, object_id: object_id.clone(), vertex_ids: Vec::new(), pivot: [0.0; 3], factor: [2.0, 1.0, 1.0], frame: [0.0, 0.0, 0.0, 1.0] }), LowpolyMutation::MoveSelection(MoveSelection { topology: None, object_id: object_id.clone(), vertex_ids: vec![0], offset: [0.0, 0.5, 0.0] })];
    for mutation in &log {
        store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![mutation.clone()], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("the edit applies");
    }
    let ids: Vec<protocol::MutationId> = store.mutation_ops().expect("applied operations").into_iter().map(|operation| operation.mutation_id).collect();
    let edited = moved([0.0, 0.0, -2.0]);
    let drafts: protocol::HistoryInputDrafts = [(ids[0].clone(), protocol::InputReplacement::Input { schema: LOWPOLY_DOCUMENT_SCHEMA.into(), payload: edited.encode_op().expect("the edited leaf encodes") })].into_iter().collect();
    let preview = store.state_before(&ids[0], &drafts).expect("the preview base folds").as_ref().clone();
    assert_eq!(preview, base, "the preview base is the state right before the edited move");
    let mut replay = store.begin_report_replay(&drafts, Some(&ids[0])).expect("the replay begins at the edited move");
    assert!(matches!(replay.step(store.replay_edits(), &mut || false).expect("the replay steps"), store::os_store::replay::ReplayStep::Finished(_)));
    let result = replay.finish().expect("a finished replay yields its result");
    assert!(!store.replay_report(&result).expect("report").blocks_finalize(), "a re-offset move never blocks finalizing");
    let fresh = [edited, log[1].clone(), log[2].clone()].iter().fold(base.clone(), |state, mutation| protocol::apply_mutation(&state, mutation).expect("the edited log folds").0);
    assert_ne!(fresh, protocol::apply_mutation(&base, &log[0]).map(|(state, _)| state).expect("the original move applies"), "the edit changes the outcome");
    assert_eq!(result.state().expect("the replay reached a state").as_ref(), &fresh, "the replay equals the fresh fold of the edited log");
    store.commit_finished_replay(result, store::HistoryFinalization::Overwrite, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("overwrite commits");
    assert_eq!(store.snapshot_ref(), &fresh, "the overwritten history folds to the edited state");
    semio_os_store_test_support::close_plain_test_store(&mut store);
}

/// ⏪️ One `historyEdit*` verb from the Model window; a refused verb fails the law.
async fn history_edit(app: &mut crate::context::LowpolyApp, verb: &str, args: serde_json::Value) {
    let args = semio_framework_value::DslValue::from(&args);
    let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, verb, Some(args), &crate::context::action_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{verb}: {fault:?}"));
    assert!(result.output.get("rejected").is_none(), "{verb} was refused: {:?}", result.output);
}

/// ⏳️ Drives the history edit's replay until `done` holds for its stage (absent = time travel closed).
async fn pump(app: &mut crate::context::LowpolyApp, done: impl Fn(Option<semio_framework::kernel::HistoryTimeTravelStage>) -> bool) {
    for _ in 0..10_000 {
        let stage = app.0.history_snapshot().await.expect("history").time_travel.map(|status| status.stage);
        if done(stage) {
            return;
        }
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("a driver turn");
        while app.0.take_typed_operation_ui_progress().is_some() {}
    }
    panic!("the history edit never settled");
}

/// 🖱️ LAW (gap N3): "Use selection" on a gumball move's `vertexIds` drafts the mesh-domain vertex selection as the integer
/// vertex ids the leaf names — `selection_reference_id` strips the composite `lowpoly-document.<object>.vertex.<n>` row —
/// and the overwrite replays the move onto exactly those vertices, equal to a fresh fold of the edited log.
#[semio_framework_async_macros::async_test]
async fn use_selection_retargets_a_vertex_move_onto_the_selected_vertices() {
    use crate::context::select;
    use semio_s_artifact_lowpoly_lowpoly_view::document_target_row_id;
    let mut a = app().await;
    let base = a.snapshot().expect("projection").clone();
    let object_id = base.objects[0].id.clone();
    let vertex = |id: u32| ("vertex", document_target_row_id(&object_id, "vertex", id));
    let first = vertex(0);
    select(&mut a, &[(first.0, first.1.as_str())]).await;
    dispatch(&mut a, LowpolyCommand::TranslateSelection(translate_selection::TranslateSelection { dx: 0.5, dy: 0.0, dz: 0.0, mode: None, ids: None })).await;
    let row = edit_rows(&mut a).await.pop().expect("the move's row");
    let mutation_id = row.mutations[0].mutation_id.clone();
    let (two, three) = (vertex(2), vertex(3));
    select(&mut a, &[(two.0, two.1.as_str()), (three.0, three.1.as_str())]).await;
    history_edit(&mut a, "historyEditBegin", serde_json::json!({ "mutationId": mutation_id })).await;
    history_edit(&mut a, "historyEditUseSelection", serde_json::json!({ "path": "/vertexIds" })).await;
    history_edit(&mut a, "historyEditAccept", serde_json::json!({})).await;
    pump(&mut a, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    history_edit(&mut a, "historyEditFinalize", serde_json::json!({})).await;
    history_edit(&mut a, "historyEditCommit", serde_json::json!({ "choice": "overwrite" })).await;
    pump(&mut a, |stage| stage.is_none()).await;
    let retargeted = LowpolyMutation::MoveSelection(MoveSelection { topology: None, object_id: object_id.clone(), vertex_ids: vec![2, 3], offset: [0.5, 0.0, 0.0] });
    let fresh = protocol::apply_mutation(&base, &retargeted).expect("the retargeted move folds").0;
    assert_eq!(a.snapshot().expect("edited head"), fresh, "the move now carries the selected vertices");
}

/// 🧲️ LAW: the mesh-domain row → reference-id map — an object row names the object for an `object` reference, a component
/// row names its number for a reference of the same granularity, every other pairing names nothing.
#[test]
fn mesh_rows_name_the_references_of_their_granularity() {
    use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyPlayApp;
    use semio_plugin::ArtifactEditor;
    let snapshot: <LowpolyPlayApp as ArtifactEditor>::Snapshot = Default::default();
    let kinds = |kind: &str| vec![kind.to_string()];
    let row = |object: &str, granularity: &str, id: u32| semio_s_artifact_lowpoly_lowpoly_view::document_target_row_id(object, granularity, id);
    let pick = |kinds: &[String], row: &str| LowpolyPlayApp::selection_reference_id(&snapshot, kinds, row, "/id", &semio_framework_value::DslValue::Null).map(|value| value.0);
    assert_eq!(pick(&kinds("vertex"), &row("obj-1", "vertex", 12)), Some("12".to_string()));
    assert_eq!(pick(&kinds("face"), &row("obj-1", "face", 3)), Some("3".to_string()));
    assert_eq!(pick(&kinds("vertex"), &row("obj-1", "face", 3)), None, "a face row names no vertex");
    assert_eq!(pick(&kinds("object"), "lowpoly-document.obj-1"), Some("obj-1".to_string()));
    assert_eq!(pick(&kinds("vertex"), "lowpoly-document.obj-1"), None, "an object row names no vertex");
    assert_eq!(pick(&kinds("object"), "obj-1"), None, "a row outside the mesh domain names nothing");
}

/// 🔒️ A locked object never moves with the gumball; the rest of the selection does.
#[test]
fn the_gumball_leaves_out_locked_objects_and_refuses_a_wholly_locked_selection() {
    let mut snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let free = snapshot.objects[0].id.clone();
    let mut twin = snapshot.objects[0].clone();
    twin.id = "locked-twin".into();
    if let Some(state) = &twin.mesh_state {
        twin.mesh = Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&twin.id, state));
    }
    snapshot.objects.push(twin);
    let config = LowpolyConfig { active_object_id: free.clone(), utility_params_json: serde_json::json!({ "lockedObjects": ["locked-twin"] }).to_string(), ..LowpolyConfig::default() };
    let moved = |selected: &[&str]| {
        let mut ctx = LowpolyScratch::default();
        ctx.set_selected_object_ids(selected.iter().map(|id| id.to_string()).collect());
        lowpoly_gumball_leaves(&snapshot, &config, &ctx, LowpolyGumballMotion::Translate([1.0, 0.0, 0.0]))
    };
    let leaves = moved(&[free.as_str(), "locked-twin"]).expect("the free object moves");
    assert_eq!(leaves.len(), 1);
    assert!(!format!("{leaves:?}").contains("locked-twin"));
    assert!(moved(&["locked-twin"]).is_err());
}

/// 🎯️ Component gestures target only the vertices named by the selected topology.
#[test]
fn gumball_component_leaves_name_only_selected_vertices() {
    use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection;
    use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyTransient;
    let snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let config = LowpolyConfig::default();
    let object = snapshot.objects[0].id.clone();
    for mode in ["vertex", "edge", "face"] {
        let selection = LowpolySelection { mode: mode.into(), ids: vec![0], ..Default::default() };
        let mut ctx = LowpolyScratch::from_transient(&LowpolyTransient::default(), selection);
        ctx.set_selection_object_id(Some(object.clone()));
        let doc = try_build_doc(&snapshot, &config, &ctx).expect("document");
        let expected: Vec<u32> = doc.selection_vertex_ids().expect("selected vertices").into_iter().map(|vertex| vertex.0).collect();
        assert!(!expected.is_empty());
        assert!(expected.len() < doc.mesh_at(0).expect("mesh").vertex_count());
        for motion in [LowpolyGumballMotion::Translate([1.0, 0.0, 0.0]), LowpolyGumballMotion::Rotate { axis: [0.0, 0.0, 1.0], angle: 0.5 }, LowpolyGumballMotion::Scale { factor: [2.0, 1.0, 1.0], frame: None }] {
            let leaves = lowpoly_gumball_leaves(&snapshot, &config, &ctx, motion).expect("component leaves");
            let ids = match &leaves[..] {
                [LowpolyMutation::MoveSelection(value)] => &value.vertex_ids,
                [LowpolyMutation::RotateSelection(value)] => &value.vertex_ids,
                [LowpolyMutation::ScaleSelection(value)] => &value.vertex_ids,
                _ => panic!("component gesture produced object leaves"),
            };
            assert_eq!(ids, &expected);
        }
    }
}

#[test]
fn grouped_component_gesture_retains_distinct_owners_and_one_world_pivot() {
    use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection;
    use semio_s_artifact_lowpoly_lowpoly_view::{document_target_row_id, editor::lowpoly::session::LowpolyTransient};
    let mut snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let first = snapshot.objects[0].id.clone();
    let mut second = snapshot.objects[0].clone();
    second.id = "second".into();
    second.transform.position = [4.0, -2.0, 1.0];
    second.transform.scale = [-2.0, 1.0, 0.5];
    if let Some(state) = &second.mesh_state { second.mesh = Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&second.id, state)); }
    snapshot.objects.push(second);
    let config = LowpolyConfig::default();
    let keys = vec![document_target_row_id(&first, "vertex", 0), document_target_row_id("second", "vertex", 1)];
    let selection = LowpolySelection { mode: "vertex".into(), ids: vec![1], keys, ..Default::default() };
    let mut ctx = LowpolyScratch::from_transient(&LowpolyTransient::default(), selection);
    ctx.set_selection_object_id(Some("second".into()));
    let doc = try_build_doc(&snapshot, &config, &ctx).unwrap();
    let sources = snapshot.objects.iter().map(|object| (object.id.clone(), LowpolyComponentSource { mesh_revision: object.mesh.as_ref().unwrap().child_id.clone(), topology: semio_s_artifact_lowpoly_lowpoly_model::snapshot::mesh_topology_id(object.mesh_state.as_ref().unwrap()) })).collect();
    let group = lowpoly_component_group(&snapshot, &config, &doc, &sources, [0.0, 0.0, 0.0, 1.0]).unwrap();
    assert_eq!(group.targets.len(), 2);
    assert_eq!(group.targets[0].object_id, first);
    assert_eq!(group.targets[0].vertex_ids, vec![0]);
    assert_eq!(group.targets[1].object_id, "second");
    assert_eq!(group.targets[1].vertex_ids, vec![1]);
    let points: Vec<[f32; 3]> = group.targets.iter().map(|target| {
        let index = doc.object_index(&target.object_id).unwrap();
        let object = &snapshot.objects[index];
        let placement = object.transform.mesh_placement();
        placement.apply(doc.mesh_at(index).unwrap().vertex_position(VertexId(target.vertex_ids[0])).unwrap().0)
    }).collect();
    for axis in 0..3 { assert!((group.world_pivot[axis] - (points[0][axis] + points[1][axis]) * 0.5).abs() < 1e-5); }
    for motion in [LowpolyGumballMotion::Translate([0.5, -1.0, 2.0]), LowpolyGumballMotion::Rotate { axis: [0.0, 0.0, 1.0], angle: std::f32::consts::FRAC_PI_2 }, LowpolyGumballMotion::Scale { factor: [2.0, 0.5, 1.0], frame: None }] {
        let leaves = lowpoly_grouped_component_leaves(&snapshot, &group, motion).unwrap();
        assert_eq!(leaves.len(), 2);
        let mut after = snapshot.clone();
        let mut inverse = Vec::new();
        for leaf in &leaves {
            inverse.push(<LowpolyMutation as protocol::ColdMutation<LowpolySnapshot>>::inverse(leaf, &after).unwrap());
            after = protocol::apply_mutation(&after, leaf).unwrap().0;
        }
        let result = try_build_doc(&after, &config, &ctx).unwrap();
        for (index, target) in group.targets.iter().enumerate() {
            let object_index = result.object_index(&target.object_id).unwrap();
            let object = &after.objects[object_index];
            let placement = object.transform.mesh_placement();
            let point = placement.apply(result.mesh_at(object_index).unwrap().vertex_position(VertexId(target.vertex_ids[0])).unwrap().0);
            let relative = [points[index][0] - group.world_pivot[0], points[index][1] - group.world_pivot[1], points[index][2] - group.world_pivot[2]];
            let expected = match motion {
                LowpolyGumballMotion::Translate(delta) => std::array::from_fn(|axis| points[index][axis] + delta[axis]),
                LowpolyGumballMotion::Rotate { .. } => [group.world_pivot[0] - relative[1], group.world_pivot[1] + relative[0], points[index][2]],
                LowpolyGumballMotion::Scale { factor, .. } => std::array::from_fn(|axis| group.world_pivot[axis] + relative[axis] * factor[axis]),
            };
            for axis in 0..3 { assert!((point[axis] - expected[axis]).abs() < 1e-4); }
            let untouched = if target.vertex_ids[0] == 0 { 1 } else { 0 };
            assert_eq!(result.mesh_at(object_index).unwrap().vertex_position(VertexId(untouched)).unwrap().0, doc.mesh_at(object_index).unwrap().vertex_position(VertexId(untouched)).unwrap().0);
        }
        for steps in inverse.into_iter().rev() { for step in steps { after = protocol::apply_mutation(&after, &step).unwrap().0; } }
        for (before, restored) in snapshot.objects.iter().zip(&after.objects) { assert_eq!(before.mesh_state, restored.mesh_state); }
    }
}

#[test]
fn explicit_gumball_capture_does_not_follow_later_selection() {
    use semio_s_artifact_lowpoly_lowpoly_view::document_target_row_id;
    let mut snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let first = snapshot.objects[0].id.clone();
    let mut second = snapshot.objects[0].clone();
    second.id = "second".into();
    snapshot.objects.push(second);
    let captured = vec![document_target_row_id(&first, "vertex", 0), document_target_row_id("second", "vertex", 1)];
    let selection = lowpoly_capture_gumball_selection(&snapshot, Some("vertex"), Some(&captured)).unwrap().unwrap();
    assert_eq!(selection.selection.keys, captured);
    assert_eq!(selection.object_id.as_deref(), Some("second"));
    assert_eq!(selection.selection.ids, vec![1]);
    assert!(lowpoly_capture_gumball_selection(&snapshot, Some("face"), Some(&captured)).is_err());
    assert!(lowpoly_capture_gumball_selection(&snapshot, Some("vertex"), Some(&[])).is_err());
    assert!(lowpoly_capture_gumball_selection(&snapshot, Some("mesh"), Some(&[])).unwrap().is_none());
    assert!(lowpoly_capture_gumball_selection(&snapshot, None, Some(&captured)).is_err());
    assert!(lowpoly_capture_gumball_selection(&snapshot, None, None).unwrap().is_none());
}

/// 🧯️ A stale mesh on another object cannot prevent an otherwise valid component gesture.
#[test]
fn gumball_component_only_opens_the_selected_mesh() {
    use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection;
    use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyTransient;

    let mut snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let id = snapshot.objects[0].id.clone();
    let config = LowpolyConfig::default();
    let selection = LowpolySelection { mode: "vertex".into(), ids: vec![0], ..Default::default() };
    let mut ctx = LowpolyScratch::from_transient(&LowpolyTransient::default(), selection);
    ctx.set_selection_object_id(Some(id.clone()));
    let motion = LowpolyGumballMotion::Translate([0.5, -1.0, 2.0]);
    let expected = lowpoly_gumball_leaves(&snapshot, &config, &ctx, motion).unwrap();
    let mut unavailable = snapshot.objects[0].clone();
    unavailable.id = "unavailable".into();
    unavailable.mesh = None;
    unavailable.mesh_state = None;
    snapshot.objects.push(unavailable);
    assert_eq!(lowpoly_gumball_leaves(&snapshot, &config, &ctx, motion).unwrap(), expected);
    ctx.set_selection_object_id(Some("unavailable".into()));
    assert!(lowpoly_gumball_leaves(&snapshot, &config, &ctx, motion).is_err());
}
