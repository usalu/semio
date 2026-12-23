//! 🧪️ Editor laws — the manifest shape, the action roster, the typed command channel, and the
//! per-pane dispatch every command owes its own window.

use crate::editor::grid2d::modes::edit;
use crate::editor::grid2d::modes::edit::tools::fill as fill_tool;
use crate::{editor::grid2d::modes::edit::windows::grid, editor::grid2d::modes::edit::windows::preview};
use crate::{editor::grid2d::window, editor::grid2d::window::Grid2dWindowConfig};
use crate::{Grid2dMutation, Grid2dSnapshot, WFC_GRID2D_DIALECT, WFC_GRID2D_DOCUMENT_SCHEMA};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Editor;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::NoConfig;
use semio_plugin::PluginApp;
use semio_plugin::ViewModel;
use crate::editor::grid2d::*;
use crate::schema::snapshot::{WfcColor, WfcTile2d, WfcTileMedia2d};

#[test]
fn the_editor_builds_a_definition_for_the_editor_role() {
    let definition = create_grid2d_editor();
    assert_eq!(definition.role, semio_plugin::AppRole::Editor);
    assert_eq!(definition.dialect, WFC_GRID2D_DIALECT.into());
}

#[test]
fn the_editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Grid2dEditor as ArtifactEditor>::DIALECT, WFC_GRID2D_DIALECT);
    assert_eq!(<Grid2dEditor as ArtifactEditor>::DOCUMENT_SCHEMA, WFC_GRID2D_DOCUMENT_SCHEMA);
}

#[test]
fn the_editor_declares_both_panes_and_a_fifty_fifty_row_layout() {
    let definition = create_grid2d_editor();
    assert!(definition.window_kinds.iter().any(|window| window.id == grid::WINDOW_KIND_ID));
    assert!(definition.window_kinds.iter().any(|window| window.id == preview::WINDOW_KIND_ID));
    let layout = semio_framework_pack_json::to_json_string(&edit::layout());
    assert!(layout.contains(grid::WINDOW_KIND_ID) && layout.contains(preview::WINDOW_KIND_ID), "{layout}");
    assert_eq!(layout.matches("\"size\":0.5").count(), 2, "the two panes share the row evenly: {layout}");
}

#[test]
fn both_panes_are_localized_en_and_de() {
    let definition = create_grid2d_editor();
    let grid_window = definition.window_kinds.iter().find(|window| window.id == grid::WINDOW_KIND_ID).expect("grid pane");
    assert_eq!(grid_window.label, semio_ui_locale::LocalizedLabel::native("Grid", "Raster"));
    let preview_window = definition.window_kinds.iter().find(|window| window.id == preview::WINDOW_KIND_ID).expect("preview pane");
    assert_eq!(preview_window.label, semio_ui_locale::LocalizedLabel::native("Preview", "Vorschau"));
}


/// 🔎️ One declared verb of the built manifest, whether it is an app command or a window action: its staged arguments, palette visibility and interactive classification.
fn declared_verb(definition: &semio_plugin::AppDefinition, id: &str) -> Option<(Vec<semio_plugin::ActionArgDef>, bool, InteractiveJobClassification)> {
    definition.commands.iter().find(|command| command.id == id).map(|command| (command.args.clone(), command.in_palette, command.semantics.execution.interactive_job)).or_else(|| definition.window_kinds.iter().flat_map(|window| window.actions.iter()).find(|action| action.id == id).map(|action| (action.args.clone(), action.in_palette, action.semantics.execution.interactive_job))).or_else(|| definition.actions.iter().find(|action| action.id == id).map(|action| (action.args.clone(), action.in_palette, action.semantics.execution.interactive_job)))
}

#[test]
fn the_grid_pane_declares_every_mutation_action_as_a_migrated_verb() {
    let definition = create_grid2d_editor();
    let window = definition.window_kinds.iter().find(|window| window.id == grid::WINDOW_KIND_ID).expect("grid pane");
    for id in crate::mutations::KINDS.iter().filter(|kind| **kind != "replace-content") {
        assert!(declared_verb(&definition, id).is_some(), "{id} is not clickable in the grid pane");
    }
    assert!(!window.actions.iter().any(|action| action.kind == semio_plugin::ActionKind::Mutation && action.id != "pick-cell"), "the grid mutations are whole-artifact commands");
    for action in &window.actions {
        assert_eq!(action.semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "{} would be hard-dead in the interactive app", action.id);
    }
    for command in &definition.commands {
        assert_eq!(command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "{} would be hard-dead in the interactive app", command.id);
    }
}

