//! 🧪️ The command bridge, the pure reducer and the manifest.

use super::*;
use semio_framework_value::DslValue;
use semio_plugin::ArtifactEditor;

fn run(command: &Nest3dEditorCommand, selection: &[String]) -> Result<Outcome, Fault> {
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let (config, transient) = (Nest3dConfig::default(), Nest3dTransient::default());
    dispatch(command, &Session { document: &document, config: &config, transient: &transient, selection, window_id: Some("window"), locale: Some(Locale::De) })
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
    let lift = Nest3dEditorCommand::TranslateSelection { ids: vec!["carton-large#0".into()], dx: 0.0, dy: 0.0, dz: 0.3 };
    assert_eq!(run(&lift, &[]).unwrap().emit.artifact_mutations.len(), 0, "a snapped carton settles back under gravity");
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let (config, transient) = (Nest3dConfig { snapping: false, ..Default::default() }, Nest3dTransient::default());
    let outcome = dispatch(&lift, &Session { document: &document, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::De) }).unwrap();
    let [Nest3dMutation::MovePlacements(moved)] = outcome.emit.artifact_mutations.as_slice() else { panic!("one move: {:?}", outcome.emit.artifact_mutations) };
    assert_eq!(moved.placements[0].pose.z, 300.0);
}

#[test]
fn fields_are_validated_before_a_mutation_is_written() {
    let change = |field: &str, value: &str| run(&Nest3dEditorCommand::ChangePart { id: "carton-large".into(), field: field.into(), value: value.into() }, &[]);
    assert_eq!(change("quantity", "5").unwrap().emit.artifact_mutations.len(), 1);
    assert_eq!(change("quantity", "4").unwrap().emit.artifact_mutations.len(), 0, "unchanged writes nothing");
    assert!(change("mass", "-1").is_err());
    assert!(change("orientation", "sideways").is_err());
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
        start_action: "nest-start",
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
    assert!(measured_between(&Nest3dSnapshot::default(), &["a#0".into(), "a#1".into()]).is_empty());
}

#[test]
fn the_gizmo_stands_in_the_middle_of_the_selection_in_scene_metres() {
    let document = crate::examples::mixed_carton_pallet::snapshot();
    let lane = |tool: &str, selection: &[String]| {
        let config = Nest3dConfig { active_tool: tool.into(), ..Default::default() };
        serde_json::from_str::<serde_json::Value>(&windows::layout::selection_json(&document, &config, selection)).unwrap()
    };
    let armed = lane(tools::transform::TOOL_ID, &["carton-large#0".into()]);
    assert_eq!((armed["gumballActive"].as_bool(), armed["transformMode"].as_str()), (Some(true), Some("transform")));
    let centre: Vec<f64> = armed["gumballTarget"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    assert!(centre.iter().zip([0.3, 0.2, 0.15]).all(|(actual, expected)| (actual - expected).abs() < 1e-9), "{centre:?}");
    for idle in [lane(tools::measure::TOOL_ID, &["carton-large#0".into()]), lane(tools::transform::TOOL_ID, &[])] {
        assert_eq!((idle["gumballActive"].as_bool(), idle["gumballTarget"].is_null()), (Some(false), true));
    }
}

#[test]
fn a_tick_refreshes_every_window_of_the_document() {
    let windows = [windows::layout::WINDOW, windows::parts::WINDOW, windows::containers::WINDOW, windows::report::WINDOW];
    assert_eq!(tools::nest::run_definition(&windows).windows, windows);
}
