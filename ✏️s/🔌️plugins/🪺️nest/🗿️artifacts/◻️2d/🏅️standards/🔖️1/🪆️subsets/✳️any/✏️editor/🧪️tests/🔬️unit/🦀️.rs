//! 🧪️ The command bridge, the pure reducer and the manifest.

use super::*;
use semio_framework_value::DslValue;
use semio_plugin::ArtifactEditor;

fn document() -> Nest2dSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).expect("scene fixture");
    semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

fn run(command: &Nest2dEditorCommand, document: &Nest2dSnapshot, transient: &Nest2dTransient, selection: &[String]) -> Result<Outcome, Fault> {
    let config = Nest2dConfig::default();
    dispatch(command, &Session { document, config: &config, transient, selection, window_id: Some("window"), locale: Some(Locale::En) })
}

#[test]
fn every_action_maps_to_the_command_with_its_own_id() {
    for id in NEST_2D_RETAINED_TOOL_IDS {
        let command = Nest2dEditor::command_from_action(id, &mut None::<DslValue>, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(nest2d_command_id(&command), *id);
    }
    assert_eq!(NEST_2D_ACTIONS.len(), NEST_2D_RETAINED_TOOL_IDS.len());
}

#[test]
fn every_keybinding_names_a_declared_action_once_per_chord() {
    let mut chords = std::collections::BTreeSet::new();
    for (chord, action) in editor_assembly::KEYBINDINGS {
        assert!(chords.insert(chord), "{chord} bound twice");
        assert!(NEST_2D_RETAINED_TOOL_IDS.contains(action), "{action}");
    }
}

#[test]
fn a_nudge_moves_the_selection_as_one_move_mutation() {
    let outcome = run(&Nest2dEditorCommand::Nudge { direction: "right".into(), far: true }, &document(), &Nest2dTransient::default(), &["a#0".into(), "b#0".into()]).unwrap();
    assert_eq!(outcome.emit.artifact_mutations.len(), 1);
    let Nest2dMutation::MovePlacements(moved) = &outcome.emit.artifact_mutations[0] else { panic!("expected a move") };
    assert_eq!(moved.placements.iter().map(|placement| placement.pose.x).collect::<Vec<_>>(), vec![10.0, 15.0]);
}

#[test]
fn a_drag_on_the_canvas_holds_then_drops_and_pins() {
    let document = document();
    let fit = scene::fit(&document);
    let [x, y] = fit.canvas([1.0, 1.0]);
    let pressed = run(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &document, &Nest2dTransient::default(), &[]).unwrap();
    assert!(pressed.emit.artifact_mutations.is_empty(), "a press writes nothing durable");
    assert_eq!(pressed.presence, vec![Nest2dPresenceMutation::SetHeld { keys: vec!["a#0".into()] }]);
    let held = Nest2dTransient { drag_keys: vec!["a#0".into()], drag_from: vec![1.0, 1.0], drag_to: vec![1.0, 1.0], measure: Vec::new(), turn: Vec::new(), drop: Vec::new() };
    let [x, y] = fit.canvas([61.0, 31.0]);
    let released = run(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &document, &held, &["a#0".into()]).unwrap();
    assert_eq!(released.emit.artifact_mutations.len(), 1, "one history entry");
    let cancelled = run(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: true }, &document, &held, &["a#0".into()]).unwrap();
    assert!(cancelled.emit.artifact_mutations.is_empty());
}

#[test]
fn fields_are_validated_before_a_mutation_is_written() {
    let document = document();
    let change = |field: &str, value: &str| run(&Nest2dEditorCommand::ChangePart { id: "a".into(), field: field.into(), value: value.into() }, &document, &Nest2dTransient::default(), &[]);
    assert_eq!(change("quantity", "5").unwrap().emit.artifact_mutations.len(), 1);
    assert_eq!(change("quantity", "3").unwrap().emit.artifact_mutations.len(), 0, "unchanged writes nothing");
    assert!(change("quantity", "0").is_err());
    assert!(change("orientation", "sideways").is_err());
    assert_eq!(parse_orientation("list:0,180").unwrap(), Nest2dOrientation::List(Nest2dListOrientation { degrees: vec![0.0, 180.0] }));
}

#[test]
fn a_report_export_needs_a_language() {
    let document = document();
    let config = Nest2dConfig::default();
    let transient = Nest2dTransient::default();
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], window_id: None, locale: None };
    assert!(dispatch(&Nest2dEditorCommand::ExportReport { format: "txt".into(), language: String::new() }, &session).is_err());
    assert!(dispatch(&Nest2dEditorCommand::ExportReport { format: "txt".into(), language: "de".into() }, &session).is_ok());
}