#[test]
fn completion_is_app_scoped_for_a_fill_started_from_the_grid() {
    let definition = create_grid2d_editor();
    let completion = definition.actions.iter().find(|action| action.id == "commit-fill").expect("app owns fill completion");
    assert!(!completion.in_palette);
    assert_eq!(completion.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    assert!(!definition.window_kinds.iter().any(|window| window.actions.iter().any(|action| action.id == "commit-fill")));
    let route = super::GRID2D_PUBLICATION_CONTRACTS.iter().find(|route| route.tool_id == "commit-fill").unwrap();
    assert_eq!(route.lanes, &[ArtifactToolPublicationLane::Transient]);
}

#[test]
fn the_preview_pane_owns_the_solve_verb() {
    let definition = create_grid2d_editor();
    let window = definition.window_kinds.iter().find(|window| window.id == preview::WINDOW_KIND_ID).expect("preview pane");
    assert!(window.actions.iter().any(|action| action.id == "solve"));
}

#[test]
fn the_grid_pane_arms_exactly_the_three_declared_utilities() {
    let definition = create_grid2d_editor();
    let window = definition.window_kinds.iter().find(|window| window.id == grid::WINDOW_KIND_ID).expect("grid pane");
    let armed: Vec<&str> = window.utilities.iter().map(semio_plugin::UtilityRef::as_str).collect();
    for utility in [grid::UTILITY_SELECT, grid::UTILITY_PIN, grid::UTILITY_MASK] {
        assert!(armed.contains(&utility), "{utility} is not armed: {armed:?}");
    }
    assert_eq!(edit::utilities().len(), 3);
}

/// 🎮️ Every verb THIS editor authors resolves to a typed command. Framework-reserved rows the
/// builder injects (history/clipboard/revert/filter) are deliberately excluded: they are dispatched
/// by the shell, never through an app's own command channel.
#[test]
fn every_authored_action_id_maps_back_to_a_typed_command() {
    const AUTHORED: &[&str] = &[
        "pick-cell",
        "set-active-tile",
        "set-camera",
        "set-grid-visible",
        "set-grid-snap-enabled",
        "set-grid-factor",
        "solve",
        "commit-fill",
        "setActiveExample",
        "canvasPointerDown",
        "canvasPointerMove",
        "canvasPointerUp",
        "canvasDoubleClick",
        "setCamera",
    ];
    let definition = create_grid2d_editor();
    let declared: Vec<String> = definition.window_kinds.iter().flat_map(|window| window.actions.iter().map(|action| action.id.clone())).chain(definition.commands.iter().map(|command| command.id.clone())).chain(definition.actions.iter().map(|action| action.id.clone())).collect();
    for id in crate::mutations::KINDS.iter().copied().filter(|kind| *kind != "replace-content").chain(AUTHORED.iter().copied()) {
        assert!(declared.iter().any(|declared| declared == id), "{id} is declared by no pane");
        <Grid2dEditor as ArtifactEditor>::command_from_action(id, &mut None, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
    }
}

/// 🎯️ The proof catalog, the wire's tool-job ids and the command roster are ONE declaration: a
/// verb missing from `TOOL_JOB_IDS` is refused `interactive-job.missing-factory` at every UI
/// dispatch, and a verb missing from the window manifest is dropped before that.
#[test]
fn every_tool_job_id_is_a_declared_migrated_verb_with_a_command() {
    assert_eq!(GRID2D_TOOL_IDS, <Grid2dEditorCommand as protocol::OpBinary>::TOOL_JOB_IDS);
    let definition = create_grid2d_editor();
    for id in GRID2D_TOOL_IDS {
        let (_, _, job) = declared_verb(&definition, id).unwrap_or_else(|| panic!("{id} is a tool-job id nothing declares"));
        assert_eq!(job, InteractiveJobClassification::Migrated, "{id}");
        let command = <Grid2dEditor as ArtifactEditor>::command_from_action(id, &mut None, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(grid2d_command_id(&command), *id, "the command a verb decodes to must answer that verb's own id");
    }
    for kind in crate::mutations::KINDS.iter().filter(|kind| **kind != "replace-content") {
        assert!(GRID2D_TOOL_IDS.contains(kind), "{kind} has no retained tool proof and would be dispatch-dead");
    }
}

#[test]
fn an_unknown_action_is_refused_rather_than_silently_defaulted() {
    assert!(<Grid2dEditor as ArtifactEditor>::command_from_action("not-a-verb", &mut None, &mut None).is_err());
}

#[test]
fn the_command_channel_round_trips_through_its_binary_op_form() {
    for command in [
        Grid2dEditorCommand::ChangeSeed { seed: 99 },
        Grid2dEditorCommand::PickCell { x: 2, y: 1 },
        Grid2dEditorCommand::SetCamera { x: 1.0, y: 2.0, zoom: 3.0 },
        Grid2dEditorCommand::Solve,
        Grid2dEditorCommand::CommitFill { solve_json: String::new() },
    ] {
        let bytes = <Grid2dEditorCommand as protocol::OpBinary>::encode_op(&command).expect("encode");
        assert_eq!(<Grid2dEditorCommand as protocol::OpBinary>::decode_op(&bytes).expect("decode"), command);
    }
}

#[test]
fn the_boot_document_is_the_first_bundled_example() {
    assert_eq!(<Grid2dEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), crate::examples::grid2d::pipes::document());
}

/// 🗃️ The navbar switcher's verb resolves every bundled id and refuses anything else, so a picker
/// row can never open a blank document.
#[test]
fn the_example_switcher_resolves_exactly_the_bundled_ids() {
    for source in crate::examples::grid2d::sources() {
        assert!(example_document(source.id()).is_some(), "{} is offered by the picker but resolves to no document", source.id());
    }
    assert_eq!(example_document("pipes"), Some(crate::examples::grid2d::pipes::document()));
    assert!(example_document("not-an-example").is_none());
}

/// 🌱️ Switching example is ONE undoable tool transaction of ordinary mutations: applying them carries the authored
/// document exactly onto the example, and the framework inverses carry it back — no authored work is ever lost.
#[test]
fn switching_example_is_one_undoable_transaction_that_round_trips() {
    let command = <Grid2dEditor as ArtifactEditor>::command_from_action("setActiveExample", &mut Some((semio_framework_value::DslValue::Object(vec![("exampleId".into(), semio_framework_value::DslValue::String("terrain".into()))])).clone()), &mut None).expect("decode");
    assert_eq!(command, Grid2dEditorCommand::SetActiveExample { example_id: "terrain".into() });
    assert_eq!(
        <Grid2dEditor as ArtifactEditor>::command_from_action("setActiveExample", &mut Some((semio_framework_value::DslValue::Object(vec![("id".into(), semio_framework_value::DslValue::String("pipes".into()))])).clone()), &mut None).expect("decode"),
        Grid2dEditorCommand::SetActiveExample { example_id: "pipes".into() },
        "the navbar's alternative argument spelling decodes to the same command"
    );
    let mut authored = crate::examples::grid2d::pipes::document();
    authored.tiles.push(WfcTile2d { id: "zz-authored".into(), label: Some("Mine".into()), weight: 2.0, media: WfcTileMedia2d::default(), symmetry: Default::default() });
    authored.seed = 4242;
    authored.solver.max_attempts += 6;
    let target = crate::examples::grid2d::terrain::document();
    let steps = example_load_mutations(&authored, &target);
    let mut state = authored.clone();
    let mut inverses: Vec<Vec<Grid2dMutation>> = Vec::new();
    for step in &steps {
        inverses.push(crate::mutations::inverse_grid2d_mutation(&state, step).expect("step inverts"));
        semio_os_kernel::os_vcs::apply_mutation(&state, step).map(|(applied, _)| state = applied).expect("step applies");
    }
    assert_eq!(state, target, "the batch carries the authored document exactly onto the example");
    for inverse in inverses.iter().rev() {
        for step in inverse {
            semio_os_kernel::os_vcs::apply_mutation(&state, step).map(|(applied, _)| state = applied).expect("inverse applies");
        }
    }
    assert_eq!(state, authored, "undo restores every authored tile, rule, pin and mask");
    assert!(example_load_mutations(&target, &target).is_empty());
    assert_eq!(steps.len(), 1, "one undo step, whatever the size of the replaced document");
}

/// 🔁️ The largest permitted document, every tile count and cell state filled, is replaced by one small operation with one exact undo and redo.
#[test]
fn switching_example_from_the_largest_document_is_one_step() {
    let target = crate::examples::grid2d::terrain::document();
    let mut authored = crate::examples::grid2d::pipes::document();
    let tile = authored.tiles[0].clone();
    authored.tiles = (0..256).map(|index| WfcTile2d { id: format!("tile-{index:04}"), ..tile.clone() }).collect();
    authored.rules.clear();
    authored.pinned.clear();
    let side = crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT;
    authored.width = side;
    authored.height = side;
    authored.masked = (0..side).flat_map(|y| (0..side).map(move |x| crate::schema::snapshot::WfcCell2d { x, y })).collect();
    let steps = example_load_mutations(&authored, &target);
    assert_eq!(steps.len(), 1);
    assert!(<Grid2dMutation as protocol::OpBinary>::encode_op(&steps[0]).expect("encodes").len() <= 258_048);
    let undo = crate::mutations::inverse_grid2d_mutation(&authored, &steps[0]).expect("inverts");
    assert_eq!(undo.len(), 1);
    let replaced = semio_os_kernel::os_vcs::apply_mutation(&authored, &steps[0]).expect("applies").0;
    assert_eq!(replaced, target);
    let restored = semio_os_kernel::os_vcs::apply_mutation(&replaced, &undo[0]).expect("undoes").0;
    assert_eq!(restored, authored);
    assert_eq!(semio_os_kernel::os_vcs::apply_mutation(&restored, &steps[0]).expect("redoes").0, target);
}

/// 🌱️ The dispatch publishes the batch as one admitted transaction, publishes nothing when the example is already loaded, and still refuses an unknown id.
#[test]
fn the_example_switch_dispatches_one_transaction_and_refuses_unknown_ids() {
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let admitted = ArtifactView::with_operation(&document, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let emit = Grid2dEditor::dispatch(&Grid2dEditorCommand::SetActiveExample { example_id: "terrain".into() }, &admitted, &cfg, None, &Default::default()).expect("the switch dispatches");
    assert_eq!(emit.transaction.expect("one tool transaction").tool, format!("{}#load-example", Grid2dEditor::TOOL_APP_ID));
    assert!(emit.effects.is_empty() && !emit.artifact_mutations.is_empty(), "no LoadDocument effect: the swap rides the history");
    let same = Grid2dEditor::dispatch(&Grid2dEditorCommand::SetActiveExample { example_id: "pipes".into() }, &admitted, &cfg, None, &Default::default()).expect("re-picking dispatches");
    assert!(same.artifact_mutations.is_empty() && same.transaction.is_none(), "re-picking the loaded example leaves no trace");
    assert!(Grid2dEditor::dispatch(&Grid2dEditorCommand::SetActiveExample { example_id: "nope".into() }, &admitted, &cfg, None, &Default::default()).is_err());
}

/// 🎨️ The colour control's `0..=1` components and the hex spelling both author the same strict media; a bad colour or kind is refused.
#[test]
fn tile_media_is_authored_from_a_kind_and_a_colour() {
    let vector = solid_media("vector", "#ff8000").expect("vector");
    let WfcTileMedia2d::Vector { paths } = &vector else { panic!("not a vector") };
    assert_eq!((paths.len(), paths[0].segments.len(), paths[0].fill), (1, 5, Some(WfcColor { r: 255, g: 128, b: 0, a: 255 })));
    assert_eq!(solid_media("bitmap", "#00000080").expect("bitmap"), WfcTileMedia2d::Bitmap { width: 1, height: 1, palette: vec![WfcColor { r: 0, g: 0, b: 0, a: 128 }], pixels: "AA==".into() });
    assert!(solid_media("image", "#000000").is_err() && solid_media("vector", "red").is_err());
    let args = semio_framework_value::DslValue::Object(vec![("color".into(), semio_framework_value::DslValue::Array([1.0, 0.0, 0.5, 1.0].map(semio_framework_value::DslValue::float).to_vec()))]);
    assert_eq!(super::arg_color(Some(&args), "color"), "#ff0080ff");
}

/// 📛️ The rename and rule-edit verbs decode, dispatch their own mutation and refuse a bad direction.
#[test]
fn the_label_and_rule_verbs_dispatch_their_own_mutations() {
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let tile = document.tiles[0].id.clone();
    let rule = document.rules[0].clone();
    let emit = Grid2dEditor::dispatch(&Grid2dEditorCommand::ChangeTileLabel { id: tile.clone(), label: Some("Renamed".into()) }, &doc, &cfg, None, &Default::default()).expect("rename dispatches");
    assert_eq!(emit.artifact_mutations, vec![crate::mutations::change_tile_label(tile.clone(), Some("Renamed".into()))]);
    let cleared = Grid2dEditor::dispatch(&Grid2dEditorCommand::ChangeTileLabel { id: tile.clone(), label: Some("  ".into()) }, &doc, &cfg, None, &Default::default()).expect("blank clears");
    assert_eq!(cleared.artifact_mutations, vec![crate::mutations::change_tile_label(tile, None)]);
    let edited = Grid2dEditor::dispatch(&Grid2dEditorCommand::ChangeRule { id: rule.id.clone(), direction: "TOP".into(), allowed: false }, &doc, &cfg, None, &Default::default()).expect("rule edit dispatches");
    assert_eq!(edited.artifact_mutations, vec![crate::mutations::change_rule(rule.id.clone(), crate::schema::snapshot::WfcDirection2d::Top, false)]);
    assert!(Grid2dEditor::dispatch(&Grid2dEditorCommand::ChangeRule { id: rule.id, direction: "UP".into(), allowed: true }, &doc, &cfg, None, &Default::default()).is_err());
}

/// 🪞️ The `change-tile-symmetry` verb parses its class token, dispatches its own mutation, refuses an unknown class and declares its class selector.
#[test]
fn change_tile_symmetry_dispatches_the_typed_class_and_declares_its_selector() {
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let tile = document.tiles[0].id.clone();
    let command = |symmetry: &str| Grid2dEditorCommand::ChangeTileSymmetry { id: tile.clone(), symmetry: symmetry.into() };
    for class in crate::schema::snapshot::WfcTileSymmetry2d::ALL {
        let emit = Grid2dEditor::dispatch(&command(class.label()), &doc, &cfg, None, &Default::default()).expect("every class token dispatches");
        assert_eq!(emit.artifact_mutations, vec![crate::mutations::change_tile_symmetry(tile.clone(), class)]);
    }
    assert!(Grid2dEditor::dispatch(&command("Z"), &doc, &cfg, None, &Default::default()).is_err());
    let definition = create_grid2d_editor();
    let (declared_args, _, _) = declared_verb(&definition, "change-tile-symmetry").expect("the verb is declared");
    assert!(declared_args.iter().any(|arg| arg.id == "symmetry" && arg.required));
}

/// 🎛️ The `change-solver` form maps its tokens onto the typed settings, drops parameters its restart kind does not take, and rejects unknown tokens.
#[test]
fn change_solver_dispatches_the_typed_settings_and_refuses_unknown_tokens() {
    use crate::schema::snapshot::{WfcHeuristic2d, WfcRestart2d, WfcRestartKind2d, WfcSolver2d};
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let command = |heuristic: &str, restart: &str| Grid2dEditorCommand::ChangeSolver { heuristic: heuristic.into(), max_backtracks: Some(500), restart: restart.into(), restart_base: Some(8), restart_factor: Some(1.5), max_attempts: 3 };
    let geometric = Grid2dEditor::dispatch(&command("mrv", "geometric"), &doc, &cfg, None, &Default::default()).expect("geometric dispatches");
    assert_eq!(geometric.artifact_mutations, vec![crate::mutations::change_solver(WfcSolver2d { heuristic: WfcHeuristic2d::Mrv, max_backtracks: Some(500), restart: WfcRestart2d { kind: WfcRestartKind2d::Geometric, base: Some(8), factor: Some(1.5) }, max_attempts: 3 })]);
    let never = Grid2dEditor::dispatch(&command("scanline", "never"), &doc, &cfg, None, &Default::default()).expect("never dispatches");
    assert_eq!(never.artifact_mutations, vec![crate::mutations::change_solver(WfcSolver2d { heuristic: WfcHeuristic2d::Scanline, max_backtracks: Some(500), restart: WfcRestart2d { kind: WfcRestartKind2d::Never, base: None, factor: None }, max_attempts: 3 })]);
    assert!(Grid2dEditor::dispatch(&command("random", "never"), &doc, &cfg, None, &Default::default()).is_err());
    assert!(Grid2dEditor::dispatch(&command("mrv", "sometimes"), &doc, &cfg, None, &Default::default()).is_err());
}

/// 🖱️ A press on the grid surface runs the armed utility on exactly the cell under the pointer; the
/// `select` utility only picks, and a press outside the authored grid resolves to no cell at all.
#[test]
fn a_canvas_press_on_the_grid_pins_the_cell_under_the_pointer() {
    let document = crate::examples::grid2d::pipes::document();
    let config = Grid2dWindowConfig::default();
    let centre = grid::cell_at(&document, &config, 400.0, 300.0, 800.0, 600.0).expect("the pane centre is a cell");
    assert_eq!(centre, (document.width / 2, document.height / 2));
    let pinned = Grid2dEditor::armed_pick(&document, &config, grid::UTILITY_PIN, centre.0, centre.1).expect("pick").expect("the pin utility edits");
    let english = |mutation: &Grid2dMutation| protocol::SemanticMutation::<Grid2dSnapshot>::label(mutation).resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string();
    assert!(english(&pinned).starts_with(&format!("Pin cell ({}, {}) to ", centre.0, centre.1)), "{}", english(&pinned));
    let masked = Grid2dEditor::armed_pick(&document, &config, grid::UTILITY_MASK, 5, 5).expect("pick").expect("the mask utility edits");
    assert_eq!(english(&masked), "Unmask cell (5, 5)", "an already masked cell toggles back");
    assert!(Grid2dEditor::armed_pick(&document, &config, grid::UTILITY_SELECT, 1, 1).expect("pick").is_none(), "the select utility only picks");
    assert_eq!(grid::cell_at(&document, &config, 1.0, 1.0, 800.0, 600.0), None, "a press beside the grid picks nothing");
    assert!(!grid::owns_surface(preview::SURFACE_ID), "a press on the read-only preview surface never edits");
    assert_eq!(
        <Grid2dEditor as ArtifactEditor>::command_from_action(
            "canvasPointerDown", &mut Some((semio_framework_value::DslValue::Object(vec![
                ("surfaceId".into(), semio_framework_value::DslValue::String(grid::SURFACE_ID.into())),
                ("x".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(400.0))),
                ("y".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(300.0))),
                ("width".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(800.0))),
                ("height".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(600.0))),
            ])).clone()), &mut None)
        .expect("decode"),
        Grid2dEditorCommand::CanvasPointerDown { surface_id: grid::SURFACE_ID.into(), x: 400.0, y: 300.0, width: 800.0, height: 600.0 }
    );
}

