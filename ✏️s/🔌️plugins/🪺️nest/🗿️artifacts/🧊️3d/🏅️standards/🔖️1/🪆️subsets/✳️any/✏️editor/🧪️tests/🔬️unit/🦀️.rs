//! 🧪️ The command bridge, the pure reducer and the manifest.

use semio_os_kernel as protocol;
use semio_s_artifact_nest_3d::editor::nest3d::*;
use semio_s_artifact_nest_3d::{examples, problem, scene, schema, Nest3dMutation, Nest3dSnapshot};
use semio_s_artifact_nest_3d::scene::bodies;
use semio_s_artifact_nest_3d::schema::mutations::{change_container::ChangeContainer, change_part::ChangePart, create_container::CreateContainer};
use semio_s_artifact_nest_3d::schema::snapshot::{Container3d, ContainerShape3d, LoadingSide, Objective3d, Part3d, Rules3d, Shape3d};
use config::{ChangeView, Nest3dConfig, Nest3dConfigMutation};
use panels::artifact::DOMAIN;
use presence::Nest3dPresenceMutation;
use semio_plugin::Fault;
use semio_ui_locale::Locale;
use transient::{Nest3dTransient, Nest3dTransientMutation, SetGesture, SetWaitingPage};
use semio_framework_value::DslValue;
use semio_plugin::ArtifactEditor;

fn run(command: &Nest3dEditorCommand, selection: &[String]) -> Result<Outcome, Fault> {
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    dispatch(command, &Session { document: &document, children: None, config: &config, transient: &transient, selection, window_id: Some("window"), locale: Some(Locale::De), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None })
}

#[test]
fn linked_mesh_example_loads_one_document_with_an_editor_and_viewer_member() {
    use examples::linked_mesh;
    use pack::snapshot::ArtifactPack;
    use semio_plugin::{ArtifactViewer, Effect};
    use semio_s_artifact_nest_3d::viewer::nest3d::Nest3dViewer;

    let outcome = run(&Nest3dEditorCommand::SetActiveExample { example_id: linked_mesh::ID.into() }, &[]).unwrap();
    assert!(outcome.emit.artifact_mutations.is_empty());
    let [Effect::LoadDocument { pack, spr }] = outcome.emit.effects.as_slice() else { panic!("expected exactly one whole-document load") };
    assert!(!spr.is_empty());
    let loaded = Nest3dSnapshot::decode_pack(pack).unwrap();
    assert_eq!(loaded, linked_mesh::linked_mesh_example());
    let editor = Nest3dEditor::genesis_child_pack(&loaded, linked_mesh::SLOT, linked_mesh::CHILD_ID).unwrap().unwrap();
    let viewer = Nest3dViewer::genesis_child_pack(&loaded, linked_mesh::SLOT, linked_mesh::CHILD_ID).unwrap().unwrap();
    assert!(!editor.is_empty());
    assert_eq!(editor, viewer);
    assert!(Nest3dEditor::genesis_child_pack(&loaded, "parts", linked_mesh::CHILD_ID).unwrap().is_none());
}

#[test]
fn subset_objective_commits_target_in_one_rule_edit_during_a_run() {
    let document = examples::mixed_carton_pallet::snapshot();
    assert!(document.rules.target_volume.is_none());
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
    let outcome = dispatch(&Nest3dEditorCommand::ChangeRules { field: "objective".into(), value: "subsetSum".into(), expected_value: None }, &session).unwrap();
    let [Nest3dMutation::ChangeRules(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one atomic rule change") };
    let mut rules = document.rules.clone();
    assert!(change.edit.apply(&mut rules));
    assert_eq!(rules.objective, Objective3d::SubsetSum);
    assert!(rules.target_volume.is_some_and(|volume| volume.is_finite() && volume > 0.0));
    assert!(rules.validate().is_ok());
}

#[test]
fn fill_tracks_the_same_linked_mesh_inputs_as_nest() {
    let child = semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut document = Nest3dSnapshot::default();
    document.parts.push(Part3d { id: "linked".into(), shape: Shape3d::MeshChild { child }, ..Default::default() });
    let nest = Nest3dEditor::tool_run_child_input_key(tools::nest::TOOL_ID, &document);
    assert!(nest.is_some());
    assert_eq!(Nest3dEditor::tool_run_child_input_key(tools::nest::FILL_TOOL_ID, &document), nest);
}

#[test]
fn idle_fill_starts_a_run_without_displacing_a_running_nest() {
    let document = Nest3dSnapshot::default();
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let idle = dispatch(&Nest3dEditorCommand::FillRemaining, &session).unwrap();
    assert!(idle.emit.artifact_mutations.is_empty());
    assert!(idle.emit.effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::DispatchAction { action, .. } if action.as_str() == semio_framework_tool_run::TOOL_RUN_START_ACTION_ID)));
    let filling = dispatch(&Nest3dEditorCommand::FillRemaining, &Session { nest_run: Some(tools::nest::RunKind::Fill), ..session }).unwrap();
    assert!(filling.emit.effects.is_empty() && filling.emit.artifact_mutations.is_empty());
    let nesting = dispatch(&Nest3dEditorCommand::FillRemaining, &Session { nest_run: Some(tools::nest::RunKind::Nest), ..session }).unwrap();
    assert!(nesting.emit.effects.is_empty());
}

#[test]
fn copy_shortcuts_use_stock_order_while_the_solver_moves_copies() {
    use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Part3d, Placement3d};
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/copy-selection-order.json")).unwrap();
    let parts = data["stock"].as_array().unwrap().iter().map(|row| Part3d { id: row["id"].as_str().unwrap().into(), quantity: row["quantity"].as_u64().unwrap() as u32, ..Default::default() }).collect();
    let placements = |field: &str| data[field].as_array().unwrap().iter().map(|row| {
        let key = crate::scene::parse_key(row.as_str().unwrap()).unwrap();
        Placement3d { part_id: key.part_id, copy: key.copy, ..Default::default() }
    }).collect::<Vec<_>>();
    let document = Nest3dSnapshot { parts, placements: placements("panePlacements"), ..Default::default() };
    let preview = placements("solverPlacements");
    for case in data["cases"].as_array().unwrap() {
        let selection: Vec<_> = case["selected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let expected = case["next"].as_str().unwrap();
        let command = Nest3dEditorCommand::SelectStep { forward: case["forward"].as_bool().unwrap() };
        let initial = Session { document: &document, children: None, config: &Nest3dConfig::default(), transient: &Nest3dTransient::default(), selection: &selection, window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
        let held = Nest3dTransient { held: vec!["copy:beam#1".into()], ..Default::default() };
        for session in [
            initial,
            Session { preview_rows: Some(&preview), ..initial },
            Session { preview_rows: Some(&preview), nest_run: Some(tools::nest::RunKind::Nest), transient: &held, ..initial },
            Session { preview_rows: Some(&preview), nest_run: Some(tools::nest::RunKind::Fill), transient: &held, ..initial },
        ] {
            let outcome = dispatch(&command, &session).unwrap();
            let [Nest3dPresenceMutation::SetSelection { keys }] = outcome.presence.as_slice() else { panic!("expected a single selection"); };
            assert_eq!(keys.as_slice(), &[expected.to_owned()]);
            assert!(outcome.emit.artifact_mutations.is_empty());
            assert!(outcome.emit.config_mutations.is_empty() && outcome.transient.is_empty());
            assert!(matches!(outcome.emit.effects.as_slice(), [semio_plugin::Effect::DispatchAction { action, .. }] if action.as_str() == semio_plugin::INTERACTION_SELECT_ACTION_ID));
        }
    }
}

#[test]
fn every_action_maps_to_the_command_with_its_own_id() {
    for id in NEST_3D_RETAINED_TOOL_IDS {
        let command = Nest3dEditor::command_from_action(id, &mut None::<DslValue>, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(nest3d_command_id(&command), *id);
    }
    assert_eq!(NEST_3D_ACTIONS.len(), NEST_3D_RETAINED_TOOL_IDS.len());
}

#[test]
fn every_keybinding_names_a_declared_action_once_per_chord() {
    let mut chords = std::collections::BTreeSet::new();
    for (chord, action) in editor_assembly::KEYBINDINGS {
        assert!(chords.insert(chord), "{chord} bound twice");
        assert!(NEST_3D_RETAINED_TOOL_IDS.contains(action), "{action}");
    }
}

#[test]
fn a_gizmo_drag_in_scene_metres_is_one_millimetre_move() {
    let lift = Nest3dEditorCommand::TranslateSelection { ids: vec!["copy:carton-large#0".into()], dx: 0.0, dy: 0.0, dz: 0.3, phase: None, reason: None };
    assert_eq!(run(&lift, &[]).unwrap().emit.artifact_mutations.len(), 0, "a snapped carton settles back under gravity");
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let (config, transient) = (Nest3dConfig { snapping: false, ..Default::default() }, Nest3dTransient::default());
    let outcome = dispatch(&lift, &Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::De), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None }).unwrap();
    let [Nest3dMutation::ChangePlacements(moved)] = outcome.emit.artifact_mutations.as_slice() else { panic!("one guarded move: {:?}", outcome.emit.artifact_mutations) };
    assert_eq!(moved.changes[0].replacement.as_ref().unwrap().pose.z, 300.0);
}