#[test]
fn a_json_import_replaces_the_document_once() {
    let next = document();
    let content = semio_framework_pack_json::to_json_string(&next);
    let command = Nest2dEditorCommand::ImportDocument { format: "json".into(), content };
    let empty = Nest2dSnapshot::default();
    assert_eq!(run(&command, &empty, &Nest2dTransient::default(), &[]).unwrap().emit.artifact_mutations.len(), 1);
    assert_eq!(run(&command, &next, &Nest2dTransient::default(), &[]).unwrap().emit.artifact_mutations.len(), 0);
}

#[test]
fn a_press_on_the_knob_starts_a_turn_and_the_release_writes_one_mutation() {
    let document = document();
    let fit = scene::fit(&document);
    let selection = vec!["a#1".to_string()];
    let handle = scene::rotate_handle(&scene::shapes(&document), &selection.iter().filter_map(|id| operations::parse_instance(id)).collect(), fit.scale).expect("a handle");
    let [x, y] = fit.canvas(handle.knob);
    let pressed = run(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &document, &Nest2dTransient::default(), &selection).unwrap();
    assert!(pressed.emit.artifact_mutations.is_empty());
    let [Nest2dTransientMutation::SetGesture(gesture)] = pressed.transient.as_slice() else { panic!("expected a gesture") };
    assert_eq!(gesture.turn, handle.pivot.to_vec());
    let held = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_from: gesture.drag_from.clone(), drag_to: gesture.drag_to.clone(), turn: gesture.turn.clone(), ..Nest2dTransient::default() };
    let [x, y] = fit.canvas([handle.pivot[0] - 10.0, handle.pivot[1]]);
    let released = run(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &document, &held, &selection).unwrap();
    let [Nest2dMutation::MovePlacements(moved)] = released.emit.artifact_mutations.as_slice() else { panic!("expected one move") };
    assert_eq!(moved.placements[0].pose.angle, 90.0);
}

#[test]
fn a_part_dropped_from_the_parts_window_is_placed_under_the_pointer() {
    let document = document();
    let world = scene::fit(&document).canvas([70.0, 30.0]);
    let command = Nest2dEditorCommand::CanvasDrop { x: world[0] + 400.0, y: world[1] + 300.0, width: 800.0, height: 600.0, data: r#"{"partId":"a"}"#.into() };
    let outcome = run(&command, &document, &Nest2dTransient::default(), &[]).unwrap();
    let [Nest2dMutation::MovePlacements(moved)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one move") };
    assert_eq!((moved.placements[0].part_id.as_str(), moved.placements[0].copy, moved.placements[0].pinned), ("a", 2, true));
    let foreign = Nest2dEditorCommand::CanvasDrop { x: 0.0, y: 0.0, width: 800.0, height: 600.0, data: "{}".into() };
    assert!(run(&foreign, &document, &Nest2dTransient::default(), &[]).is_err());
}

#[test]
fn the_file_picker_answers_with_the_import_action_and_the_file_name_names_the_format() {
    let outcome = run(&Nest2dEditorCommand::RequestImport { format: String::new() }, &document(), &Nest2dTransient::default(), &[]).unwrap();
    let [semio_framework::kernel::Effect::RequestFileOpen { import_action, accept, .. }] = outcome.emit.effects.as_slice() else { panic!("expected a picker") };
    assert_eq!(import_action, "import-document");
    for extension in [".json", ".svg", ".dxf", ".csv"] {
        assert!(accept.contains(extension), "{accept}");
    }
    let mut args = None::<DslValue>;
    let picked = semio_framework_pack_json::object([("payload".into(), semio_framework_pack_json::Value::String("text".into())), ("name".into(), semio_framework_pack_json::Value::String("part.SVG".into()))]);
    args.replace(semio_framework_pack_json::to_dsl_value(&picked));
    let command = Nest2dEditor::command_from_action("import-document", &mut args, &mut None).unwrap();
    assert_eq!(command, Nest2dEditorCommand::ImportDocument { format: "svg".into(), content: "text".into() });
}

#[test]
fn every_ephemeral_change_rides_a_declared_publication_lane() {
    use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationLane};
    let document = document();
    let [x, y] = scene::fit(&document).canvas([1.0, 1.0]);
    let selection = vec!["a#0".to_string()];
    let commands = [
        Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false },
        Nest2dEditorCommand::CanvasPointerMove { x, y },
        Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false },
        Nest2dEditorCommand::SelectStep { forward: true },
        Nest2dEditorCommand::SelectStep { forward: false },
        Nest2dEditorCommand::CancelGesture,
        Nest2dEditorCommand::CanvasDragLeave,
        Nest2dEditorCommand::SetTool { tool: "measure".into() },
    ];
    let held = Nest2dTransient { drag_keys: selection.clone(), drag_from: vec![1.0, 1.0], drag_to: vec![1.0, 1.0], ..Nest2dTransient::default() };
    for command in &commands {
        let outcome = run(command, &document, &held, &selection).unwrap();
        let id = nest2d_command_id(command);
        let lanes = <Nest2dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == id).expect("a contract").lanes;
        assert!(outcome.presence.is_empty() || lanes.contains(&ArtifactToolPublicationLane::Presence), "{id}");
        assert!(outcome.transient.is_empty() || lanes.contains(&ArtifactToolPublicationLane::Transient), "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<Nest2dEditor>>(create_nest2d_editor).await;
}