/// 🎥️ The canvas host syncs its camera as one nested object; the palette form states the scalars
/// flat. They are two commands on purpose — a dispatch is refused when a command's own id is not
/// the action it was admitted under — but they write the same camera.
#[test]
fn both_camera_spellings_decode_to_their_own_command() {
    let nested = semio_framework_value::DslValue::Object(vec![(
        "camera".into(),
        semio_framework_value::DslValue::Object(vec![("x".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(4.0))), ("y".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(5.0))), ("zoom".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(2.0)))]),
    )]);
    assert_eq!(
        <Grid2dEditor as ArtifactEditor>::command_from_action("setCamera", &mut Some((nested).clone()), &mut None).expect("decode"),
        Grid2dEditorCommand::SyncCamera { x: 4.0, y: 5.0, zoom: 2.0 }
    );
    let flat = semio_framework_value::DslValue::Object(vec![("x".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(4.0))), ("y".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(5.0))), ("zoom".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(2.0)))]);
    assert_eq!(
        <Grid2dEditor as ArtifactEditor>::command_from_action("set-camera", &mut Some((flat).clone()), &mut None).expect("decode"),
        Grid2dEditorCommand::SetCamera { x: 4.0, y: 5.0, zoom: 2.0 }
    );
}

#[test]
fn the_armed_utility_falls_back_through_window_then_focus_then_flat_then_select() {
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    assert_eq!(grid2d_active_utility(&view), grid::UTILITY_SELECT);
    view.active_utility_id = Some(grid::UTILITY_MASK.into());
    assert_eq!(grid2d_active_utility(&view), grid::UTILITY_MASK);
    view.focused_window_id = Some("focused".into());
    view.active_utility_by_window_id.insert("focused".into(), Some(grid::UTILITY_PIN.into()));
    assert_eq!(grid2d_active_utility(&view), grid::UTILITY_PIN);
    view.window_id = Some("rendered".into());
    view.active_utility_by_window_id.insert("rendered".into(), Some(grid::UTILITY_SELECT.into()));
    assert_eq!(grid2d_active_utility(&view), grid::UTILITY_SELECT);
    std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
}