#[test]
fn fields_are_validated_before_a_mutation_is_written() {
    let change = |field: &str, value: &str| run(&Nest3dEditorCommand::ChangePart { id: "carton-large".into(), field: field.into(), value: value.into(), expected_value: None }, &[]);
    let changed = change("quantity", "5").unwrap();
    let [Nest3dMutation::SetPartQuantity(quantity)] = changed.emit.artifact_mutations.as_slice() else { panic!("expected one guarded quantity edit") };
    assert_eq!((quantity.id.as_str(), quantity.expected, quantity.quantity), ("carton-large", 4, 5));
    assert_eq!(change("quantity", "4").unwrap().emit.artifact_mutations.len(), 0, "unchanged writes nothing");
    assert!(change("mass", "-1").is_err());
    assert!(change("orientation", "sideways").is_err());
}

#[test]
fn custom_orientations_use_guarded_indexed_edits() {
    use schema::snapshot::Orientation3d;
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/orientation-edit.json")).unwrap();
    let rows = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    let part = &mut document.parts[0]; part.orientation = Orientation3d::List { quaternions: rows(&data["initial"]) };
    let before = part.metadata(); let id = part.id.clone();
    let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let edit = |field: &str, value: &str| dispatch(&Nest3dEditorCommand::ChangePart { id: id.clone(), field: field.into(), value: value.into(), expected_value: None }, &session);
    let changed = edit("orientationSet", data["set"].as_str().unwrap()).unwrap();
    let [Nest3dMutation::SetPartMetadata(patch)] = changed.emit.artifact_mutations.as_slice() else { panic!("expected guarded metadata") };
    assert_eq!(patch.expected, before);
    let Orientation3d::List { quaternions } = &patch.metadata.orientation else { panic!("expected custom rotations") };
    assert_eq!(quaternions[3], data["updated"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>());
    assert_eq!(&quaternions[..3], &rows(&data["initial"])[..3]);
    assert!(edit("orientationSet", data["append"].as_str().unwrap()).is_ok());
    assert!(edit("orientationRemove", "4").is_ok());
    assert!(edit("orientation", "list").unwrap().emit.artifact_mutations.is_empty());
    for value in data["invalid"].as_array().unwrap() { assert!(edit("orientationSet", value.as_str().unwrap()).is_err()); }
    for (value, expected) in data["extreme"].as_array().unwrap().iter().zip(data["extremeExpected"].as_array().unwrap()) {
        let outcome = edit("orientationSet", value.as_str().unwrap()).unwrap();
        let [Nest3dMutation::SetPartMetadata(patch)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected guarded metadata") };
        let Orientation3d::List { quaternions } = &patch.metadata.orientation else { panic!("expected rotations") };
        for (actual, expected) in quaternions[0].iter().zip(expected.as_array().unwrap()) { assert!((actual - expected.as_f64().unwrap()).abs() < 1e-12); }
    }
}

#[test]
fn quantity_reduction_refuses_peer_placements_and_reservations() {
    use schema::snapshot::{Placement3d, PlacementKey};
    use semio_os_kernel::ColdMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/quantity-peer-guard.json")).unwrap();
    let n = |name| fixture[name].as_u64().unwrap() as u32;
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.placements.clear(); document.waiting_reservations.clear();
    document.parts[0].quantity = n("initial"); document.containers[0].quantity = n("initial");
    let part_id = document.parts[0].id.clone(); let container_id = document.containers[0].id.clone();
    let row = Placement3d { part_id: part_id.clone(), copy: n("peerCopy"), container_id: container_id.clone(), container_copy: n("peerCopy"), ..Default::default() };
    let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let part = dispatch(&Nest3dEditorCommand::ChangePart { id: part_id.clone(), field: "quantity".into(), value: n("reduced").to_string(), expected_value: None }, &session).unwrap().emit.artifact_mutations.pop().unwrap();
    let container = dispatch(&Nest3dEditorCommand::ChangeContainer { id: container_id, field: "quantity".into(), value: n("reduced").to_string(), expected_value: None, expected_shape: None }, &session).unwrap().emit.artifact_mutations.pop().unwrap();
    let mut peer = document.clone(); peer.placements.push(row);
    assert!(!matches!(part.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_)));
    assert!(!matches!(container.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_)));
    peer.placements.clear(); peer.waiting_reservations.push(PlacementKey { part_id, copy: n("peerCopy") });
    assert!(!matches!(part.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_)));
    assert!(matches!(container.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_)));
}

fn target_fixture_shape(row: &serde_json::Value) -> ContainerShape3d {
    let size = |key| row[key].as_f64().expect("shape dimension");
    match row["kind"].as_str().expect("shape kind") {
        "box" => ContainerShape3d::Box { width: size("width"), depth: size("depth"), height: size("height") },
        "cylinder" => ContainerShape3d::Cylinder { radius: size("radius"), height: size("height") },
        other => panic!("unexpected shape kind {other}"),
    }
}

#[test]
fn target_geometry_changes_without_replacing_the_container() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧊️target-shapes/🔣️.json")).unwrap();
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    for case in fixture["cases"].as_array().unwrap() {
        let mut document = crate::examples::mixed_carton_pallet::snapshot();
        let container = &mut document.containers[0];
        container.shape = target_fixture_shape(&case["initial"]);
        let selection = [format!("container:{}", container.id)];
        let before = container.clone();
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &selection, window_id: Some("window"), locale: Some(Locale::De), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
        let command = Nest3dEditorCommand::ChangeContainer { id: String::new(), field: "shapeKind".into(), value: case["select"].as_str().unwrap().into(), expected_value: None, expected_shape: None };
        let outcome = dispatch(&command, &session).unwrap();
        let [Nest3dMutation::ChangeContainer(edit)] = outcome.emit.artifact_mutations.as_slice() else {
            panic!("expected exactly one target geometry mutation");
        };
        use semio_os_kernel::ColdMutation;
        assert_eq!(edit.id, before.id);
        assert_eq!(edit.expected, before.shape);
        assert_eq!(edit.shape, target_fixture_shape(&case["expected"]));
        let obstacle = semio_framework_pack_json::from_json_str(&fixture["peerObstacle"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut peer = document.clone();
        peer.containers[0].obstacles.push(obstacle);
        peer.containers[0].quantity += 1;
        peer.containers[0].cost += 1.0;
        let op = &outcome.emit.artifact_mutations[0];
        let protocol::MutationAdmission::Admitted(diff) = op.diff(&peer).admit() else { panic!("shape edit must coexist with peer fields") };
        let changed = semio_os_kernel::apply_diff_cold(diff.diff(), &peer).unwrap();
        assert_eq!(changed.containers[0], Container3d { shape: edit.shape.clone(), ..peer.containers[0].clone() });
        let inverse = op.inverse(&peer).unwrap();
        let mut after_peer = changed.clone();
        after_peer.containers[0].cost += 1.0;
        let protocol::MutationAdmission::Admitted(diff) = inverse[0].diff(&after_peer).admit() else { panic!("shape undo must coexist with peer fields") };
        let undone = semio_os_kernel::apply_diff_cold(diff.diff(), &after_peer).unwrap();
        assert_eq!(undone.containers[0], Container3d { shape: before.shape.clone(), ..after_peer.containers[0].clone() });
        assert!(!matches!(op.diff(&changed).admit(), protocol::MutationAdmission::Admitted(_)));
    }
}

#[test]
fn catalogue_add_buttons_create_valid_default_stock_and_parts() {
    for action in ["add-part", "add-container"] {
        let command = Nest3dEditor::command_from_action(action, &mut None, &mut None).expect("command");
        assert_eq!(run(&command, &[]).expect("valid default").emit.artifact_mutations.len(), 1);
    }
}

#[test]
fn every_export_format_downloads() {
    for format in ["json", "stl", "stl-ascii", "obj", "3mf", "csv", "report-json", "txt"] {
        run(&Nest3dEditorCommand::ExportDocument { format: format.into(), language: String::new() }, &[]).unwrap_or_else(|error| panic!("{format}: {error:?}"));
    }
}

#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<Nest3dEditor>>(create_nest3d_editor).await;
}

#[path = "../../../../../../../../../🧪️tests/🪢️app-run/🦀️.rs"]
mod app_run;

/// 📨️ 120 cubes: a layout of several provisional operations.
#[semio_framework_async_macros::async_test]
async fn a_finalized_run_is_one_history_entry_in_the_mounted_editor() {
    let document = Nest3dSnapshot {
        parts: vec![Part3d { id: "cube".into(), shape: Shape3d::Box { width: 100.0, depth: 100.0, height: 100.0 }, quantity: 120, stackable: true, ..Default::default() }],
        containers: vec![Container3d { id: "bin".into(), shape: ContainerShape3d::Box { width: 1000.0, depth: 600.0, height: 400.0 }, quantity: 1, ..Default::default() }],
        rules: Rules3d { work_limit: Some(400), ..Default::default() },
        placements: Vec::new(),
    };
    let load = Nest3dEditorCommand::ImportDocument { format: "json".into(), content: semio_framework_pack_json::to_json_string(&document), id: String::new(), quantity: 0, scale: 0.0 };
    let run = app_run::NestAppRun::<semio_plugin::EditorApp<Nest3dEditor>> {
        manifest: || semio_plugin::App { definition: create_nest3d_editor(), examples: Vec::new() },
        window: "layout-1",
        window_kind: windows::layout::WINDOW,
        load,
        start: Nest3dEditorCommand::NestStart,
        placed: |document| document.placements.len(),
        expected: 120,
    };
    app_run::assert_run_is_one_history_entry(run, 9_300).await;
}