#[path = "../../../../../../../../../🧪️tests/🪢️app-run/🦀️.rs"]
mod app_run;

/// 🗄️ 48 cabinet panels: a layout of several provisional operations.
#[semio_framework_async_macros::async_test]
async fn a_finalized_run_is_one_history_entry_in_the_mounted_editor() {
    let mut document = crate::examples::cabinet_panels::document();
    document.rules.work_limit = Some(400);
    let copies = document.parts.iter().map(|part| part.quantity as usize).sum();
    let run = app_run::NestAppRun::<semio_plugin::EditorApp<Nest2dEditor>> {
        manifest: || semio_plugin::App { definition: create_nest2d_editor(), examples: Vec::new() },
        window: "layout-1",
        window_kind: modes::edit::windows::layout::WINDOW,
        load: Nest2dEditorCommand::ImportDocument { format: "json".into(), content: semio_framework_pack_json::to_json_string(&document) },
        start_action: "nest-start",
        placed: |document| document.placements.len(),
        expected: copies,
    };
    app_run::assert_run_is_one_history_entry(run, 9_200).await;
}

fn tools_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🛠️tools/🔣️.json")).expect("tool fixture")
}

#[test]
fn the_tool_the_shell_armed_outranks_the_stored_one() {
    for row in tools_fixture()["armed"].as_array().expect("rows") {
        let stored = Nest2dConfig { active_tool: row["stored"].as_str().expect("stored").into(), ..Nest2dConfig::default() };
        assert_eq!(armed(&stored, row["shell"].as_str()).active_tool, row["active"].as_str().expect("active"), "{row}");
    }
}

#[test]
fn a_click_with_the_pin_tool_toggles_the_pin_and_drags_nothing() {
    let document = document();
    let config = Nest2dConfig { active_tool: "pin".into(), ..Nest2dConfig::default() };
    let transient = Nest2dTransient::default();
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En) };
    let [x, y] = scene::fit(&document).canvas([1.0, 1.0]);
    let pressed = dispatch(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &session).unwrap();
    assert!(pressed.presence.is_empty() && pressed.emit.artifact_mutations.is_empty());
    let released = dispatch(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &session).unwrap();
    assert_eq!(released.emit.artifact_mutations.len(), 1);
}

#[test]
fn a_file_the_host_sends_in_chunks_imports_as_the_whole_file() {
    use semio_framework::kernel::{import_chunk_arguments, ImportArguments, ImportChunk, ImportStaging, IMPORT_STAGING_MAXIMUM_BYTES};
    let pieces = ["0\nSECTION\n", "2\nENTITIES — ü\n", "0\nEOF\n"];
    let admit = |staging: &mut ImportStaging, payload: String, chunk: usize, chunk_count: usize| staging.admit_args(Some(&import_chunk_arguments("part.dxf", &ImportChunk { payload, chunk, chunk_count }, None)), IMPORT_STAGING_MAXIMUM_BYTES).expect("admitted");
    let command = |arguments: ImportArguments| {
        let ImportArguments::Whole(arguments) = arguments else { panic!("expected the whole file") };
        Nest2dEditor::command_from_action("import-document", &mut Some(arguments), &mut None).expect("command")
    };
    let mut staging = ImportStaging::default();
    for (chunk, piece) in pieces.iter().enumerate().take(pieces.len() - 1) {
        assert!(matches!(admit(&mut staging, piece.to_string(), chunk, pieces.len()), ImportArguments::Staged { .. }));
    }
    let last = admit(&mut staging, pieces[2].into(), 2, pieces.len());
    assert_eq!(command(last), command(admit(&mut ImportStaging::default(), pieces.concat(), 0, 1)));
}

#[test]
fn the_add_tools_create_a_sheet_and_a_part_on_the_canvas() {
    let document = document();
    let fit = scene::fit(&document);
    let release = |tool: &str, from: [f64; 2], to: [f64; 2]| {
        let config = Nest2dConfig { active_tool: tool.into(), ..Nest2dConfig::default() };
        let transient = Nest2dTransient { measure: from.to_vec(), ..Nest2dTransient::default() };
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En) };
        let [x, y] = fit.canvas(to);
        dispatch(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &session).unwrap().emit.artifact_mutations
    };
    let sheet = release("add-stock", [0.0, 0.0], [600.0, 400.0]);
    assert!(matches!(sheet.as_slice(), [Nest2dMutation::CreateStock(_)]), "{sheet:?}");
    let part = release("add-part", [1.0, 1.0], [1.0, 1.0]);
    assert!(matches!(part.first(), Some(Nest2dMutation::CreatePart(_))), "{part:?}");
}