#[test]
fn the_solve_command_starts_the_fill_run() {
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("preview-1".into());
    view.focused_window_id = Some("grid-1".into());
    let emit = Grid2dEditor::dispatch(&Grid2dEditorCommand::Solve, &doc, &cfg, Some(&view), &Default::default()).expect("solve starts");
    assert!(emit.window_config_mutations.is_empty(), "solve must not write solve_json itself");
    assert!(
        emit.effects.iter().any(|effect| match effect {
            semio_framework::kernel::Effect::DispatchAction { action, args: Some(args), .. } => {
                action == semio_framework_tool_run::TOOL_RUN_START_ACTION_ID
                    && args.get(semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID).and_then(semio_framework_value::DslValue::as_str) == Some(fill_tool::TOOL_ID)
                    && args.get(semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID).and_then(semio_framework_value::DslValue::as_str) == Some("preview-1")
            }
            _ => false,
        }),
        "solve must start the fill tool run: {:?}",
        emit.effects
    );
}

#[test]
fn fill_effect_survives_host_json_and_decodes_to_a_revision_bound_preview() {
    let document = crate::examples::grid2d::pipes::document();
    let commit = crate::schema::inferences::Grid2dInferenceCommit { entropy: Vec::new(), ..crate::host::inferences::solve_with_clock(&document, semio_framework_job::logical_now_us).expect("pipes solves") };
    let revision = [7u8; 32];
    let effect = fill_tool::commit_effect(&document, &commit, revision);
    let semio_framework::kernel::Effect::DispatchAction { action, args: Some(args), .. } = effect else { panic!("fill dispatches its commit") };
    assert_eq!(action, "commit-fill");
    assert!(args.get("sourceRevision").is_none(), "the effect carries no duplicate numeric revision");
    let wire = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&args));
    let parsed = semio_framework_pack_json::parse(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("host JSON decodes");
    let mut args = Some(semio_framework_pack_json::to_dsl_value(&parsed));
    let command = <Grid2dEditor as ArtifactEditor>::command_from_action(&action, &mut args, &mut None).expect("commit action decodes");
    let cached = accepted_solve(&command, Some(&revision)).expect("the current revision admits the cache");
    assert_eq!(preview::cached_commit(&document, &cached.payload_json, Some(revision)), Some(commit));
    assert!(accepted_solve(&command, Some(&[8; 32])).is_none());
}