/// 🖱️ What the world host wires and dispatches is an action the layout window owns.
#[test]
fn the_layout_window_owns_every_action_its_host_sends() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🖱️host/🔣️.json")).expect("host fixture");
    let app = create_nest3d_editor();
    let window = app.window_kinds.iter().find(|window| Some(window.id.as_str()) == fixture["windowKind"].as_str()).expect("window");
    let owned = semio_plugin::resolve_window_actions(&app, window);
    for row in fixture["hostActions"].as_array().expect("host actions") {
        let id = row["id"].as_str().expect("id");
        let kind = match row["kind"].as_str() {
            Some("mutation") => semio_plugin::ActionKind::Mutation,
            _ => semio_plugin::ActionKind::View,
        };
        assert_eq!(owned.iter().find(|action| action.id == id).map(|action| action.kind), Some(kind), "{id}");
    }
}

#[test]
fn a_file_the_host_sends_in_chunks_imports_as_the_whole_file() {
    use semio_framework::kernel::{import_chunk_arguments, ImportArguments, ImportChunk, ImportStaging, IMPORT_STAGING_MAXIMUM_BYTES};
    let pieces = ["0\nSECTION\n", "2\nENTITIES — ü\n", "0\nEOF\n"];
    let admit = |staging: &mut ImportStaging, payload: String, chunk: usize, chunk_count: usize| staging.admit_args(Some(&import_chunk_arguments("part.dxf", &ImportChunk { payload, chunk, chunk_count }, None)), IMPORT_STAGING_MAXIMUM_BYTES).expect("admitted");
    let command = |arguments: ImportArguments| {
        let ImportArguments::Whole(arguments) = arguments else { panic!("expected the whole file") };
        Nest3dEditor::command_from_action("import-document", &mut Some(arguments), &mut None).expect("command")
    };
    let mut staging = ImportStaging::default();
    for (chunk, piece) in pieces.iter().enumerate().take(pieces.len() - 1) {
        assert!(matches!(admit(&mut staging, piece.to_string(), chunk, pieces.len()), ImportArguments::Staged { .. }));
    }
    let last = admit(&mut staging, pieces[2].into(), 2, pieces.len());
    assert_eq!(command(last), command(admit(&mut ImportStaging::default(), pieces.concat(), 0, 1)));
}

#[test]
fn the_measure_tool_needs_two_selected_copies() {
    assert!(measured_between(&Nest3dSnapshot::default(), &["copy:a#0".into(), "copy:a#1".into()]).is_empty());
    let malformed = Nest3dEditorCommand::Measure { ax: f64::NAN, ay: 0.0, az: 0.0, bx: 0.0, by: 0.0, bz: 0.0 };
    assert!(run(&malformed, &[]).is_err());
}

#[test]
fn the_measure_command_uses_preview_poses_and_respects_the_visible_loading_step() {
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Part3d, Placement3d, Pose3d, Shape3d};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../👁️viewer/🖼️scene/🎨️paint/🧪️tests/🧫️fixtures/live-measurement.json")).unwrap();
    let centres: [[f64; 3]; 2] = serde_json::from_value(fixture["centres"].clone()).unwrap();
    let document = Nest3dSnapshot {
        parts: vec![Part3d { id: "part".into(), quantity: 2, shape: Shape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, ..Default::default() }],
        containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::Box { width: 500.0, depth: 500.0, height: 500.0 }, ..Default::default() }],
        ..Default::default()
    };
    let rows = centres.map(|[x, y, z]| Pose3d { x: x - 5.0, y: y - 5.0, z: z - 5.0, ..Default::default() });
    let rows: Vec<_> = rows.into_iter().enumerate().map(|(copy, pose)| Placement3d { part_id: "part".into(), container_id: "target".into(), copy: copy as u32, pose, ..Default::default() }).collect();
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    let selection = ["copy:part#0".into(), "copy:part#1".into()];
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &selection, window_id: None, locale: None, preview_placed: Some(2), preview_rows: Some(&rows), preview_run: None, nest_run: None };
    let preparing = tools::nest::Nest3dRunView { phase: "preparing".into(), retained_live: rows.clone(), ..Default::default() };
    let playback = Nest3dConfig { load_step: 1, ..config.clone() };
    for session in [session, Session { preview_rows: None, preview_run: Some(&preparing), ..session }] {
        let outcome = dispatch(&Nest3dEditorCommand::MeasureSelection, &session).unwrap();
        let [Nest3dTransientMutation::SetGesture(next)] = outcome.transient.as_slice() else { panic!("expected tape") };
        assert_eq!(next.measure, centres.into_iter().flatten().collect::<Vec<_>>());
        assert!(dispatch(&Nest3dEditorCommand::MeasureSelection, &Session { config: &playback, ..session }).is_err());
    }
}

#[test]
fn the_gizmo_stands_in_the_middle_of_the_selection_in_scene_metres() {
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let lane = |tool: &str, selection: &[String]| {
        let config = Nest3dConfig { active_tool: tool.into(), ..Default::default() };
        serde_json::from_str::<serde_json::Value>(&windows::layout::selection_json(&document, &config, selection)).unwrap()
    };
    let armed = lane(tools::transform::TOOL_ID, &["copy:carton-large#0".into()]);
    assert_eq!((armed["gumballActive"].as_bool(), armed["transformMode"].as_str()), (Some(true), Some("transform")));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🖱️host/🔣️.json")).unwrap();
    for key in ["gumballLiveDispatch", "gumballCumulative", "gumballHoldOnGrab"] { assert_eq!(armed[key], fixture["gesture"][key]); }
    let centre: Vec<f64> = armed["gumballTarget"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    assert!(centre.iter().zip([0.3, 0.2, 0.15]).all(|(actual, expected)| (actual - expected).abs() < 1e-9), "{centre:?}");
    for idle in [lane(tools::measure::TOOL_ID, &["copy:carton-large#0".into()]), lane(tools::transform::TOOL_ID, &[])] {
        assert_eq!((idle["gumballActive"].as_bool(), idle["gumballTarget"].is_null()), (Some(false), true));
    }
}

#[test]
fn a_tick_refreshes_every_window_of_the_document() {
    let windows = [windows::layout::WINDOW, windows::parts::WINDOW, windows::containers::WINDOW, windows::report::WINDOW];
    assert_eq!(tools::nest::run_definition(&windows).windows, windows);
}

#[test]
fn load_steps_follow_preview_count_before_any_placements_are_committed() {
    let document = Nest3dSnapshot::default();
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::De), preview_placed: Some(3), preview_rows: None, preview_run: None, nest_run: None };
    let previous = Nest3dEditorCommand::LoadStep { step: "previous".into(), value: 0 };
    let outcome = dispatch(&previous, &session).unwrap();
    let [Nest3dConfigMutation::ChangeView(view)] = outcome.emit.config_mutations.as_slice() else { panic!("expected a loading step") };
    assert_eq!(view.load_step, 2);

    let outcome = dispatch(&previous, &Session { preview_placed: None, ..session }).unwrap();
    let [Nest3dConfigMutation::ChangeView(view)] = outcome.emit.config_mutations.as_slice() else { panic!("expected a loading step") };
    assert_eq!(view.load_step, 0);
}