fn assert_mounted_fill_completion(large: bool) {
    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        loop { match future.as_mut().poll(&mut cx) { std::task::Poll::Ready(value) => return value, std::task::Poll::Pending => std::thread::yield_now() } }
    }
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = block_on(semio_plugin::artifact_app_laws::new_app_with_registry::<semio_plugin::EditorApp<Grid2dEditor>>(
        || semio_plugin::App { definition: create_grid2d_editor(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
        &mut semio_plugin::artifact_app_laws::fixture_identity(),
    ));
    block_on(app.bind_instance_id(1));
    let view = ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: "grid-1".into(), window_kind_id: grid::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance("grid-1").expect("grid window belongs to app");
    let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..semio_plugin::artifact_app_laws::meta("local") };
    if large {
        for (action, args) in [
            ("change-seed", semio_framework::dsl_value!({ "seed": 4001u64 })),
            ("create-tile", semio_framework::dsl_value!({ "id": "scenario-tile", "weight": 2.0f64 })),
            ("resize-grid", semio_framework::dsl_value!({ "width": 24u32, "height": 16u32 })),
        ] {
            let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: block_on(semio_plugin::ArtifactApp::instance_id(&app.app)).to_string() }, command_id: action.into() };
            block_on(semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app, &address, Some(args), None, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("the authored setup is admitted");
            block_on(semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx())).expect("the authored setup settles");
        }
    }
    let document = app.snapshot().expect("mounted document");
    let revision = app.stores.store.content_revision_now();
    let preview_view = ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: "preview-1".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance("preview-1").expect("preview window belongs to app");
    if large {
        let body = block_on(semio_plugin::artifact_app_laws::render_registered_fixture_app_over(&mut app, preview::BODY_KEY, None, &preview_view, scope.cx())).expect("the empty preview body renders");
        let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&body).expect("the preview exposes its canvas lanes");
        assert_eq!(scene.layers_json, preview::scene(&document, &Default::default(), "", None, Some(revision), Default::default()).layers_json, "the mounted preview starts empty");
    }
    let commit = crate::schema::inferences::Grid2dInferenceCommit { entropy: Vec::new(), ..crate::host::inferences::solve_with_clock(&document, semio_framework_job::logical_now_us).expect("mounted document solves") };
    if large { assert_eq!(commit.assignments.len(), 383, "the browser workload has 383 unmasked assignments"); }
    let semio_framework::kernel::Effect::DispatchAction { action, args: Some(args), .. } = fill_tool::commit_effect(&document, &commit, revision) else { panic!("fill dispatches completion") };
    assert_eq!(block_on(app.stores.transient_store.generation()), 0);
    let args = if large {
        let wire = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&args));
        let mut arguments: serde_json::Value = serde_json::from_str(&wire).expect("host arguments serialize");
        arguments["windowId"] = "grid-1".into();
        let invocation = serde_json::json!({ "address": { "pluginId": "s.wfc.grid2d", "appId": "editor", "modeId": "edit", "windowKindId": grid::WINDOW_KIND_ID, "windowInstanceId": "grid-1", "actionId": action }, "arguments": arguments }).to_string();
        let decoded: semio_framework::manifest::ActionInvocation = semio_framework_pack_json::from_json_str(&invocation, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the host invocation decodes");
        assert!(!decoded.arguments.contains_key("sourceRevision"), "the Pack boundary carries no duplicate numeric revision");
        assert!(matches!(decoded.arguments.get("solveJson"), Some(semio_framework_value::DslValue::String(_))), "the complete typed cache crosses the host as a string");
        let packed = semio_os_kernel::os_pack::pack_rt::encode_wire_value(&semio_framework_value::DslValue::Object(decoded.arguments.into_iter().collect()));
        semio_os_kernel::os_pack::pack_rt::decode_wire_value(&packed).expect("the host Pack payload decodes")
    } else { args };
    block_on(semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app, &action, Some(args), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("the app-scoped completion is admitted");
    block_on(semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx())).expect("the retained completion settles");
    assert_eq!(app.stores.store.content_revision_now(), revision, "completion leaves the document revision unchanged");
    assert_eq!(app.snapshot().expect("mounted document after completion"), document, "completion leaves the authored snapshot unchanged");
    assert_eq!(block_on(app.stores.transient_store.generation()), 1, "the completed result reaches the app transient lane");
    let cached = block_on(app.stores.transient_store.current()).payload_json.clone();
    if large {
        let body = block_on(semio_plugin::artifact_app_laws::render_registered_fixture_app_over(&mut app, preview::BODY_KEY, None, &preview_view, scope.cx())).expect("the completed preview body renders");
        let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&body).expect("the completed preview exposes its canvas lanes");
        assert_eq!(scene.layers_json, preview::scene(&document, &Default::default(), &cached, None, Some(revision), Default::default()).layers_json, "the mounted preview renders the retained solution with no live run");
    }
    assert_eq!(preview::paint_commit_from_payload(&document, &cached, None, Some(revision)), Some(commit), "the preview uses the retained result with no live run");
    let mut stale = revision; stale[0] ^= 1;
    assert!(preview::paint_commit_from_payload(&document, &cached, None, Some(stale)).is_none(), "a changed revision hides the old solution");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("the mounted app closes");
}

#[test]
fn mounted_fill_completion_retains_preview_without_a_live_tool_run() { assert_mounted_fill_completion(false); }

#[test]
fn mounted_large_fill_completion_retains_preview_without_a_live_tool_run() { assert_mounted_fill_completion(true); }

#[test]
fn the_commit_fill_command_publishes_app_transient_from_the_grid() {
    let document = crate::examples::grid2d::pipes::document();
    let commit = crate::schema::inferences::Grid2dInferenceCommit { entropy: Vec::new(), ..crate::host::inferences::solve_with_clock(&document, semio_framework_job::logical_now_us).expect("pipes solves") };
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::with_operation(&document, &history, AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("preview-1".into());
    view.window_instances = vec![semio_framework::ViewWindowInstance { id: "preview-1".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }];
    let solve_json = semio_framework_pack_json::to_json_string(&fill_tool::Grid2dCachedSolve::pack(&document, &commit, [7; 32]));
    view.window_id = Some("grid-1".into());
    view.window_instances = vec![semio_framework::ViewWindowInstance { id: "grid-1".into(), window_kind_id: grid::WINDOW_KIND_ID.into() }];
    let command = Grid2dEditorCommand::CommitFill { solve_json: solve_json.clone() };
    let emit = Grid2dEditor::dispatch(&command, &doc, &cfg, Some(&view), &Default::default()).expect("commit-fill accepted");
    assert!(emit.window_config_mutations.is_empty());
    assert_eq!(accepted_solve(&command, Some(&[7; 32])).unwrap().payload_json, solve_json);
    assert!(accepted_solve(&command, Some(&[8; 32])).is_none());
}

/// 🎯️ LAW (design §22.32): a cell click of an armed writing utility is the framework's one-step tool — ONE tool transaction
/// `s.wfc.grid2d@1/*#editor#<utility>` holding the click's one leaf, from the pick verb; `select` yields nothing and leaves
/// zero trace; a view without an admission publishes the leaf plainly.
#[test]
fn a_cell_click_of_an_armed_utility_is_one_tool_transaction() {
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let admitted = ArtifactView::with_operation(&document, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let armed = |utility: &str| {
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.active_utility_id = Some(utility.into());
        view
    };
    let click = Grid2dEditorCommand::PickCell { x: 0, y: 0 };
    for utility in [grid::UTILITY_PIN, grid::UTILITY_MASK] {
        let emit = Grid2dEditor::dispatch(&click, &admitted, &cfg, Some(&armed(utility)), &Default::default()).expect("the armed click dispatches");
        let transaction = emit.transaction.clone().expect("the click is a tool transaction");
        assert_eq!((transaction.tool, emit.artifact_mutations.len()), (format!("{}#{utility}", Grid2dEditor::TOOL_APP_ID), 1), "ONE transaction of the click's one leaf");
    }
    let selected = Grid2dEditor::dispatch(&click, &admitted, &cfg, Some(&armed(grid::UTILITY_SELECT)), &Default::default()).expect("select dispatches");
    assert!(selected.transaction.is_none() && selected.artifact_mutations.is_empty(), "select yields nothing: zero trace");
    let plain = Grid2dEditor::dispatch(&click, &ArtifactView::new(&document, &history), &cfg, Some(&armed(grid::UTILITY_MASK)), &Default::default()).expect("a view without an admission dispatches");
    assert!(plain.transaction.is_none() && plain.artifact_mutations.len() == 1, "no admission: the leaf publishes plainly");
}

/// ⚖️ LAW: `TOOL_IDS`, the per-tool publication-lane contracts and the `bounded_first_step_tool_proofs!`
/// rows are ONE roster. The framework joins all three at app registration and refuses the whole app with
/// `interactive-job.publication-contract` the moment they drift — and that refusal is a guest-side
/// `panic!`, so one missing lane row aborts the entire wfc component and EVERY wfc pane reaches
/// `data-shell-error` instead of `data-shell-ready`. That is exactly how `wfc2d`, `wfc3d` and `grid3d`
/// went red on 2026-09-22 when a new tool reached `TOOL_IDS` and the proofs but not the lane contracts.
#[test]
fn the_owned_factory_tool_ids_publication_contracts_and_proofs_are_one_exact_roster() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let tools: std::collections::BTreeSet<&str> = GRID2D_TOOL_IDS.iter().copied().collect();
    assert_eq!(<Grid2dCommandJobFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS, GRID2D_TOOL_IDS);
    let publication: std::collections::BTreeSet<&str> = <Grid2dCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(publication, tools, "every owned tool declares exactly one publication-lane contract");
    for contract in <Grid2dCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS {
        assert!(!contract.lanes.is_empty(), "tool {} declares no publication lane", contract.tool_id);
        assert!(
            !contract.lanes.contains(&semio_plugin::ArtifactToolPublicationLane::HostOnly) || contract.lanes.len() == 1,
            "tool {} mixes the HostOnly lane with a publishing lane",
            contract.tool_id
        );
    }
    let proofs: std::collections::BTreeSet<&str> = <Grid2dEditor as ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id()).collect();
    assert_eq!(proofs, tools, "every owned tool carries its owner-local bounded reducer proof");
}

/// 🎯️ LAW: the editor declares the artifact kind it edits (the artifact's own `artifact_kind()`), which is
/// what the hub's one open-target rule (`app_opens_kind`, `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🦀️.rs`)
/// pairs with this editor and the viewer of its dialect — so a WFC 2D grid can be created and opened as a hub document.
#[test]
fn the_editor_declares_the_artifact_kind_it_edits() {
    assert_eq!(create_grid2d_editor().artifact_kinds, vec![crate::artifact_kind()]);
}