#[test]
fn a_solver_only_copy_can_be_moved_and_pinned_from_its_preview_pose() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let edit = &fixture["previewEdit"];
    let candidate_x = edit["candidateX"].as_f64().unwrap();
    let moved_x = edit["movedX"].as_f64().unwrap();
    let pinned = edit["pinned"].as_bool().unwrap();
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    let mut candidate = document.placements.remove(0);
    candidate.pose.x = candidate_x;
    candidate.pinned = false;
    let selection = [crate::scene::key_id(&candidate.placement_key())];
    let config = Nest3dConfig { snapping: false, ..Default::default() };
    let transient = Nest3dTransient::default();
    let session = Session {
        document: &document,
        children: None,
        config: &config,
        transient: &transient,
        selection: &selection,
        window_id: Some("window"),
        locale: Some(Locale::De),
        preview_placed: Some(1),
        preview_rows: Some(std::slice::from_ref(&candidate)),
        preview_run: None,
        nest_run: None,
    };
    let translate = Nest3dEditorCommand::TranslateSelection { ids: vec![], dx: edit["sceneDeltaX"].as_f64().unwrap(), dy: 0.0, dz: 0.0, phase: None, reason: None };
    let outcome = dispatch(&translate, &session).unwrap();
    let [Nest3dMutation::ChangePlacements(moved)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one guarded move") };
    let row = moved.changes[0].replacement.as_ref().unwrap();
    assert_eq!((row.pose.x, row.pinned), (moved_x, pinned));

    let outcome = dispatch(&Nest3dEditorCommand::Pin { keys: vec![] }, &session).unwrap();
    let [Nest3dMutation::ChangePlacements(batch)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one guarded pin") };
    let pinned = &batch.changes[0];
    assert!(pinned.expected.is_none());
    let pinned = pinned.replacement.as_ref().unwrap();
    assert_eq!(pinned.pose.x, candidate_x);
    assert!(pinned.pinned);

    let outcome = dispatch(&Nest3dEditorCommand::Nudge { direction: "right".into(), far: false }, &session).unwrap();
    let [Nest3dMutation::ChangePlacements(moved)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected a guarded keyboard move") };
    assert_eq!(moved.changes[0].replacement.as_ref().unwrap().pose.x, candidate_x + 1.0);

    let outcome = dispatch(&Nest3dEditorCommand::RotateQuarter { turn: "left".into() }, &session).unwrap();
    assert!(matches!(outcome.emit.artifact_mutations.as_slice(), [Nest3dMutation::ChangePlacements(_)]));
}

#[test]
fn topology_includes_solver_copies_beyond_the_staging_limit() {
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.parts[0].quantity = 250;
    let id = format!("copy:{}#249", document.parts[0].id);
    let topology = panels::artifact::interaction_topology(&document);
    assert!(topology.domains[DOMAIN].ordered.iter().any(|node| node.id == id));
    document.parts[0].quantity = u32::MAX;
    let topology = panels::artifact::interaction_topology(&document);
    assert!(topology.domains[DOMAIN].ordered.len() <= semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT as usize + document.parts.len() + document.containers.len() + document.placements.len());
}

#[test]
fn catalogue_constraints_are_editable_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️catalogue/🔣️.json")).unwrap();
    let document = crate::examples::mixed_carton_pallet::snapshot();
    for (id, field, value, part) in [
        (document.parts[0].id.as_str(), "material", fixture["partMaterial"].as_str().unwrap(), true),
        (document.containers[0].id.as_str(), "material", fixture["containerMaterial"].as_str().unwrap(), false),
    ] {
        let command = if part { Nest3dEditorCommand::ChangePart { id: id.into(), field: field.into(), value: value.into(), expected_value: None } } else { Nest3dEditorCommand::ChangeContainer { id: id.into(), field: field.into(), value: value.into(), expected_value: None, expected_shape: None } };
        let outcome = run(&command, &[]).unwrap();
        match &outcome.emit.artifact_mutations[..] {
            [Nest3dMutation::SetPartMetadata(edit)] => assert_eq!(edit.metadata.material.as_deref(), Some(value)),
            [Nest3dMutation::SetContainerMetadata(edit)] => assert_eq!(edit.metadata.material.as_deref(), Some(value)),
            _ => panic!("expected material change"),
        }
    }
    for value in fixture["loadingSides"].as_array().unwrap() {
        let value = value.as_str().unwrap();
        let command = Nest3dEditorCommand::ChangeContainer { id: document.containers[0].id.clone(), field: "loadingSide".into(), value: value.into(), expected_value: None, expected_shape: None };
        let outcome = run(&command, &[]).unwrap();
        if value == "Top" {
            assert!(outcome.emit.artifact_mutations.is_empty());
        } else {
            let [Nest3dMutation::SetContainerMetadata(edit)] = &outcome.emit.artifact_mutations[..] else { panic!("expected loading side change") };
            let expected = match value { "PlusX" => LoadingSide::PlusX, "MinusX" => LoadingSide::MinusX, "PlusY" => LoadingSide::PlusY, "MinusY" => LoadingSide::MinusY, _ => panic!("unknown side") };
            assert_eq!(edit.metadata.loading_side, expected);
        }
    }
    for locale in [Locale::En, Locale::De] {
        for (selection, expected) in [(format!("part:{}", document.parts[0].id), "material"), (format!("container:{}", document.containers[0].id), "loadingSide")] {
            let rows = panels::inspection::rows(&document, &[selection], locale).unwrap();
            assert!(format!("{rows:?}").contains(expected), "missing {expected}");
        }
    }
}

#[test]
fn a_waiting_catalogue_copy_beyond_the_stage_can_be_picked_and_dropped() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️catalogue/🔣️.json")).unwrap();
    let pick = &fixture["waitingPick"];
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.placements.clear();
    document.parts.truncate(1);
    document.parts[0].quantity = pick["quantity"].as_u64().unwrap() as u32;
    let id = format!("copy:{}#{}", document.parts[0].id, pick["copy"].as_u64().unwrap());
    let selection = vec![id.clone()];
    let body = crate::scene::bodies_selected(&document, &[], &selection).into_iter().find(|body| body.id == id).unwrap();
    assert!(body.staged);
    let bin = crate::scene::bins(&document).remove(0);
    let centre = body.centre();
    let target = [(bin.min[0] + bin.max[0]) / 2.0, (bin.min[1] + bin.max[1]) / 2.0, centre[2]];
    let delta = [0, 1, 2].map(|i| target[i] - centre[i]);
    let mutations = operations::drop_by(&document, &[], &selection, delta, true, false, 0, None);
    let [Nest3dMutation::MovePlacements(moved)] = mutations.as_slice() else { panic!("expected the selected copy") };
    assert_eq!(moved.placements[0].copy, pick["copy"].as_u64().unwrap() as u32);
    assert!(moved.placements[0].pinned);
    let mut other = moved.placements[0].clone();
    other.copy = 0;
    let continued = operations::drop_from(&document, &[other], &selection, delta, true, false, std::slice::from_ref(&body.row), None);
    let [Nest3dMutation::MovePlacements(continued)] = continued.as_slice() else { panic!("expected the captured staged origin") };
    assert_eq!(continued.placements[0].pose, moved.placements[0].pose);
    assert_eq!(crate::scene::tables::part_rows_for(&document, &moved.placements, Locale::En)[0].1[2], pick["expectedPlaced"].as_str().unwrap());
    assert!(!crate::scene::unplaced_for(&document, &moved.placements, 250).iter().any(|key| crate::scene::key_id(key) == id));
}

#[test]
fn active_report_uses_published_live_and_best_values() {
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️run-report.json")).unwrap();
    let cargo = &data["cargo"];
    let run = tools::nest::Nest3dRunView {
        live: vec![Default::default(); data["live"].as_u64().unwrap() as usize],
        placed: data["bestPlaced"].as_u64().unwrap() as u32,
        unplaced: data["bestUnplaced"].as_u64().unwrap() as u32,
        used_containers: data["usedContainers"].as_u64().unwrap() as u32,
        packed_volume: data["packed"].as_f64().unwrap(),
        target_volume: data["target"].as_f64(),
        containers: vec![tools::nest::Nest3dCargoView { container_id: cargo["id"].as_str().unwrap().into(), container_copy: cargo["copy"].as_u64().unwrap() as u32, mass: cargo["mass"].as_f64().unwrap(), height: cargo["height"].as_f64().unwrap(), fill: cargo["fill"].as_f64().unwrap(), centre_of_mass: cargo["centre"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect() }],
        ..Default::default()
    };
    let rows = windows::report::run_rows(&run, Locale::En);
    for (id, value) in data["expected"].as_object().unwrap() {
        assert_eq!(rows.iter().find(|row| row.0 == *id).unwrap().1[1], value.as_str().unwrap());
    }
}

#[test]
fn held_volume_report_distinguishes_bounds_from_unavailable() {
    use semio_s_artifact_nest_3d_mut_any::schema::snapshot::PlacementKey;
    use tools::nest::{Nest3dHeldBoxVolume, Nest3dRunView};
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️run-report.json")).unwrap();
    let held = &data["heldBox"];
    let instance = PlacementKey { part_id: held["partId"].as_str().unwrap().into(), copy: held["copy"].as_u64().unwrap() as u32 };
    let id = format!("held-box:{}", crate::scene::key_id(&instance));
    for case in data["heldVolumeReports"].as_array().unwrap() {
        let source = case["measurement"].to_string();
        let measurement = semio_framework_pack_json::from_json_str(&source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let run = Nest3dRunView {
            held_box_volumes: vec![Nest3dHeldBoxVolume { instance: instance.clone(), measurement, total: held["total"].as_f64().unwrap() }],
            ..Default::default()
        };
        let encoded = semio_framework_pack_json::to_json_string(&run);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap()["heldBoxVolumes"][0]["measurement"], case["measurement"]);
        for (locale, tag) in [(Locale::En, "en"), (Locale::De, "de")] {
            let rows = windows::report::run_rows(&run, locale);
            assert_eq!(rows.iter().find(|row| row.0 == id).unwrap().1[1], case["expected"][tag].as_str().unwrap());
        }
    }
}

#[test]
fn dragging_an_oblique_box_into_a_cylinder_publishes_bounds() {
    use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Container3d, Part3d, Placement3d, Pose3d, Shape3d};
    use tools::nest::{Nest3dVolumeMeasurement, session::Nest3dNestSession, view::Nest3dViewCache};
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️run-report.json")).unwrap();
    let held = &data["heldCylinder"];
    let [width, depth, height] = [0, 1, 2].map(|i| held["size"][i].as_f64().unwrap());
    let [x, y, z] = [0, 1, 2].map(|i| held["translation"][i].as_f64().unwrap());
    let [qx, qy, qz, qw] = [0, 1, 2, 3].map(|i| held["rotation"][i].as_f64().unwrap());
    let shape = ContainerShape3d::Cylinder { radius: held["radius"].as_f64().unwrap(), height: held["height"].as_f64().unwrap() };
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "box".into(), quantity: 1, shape: Shape3d::Box { width, depth, height }, ..Default::default() }],
        containers: vec![Container3d { id: "cylinder".into(), quantity: 1, shape, ..Default::default() }],
        ..Default::default()
    };
    document.rules.objective = Objective3d::SubsetSum;
    document.rules.target_volume = Some(2.0);
    let mut session = Nest3dNestSession::new(std::sync::Arc::new(document), &[]);
    session.hold(vec![Placement3d { part_id: "box".into(), container_id: "cylinder".into(), pose: Pose3d { x, y, z, qx, qy, qz, qw }, ..Default::default() }]);
    session.step(&mut || true);
    let view = Nest3dViewCache::default().view(&session);
    let [held] = view.held_box_volumes.as_slice() else { panic!("expected one held measurement") };
    let Nest3dVolumeMeasurement::Bounds { lower, upper } = held.measurement else { panic!("expected bounds for partial oblique clipping") };
    let reference = data["heldCylinder"]["reference"].as_f64().unwrap();
    assert!(lower > 0.0 && lower <= reference && reference <= upper && upper < held.total);
    assert!(windows::report::run_rows(&view, Locale::En).iter().any(|row| row.0.starts_with("held-box:") && row.1[1].ends_with("(bounds)")));
}