semio_plugin::history_edit_acceptance_law!("wfc", crate::editor::grid2d::Grid2dEditor, || semio_plugin::App { definition: crate::editor::grid2d::create_grid2d_editor(), examples: Vec::new() }, "../../🪆️subsets/✳️any");
/// 🎬️ The shared picker contract loads the boot document when its selection is cleared.
#[test]
fn the_example_picker_obeys_the_language_neutral_selection_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️example-selection/🔣️.json")).expect("selection contract");
    let artifact = fixture["artifacts"].as_array().unwrap().iter().find(|row| row["id"] == "grid2d").unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let input = case["input"].as_str().unwrap_or_else(|| artifact["examples"][case["exampleIndex"].as_u64().unwrap() as usize].as_str().unwrap());
        let actual = example_document(input);
        let expected = match case["select"].as_str().unwrap() {
            "default" => Some(crate::examples::grid2d::pipes::document()),
            "named" => Some(crate::examples::grid2d::terrain::document()),
            _ => None,
        };
        assert_eq!(actual, expected, "{}", case["id"]);
    }
    let examples = [
        (crate::examples::grid2d::pipes::ID, crate::examples::grid2d::pipes::document()),
        (crate::examples::grid2d::terrain::ID, crate::examples::grid2d::terrain::document()),
    ];
    let expected_ids: Vec<_> = examples.iter().map(|(id, _)| *id).collect();
    let fixture_ids: Vec<_> = artifact["examples"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    assert_eq!(fixture_ids, expected_ids);
    for (id, expected) in examples {
        assert_eq!(example_document(id), Some(expected), "{id}");
    }
}

/// 📝️ Every author-facing action stages the arguments its typed command consumes.
#[test]
fn the_action_forms_obey_the_language_neutral_argument_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️grid2d-action-arguments/🔣️.json")).expect("argument contract");
    let source = include_str!("../../../../../../../../../🧪️tests/🧫️grid2d-action-arguments/🔣️.json");
    let native = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native contract");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&native)).expect("native output"), fixture);
    let definition = create_grid2d_editor();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["action"].as_str().unwrap();
        let (declared_args, _, _) = declared_verb(&definition, id).unwrap();
        let args = semio_framework_pack_json::parse(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native arguments");
        let args = semio_framework_pack_json::to_dsl_value(&args);
        let effective = semio_framework::effective_action_args(&declared_args, &args, None);
        let command = <Grid2dEditor as ArtifactEditor>::command_from_action(id, &mut Some(effective), &mut None).expect("form bridges");
        let actual = serde_json::Value::from(semio_framework_value::ToValue::to_value(&command));
        assert_eq!(actual, case["command"], "{id}");
    }
    for id in fixture["internalActions"].as_array().unwrap() {
        let id = id.as_str().unwrap();
        let (_, in_palette, _) = declared_verb(&definition, id).unwrap();
        assert!(!in_palette, "{id}");
    }
    for (id, expected) in fixture["actions"].as_object().unwrap() {
        let (declared_args, _, _) = declared_verb(&definition, id).unwrap_or_else(|| panic!("{id} is declared"));
        let actual: Vec<&str> = declared_args.iter().map(|arg| arg.id.as_str()).collect();
        let expected: Vec<&str> = expected.as_array().unwrap().iter().map(|arg| arg.as_str().unwrap()).collect();
        assert_eq!(actual, expected, "{id}");
    }
}

#[test]
fn the_live_preview_paints_only_a_run_bound_to_the_render_revision() {
    use semio_framework_tool_run::ToolRunState;
    let document = crate::examples::grid2d::pipes::document();
    let bytes = fill_tool::Grid2dFillPayload::decided(&document, &[(2, 2, document.tiles[1].id.clone())], false).encode();
    let selected = |rendered: [u8; 32]| preview::select_fill_payload(fill_tool::TOOL_ID, ToolRunState::Running, &[0; 32], bytes.as_slice(), Some(rendered));
    assert!(selected([1; 32]).is_none(), "a run of another revision paints nothing");
    let live = selected([0; 32]).expect("the run of the rendered revision");
    let layers = |payload| preview::layers_json(&document, "", payload, Some([0; 32]), Default::default(), 1.0);
    assert_ne!(layers(Some(&live)), layers(None));
}

#[test]
fn the_largest_grid_fits_one_completion_message() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️dispatch-envelope/🔣️.json")).expect("portable envelope fixture");
    let width = fixture["width"].as_u64().unwrap() as u32;
    let height = fixture["height"].as_u64().unwrap() as u32;
    let tile_id = fixture["tileId"].as_str().unwrap();
    let mut document = crate::examples::grid2d::pipes::document();
    document.width = width;
    document.height = height;
    document.tiles[0].id = tile_id.to_owned();
    let filled = |document: &crate::schema::snapshot::Grid2dSnapshot| crate::schema::inferences::Grid2dInferenceCommit {
        assignments: (0..document.height).flat_map(|y| (0..document.width).map(move |x| (x, y, document.tiles[0].id.clone()))).collect(),
        contradiction: false,
        entropy: Vec::new(),
    };
    let commit = filled(&document);
    let cache = fill_tool::Grid2dCachedSolve::pack(&document, &commit, [0; 32]);
    assert_eq!(cache.unpack(&document), Some(commit));
    let encoded = semio_framework_pack_json::to_json_string(&cache);
    assert_eq!(encoded.len() as u64, fixture["cacheBytes"].as_u64().unwrap());
    let args = semio_framework::dsl_value!({ "solveJson": encoded });
    let native = semio_framework_pack_json::to_json_string(&args);
    let independent = serde_json::to_vec(&serde_json::json!({ "solveJson": semio_framework_pack_json::to_json_string(&cache) })).expect("third-party argument encoding");
    assert_eq!(native.as_bytes(), independent.as_slice());
    assert_eq!(native.len() as u64, fixture["argsBytes"].as_u64().unwrap());
    let side = fixture["maximumSide"].as_u64().unwrap() as u32;
    let limit = fixture["messageBytes"].as_u64().unwrap() as usize;
    document.width = side;
    document.height = side;
    document.tiles[0].id = "t".repeat(1024);
    let largest = fill_tool::Grid2dCachedSolve::pack(&document, &filled(&document), [255; 32]);
    assert!(semio_framework_pack_json::to_json_string(&largest).len() <= limit);
}