#[test]
fn dragged_box_volume_tracks_the_target_then_clears_on_release() {
    use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Container3d, Part3d, Placement3d, Pose3d, Shape3d};
    use std::sync::Arc;
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️run-report.json")).unwrap();
    let held = &data["heldBox"];
    let vector = |key: &str, axis: usize| held[key][axis].as_f64().unwrap();
    let part_id = held["partId"].as_str().unwrap();
    let copy = held["copy"].as_u64().unwrap() as u32;
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: part_id.into(), quantity: copy + 1, shape: Shape3d::Box { width: vector("size", 0), depth: vector("size", 1), height: vector("size", 2) }, ..Default::default() }],
        containers: vec![Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::Box { width: vector("targetSize", 0), depth: vector("targetSize", 1), height: vector("targetSize", 2) }, ..Default::default() }],
        ..Default::default()
    };
    document.rules.objective = Objective3d::SubsetSum;
    document.rules.target_volume = data["target"].as_f64();
    let row = Placement3d {
        part_id: part_id.into(),
        copy,
        container_id: "bin".into(),
        pose: Pose3d {
            x: vector("translation", 0), y: vector("translation", 1), z: vector("translation", 2),
            qx: vector("quaternion", 0), qy: vector("quaternion", 1), qz: vector("quaternion", 2), qw: vector("quaternion", 3),
        },
        ..Default::default()
    };
    let mut session = tools::nest::session::Nest3dNestSession::new(Arc::new(document.clone()), &[]);
    let mut cache = tools::nest::view::Nest3dViewCache::default();
    session.hold(vec![row.clone()]);
    session.step(&mut || true);
    let view = cache.view(&session);
    assert!(view.live.iter().any(|live| live.placement_key() == row.placement_key() && live.pose == row.pose));
    assert!(!view.best.iter().any(|best| best.placement_key() == row.placement_key()));
    let [volume] = view.held_box_volumes.as_slice() else { panic!("expected a held box measurement") };
    assert_eq!(volume.instance, row.placement_key());
    assert_eq!(volume.measurement, tools::nest::Nest3dVolumeMeasurement::Exact { volume: held["inside"].as_f64().unwrap() });
    assert_eq!(volume.total, held["total"].as_f64().unwrap());
    let json = semio_framework_pack_json::to_json_string(&view);
    let decoded: tools::nest::Nest3dRunView = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded.held_box_volumes, view.held_box_volumes);
    let id = format!("held-box:{}", crate::scene::key_id(&volume.instance));
    let rows = windows::report::run_rows(&view, Locale::En);
    assert_eq!(rows.iter().find(|row| row.0 == id).unwrap().1[1], data["expectedHeld"].as_str().unwrap());
    let rows = windows::report::run_rows(&view, Locale::De);
    assert!(rows.iter().find(|row| row.0 == id).unwrap().1[0].starts_with("Gehaltenes Stück"));

    document.containers[0].shape = ContainerShape3d::Box { width: held["retargetWidth"].as_f64().unwrap(), depth: vector("targetSize", 1), height: vector("targetSize", 2) };
    session.rebind(Arc::new(document));
    cache.clear();
    session.step(&mut || true);
    let retargeted = cache.view(&session);
    assert_eq!(retargeted.held_box_volumes[0].measurement, tools::nest::Nest3dVolumeMeasurement::Exact { volume: held["retargetInside"].as_f64().unwrap() });

    session.hold(Vec::new());
    cache.clear();
    session.step(&mut || true);
    let released = cache.view(&session);
    assert!(released.held_box_volumes.is_empty());
    assert!(windows::report::run_rows(&released, Locale::En).iter().all(|row| row.0 != id));
}

#[test]
fn live_scene_marks_borrow_the_visible_frame_and_playback_order() {
    let mut active = tools::nest::Nest3dRunView::default();
    active.live = crate::examples::mixed_carton_pallet::snapshot().placements;
    active.best = active.live.clone();
    active.sequence = active.live.iter().map(|row| row.placement_key()).collect();
    let marks = marks(&Nest3dConfig::default(), &Nest3dTransient::default(), &[], &[], Some(&active));
    assert!(!active.live.is_empty());
    assert!(std::ptr::eq(marks.preview.as_ptr(), active.live.as_ptr()));
    assert!(std::ptr::eq(marks.preview_order.as_ptr(), active.sequence.as_ptr()));
}

#[test]
fn an_overflow_waiting_copy_has_a_pick_record_and_drops_from_its_paged_pose() {
    use crate::scene::{self, paint};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/spatial-waiting-page-drop.json")).unwrap();
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.parts.truncate(1);
    document.parts[0].quantity = fixture["quantity"].as_u64().unwrap() as u32;
    document.placements.clear();
    let copy = fixture["copy"].as_u64().unwrap() as u32;
    let page = fixture["page"].as_u64().unwrap() as u32;
    let id = scene::key_id(&crate::schema::snapshot::PlacementKey { part_id: document.parts[0].id.clone(), copy });
    let transient = Nest3dTransient { waiting_page: page, ..Default::default() };
    let active = tools::nest::Nest3dRunView::default();
    let marks = marks(&Nest3dConfig::default(), &transient, &[], &[], Some(&active));
    let bodies = paint::visible(&document, &marks);
    let body = bodies.iter().find(|body| body.id == id).unwrap();
    assert!(body.staged);
    let framed = paint::frame_extent(&document, &active.live, &marks, None);
    let playback = paint::frame_extent(&document, &active.live, &paint::Marks { load_step: 1, ..Default::default() }, None);
    assert!(framed.0[1] < playback.0[1]);
    assert!(bodies.iter().all(|body| (0..3).all(|axis| body.min[axis] >= framed.0[axis] && body.max[axis] <= framed.1[axis])));
    let scene = paint::world(&document, &Default::default(), &marks, "{}".into());
    let records: Vec<serde_json::Value> = serde_json::from_str(&scene.instances_json).unwrap();
    assert_eq!(records.iter().filter(|row| row["interactionId"] == id && row["interactionGranularityId"] == "instance").count(), 1);
    let selection = vec![id];
    assert_eq!(operations::pivot(&document, &[], &selection, page), Some(body.centre()));
    let bin = scene::bins(&document).remove(0);
    let fraction = |axis| fixture["targetFraction"][axis].as_f64().unwrap();
    let target = [bin.min[0] + (bin.max[0] - bin.min[0]) * fraction(0), bin.min[1] + (bin.max[1] - bin.min[1]) * fraction(1), body.centre()[2]];
    let delta = [0, 1, 2].map(|axis| target[axis] - body.centre()[axis]);
    let once = operations::drop_by(&document, &[], &selection, delta, true, false, page, None);
    let [Nest3dMutation::MovePlacements(once)] = once.as_slice() else { panic!("expected a paged placement") };
    assert_eq!(once.placements[0].copy, copy);
    assert!(once.placements[0].pinned);
    let mut prior = once.placements[0].clone();
    prior.copy = (fixture["livePlaced"].as_u64().unwrap() - 1) as u32;
    let continued = operations::drop_from(&document, &[prior], &selection, delta, true, false, std::slice::from_ref(&body.row), None);
    let [Nest3dMutation::MovePlacements(continued)] = continued.as_slice() else { panic!("expected the captured staged origin") };
    assert_eq!(continued.placements, once.placements);
}

#[test]
fn waiting_page_clamps_to_displayed_preview_and_preserves_measurement() {
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.parts.truncate(1);
    document.parts[0].quantity = 401;
    document.placements.clear();
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient { measure: vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0], ..Default::default() };
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: Some(&[]), preview_run: None, nest_run: None };
    let outcome = dispatch(&Nest3dEditorCommand::SetWaitingPage { value: 99 }, &session).unwrap();
    let [Nest3dTransientMutation::SetWaitingPage(page)] = outcome.transient.as_slice() else { panic!("expected a page mutation") };
    assert_eq!(page.waiting_page, 2);
    let next = protocol::apply_mutation(&transient, &outcome.transient[0]).unwrap().0;
    assert_eq!(next.measure, transient.measure);
    let held = Nest3dTransient { held: vec!["copy:part#0".into()], ..transient.clone() };
    let session = Session { transient: &held, ..session };
    assert!(dispatch(&Nest3dEditorCommand::SetWaitingPage { value: 2 }, &session).unwrap().transient.is_empty());
}