#[test]
fn completed_cache_callbacks_publish_only_for_current_command_authority() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).expect("revision cases");
    let document = crate::examples::grid2d::pipes::document();
    let history = semio_plugin::HistoryView::empty();
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("preview-1".into());
    view.window_instances = vec![semio_framework::ViewWindowInstance { id: "preview-1".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }];
    for case in fixture["cases"].as_array().expect("cases") {
        let current: Option<[u8; 32]> = serde_json::from_value(case["currentRevision"].clone()).expect("current");
        let doc = match current {
            Some(revision) => ArtifactView::with_operation(&document, &history, AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: revision, retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() }),
            None => ArtifactView::new(&document, &history),
        };
        let source_revision: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).expect("source");
        let commit = crate::schema::inferences::Grid2dInferenceCommit { assignments: vec![(0, 0, document.tiles[0].id.clone())], ..Default::default() };
        let solve_json = semio_framework_pack_json::to_json_string(&fill_tool::Grid2dCachedSolve { source_revision: source_revision.clone(), ..fill_tool::Grid2dCachedSolve::pack(&document, &commit, [0; 32]) });
        let command = Grid2dEditorCommand::CommitFill { solve_json };
        let dispatched = Grid2dEditor::dispatch(&command, &doc, &cfg, Some(&view), &Default::default());
        assert_eq!(dispatched.is_err(), current.is_some_and(|revision| revision.as_slice() != source_revision.as_slice()), "a stale result is refused with a notice: {}", case["id"]);
        let emitted = dispatched.unwrap_or_default();
        assert!(emitted.window_config_mutations.is_empty());
        assert_eq!(accepted_solve(&command, current.as_ref()).is_some(), case["visible"].as_bool().unwrap(), "{}", case["id"]);
        assert!(emitted.artifact_mutations.is_empty());
    }
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    use semio_plugin::PluginApp as _;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<semio_plugin::EditorApp<crate::editor::grid2d::Grid2dEditor>>(|| semio_plugin::App { definition: crate::editor::grid2d::create_grid2d_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, "wfc.grid2d.artifact", &view, scope.cx()).await.expect("the artifact body renders");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

/// 📢️ The published notice table keeps every framework rule, so the component's `describe` never refuses it.
#[test]
fn the_fault_notice_table_is_publishable() {
    let table = semio_framework::fault_notice_definitions(<Grid2dEditor as semio_plugin::ArtifactEditor>::fault_notices());
    assert_eq!(semio_framework::validate_fault_notices(&table), []);
}

/// 🪪️ The component's own registration of this editor accepts its notices and every tool's cancellation proof, so `describe` never refuses it.
#[test]
fn the_editor_registers_like_the_component_does() {
    let _registration = semio_plugin::plugin_app_close_prelude::editor_registration::<crate::editor::grid2d::Grid2dEditor>(crate::editor::grid2d::create_grid2d_editor());
}

/// ⌨️ The shortcut scheme the five wfc editors share, plus the grid keys.
#[test]
fn the_editor_binds_exactly_the_shared_shortcuts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️shortcuts/🔣️.json")).expect("shortcut fixture");
    let definition = create_grid2d_editor();
    for (keys, action) in fixture["bindings"].as_object().expect("bindings") {
        let bound: Vec<&str> = definition.keybindings.iter().filter(|binding| binding.keys == *keys).map(|binding| binding.action.action.as_str()).collect();
        assert_eq!(bound, [action.as_str().expect("action")], "{keys}");
    }
    for keys in fixture["unbound"].as_array().expect("unbound") {
        assert!(definition.keybindings.iter().all(|binding| binding.keys != keys.as_str().expect("keys")), "{keys}");
    }
}

/// 📢️ Every engine refusal reaches the person with its English and its German text.
#[test]
fn every_engine_refusal_has_both_texts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️refusals/🔣️.json")).expect("refusal fixture");
    let notices = <Grid2dEditor as semio_plugin::ArtifactEditor>::fault_notices();
    for row in fixture["refusals"].as_array().expect("refusals") {
        let code = row["code"].as_str().expect("code");
        let refusal = fill_tool::Grid2dRefusal::of(code);
        assert_eq!((refusal.code, refusal.notice), (code, row["notice"].as_str().expect("notice")), "{code} has no row");
        let (_, label) = notices.iter().find(|(declared, _)| *declared == refusal.notice).unwrap_or_else(|| panic!("{code} has no notice"));
        for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, locale), row[key].as_str().expect("text"), "{code} {key}");
        }
    }
    for (code, _) in notices {
        assert!(code.starts_with("wfc.grid2d.") && code.split('.').all(|part| !part.is_empty() && part.chars().all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')), "{code} is not a notice code");
    }
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<Grid2dEditor>>(create_grid2d_editor).await;
}

#[test]
fn reloading_the_current_example_names_only_the_cells_edited_by_hand() {
    let target = crate::examples::grid2d::pipes::document();
    let mut authored = target.clone();
    authored.pinned.retain(|cell| (cell.x, cell.y) != (4, 4));
    authored.restricted.retain(|cell| (cell.x, cell.y) != (4, 4));
    authored.masked.retain(|cell| (cell.x, cell.y) != (4, 4));
    authored.masked.push(crate::schema::snapshot::WfcCell2d { x: 4, y: 4 });
    authored.masked.sort_by_key(|cell| (cell.y, cell.x));
    let steps = example_load_mutations(&authored, &target);
    let [Grid2dMutation::AssignCells(assigned)] = steps.as_slice() else { panic!("{steps:?}") };
    assert_eq!(assigned.cells.iter().map(|cell| (cell.x, cell.y)).collect::<Vec<_>>(), vec![(4, 4)]);
    assert_eq!(semio_os_kernel::os_vcs::apply_mutation(&authored, &steps[0]).expect("applies").0, target);
}

/// 👥️ One person lifts a restriction and takes that back while another pins: the pin that depends on it is skipped with a warning on both
/// replicas, a pin elsewhere stays.
#[semio_framework_async_macros::async_test]
async fn undo_beside_another_persons_pin_keeps_replicas_converged() {
    let document = crate::examples::grid2d::pipes::document();
    let free: Vec<(u32, u32)> = (0..document.height)
        .flat_map(|y| (0..document.width).map(move |x| (x, y)))
        .filter(|at| !document.pinned.iter().map(|cell| (cell.x, cell.y)).chain(document.restricted.iter().map(|cell| (cell.x, cell.y))).chain(document.masked.iter().map(|cell| (cell.x, cell.y))).any(|held| held == *at))
        .take(2)
        .collect();
    let [(x, y), (other_x, other_y)] = free[..] else { panic!("two untouched cells") };
    let (kept, freed) = (document.tiles[0].id.clone(), document.tiles[1].id.clone());
    let assign = |allowed: &str| Grid2dEditorCommand::AssignCells { x, y, tile_id: String::new(), allowed: allowed.to_string() };
    let setup = vec![assign(&kept)];
    for (channel, second) in [("mem://wfc-grid2d-undo-dependent", Grid2dEditorCommand::PinCell { x, y, tile_id: freed.clone() }), ("mem://wfc-grid2d-undo-independent", Grid2dEditorCommand::PinCell { x: other_x, y: other_y, tile_id: freed.clone() })] {
        semio_plugin::artifact_app_laws::assert_undo_keeps_replicas_converged::<semio_plugin::EditorApp<Grid2dEditor>, _, _, _>(
            channel,
            || std::future::ready(semio_plugin::App { definition: create_grid2d_editor(), examples: Vec::new() }),
            &semio_plugin::artifact_app_laws::UndoMergePair { setup: setup.clone(), first: assign(""), second },
            |app| app.snapshot().expect("snapshot"),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut semio_plugin::artifact_app_laws::fixture_identity(),
        )
        .await;
    }
}