#[test]
fn import_target_admits_closed_meshes_and_preserves_the_document() {
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/spatial-target-import.json")).unwrap();
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "part".into(), quantity: 1, shape: Shape3d::Box { width: 0.1, depth: 0.1, height: 0.1 }, ..Default::default() }],
        containers: vec![Container3d { id: data["existingId"].as_str().unwrap().into(), quantity: 1, ..Default::default() }],
        ..Default::default()
    };
    document.rules.objective = Objective3d::SubsetSum;
    document.rules.target_volume = Some(0.001);
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    for case in data["cases"].as_array().unwrap() {
        let command = Nest3dEditorCommand::ImportTarget {
            format: case["format"].as_str().unwrap().into(),
            content: case["content"].as_str().unwrap().into(),
            id: data["id"].as_str().unwrap().into(),
            quantity: data["quantity"].as_u64().unwrap(),
            scale: data["scale"].as_f64().unwrap(),
        };
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
        let result = dispatch(&command, &session);
        if !case["accepted"].as_bool().unwrap() {
            assert!(result.is_err(), "{}", case["name"]);
            continue;
        }
        let outcome = result.unwrap();
        let [Nest3dMutation::CreateContainer(created)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected exactly one target creation") };
        assert_eq!(created.container.id, data["importedId"].as_str().unwrap());
        assert_eq!(u64::from(created.container.quantity), data["quantity"].as_u64().unwrap());
        let bounds = crate::scene::container_bounds(&created.container);
        for axis in 0..3 {
            assert_eq!(bounds.0[axis], data["expectedMin"][axis].as_f64().unwrap());
            assert_eq!(bounds.1[axis], data["expectedMax"][axis].as_f64().unwrap());
        }
        let mut next = document.clone();
        next.containers.push(created.container.clone());
        assert_eq!(next.parts, document.parts);
        assert!(crate::problem::Nest3dProblem::new(&next).unwrap().problem().validate().is_ok());
    }
}

#[test]
fn stock_controls_resolve_the_selected_copy_and_target() {
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let command = Nest3dEditorCommand::ChangePart { id: String::new(), field: "quantity".into(), value: "0".into(), expected_value: None };
    let outcome = run(&command, &["copy:carton-large#0".into()]).unwrap();
    let [Nest3dMutation::SetPartQuantity(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected stock removal by count") };
    assert_eq!((change.expected, change.quantity), (4, 0));
    assert!(run(&command, &["copy:carton-large#4".into()]).is_err());
    let target = &document.containers[0];
    let command = Nest3dEditorCommand::ChangeContainer { id: String::new(), field: "quantity".into(), value: (target.quantity + 1).to_string(), expected_value: None, expected_shape: None };
    let outcome = run(&command, &[format!("container:{}", target.id)]).unwrap();
    let [Nest3dMutation::SetContainerQuantity(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one guarded target quantity edit") };
    assert_eq!((&change.id, change.expected, change.quantity), (&target.id, target.quantity, target.quantity + 1));
}

#[test]
fn duplicate_uses_the_displayed_pose_and_keeps_waiting_copies_unplaced() {
    use crate::schema::snapshot::{Placement3d, Pose3d};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/spatial-duplicate-live.json")).unwrap();
    let id = fixture["part"].as_str().unwrap();
    let original = &fixture["picked"][0];
    let width = original["width"].as_f64().unwrap();
    let part = Part3d { id: id.into(), quantity: fixture["before"].as_u64().unwrap() as u32, shape: Shape3d::Box { width, depth: width, height: width }, ..Part3d::default() };
    let container = Container3d { id: "target".into(), ..Container3d::default() };
    let document = Nest3dSnapshot { parts: vec![part], containers: vec![container], ..Default::default() };
    let row = Placement3d { part_id: id.into(), copy: original["copy"].as_u64().unwrap() as u32, container_id: "target".into(), container_copy: 0, pinned: original["pinned"].as_bool().unwrap(), pose: Pose3d { x: original["x"].as_f64().unwrap(), ..Default::default() } };
    let keys = fixture["picked"].as_array().unwrap().iter().map(|copy| format!("copy:{id}#{}", copy["copy"].as_u64().unwrap())).collect();
    let command = Nest3dEditorCommand::Duplicate { keys };
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    let outcome = dispatch(&command, &Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: Some(1), preview_rows: Some(&[row]), preview_run: None, nest_run: None }).unwrap();
    let [Nest3dMutation::SetPartQuantity(quantity)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one atomic stock growth event") };
    assert_eq!(u64::from(quantity.quantity), fixture["after"].as_u64().unwrap());
    assert_eq!(u64::from(quantity.expected), fixture["before"].as_u64().unwrap());
    let [duplicate] = quantity.restore.as_slice() else { panic!("expected one packed duplicate") };
    let expected = &fixture["placed"][0];
    assert_eq!((u64::from(duplicate.copy), duplicate.pose.x, duplicate.pinned), (expected["copy"].as_u64().unwrap(), expected["x"].as_f64().unwrap(), expected["pinned"].as_bool().unwrap()));
}

#[test]
fn a_waiting_drag_leaf_is_admitted_without_writing_a_placement() {
    use crate::schema::{mutations::move_placements::MovePlacements, snapshot::Placement3d};
    use semio_os_kernel::ColdMutation;
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let row = Placement3d { part_id: "carton-large".into(), copy: 0, ..Default::default() };
    let op = Nest3dMutation::MovePlacements(MovePlacements { placements: vec![row] });
    let protocol::MutationAdmission::Admitted(outcome) = op.diff(&document).admit() else { panic!("a hold outside the targets must be admitted") };
    assert_eq!(semio_os_kernel::apply_diff_cold(outcome.diff(), &document).unwrap(), document);
}

#[test]
fn place_waiting_uses_explicit_target_and_guarded_single_copy() {
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.parts.iter_mut().find(|part| part.id == "carton-small").unwrap().quantity = 10_000;
    let mut config = Nest3dConfig::default();
    config.snapping = false;
    config.pin_on_drop = true;
    config.load_step = 0;
    let transient = Nest3dTransient::default();
    let selection = vec!["copy:carton-small#9999".to_owned()];
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &selection, window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let command = Nest3dEditorCommand::PlaceWaiting { key: selection[0].clone(), value: "euro-pallet#1; 12.5; 25; 300".into() };
    let outcome = dispatch(&command, &session).unwrap();
    let [Nest3dMutation::ChangePlacement(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one guarded placement") };
    assert!(change.expected.is_none());
    let row = change.replacement.as_ref().unwrap();
    assert_eq!((row.part_id.as_str(), row.copy, row.container_id.as_str(), row.container_copy), ("carton-small", 9999, "euro-pallet", 0));
    assert_eq!([row.pose.x, row.pose.y, row.pose.z], [12.5, 25.0, 300.0]);
    assert!(row.pinned);
    let displayed = vec![row.clone()];
    assert!(dispatch(&command, &Session { preview_rows: Some(&displayed), ..session }).is_err());
    let mut hidden = config.clone(); hidden.load_step = 1;
    assert!(dispatch(&command, &Session { config: &hidden, ..session }).is_err());
    let missing = Nest3dEditorCommand::PlaceWaiting { key: selection[0].clone(), value: "euro-pallet#2; 0; 0; 0".into() };
    assert!(dispatch(&missing, &session).is_err());
}

#[test]
fn grouped_placement_guard_refuses_peer_change_without_partial_apply() {
    use crate::schema::mutations::{change_placement::ChangePlacement, change_placements::ChangePlacements};
    use semio_os_kernel::ColdMutation;
    let document = crate::examples::mixed_carton_pallet::snapshot();
    assert!(document.placements.len() >= 2);
    let first = document.placements[0].clone();
    let second = document.placements[1].clone();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/guarded-transform.json")).unwrap();
    let delta = fixture["changes"][0]["replacement"].as_f64().unwrap() - fixture["changes"][0]["expected"].as_f64().unwrap();
    let mut a = first.clone(); a.pose.x += delta;
    let mut b = second.clone(); b.pose.x += delta;
    let op = Nest3dMutation::ChangePlacements(ChangePlacements { changes: vec![ChangePlacement { expected: Some(first), replacement: Some(a) }, ChangePlacement { expected: Some(second), replacement: Some(b) }] });
    let mut peer = document.clone(); peer.placements[1].pose.y += 1.0;
    assert!(!matches!(op.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_)));
    let protocol::MutationAdmission::Admitted(outcome) = op.diff(&document).admit() else { panic!("expected batch admission") };
    let next = semio_os_kernel::apply_diff_cold(outcome.diff(), &document).unwrap();
    let inverse = op.inverse(&document).unwrap();
    assert_eq!(inverse.len(), 1);
    let protocol::MutationAdmission::Admitted(undo) = inverse[0].diff(&next).admit() else { panic!("expected inverse admission") };
    let restored = semio_os_kernel::apply_diff_cold(undo.diff(), &next).unwrap();
    assert_eq!(restored, document);
}

#[test]
fn guarded_empty_and_unchanged_batches_have_no_inverse_even_when_rows_unsorted() {
    use crate::schema::mutations::{change_placement::ChangePlacement, change_placements::ChangePlacements};
    use semio_os_kernel::ColdMutation;
    let mut document = crate::examples::mixed_carton_pallet::snapshot(); document.placements.reverse();
    let row = document.placements[0].clone();
    for changes in [vec![], vec![ChangePlacement { expected: Some(row.clone()), replacement: Some(row.clone()) }]] {
        let op = Nest3dMutation::ChangePlacements(ChangePlacements { changes });
        assert!(op.inverse(&document).unwrap().is_empty());
    }
}

#[test]
fn linked_mesh_transform_is_refused_without_blocking_primitive_copies() {
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    let child = semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    document.parts.iter_mut().find(|part| part.id == "carton-small").unwrap().shape = Shape3d::MeshChild { child };
    let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
    let linked = vec!["copy:carton-small#0".into(), "copy:carton-large#0".into()];
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &linked, window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let command = Nest3dEditorCommand::Nudge { direction: "right".into(), far: false };
    assert!(dispatch(&command, &session).is_err());
    let primitive = vec!["copy:carton-large#0".into()];
    assert!(dispatch(&command, &Session { selection: &primitive, ..session }).is_ok());
}

#[test]
fn active_inventory_deletion_checks_the_authored_rows_it_removes() {
    use crate::schema::snapshot::{Obstacle, PlacementKey};
    use semio_os_kernel::ColdMutation;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-inventory-delete.json")).unwrap();
    let mut document = examples::mixed_carton_pallet::snapshot();
    let part_id = document.placements[0].part_id.clone();
    let container_id = document.placements[0].container_id.clone();
    let owner = document.parts.iter_mut().find(|row| row.id == part_id).unwrap();
    let waiting_copy = owner.quantity;
    owner.quantity += 1;
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    let mut preview = document.placements.clone();
    preview[0].pose.x += 1.0;
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: Some(&preview), preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
    for case in fixture["cases"].as_array().unwrap() {
        let part = case["target"] == "part";
        let command = if part { Nest3dEditorCommand::DeletePart { id: part_id.clone() } }
            else { Nest3dEditorCommand::DeleteContainer { id: container_id.clone() } };
        let outcome = dispatch(&command, &session).unwrap();
        let [operation] = outcome.emit.artifact_mutations.as_slice() else { panic!("guarded deletion") };
        let mut peer = document.clone();
        let part_index = peer.parts.iter().position(|row| row.id == part_id).unwrap();
        let container_index = peer.containers.iter().position(|row| row.id == container_id).unwrap();
        match (case["changed"].as_str().unwrap(), part) {
            ("owner", true) => peer.parts[part_index].label = Some("peer".into()),
            ("owner", false) => peer.containers[container_index].label = Some("peer".into()),
            ("placement", _) => peer.placements[0].pose.x += 2.0,
            ("reservation", _) => peer.waiting_reservations.push(PlacementKey { part_id: part_id.clone(), copy: waiting_copy }),
            ("obstacle", false) => peer.containers[container_index].obstacles.push(Obstacle { id: "peer".into(), x: 0.0, y: 0.0, z: 0.0, width: 1.0, depth: 1.0, height: 1.0 }),
            ("unrelated", _) => peer.rules.seed ^= 1,
            ("none", _) => {}
            _ => panic!("unknown inventory mutation fixture"),
        }
        let admitted = matches!(operation.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_));
        assert_eq!(admitted, case["allowed"].as_bool().unwrap(), "{case}");
    }
}

#[test]
fn metadata_edit_is_compact_and_guarded_against_peer_changes() {
    use crate::schema::{mutations::change_part::ChangePart, snapshot::Shape3d};
    use semio_os_kernel::ColdMutation;
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    let positions = vec![0.0,0.0,0.0, 10.0,0.0,0.0, 0.0,10.0,0.0, 0.0,0.0,10.0].repeat(1000);
    let indices = vec![0,2,1, 0,1,3, 0,3,2, 1,2,3];
    document.parts[0].shape = Shape3d::Mesh { positions, indices };
    let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let command = Nest3dEditorCommand::ChangePart { id: document.parts[0].id.clone(), field: "material".into(), value: "PETG".into(), expected_value: None };
    let outcome = dispatch(&command, &session).unwrap();
    let [op @ Nest3dMutation::SetPartMetadata(_)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected compact metadata") };
    let encoded = semio_framework_pack_json::to_json_string(op); assert!(!encoded.contains("positions")); assert!(encoded.len() < 2048);
    let mut peer = document.clone(); peer.parts[0].quantity += 1;
    let protocol::MutationAdmission::Admitted(diff) = op.diff(&peer).admit() else { panic!("quantity must coexist") };
    let edited = semio_os_kernel::apply_diff_cold(diff.diff(), &peer).unwrap();
    assert_eq!(edited.parts[0].shape, peer.parts[0].shape); assert_eq!(edited.parts[0].quantity, peer.parts[0].quantity); assert_eq!(edited.parts[0].material.as_deref(), Some("PETG"));
    let undo = op.inverse(&peer).unwrap(); assert_eq!(undo.len(), 1);
    let protocol::MutationAdmission::Admitted(diff) = undo[0].diff(&edited).admit() else { panic!("undo must apply") };
    assert_eq!(semio_os_kernel::apply_diff_cold(diff.diff(), &edited).unwrap(), peer);
    let mut conflicting = peer.clone(); conflicting.parts[0].label = Some("peer".into());
    assert!(!matches!(op.diff(&conflicting).admit(), protocol::MutationAdmission::Admitted(_)));
    let mut stale = document.parts[0].clone(); stale.shape = Shape3d::Box { width: 5.0, depth: 6.0, height: 7.0 };
    let shape_op = Nest3dMutation::ChangePart(ChangePart { id: stale.id, expected: document.parts[0].shape.clone(), shape: stale.shape });
    let protocol::MutationAdmission::Admitted(diff) = shape_op.diff(&edited).admit() else { panic!("shape edit must apply") };
    let after_shape = semio_os_kernel::apply_diff_cold(diff.diff(), &edited).unwrap();
    assert_eq!(after_shape.parts[0].material.as_deref(), Some("PETG")); assert_eq!(after_shape.parts[0].quantity, edited.parts[0].quantity);
    assert!(!matches!(shape_op.diff(&after_shape).admit(), protocol::MutationAdmission::Admitted(_)));
    assert!(shape_op.inverse(&after_shape).unwrap().is_empty());
    let undo = shape_op.inverse(&edited).unwrap().pop().unwrap();
    let protocol::MutationAdmission::Admitted(diff) = undo.diff(&after_shape).admit() else { panic!("shape undo must apply") };
    assert_eq!(semio_os_kernel::apply_diff_cold(diff.diff(), &after_shape).unwrap(), edited);
}

#[test]
fn container_metadata_is_compact_and_preserves_geometry_and_obstacles() {
    use crate::schema::{mutations::change_container::ChangeContainer, snapshot::{ContainerShape3d, mesh_source_id}};
    use semio_os_kernel::ColdMutation;
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    let positions = vec![0.0,0.0,0.0, 10.0,0.0,0.0, 0.0,10.0,0.0, 0.0,0.0,10.0].repeat(1000);
    let indices = vec![0,2,1, 0,1,3, 0,3,2, 1,2,3];
    let source_id = mesh_source_id(&positions, &indices);
    document.containers[0].shape = ContainerShape3d::Mesh { positions, indices, source_id, scale: [1.0; 3] };
    let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
    let command = Nest3dEditorCommand::ChangeContainer { id: document.containers[0].id.clone(), field: "material".into(), value: "steel".into(), expected_value: None, expected_shape: None };
    let outcome = dispatch(&command, &session).unwrap();
    let [op @ Nest3dMutation::SetContainerMetadata(_)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected compact metadata") };
    let encoded = semio_framework_pack_json::to_json_string(op); assert!(!encoded.contains("positions")); assert!(!encoded.contains("obstacles")); assert!(encoded.len() < 2048);
    let mut peer = document.clone(); peer.containers[0].quantity += 1;
    let protocol::MutationAdmission::Admitted(diff) = op.diff(&peer).admit() else { panic!("quantity must coexist") };
    let edited = semio_os_kernel::apply_diff_cold(diff.diff(), &peer).unwrap();
    assert_eq!(edited.containers[0].shape, peer.containers[0].shape); assert_eq!(edited.containers[0].obstacles, peer.containers[0].obstacles); assert_eq!(edited.containers[0].quantity, peer.containers[0].quantity); assert_eq!(edited.containers[0].material.as_deref(), Some("steel"));
    let undo = op.inverse(&peer).unwrap(); assert_eq!(undo.len(), 1);
    let protocol::MutationAdmission::Admitted(diff) = undo[0].diff(&edited).admit() else { panic!("undo must apply") };
    assert_eq!(semio_os_kernel::apply_diff_cold(diff.diff(), &edited).unwrap(), peer);
    let mut conflicting = peer.clone(); conflicting.containers[0].label = Some("peer".into());
    assert!(!matches!(op.diff(&conflicting).admit(), protocol::MutationAdmission::Admitted(_)));
    let shape_op = Nest3dMutation::ChangeContainer(ChangeContainer {
        id: document.containers[0].id.clone(),
        expected: document.containers[0].shape.clone(),
        shape: ContainerShape3d::Box { width: 50.0, depth: 60.0, height: 70.0 },
    });
    let protocol::MutationAdmission::Admitted(diff) = shape_op.diff(&edited).admit() else { panic!("shape edit must apply") };
    let after_shape = semio_os_kernel::apply_diff_cold(diff.diff(), &edited).unwrap();
    assert_eq!(after_shape.containers[0].material.as_deref(), Some("steel")); assert_eq!(after_shape.containers[0].quantity, edited.containers[0].quantity);
}

#[test]
fn editor_frames_the_scaled_linked_target() {
    fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
        semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-target-scale.json")).unwrap();
    let target = Container3d {
        id: "linked".into(),
        quantity: 1,
        shape: ContainerShape3d::MeshChild { child: decode(&fixture["child"]), scale: decode(&fixture["after"]) },
        ..Default::default()
    };
    let document = Nest3dSnapshot { containers: vec![target], ..Default::default() };
    let mut children = scene::ViewerChildMeshes::default();
    children.containers.insert("linked".into(), scene::ViewerChildMesh {
        revision: [2; 32],
        positions: decode(&fixture["positions"]),
        indices: decode(&fixture["indices"]),
    });
    let bounds = scene::paint::extent(&document, &[], Some(&children));
    let orbit = orbit_of(&document, &[], &Nest3dConfig::default(), Some(&children));
    assert_eq!(orbit.target, [0, 1, 2].map(|axis| bounds.0[axis] / 2.0 + bounds.1[axis] / 2.0));
}

#[test]
fn oversized_waiting_selection_is_refused_before_group_transforms() {
    let mut document = crate::examples::mixed_carton_pallet::snapshot();
    document.parts.truncate(1);
    document.parts[0].quantity = 500;
    document.placements.clear();
    let ids: Vec<_> = (0..201).map(|copy| crate::scene::key_id(&crate::schema::snapshot::PlacementKey { part_id: document.parts[0].id.clone(), copy })).collect();
    assert!(operations::waiting_selection_exceeds_limit(&document, &[], &ids));
    assert!(!operations::waiting_selection_exceeds_limit(&document, &[], &ids[..200]));
    let mut duplicate = ids[..200].to_vec();
    duplicate.push(ids[0].clone());
    assert!(!operations::waiting_selection_exceeds_limit(&document, &[], &duplicate));
    let config = Nest3dConfig::default();
    let transient = Nest3dTransient::default();
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &ids, window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: Some(&[]), preview_run: None, nest_run: None };
    let move_all = Nest3dEditorCommand::TranslateSelection { ids: vec![], dx: 1.0, dy: 0.0, dz: 0.0, phase: None, reason: None };
    assert!(dispatch(&move_all, &session).is_err());
    assert!(dispatch(&Nest3dEditorCommand::Duplicate { keys: vec![] }, &session).is_err());
}

#[path = "🔗️linked-member.rs"]
mod linked_member;

#[test]
fn running_stock_quantity_keeps_pinned_copies_and_reservations() {
    use schema::snapshot::{Placement3d, PlacementKey};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-pins.json")).unwrap();
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    for case in fixture["cases"].as_array().unwrap() {
        let mut document = Nest3dSnapshot::default();
        document.parts = ["item", "other"].into_iter().map(|id| Part3d { id: id.into(), quantity: 4, ..Default::default() }).collect();
        let part_id = case["part"].as_str().unwrap().to_string();
        let copy = case["copy"].as_u64().unwrap() as u32;
        match case["state"].as_str().unwrap() {
            "reserved" => document.waiting_reservations.push(PlacementKey { part_id, copy }),
            state => document.placements.push(Placement3d { part_id, copy, pinned: state == "pinned", ..Default::default() }),
        }
        for objective in [Objective3d::MinimiseCount, Objective3d::SubsetSum] {
            document.rules.objective = objective;
            for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
                let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(locale), preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
                let command = Nest3dEditorCommand::ChangePart { id: "item".into(), field: "quantity".into(), value: case["quantity"].to_string(), expected_value: Some("4".into()) };
                match dispatch(&command, &session) {
                    Err(fault) => { assert!(case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(fault.code.as_str(), fixture["code"].as_str().unwrap()); assert_eq!(fault.message, fixture[key].as_str().unwrap()); }
                    Ok(outcome) => { assert!(!case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(outcome.emit.artifact_mutations.len(), usize::from(case["quantity"].as_u64().unwrap() != 4)); }
                }
                let stale = Nest3dEditorCommand::ChangePart { id: "item".into(), field: "quantity".into(), value: case["quantity"].to_string(), expected_value: Some("3".into()) };
                let fault = match dispatch(&stale, &session) { Err(fault) => fault, Ok(_) => panic!("stale draft must be refused") };
                assert_eq!(fault.code.as_str(), "nest3d.quantity.stale");
            }
        }
    }
}

#[test]
fn running_target_quantity_preserves_pins_on_removed_copies() {
    use schema::snapshot::Placement3d;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-pins.json")).unwrap();
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    for case in fixture["targetCases"].as_array().unwrap() {
        let mut document = Nest3dSnapshot::default();
        document.containers = ["target", "other"].into_iter().map(|id| Container3d { id: id.into(), shape: ContainerShape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, quantity: 4, ..Default::default() }).collect();
        document.placements.push(Placement3d { part_id: "item".into(), container_id: case["container"].as_str().unwrap().into(), container_copy: case["copy"].as_u64().unwrap() as u32, pinned: case["pinned"].as_bool().unwrap(), ..Default::default() });
        for objective in [Objective3d::MinimiseCount, Objective3d::SubsetSum] {
            document.rules.objective = objective;
            for (locale, key) in [(Locale::En, "targetEn"), (Locale::De, "targetDe")] {
                let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(locale), preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
                let command = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "quantity".into(), value: case["quantity"].to_string(), expected_value: Some("4".into()), expected_shape: None };
                match dispatch(&command, &session) {
                    Err(fault) => { assert!(case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(fault.code.as_str(), fixture["code"].as_str().unwrap()); assert_eq!(fault.message, fixture[key].as_str().unwrap()); }
                    Ok(outcome) => { assert!(!case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(outcome.emit.artifact_mutations.len(), usize::from(case["quantity"].as_u64().unwrap() != 4)); }
                }
                let stale = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "quantity".into(), value: case["quantity"].to_string(), expected_value: Some("3".into()), expected_shape: None };
                let fault = match dispatch(&stale, &session) { Err(fault) => fault, Ok(_) => panic!("stale draft must be refused") };
                assert_eq!(fault.code.as_str(), "nest3d.quantity.stale");
                let geometry = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "width".into(), value: "12".into(), expected_value: None, expected_shape: None };
                assert!(dispatch(&geometry, &session).is_ok(), "target geometry remains adjustable");
            }
        }
    }
}

#[test]
fn running_stock_and_target_deletion_keep_authored_pins() {
    use schema::snapshot::{Placement3d, PlacementKey};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-pins.json")).unwrap();
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    for case in fixture["deleteCases"].as_array().unwrap() {
        let mut document = Nest3dSnapshot::default();
        document.parts = ["item", "other"].into_iter().map(|id| Part3d { id: id.into(), quantity: 1, ..Default::default() }).collect();
        document.containers = ["target", "other"].into_iter().map(|id| Container3d { id: id.into(), quantity: 1, ..Default::default() }).collect();
        let part = if case["kind"] == "part" { case["owner"].as_str().unwrap() } else { "item" };
        let target = if case["kind"] == "target" { case["owner"].as_str().unwrap() } else { "target" };
        match case["state"].as_str().unwrap() {
            "reserved" => document.waiting_reservations.push(PlacementKey { part_id: part.into(), copy: 0 }),
            state => document.placements.push(Placement3d { part_id: part.into(), container_id: target.into(), pinned: state == "pinned", ..Default::default() }),
        }
        for objective in [Objective3d::MinimiseCount, Objective3d::SubsetSum] {
            document.rules.objective = objective;
            for (locale, suffix) in [(Locale::En, "En"), (Locale::De, "De")] {
                let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(locale), preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
                let (command, key) = if case["kind"] == "part" { (Nest3dEditorCommand::DeletePart { id: "item".into() }, format!("deletePart{suffix}")) } else { (Nest3dEditorCommand::DeleteContainer { id: "target".into() }, format!("deleteTarget{suffix}")) };
                match dispatch(&command, &session) {
                    Err(fault) => { assert!(case["blocked"].as_bool().unwrap(), "{case}"); assert_eq!(fault.code.as_str(), fixture["code"].as_str().unwrap()); assert_eq!(fault.message, fixture[key.as_str()].as_str().unwrap()); }
                    Ok(outcome) => { assert!(!case["blocked"].as_bool().unwrap(), "{case}"); assert_eq!(outcome.emit.artifact_mutations.len(), 1); }
                }
            }
        }
    }
}

#[test]
fn deleting_an_unknown_owner_keeps_its_existing_diagnostic() {
    for (command, code) in [(Nest3dEditorCommand::DeletePart { id: "missing".into() }, "nest3d.part.unknown"), (Nest3dEditorCommand::DeleteContainer { id: "missing".into() }, "nest3d.container.unknown")] {
        let fault = match run(&command, &[]) { Err(fault) => fault, Ok(_) => panic!("unknown owner") };
        assert_eq!(fault.code.as_str(), code);
    }
}

#[test]
fn active_fill_remains_a_noop_when_preview_is_unavailable() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/preview-demand.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|row| row["command"] == "FillRemaining" && row["run"] == "fill").unwrap();
    assert_eq!(case["demand"], "none");
    let document = Nest3dSnapshot::default();
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Fill) };
    let outcome = dispatch(&Nest3dEditorCommand::FillRemaining, &session).unwrap();
    assert!(outcome.emit.effects.is_empty() && outcome.emit.artifact_mutations.is_empty());
}
