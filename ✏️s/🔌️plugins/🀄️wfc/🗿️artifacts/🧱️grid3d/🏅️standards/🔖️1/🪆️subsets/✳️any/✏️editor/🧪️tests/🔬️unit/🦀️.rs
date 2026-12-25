//! 🔬️ Editor laws — every declared verb dispatches, the pick verb reads the ARMED UTILITY of the
//! window it was dispatched in, and the two windows both render non-empty for both examples.

use crate::{editor::grid3d::modes::edit::windows::grid, editor::grid3d::modes::edit::windows::preview};
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::NoConfig;
use crate::editor::grid3d::{command_from_action, GRID3D_PUBLICATION_CONTRACTS, Grid3dRetainedCommandJobFactory};
use crate::editor::grid3d::*;

#[test]
fn the_manifest_declares_both_window_kinds_and_their_utilities() {
    let definition = create_grid3d_editor();
    assert_eq!(definition.id, "s.wfc.grid3d@1/*#editor");
    assert!(definition.window_kinds.iter().any(|window| window.id == grid::WINDOW_KIND_ID));
    assert!(definition.window_kinds.iter().any(|window| window.id == preview::WINDOW_KIND_ID));
    let utilities: Vec<&str> = definition.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(utilities, vec![grid::UTILITY_SELECT, grid::UTILITY_LASSO, grid::UTILITY_PIN, grid::UTILITY_MASK]);
    let lasso = definition.utilities.iter().find(|utility| utility.id == grid::UTILITY_LASSO).expect("lasso is declared");
    assert_eq!(lasso.label, semio_ui_locale::LocalizedLabel::native("Lasso Select", "Lasso-Auswahl"));
    fn assert_disposer_birth<O: semio_plugin::WindowConfigOwner>() {
        let demand = O::store_disposer_birth().expect("the mounted owner declares its disposer birth");
        let disposer = O::build_store_disposer();
        assert_eq!(demand.capacity_bytes, std::mem::size_of_val(disposer.as_ref()));
    }
    assert_disposer_birth::<crate::editor::grid3d::window::Grid3dGridWindowConfigOwner>();
    assert_disposer_birth::<crate::editor::grid3d::window::Grid3dPreviewWindowConfigOwner>();
}

#[test]
fn the_fill_completion_is_owned_by_the_editor_across_window_focus() {
    let definition = create_grid3d_editor();
    let completion = definition.actions.iter().find(|action| action.id == "commit-fill").expect("the editor owns fill completion");
    assert!(!completion.in_palette);
    assert_eq!(completion.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated);
    for window in &definition.window_kinds {
        assert!(window.actions.iter().all(|action| action.id != completion.id));
        assert!(semio_framework::resolve_window_actions(&definition, window).into_iter().any(|action| action.id == completion.id));
    }
}

#[test]
fn every_declared_action_is_migrated_so_it_can_actually_be_dispatched() {
    let definition = create_grid3d_editor();
    for window in &definition.window_kinds {
        for action in &window.actions {
            assert_eq!(action.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated, "action {} would be dead in the interactive app", action.id);
        }
    }
    for command in &definition.commands {
        assert_eq!(command.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated, "command {} would be dead in the interactive app", command.id);
    }
}

#[test]
fn the_grid_declares_one_whole_artifact_command_per_document_verb() {
    assert!(grid::definition().actions.iter().all(|action| action.kind != semio_plugin::ActionKind::Mutation || ["pick-cell", grid::ACTION_WORLD_SELECT, "set-active-tile", grid::ACTION_SET_HOVER, grid::ACTION_WORLD_PICK, "solve"].contains(&action.id.as_str())));
    let commands = grid::commands();
    let ids: Vec<&str> = commands.iter().map(|command| command.id.as_str()).collect();
    for verb in ["change-seed", "resize-grid", "change-cell-sizes", "change-periodicity", "change-solver", "create-tile", "delete-tile", "change-tile-weight", "change-tile-color", "change-tile-label", "rename-tile", "change-tile-shape", "change-rule", "create-rule", "delete-rule", "pin-cells", "restrict-cells", "release-cells", "mask-cells", "unmask-cells", "keep-preview", "collapse-selected"] {
        assert!(ids.contains(&verb), "the grid window must declare {verb}");
    }
}

#[test]
fn the_armed_utility_defaults_to_select_when_no_window_has_one() {
    assert_eq!(grid3d_active_utility(None), grid::UTILITY_SELECT);
}

#[test]
fn every_command_maps_onto_a_real_mutation_builder() {
    let commands = vec![
        Grid3dEditorCommand::ChangeSeed { seed: 1 },
        Grid3dEditorCommand::ResizeGrid { width: 2, height: 2, depth: 2 },
        Grid3dEditorCommand::ChangePeriodicity { periodic_x: true, periodic_y: false, periodic_z: false },
        Grid3dEditorCommand::DeleteTile { id: "wall".into() },
        Grid3dEditorCommand::ChangeSolver { heuristic: "mrv".into(), max_backtracks: Some(500), restart: "geometric".into(), restart_base: Some(8), restart_factor: Some(1.5), max_attempts: 3 },
        Grid3dEditorCommand::PinCells { cells: vec!["0:0:0".into()], tile_id: None },
        Grid3dEditorCommand::RestrictCells { cells: Vec::new(), tile_ids: vec!["wall".into()] },
        Grid3dEditorCommand::CollapseSelected { cells: vec!["1:1:1".into()] },
        Grid3dEditorCommand::SetLayer { axis: crate::schema::snapshot::Grid3dAxis::Z, layer: 2 },
        Grid3dEditorCommand::SelectNeighbours,
        Grid3dEditorCommand::PickCell { cell_id: "1:0:0".into() },
        Grid3dEditorCommand::SetActiveTile { tile_id: "wall".into() },
    ];
    for command in commands {
        let bytes = protocol::OpBinary::encode_op(&command).expect("command encodes");
        assert_eq!(<Grid3dEditorCommand as protocol::OpBinary>::decode_op(&bytes).expect("command decodes"), command);
    }
}

/// 🎯️ Every action a window kind declares has to bridge back through `command_from_action` onto the
/// command it was declared for. The trait default answers `app.command.unsupported` for ALL of them,
/// which is why the whole vocabulary was unreachable from the browser before this bridge existed.
/// 🏛️ The framework injects its own reserved vocabulary onto every window kind (history, clipboard,
/// the six interaction verbs, the utility/tool arming). Those are dispatched by the framework, never
/// through an app's command channel, so they are not this bridge's business.
#[test]
fn every_declared_action_bridges_to_the_command_it_names() {
    let definition = create_grid3d_editor();
    let staged = |args: &[semio_plugin::ActionArgDef]| {
        let chosen = args.iter().filter(|arg| arg.required).filter_map(|arg| match &arg.schema {
            semio_plugin::ArgSchema::String { options, .. } => options.first().map(|option| (arg.id.clone(), semio_framework_value::DslValue::String(option.value.clone()))),
            _ => None,
        });
        semio_framework::effective_action_args(args, &semio_framework_value::DslValue::Object(chosen.collect()), None)
    };
    let arguments: std::collections::BTreeMap<&str, semio_framework_value::DslValue> = [
        ("change-seed", semio_framework_pack_json::parse(r#"{"seed":7}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("resize-grid", semio_framework_pack_json::parse(r#"{"width":2,"height":2,"depth":2}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("change-cell-sizes", semio_framework_pack_json::parse(r#"{"axis":"x","sizes":[1.0,2.0]}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("create-tile", semio_framework_pack_json::parse(r#"{"id":"air"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("delete-tile", semio_framework_pack_json::parse(r#"{"id":"air"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("change-tile-weight", semio_framework_pack_json::parse(r#"{"tileId":"air","weight":2.0}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("change-tile-color", semio_framework_pack_json::parse(r#"{"tileId":"air","r":1,"g":2,"b":3,"a":4}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("create-rule", semio_framework_pack_json::parse(r#"{"id":"r","tileAId":"air","tileBId":"wall","direction":"RIGHT","allowed":true}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("delete-rule", semio_framework_pack_json::parse(r#"{"id":"r"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("restrict-cells", semio_framework_pack_json::parse(r#"{"tileIds":"air"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("commit-fill", Ok(semio_framework::dsl_value!({"payloadJson":"{}"}))),
        ("setCamera", Ok(semio_framework::dsl_value!({"windowId":"preview-1","camera":{"position":[5.0,5.0,5.0],"target":[0.0,0.0,0.0],"zoom":1.0}}))),
        ("importMediaFile", Ok(semio_framework::dsl_value!({"name":"grid3d.json","payload":"{}"}))),
        ("change-tile-label", semio_framework_pack_json::parse(r#"{"tileId":"air","label":"Air"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("rename-tile", semio_framework_pack_json::parse(r#"{"tileId":"air","newId":"gas"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("change-tile-shape", semio_framework_pack_json::parse(r#"{"tileId":"air","shape":"wedge"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        ("change-rule", semio_framework_pack_json::parse(r#"{"id":"r","tileAId":"air","tileBId":"wall","direction":"RIGHT","allowed":true}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
        (grid::ACTION_WORLD_SELECT, semio_framework_pack_json::parse(r#"{"ids":["1:2:3"],"merge":"replace"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value))),
    ]
    .into_iter()
    .map(|(id, value)| (id, value.expect("argument fixture parses")))
    .collect();
    const RESERVED: &[&str] = &[
        "undo",
        "redo",
        "commitCheckpoint",
        "cancelTypedOperation",
        "hostEvent",
        "exportArtifactDocument",
        "importArtifactDocument",
        "exportMediaFile",
        "exportSnapshotFile",
        "createAlternative",
        "switchAlternative",
        "checkoutCheckpoint",
        "copy",
        "cut",
        "paste",
        "revertToCommand",
        "setHistoryCommandFilter",
        "noteShellCommand",
        "recordTutorial",
        "startIntroduction",
        "startTutorial",
        "setActiveUtility",
        "setActiveTool",
        "interactionSelect",
        "interactionHover",
        "clearSelection",
        "selectAll",
        "setSelectionMode",
        "setInteractionGranularity",
    ];
    let mut bridged = 0usize;
    let declared: Vec<(String, Vec<semio_plugin::ActionArgDef>)> = definition.window_kinds.iter().flat_map(|window| window.actions.iter().map(|action| (action.id.clone(), action.args.clone()))).chain(definition.commands.iter().map(|command| (command.id.clone(), command.args.clone()))).chain(definition.actions.iter().filter(|action| GRID3D_RETAINED_TOOL_IDS.contains(&action.id.as_str())).map(|action| (action.id.clone(), action.args.clone()))).collect();
    for (id, declared_args) in &declared {
        if RESERVED.contains(&id.as_str()) || semio_plugin::is_tool_run_action_id(id) {
            continue;
        }
        let args = arguments.get(id.as_str()).cloned().unwrap_or_else(|| staged(declared_args));
        let command = command_from_action(id, Some(&args)).unwrap_or_else(|fault| panic!("verb {id} failed to bridge: {}", fault.message));
        assert_eq!(Grid3dEditor::command_id(&command), id.as_str(), "command_id mismatch for verb {id}");
        bridged += 1;
    }
    assert_eq!(bridged, GRID3D_RETAINED_TOOL_IDS.len(), "every declared grid verb must be exercised");
}

/// 🖱️ The host's plugin-private world pick wraps the cell key in a one-entry `ids` array while the
/// declared verb carries it bare. They stay two commands — `dispatch_typed_command_inner` rejects a
/// command whose id is not the action it was admitted under — but they must carry the SAME key and
/// resolve through the same reducer arm.
#[test]
fn both_pick_lanes_carry_the_same_cell_key() {
    let world = command_from_action(grid::ACTION_WORLD_SELECT, Some(&semio_framework_pack_json::parse(r#"{"ids":["2:1:0"],"merge":"replace"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).expect("args"))).expect("world pick bridges");
    let direct = command_from_action("pick-cell", Some(&semio_framework_pack_json::parse(r#"{"cellId":"2:1:0"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).expect("args"))).expect("pick bridges");
    assert_eq!(world, Grid3dEditorCommand::WorldSelect { cell_id: "2:1:0".into() });
    assert_eq!(direct, Grid3dEditorCommand::PickCell { cell_id: "2:1:0".into() });
    assert_eq!(Grid3dEditor::command_id(&world), grid::ACTION_WORLD_SELECT);
    assert_eq!(Grid3dEditor::command_id(&direct), "pick-cell");
}

/// 🧵️ `Migrated` is the only live classification, so every declared verb runs the retained route and
/// needs an exact app-owned proof; an id missing from the roster or from the publication contracts
/// answers `interactive-job.missing-factory` and is dead in the running app.
#[test]
fn every_declared_verb_carries_a_retained_proof_and_a_publication_lane() {
    let definition = create_grid3d_editor();
    let declared_ids: Vec<&str> = definition.window_kinds.iter().flat_map(|window| window.actions.iter().map(|action| action.id.as_str())).chain(definition.commands.iter().map(|command| command.id.as_str())).chain(definition.actions.iter().map(|action| action.id.as_str())).collect();
    for id in &declared_ids {
        if !GRID3D_RETAINED_TOOL_IDS.contains(id) {
            continue;
        }
        assert!(GRID3D_PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == *id), "declared verb {id} rides the retained route with no publication lane");
    }
    for tool_id in GRID3D_RETAINED_TOOL_IDS {
        assert!(GRID3D_PUBLICATION_CONTRACTS.iter().any(|contract| &contract.tool_id == tool_id), "retained tool {tool_id} declares no publication lane");
        assert!(declared_ids.contains(tool_id), "retained tool {tool_id} is declared by no window kind and no app command, so no pane can ever dispatch it");
    }
}

/// 📚️ Switching examples is ONE tool transaction of existing mutations that carries the authored document exactly onto the example and undoes back, and re-selecting the open example emits nothing.
#[test]
fn switching_example_is_one_undoable_transaction_that_round_trips() {
    for id in [crate::examples::blocks::ID, crate::examples::pipes_3d::ID] {
        assert!(example_snapshot(id).is_some(), "example '{id}' must resolve");
    }
    assert!(example_snapshot("nope").is_none());
    let mut authored = crate::examples::blocks::snapshot();
    authored.tiles.push(crate::schema::snapshot::Grid3dTile { id: "zz-authored".into(), label: Some("Mine".into()), weight: 2.0, media: Default::default() });
    authored.seed = 4242;
    authored.solver.max_attempts = 7;
    let target = crate::examples::pipes_3d::snapshot();
    assert_ne!(target, authored, "the two examples must actually differ");
    let emit = emit_for(&authored, &Grid3dEditorCommand::SetActiveExample { example_id: crate::examples::pipes_3d::ID.into() }).expect("the switch dispatches");
    assert_eq!(emit.artifact_mutations.len(), 1, "one row, whatever the size of the document");
    let inverse = crate::mutations::inverse_grid3d_mutation(&authored, &emit.artifact_mutations[0]).expect("inverts");
    let mut state = applied(&authored, &emit.artifact_mutations);
    assert_eq!(state, target, "the row carries the authored document exactly onto the example");
    state = applied(&state, &inverse);
    assert_eq!(state, authored, "undo restores every authored tile, rule, pin and mask");
}

/// 🧳️ An example loads over a document with every cell of the largest grid pinned as one row, and undo restores it.
#[test]
fn an_example_loads_over_the_largest_pinned_grid_and_undoes() {
    let mut document = crate::examples::blocks::snapshot();
    document.masked.clear();
    document.restricted.clear();
    (document.width, document.height, document.depth) = (64, 64, 64);
    document.cell_sizes_x = vec![1.0; 64];
    document.cell_sizes_y = vec![1.0; 64];
    document.cell_sizes_z = vec![1.0; 64];
    let tile = document.tiles[0].id.clone();
    document.pinned = (0..64 * 64 * 64u32).map(|at| crate::schema::snapshot::Grid3dPinnedCell { x: at % 64, y: at / 64 % 64, z: at / 4096, tile_id: tile.clone() }).collect();
    document.pinned.sort_by_cached_key(|cell| crate::schema::snapshot::cell_key(cell.x, cell.y, cell.z));
    let emit = emit_for(&document, &Grid3dEditorCommand::SetActiveExample { example_id: crate::examples::pipes_3d::ID.into() }).expect("the switch dispatches");
    assert_eq!(emit.artifact_mutations.len(), 1);
    let inverse = crate::mutations::inverse_grid3d_mutation(&document, &emit.artifact_mutations[0]).expect("inverts");
    assert!(semio_framework_pack_json::to_json_string(&inverse[0]).len() < 16 * 1024 * 1024, "the whole edit stays below the canonical edit limit");
    let loaded = applied(&document, &emit.artifact_mutations);
    assert_eq!(loaded, crate::examples::pipes_3d::snapshot());
    assert_eq!(applied(&loaded, &inverse), document);
}

/// 🌱️ The dispatch publishes the batch as one admitted transaction without a `LoadDocument` effect, publishes nothing when the example is already loaded, and refuses an unknown id with a coded fault.
#[test]
fn the_example_switch_dispatches_one_transaction_and_refuses_unknown_ids() {
    let document = crate::examples::blocks::snapshot();
    let emit = emit_for(&document, &Grid3dEditorCommand::SetActiveExample { example_id: crate::examples::pipes_3d::ID.into() }).expect("the switch dispatches");
    assert_eq!(emit.transaction.expect("one tool transaction").tool, format!("{GRID3D_EDITOR_APP_ID}#load-example"));
    assert!(emit.effects.is_empty() && !emit.artifact_mutations.is_empty(), "no LoadDocument effect: the swap rides the history");
    let same = emit_for(&document, &Grid3dEditorCommand::SetActiveExample { example_id: crate::examples::blocks::ID.into() }).expect("re-picking dispatches");
    assert!(same.artifact_mutations.is_empty() && same.transaction.is_none(), "re-picking the loaded example leaves no trace");
    let refusal = emit_for(&document, &Grid3dEditorCommand::SetActiveExample { example_id: "nope".into() }).err().expect("unknown id");
    assert_eq!(refusal.code.0, "wfc.grid3d.example.unknown");
}

/// 📢️ Every coded refusal this editor raises resolves to an en and de notice through the fault table.
#[test]
fn every_coded_refusal_has_an_english_and_german_notice() {
    let notices = <Grid3dEditor as semio_plugin::ArtifactEditor>::fault_notices();
    for code in ["wfc.grid3d.selection.empty", "wfc.grid3d.selection.too-large", "wfc.grid3d.cell.unknown", "wfc.grid3d.tile.colour-needs-inline-mesh", "wfc.grid3d.tile.unknown-shape", "wfc.grid3d.rule.unknown", "wfc.grid3d.example.unknown", "wfc.grid3d.preview.stale"] {
        let label = &notices.iter().find(|(known, _)| *known == code).unwrap_or_else(|| panic!("{code} has no notice")).1;
        for locale in semio_ui_locale::Locale::ALL {
            assert!(!label.resolve(semio_ui_locale::Terminology::ALL[0], locale).trim().is_empty(), "{code} lacks a {locale:?} text");
        }
    }
}

/// ⚖️ LAW: this app's one app-owned factory carries ONE roster — `TOOL_IDS`, its
/// `PUBLICATION_CONTRACTS` and its `bounded_first_step_tool_proofs!` rows name exactly the same
/// tools. The framework refuses app registration outright when they drift
/// (`interactive-job.publication-contract` when a lane contract names an unowned tool,
/// `interactive-job.catalog-incomplete` when a migrated command has no owner-local proof), and that
/// refusal is a guest-side `panic!` — so one missing row aborted the whole wfc component at boot and
/// every one of its panes reached `data-shell-error` instead of `data-shell-ready`.
#[test]
fn the_owned_factory_tool_ids_publication_contracts_and_proofs_are_one_exact_roster() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let tools: std::collections::BTreeSet<&str> = GRID3D_RETAINED_TOOL_IDS.iter().copied().collect();
    let publication: std::collections::BTreeSet<&str> = <Grid3dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(publication, tools, "every owned tool declares exactly one publication-lane contract");
    for contract in <Grid3dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS {
        assert!(!contract.lanes.is_empty(), "tool {} declares no publication lane", contract.tool_id);
    }
    let proofs: std::collections::BTreeSet<&str> = <Grid3dEditor as semio_plugin::ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id()).collect();
    assert_eq!(proofs, tools, "every owned tool carries its owner-local bounded reducer proof");
}

/// 🎯️ LAW (design §22.32): a cell click of an armed writing utility is the framework's one-step tool — ONE tool transaction
/// `s.wfc.grid3d@1/*#editor#<utility>` holding the click's one leaf; `select` yields nothing and leaves zero trace; a view
/// without an admission publishes the leaf plainly.
#[test]
fn a_cell_click_of_an_armed_utility_is_one_tool_transaction() {
    let document = crate::examples::blocks::snapshot();
    let history = semio_plugin::HistoryView::empty();
    let admitted = ArtifactView::with_operation(&document, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    let no_config = NoConfig::default();
    let cfg = ConfigView { snapshot: &no_config, window: None };
    let armed = |utility: &str| {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.active_utility_id = Some(utility.into());
        view
    };
    let click = Grid3dEditorCommand::PickCell { cell_id: "1:0:0".into() };
    let masked = grid3d_command_emit(&click, &admitted, &cfg, Some(&armed(grid::UTILITY_MASK)), &[], None).expect("the armed click dispatches");
    let transaction = masked.transaction.clone().expect("the click is a tool transaction");
    assert_eq!((transaction.tool, masked.artifact_mutations.len()), (format!("{GRID3D_EDITOR_APP_ID}#{}", grid::UTILITY_MASK), 1), "ONE transaction of the click's one leaf");
    let selected = grid3d_command_emit(&click, &admitted, &cfg, Some(&armed(grid::UTILITY_SELECT)), &[], None).expect("select dispatches");
    assert!(selected.transaction.is_none() && selected.artifact_mutations.is_empty(), "select yields nothing: zero trace");
    let plain = grid3d_command_emit(&click, &ArtifactView::new(&document, &history), &cfg, Some(&armed(grid::UTILITY_MASK)), &[], None).expect("a view without an admission dispatches");
    assert!(plain.transaction.is_none() && plain.artifact_mutations.len() == 1, "no admission: the leaf publishes plainly");
}

semio_plugin::history_edit_acceptance_law!("wfc", crate::editor::grid3d::Grid3dEditor, || semio_plugin::App { definition: crate::editor::grid3d::create_grid3d_editor(), examples: Vec::new() }, "../../..");


#[test]
fn every_authored_action_argument_is_exposed_by_its_form() {
    let source = include_str!("../🧫️fixtures/🎛️action-arguments/🔣️.json");
    let oracle: serde_json::Value = serde_json::from_str(source).expect("third-party fixture decoder");
    let native = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native fixture decoder");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&native)).expect("native output"), oracle);
    let commands = grid::commands();
    for case in oracle["cases"].as_array().expect("cases") {
        let action = case["action"].as_str().expect("action");
        let window_actions = grid::definition().actions;
        let declared_args: Vec<semio_plugin::ActionArgDef> = commands.iter().find(|row| row.id == action).map(|row| row.args.clone()).or_else(|| window_actions.iter().find(|row| row.id == action).map(|row| row.args.clone())).expect("declared command");
        let keys: std::collections::BTreeSet<&str> = declared_args.iter().map(|arg| arg.id.as_str()).collect();
        let expected: std::collections::BTreeSet<&str> = case["args"].as_object().expect("arguments").keys().map(String::as_str).collect();
        assert_eq!(keys, expected, "{action} must expose every authored field");
        let args = semio_framework_pack_json::parse(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).expect("argument bag");
        let effective = semio_framework::effective_action_args(&declared_args, &args, None);
        let command = command_from_action(action, Some(&effective)).expect("the form bridges");
        assert_eq!(Grid3dEditor::command_id(&command), action);
        let encoded = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&command)));
        let actual: serde_json::Value = serde_json::from_str(&encoded).expect("serialized command");
        let expected: serde_json::Value = serde_json::from_str(case["commandJson"].as_str().expect("expected command")).expect("oracle command");
        assert_eq!(actual, expected, "{action} keeps every supplied value");
    }
}

/// 📷️ The camera form the world host publishes reads into the window's camera, for either window.
#[test]
fn the_shell_camera_form_reads_into_the_camera_command() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️action-arguments/🔣️.json")).expect("action argument fixture");
    for case in fixture["cameras"].as_array().expect("cameras") {
        let args = semio_framework_pack_json::parse(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).expect("argument bag");
        let command = command_from_action("setCamera", Some(&args)).expect("the shell form bridges");
        let encoded = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&command)));
        let actual: serde_json::Value = serde_json::from_str(&encoded).expect("serialized command");
        let expected: serde_json::Value = serde_json::from_str(case["commandJson"].as_str().expect("expected command")).expect("oracle command");
        assert_eq!(actual, expected);
    }
    let definition = create_grid3d_editor();
    for window in &definition.window_kinds {
        assert!(semio_framework::resolve_window_actions(&definition, window).into_iter().any(|action| action.id == "setCamera"), "{} publishes its camera", window.id);
    }
}

#[test]
fn example_selection_follows_the_shared_language_neutral_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️example-selection/🔣️.json")).expect("example selection fixture");
    let artifact = fixture["artifacts"].as_array().expect("artifacts").iter().find(|row| row["id"] == "grid3d").expect("artifact row");
    let examples = [(crate::examples::blocks::ID, crate::examples::blocks::snapshot()), (crate::examples::pipes_3d::ID, crate::examples::pipes_3d::snapshot())];
    assert_eq!(artifact["examples"], serde_json::json!(examples.iter().map(|(id, _)| *id).collect::<Vec<_>>()));
    for (id, document) in &examples {
        assert_eq!(example_snapshot(id).as_ref(), Some(document), "registered example {id}");
    }
    for case in fixture["cases"].as_array().expect("cases") {
        let selection = case["select"].as_str().expect("selection");
        let index = case["exampleIndex"].as_u64().unwrap_or(0) as usize;
        let input = case["input"].as_str().unwrap_or(examples[index].0);
        let resolved = example_snapshot(input);
        match selection {
            "refuse" => assert!(resolved.is_none(), "{}", case["id"]),
            "named" => assert_eq!(resolved.as_ref(), Some(&examples[index].1), "{}", case["id"]),
            "default" => assert_eq!(resolved.as_ref(), Some(&examples[0].1), "{}", case["id"]),
            other => panic!("unknown selection {other}"),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    use semio_plugin::PluginApp as _;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<semio_plugin::EditorApp<crate::editor::grid3d::Grid3dEditor>>(|| semio_plugin::App { definition: crate::editor::grid3d::create_grid3d_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, "wfc.grid3d.artifact", &view, scope.cx()).await.expect("the artifact body renders");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}


fn emit_for(document: &crate::Grid3dSnapshot, command: &Grid3dEditorCommand) -> Result<semio_plugin::Emit<crate::Grid3dMutation>, semio_plugin::Fault> {
    let history = semio_plugin::HistoryView::empty();
    let no_config = NoConfig::default();
    let admitted = ArtifactView::with_operation(document, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    grid3d_command_emit(command, &admitted, &ConfigView { snapshot: &no_config, window: None }, None, &[], None)
}

/// 🎛️ Accepted `changeSolver` settings emit exactly one `ChangeSolver`, without the parameters the chosen restart kind does not take.
#[test]
fn accepted_solver_settings_emit_exactly_one_change_solver() {
    use crate::schema::snapshot::{Grid3dHeuristic, Grid3dRestart, Grid3dRestartKind, Grid3dSolver};
    let document = crate::examples::blocks::snapshot();
    for (restart, kind, base, factor) in [
        ("never", Grid3dRestartKind::Never, None, None),
        ("fixed", Grid3dRestartKind::Fixed, Some(8), None),
        ("geometric", Grid3dRestartKind::Geometric, Some(8), Some(1.5)),
        ("luby", Grid3dRestartKind::Luby, Some(8), None),
    ] {
        let command = Grid3dEditorCommand::ChangeSolver { heuristic: "mrv".into(), max_backtracks: Some(500), restart: restart.into(), restart_base: Some(8), restart_factor: Some(1.5), max_attempts: 3 };
        let emit = emit_for(&document, &command).expect("accepted settings dispatch");
        let solver = Grid3dSolver { heuristic: Grid3dHeuristic::Mrv, max_backtracks: Some(500), restart: Grid3dRestart { kind, base, factor }, max_attempts: 3 };
        assert_eq!(emit.artifact_mutations, vec![crate::mutations::change_solver(solver)], "{restart}");
    }
}

/// 🚫️ Every missing or invalid argument of the language-neutral fixture is refused under its code, which has an en and de notice.
#[test]
fn missing_and_invalid_arguments_are_refused_with_localized_notices() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️action-arguments/🔣️.json")).expect("action argument fixture");
    let notices = <Grid3dEditor as semio_plugin::ArtifactEditor>::fault_notices();
    let document = crate::examples::blocks::snapshot();
    for case in fixture["refusals"].as_array().expect("refusals") {
        let name = case["name"].as_str().expect("name");
        let code = case["code"].as_str().expect("code");
        let args = semio_framework_pack_json::parse(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).expect("argument bag");
        let refusal = command_from_action(case["action"].as_str().expect("action"), Some(&args)).and_then(|command| emit_for(&document, &command).map(|_| ())).err().unwrap_or_else(|| panic!("{name} is refused"));
        assert_eq!(&refusal.code.0[..], code, "{name}");
        let label = &notices.iter().find(|(known, _)| *known == code).unwrap_or_else(|| panic!("{code} has no notice")).1;
        for locale in semio_ui_locale::Locale::ALL {
            assert!(!label.resolve(semio_ui_locale::Terminology::ALL[0], locale).trim().is_empty(), "{code} lacks a {locale:?} text");
        }
    }
}

/// 🎨️ A colour change on a composed mesh child is refused with a localized fault instead of silently replacing its geometry.
#[test]
fn recolouring_a_mesh_child_tile_is_refused_not_destroyed() {
    let mut document = crate::examples::blocks::snapshot();
    document.tiles[0].media = crate::schema::snapshot::Grid3dTileMedia::MeshChild { child: semio_s_artifact_wfc_grid3d_snapshot::mesh_child_handle("mesh-a") };
    let refusal = emit_for(&document, &Grid3dEditorCommand::ChangeTileColor { tile_id: document.tiles[0].id.clone(), r: 1, g: 2, b: 3, a: 4 }).err().expect("a mesh child keeps its geometry");
    assert!(refusal.code.0 == "wfc.grid3d.tile.colour-needs-inline-mesh", "{}", refusal.message);
    let inline = emit_for(&crate::examples::blocks::snapshot(), &Grid3dEditorCommand::ChangeTileColor { tile_id: document.tiles[1].id.clone(), r: 1, g: 2, b: 3, a: 4 }).expect("an inline mesh recolours");
    assert_eq!(inline.artifact_mutations.len(), 1);
}

/// 🔷️ Every primitive shape yields closed unit-box geometry whose indices all address a vertex.
#[test]
fn primitive_shapes_are_well_formed_unit_box_meshes() {
    for shape in TILE_SHAPES {
        let Some(crate::schema::snapshot::Grid3dTileMedia::Mesh { mesh }) = shape_media(shape, None) else { panic!("{shape} is a mesh") };
        assert_eq!(mesh.positions.len() % 3, 0);
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(mesh.positions.iter().all(|coordinate| (0.0..=1.0).contains(coordinate)));
        assert!(mesh.indices.iter().all(|index| (*index as usize) < mesh.positions.len() / 3));
    }
    assert!(shape_media("sphere", None).is_none());
}

/// ⛓️ A rule change keeps the tiles it is not given and refuses an unknown rule with a localized fault.
#[test]
fn a_rule_change_resolves_omitted_tiles_from_the_existing_rule() {
    let document = crate::examples::blocks::snapshot();
    let rule = document.rules[0].clone();
    let emit = emit_for(&document, &Grid3dEditorCommand::ChangeRule { id: rule.id.clone(), tile_a_id: None, tile_b_id: None, direction: rule.direction, allowed: !rule.allowed }).expect("an existing rule changes");
    assert_eq!(emit.artifact_mutations, vec![crate::mutations::change_rule(rule.id.clone(), rule.tile_a_id, rule.tile_b_id, rule.direction, !rule.allowed)]);
    let refusal = emit_for(&document, &Grid3dEditorCommand::ChangeRule { id: "missing".into(), tile_a_id: None, tile_b_id: None, direction: rule.direction, allowed: true }).err().expect("an unknown rule is refused");
    assert_eq!(refusal.code.0, "wfc.grid3d.rule.unknown");
}

/// 🛑️ The grid cap holds at the editor: a resize past the cell budget is refused by the mutation with both languages.
#[test]
fn an_oversized_resize_is_refused_with_the_limit_code() {
    let document = crate::examples::blocks::snapshot();
    let emit = emit_for(&document, &Grid3dEditorCommand::ResizeGrid { width: 1000, height: 1000, depth: 1000 }).expect("the reducer emits the mutation");
    let outcome = <crate::Grid3dMutation as protocol::ColdMutation<crate::Grid3dSnapshot>>::diff(&emit.artifact_mutations[0], &document);
    let message = outcome.messages().first().expect("a refusal");
    assert_eq!(message.code.0, "mutation.limit");
}

/// 📢️ The published notice table keeps every framework rule, so the component's `describe` never refuses it.
#[test]
fn the_fault_notice_table_is_publishable() {
    let table = semio_framework::fault_notice_definitions(<Grid3dEditor as semio_plugin::ArtifactEditor>::fault_notices());
    assert_eq!(semio_framework::validate_fault_notices(&table), []);
}

/// 🪪️ The component's own registration of this editor accepts its notices and every tool's cancellation proof, so `describe` never refuses it.
#[test]
fn the_editor_registers_like_the_component_does() {
    let _registration = semio_plugin::plugin_app_close_prelude::editor_registration::<crate::editor::grid3d::Grid3dEditor>(crate::editor::grid3d::create_grid3d_editor());
}

fn selected_emit(document: &crate::Grid3dSnapshot, command: &Grid3dEditorCommand, selected: &[&str], shown: Option<&crate::editor::grid3d::modes::edit::tools::fill::Grid3dFillPayload>) -> semio_plugin::Emit<crate::Grid3dMutation> {
    let history = semio_plugin::HistoryView::empty();
    let no_config = NoConfig::default();
    let admitted = ArtifactView::with_operation(document, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    let selected: Vec<String> = selected.iter().map(|id| (*id).to_string()).collect();
    grid3d_command_emit(command, &admitted, &ConfigView { snapshot: &no_config, window: None }, None, &selected, shown).expect("the command dispatches")
}

fn applied(document: &crate::Grid3dSnapshot, steps: &[crate::Grid3dMutation]) -> crate::Grid3dSnapshot {
    let mut state = document.clone();
    for step in steps {
        vcs::apply_mutation(&state, step).map(|(next, _)| state = next).expect("step applies");
    }
    state
}

/// 🎯️ One batch verb over a multi-selection is ONE tool transaction, so it undoes as one step.
#[test]
fn a_batch_over_the_selection_is_one_tool_transaction() {
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    let tile = document.tiles[0].id.clone();
    let selection = ["0:0:0", "1:0:0", "2:0:0", "tile:ignored"];
    let pinned = selected_emit(&document, &Grid3dEditorCommand::PinCells { cells: Vec::new(), tile_id: Some(tile.clone()) }, &selection, None);
    assert_eq!(pinned.transaction.as_ref().map(|transaction| transaction.tool.clone()), Some(format!("{GRID3D_EDITOR_APP_ID}#pin-cells")));
    let document = applied(&document, &pinned.artifact_mutations);
    assert_eq!(document.pinned.len(), 3);
    let restricted = selected_emit(&document, &Grid3dEditorCommand::RestrictCells { cells: Vec::new(), tile_ids: vec![tile.clone()] }, &selection, None);
    let document = applied(&document, &restricted.artifact_mutations);
    assert_eq!((document.pinned.len(), document.restricted.len()), (3, 3), "a restriction that allows the pin keeps it");
    let released = selected_emit(&document, &Grid3dEditorCommand::ReleaseCells { cells: Vec::new() }, &selection, None);
    let document = applied(&document, &released.artifact_mutations);
    assert_eq!((document.pinned.len(), document.restricted.len()), (0, 0));
}

/// 📥️ Keep turns the shown collapse, partial or complete, into pins for the selection, else for everything shown.
#[test]
fn keeping_the_shown_collapse_pins_its_decided_cells() {
    use crate::editor::grid3d::modes::edit::tools::fill::{code_width, pack_codes, Grid3dFillPayload};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    let tiles: Vec<String> = document.tiles.iter().map(|tile| tile.id.clone()).collect();
    let open = tiles.len() as u32 + tiles.len() as u32;
    let payload = Grid3dFillPayload { source_revision: vec![7; 32], tiles: tiles.clone(), first: 0, count: 3, cells: pack_codes([2, open, 3], code_width(tiles.len())), decided: 2, ..Default::default() };
    let all = selected_emit(&document, &Grid3dEditorCommand::KeepPreview { cells: Vec::new() }, &[], Some(&payload));
    assert_eq!(applied(&document, &all.artifact_mutations).pinned.len(), 2, "open cells are left open");
    let one = selected_emit(&document, &Grid3dEditorCommand::KeepPreview { cells: Vec::new() }, &["2:0:0"], Some(&payload));
    assert_eq!(applied(&document, &one.artifact_mutations).pinned.iter().map(|cell| (cell.x, cell.tile_id.clone())).collect::<Vec<_>>(), vec![(2, tiles[1].clone())]);
}

/// 🧳️ Keeping a solution of the largest allowed grid, every cell restricted, is one transaction of packed rows that pins every cell, undoes and redoes.
#[test]
fn keeping_the_largest_grid_is_one_transaction_that_pins_every_cell() {
    use crate::editor::grid3d::modes::edit::tools::fill::{code_width, pack_codes, Grid3dFillPayload};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    (document.width, document.height, document.depth) = (64, 64, 64);
    document.cell_sizes_x = vec![1.0; 64];
    document.cell_sizes_y = vec![1.0; 64];
    document.cell_sizes_z = vec![1.0; 64];
    let tiles: Vec<String> = document.tiles.iter().map(|tile| tile.id.clone()).collect();
    let cells = 64 * 64 * 64;
    document.restricted = (0..64).flat_map(|z| (0..64).flat_map(move |y| (0..64).map(move |x| (x, y, z)))).map(|(x, y, z)| crate::schema::snapshot::Grid3dRestrictedCell { x, y, z, tile_ids: tiles.clone() }).collect();
    document.restricted.sort_by_cached_key(|cell| crate::schema::snapshot::cell_key(cell.x, cell.y, cell.z));
    let payload = Grid3dFillPayload { source_revision: vec![7; 32], tiles: tiles.clone(), first: 0, count: cells, cells: pack_codes((0..cells).map(|at| 2 + at % tiles.len() as u32), code_width(tiles.len())), decided: cells, done: true, ..Default::default() };
    let emit = selected_emit(&document, &Grid3dEditorCommand::KeepPreview { cells: Vec::new() }, &[], Some(&payload));
    assert_eq!(emit.artifact_mutations.len(), 8, "262,144 restricted cells travel as eight rows of one transaction, their restrictions untouched");
    assert!(emit.artifact_mutations.iter().all(|row| semio_framework_pack_json::to_json_string(row).len() < 100_000), "a row stays far below every message limit");
    let kept = applied(&document, &emit.artifact_mutations);
    assert_eq!((kept.pinned.len(), kept.restricted.len()), (cells as usize, cells as usize));
    let mut undo = Vec::new();
    let mut state = document.clone();
    for step in &emit.artifact_mutations {
        undo.extend(crate::standards::v1::subsets::any::schema::mutations::inverse_grid3d_mutation(&state, step).expect("inverse"));
        state = applied(&state, std::slice::from_ref(step));
    }
    undo.reverse();
    let undone = applied(&kept, &undo);
    assert_eq!(undone, document);
    assert_eq!(applied(&undone, &emit.artifact_mutations), kept, "redo pins them again");
}

/// 🕹️ The selection helpers write the shared `cell` domain and never the document.
#[test]
fn the_selection_helpers_write_only_the_cell_domain() {
    let document = crate::examples::blocks::snapshot();
    let emit = selected_emit(&document, &Grid3dEditorCommand::SelectColumn { axis: crate::schema::snapshot::Grid3dAxis::Y }, &["1:0:2"], None);
    assert!(emit.artifact_mutations.is_empty() && emit.transaction.is_none());
    let write = emit.interaction_writes.first().expect("one selection write");
    assert_eq!(write.domain, grid::INTERACTION_DOMAIN);
    assert_eq!(write.targets.iter().map(|target| target.id.clone()).collect::<Vec<_>>(), (0..document.height).map(|y| format!("1:{y}:2")).collect::<Vec<_>>());
}

/// ⌨️ A keyboard alone selects, extends, selects all, pins a candidate and releases: every step is a declared, bound action.
#[test]
fn the_keyboard_reaches_selection_pinning_and_release() {
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    let bound: std::collections::BTreeSet<(String, String)> = create_grid3d_editor().keybindings.iter().map(|binding| (binding.keys.clone(), binding.action.action.clone())).collect();
    for id in STEP_IDS.iter().map(|(id, ..)| *id).chain(CANDIDATE_IDS) {
        assert!(bound.iter().any(|(_, action)| action == id), "{id} has no key");
    }
    for (keys, id) in [("mod+a", "select-all-cells"), ("delete,backspace", "release-cells"), ("shift+u", "release-cells"), ("shift+enter", "collapse-selected"), ("shift+k", "keep-preview")] {
        assert!(bound.contains(&(keys.to_string(), id.to_string())), "{keys} does not run {id}");
    }
    assert!(!bound.iter().any(|(keys, _)| keys == "enter" || keys == "p"), "plain Enter belongs to the graph view");
    let started = selected_emit(&document, &command_from_action("select-right", None).expect("bridges"), &[], None);
    assert_eq!(started.interaction_writes[0].targets.iter().map(|target| target.id.clone()).collect::<Vec<_>>(), vec!["0:0:0".to_string()]);
    let extended = selected_emit(&document, &command_from_action("extend-right", None).expect("bridges"), &["0:0:0"], None);
    assert_eq!(extended.interaction_writes[0].targets.iter().map(|target| target.id.clone()).collect::<Vec<_>>(), vec!["0:0:0".to_string(), "1:0:0".to_string()]);
    let all = selected_emit(&document, &Grid3dEditorCommand::SelectAllCells, &[], None);
    assert_eq!(all.interaction_writes[0].targets.len(), (document.width * document.height * document.depth) as usize);
    let pinned = selected_emit(&document, &Grid3dEditorCommand::PinCandidate { slot: 1 }, &["0:0:0", "1:0:0"], None);
    assert_eq!(applied(&document, &pinned.artifact_mutations).pinned.len(), 2);
}

/// 🚷️ Every way to pin an excluded tile is refused as a whole with the notice that names the cells.
#[test]
fn pinning_a_tile_the_restriction_excludes_is_refused_as_a_whole() {
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.restricted.clear();
    let (first, second) = (document.tiles[0].id.clone(), document.tiles[1].id.clone());
    let restricted = selected_emit(&document, &Grid3dEditorCommand::RestrictCells { cells: Vec::new(), tile_ids: vec![first] }, &["0:0:0"], None);
    let document = applied(&document, &restricted.artifact_mutations);
    let history = semio_plugin::HistoryView::empty();
    let no_config = NoConfig::default();
    let admitted = ArtifactView::with_operation(&document, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: [7; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() });
    let selected = vec!["0:0:0".to_string(), "1:0:0".to_string()];
    let refused = grid3d_command_emit(&Grid3dEditorCommand::PinCells { cells: Vec::new(), tile_id: Some(second) }, &admitted, &ConfigView { snapshot: &no_config, window: None }, None, &selected, None);
    assert!(format!("{:?}", refused.err().expect("refused")).contains("wfc.grid3d.pin.excluded"));
}

/// 🤝️ A pin and a restriction share a cell exactly when the restriction allows the pinned tile, and deleting that tile undoes.
#[test]
fn a_pin_and_a_restriction_that_allows_it_share_a_cell() {
    use crate::schema::snapshot::{Grid3dPinnedCell, Grid3dRestrictedCell};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.restricted.clear();
    let (first, second) = (document.tiles[0].id.clone(), document.tiles[1].id.clone());
    let mut allowed = vec![first.clone(), second.clone()];
    allowed.sort();
    let row = Grid3dRestrictedCell { x: 1, y: 0, z: 0, tile_ids: allowed };
    let restricted = applied(&document, &[crate::mutations::restrict_cell(row.clone())]);
    let outside: crate::Grid3dMutation = crate::mutations::pin_cell(Grid3dPinnedCell { x: 1, y: 0, z: 0, tile_id: document.tiles[2].id.clone() });
    let (unchanged, refusals) = vcs::apply_mutation(&restricted, &outside).expect("a refusal applies nothing");
    assert!(unchanged == restricted && !refusals.is_empty(), "a pin outside the restriction is refused");
    let both = applied(&restricted, &[crate::mutations::pin_cell(Grid3dPinnedCell { x: 1, y: 0, z: 0, tile_id: first.clone() })]);
    assert_eq!((both.pinned.len(), both.restricted.len()), (1, 1));
    let delete = crate::mutations::delete_tile(first);
    let mut undo = crate::mutations::inverse_grid3d_mutation(&both, &delete).expect("inverse");
    undo.reverse();
    assert_eq!(applied(&applied(&both, std::slice::from_ref(&delete)), &undo), both);
}

/// 🗑️ Deleting a tile that many cells are pinned to and restricted to undoes and redoes to the same document.
#[test]
fn deleting_a_tile_pinned_and_restricted_in_many_cells_undoes_the_whole_document() {
    use crate::schema::snapshot::{cell_key, Grid3dPinnedCell, Grid3dRestrictedCell};
    let mut document = crate::examples::blocks::snapshot();
    document.masked.clear();
    (document.width, document.height, document.depth) = (8, 8, 1);
    (document.cell_sizes_x, document.cell_sizes_y, document.cell_sizes_z) = (vec![1.0; 8], vec![1.0; 8], vec![1.0]);
    let (gone, kept) = (document.tiles[0].id.clone(), document.tiles[1].id.clone());
    let mut both = vec![gone.clone(), kept.clone()];
    both.sort();
    let cells: Vec<(u32, u32)> = (0..8).flat_map(|y| (0..8).map(move |x| (x, y))).collect();
    document.restricted = cells.iter().map(|&(x, y)| Grid3dRestrictedCell { x, y, z: 0, tile_ids: if x < 2 { vec![gone.clone()] } else { both.clone() } }).collect();
    document.pinned = cells.iter().filter(|(x, _)| *x < 6).map(|&(x, y)| Grid3dPinnedCell { x, y, z: 0, tile_id: if x < 4 { gone.clone() } else { kept.clone() } }).collect();
    document.restricted.sort_by_cached_key(|cell| cell_key(cell.x, cell.y, cell.z));
    document.pinned.sort_by_cached_key(|cell| cell_key(cell.x, cell.y, cell.z));
    let delete = crate::mutations::delete_tile(gone);
    let mut undo = crate::mutations::inverse_grid3d_mutation(&document, &delete).expect("inverse");
    undo.reverse();
    let deleted = applied(&document, std::slice::from_ref(&delete));
    assert_eq!((deleted.pinned.len(), deleted.restricted.len()), (16, 48));
    let undone = applied(&deleted, &undo);
    assert_eq!(undone, document);
    assert_eq!(applied(&undone, std::slice::from_ref(&delete)), deleted, "redo");
}

/// 👥️ Undo and redo of one user's selection edit leave the pins a second user set elsewhere in the meantime.
#[test]
fn undoing_a_selection_edit_keeps_the_pins_another_user_set_elsewhere() {
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    let tile = document.tiles[0].id.clone();
    let pin = |cells: &[&str], document: &crate::Grid3dSnapshot| selected_emit(document, &Grid3dEditorCommand::PinCells { cells: Vec::new(), tile_id: Some(tile.clone()) }, cells, None).artifact_mutations;
    let payload = {
        use crate::editor::grid3d::modes::edit::tools::fill::{code_width, pack_codes, Grid3dFillPayload};
        let cells = document.width * document.height * document.depth;
        Grid3dFillPayload { source_revision: vec![7; 32], tiles: document.tiles.iter().map(|tile| tile.id.clone()).collect(), count: cells, cells: pack_codes((0..cells).map(|_| 2), code_width(document.tiles.len())), decided: cells, done: true, ..Default::default() }
    };
    let by_hand = pin(&["0:0:0", "1:0:0"], &document);
    let kept = selected_emit(&document, &Grid3dEditorCommand::KeepPreview { cells: vec!["0:0:0".into(), "1:0:0".into()] }, &[], Some(&payload)).artifact_mutations;
    for edit in [by_hand, kept] {
        let mut undo = Vec::new();
        let mut state = document.clone();
        for step in &edit {
            undo.extend(crate::mutations::inverse_grid3d_mutation(&state, step).expect("inverse"));
            state = applied(&state, std::slice::from_ref(step));
        }
        undo.reverse();
        let other = pin(&["2:0:0", "2:0:1"], &state);
        let both = applied(&state, &other);
        let theirs = applied(&document, &other);
        assert_eq!((both.pinned.len(), theirs.pinned.len()), (4, 2));
        let undone = applied(&both, &undo);
        assert_eq!(undone, theirs, "undo takes back only the first user's cells");
        assert_eq!(applied(&undone, &edit), both, "redo");
    }
}

/// 🔁️ Replays a log the way the store does after an undo or a merge: every operation applies what it still can.
fn replayed(document: &crate::Grid3dSnapshot, log: &[&[crate::Grid3dMutation]]) -> crate::Grid3dSnapshot {
    log.iter().flat_map(|edit| edit.iter()).fold(document.clone(), |state, step| vcs::apply_mutation(&state, step).expect("a replayed step never errs").0)
}

/// 🚧️ A packed row applies every cell it still can and counts the rest; another grid or tile list skips it whole.
#[test]
fn a_packed_row_skips_and_counts_stale_cells() {
    use crate::schema::snapshot::{Grid3dCell, Grid3dRestrictedCell, Grid3dTile};
    use crate::standards::v1::subsets::any::schema::mutations::set_cell_pins::{cell_layout, pack_words, set_cell_pins};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    let row: crate::Grid3dMutation = set_cell_pins(cell_layout(&document), 0, pack_words(&[0, 0, 0]));
    let run = |document: &crate::Grid3dSnapshot| {
        let (next, messages) = vcs::apply_mutation(document, &row).expect("applies");
        (next.pinned.iter().map(|cell| cell.x).collect::<Vec<_>>(), messages.into_iter().map(|message| (format!("{:?}", message.level), message.message)).collect::<Vec<_>>())
    };
    assert_eq!(run(&document), (vec![0, 1, 2], Vec::new()));
    let mask = |x: u32| -> crate::Grid3dMutation { crate::mutations::mask_cell(Grid3dCell { x, y: 0, z: 0 }) };
    let restrict: crate::Grid3dMutation = crate::mutations::restrict_cell(Grid3dRestrictedCell { x: 0, y: 0, z: 0, tile_ids: vec![document.tiles[1].id.clone()] });
    for stale in [mask(0), restrict] {
        let (pins, messages) = run(&applied(&document, std::slice::from_ref(&stale)));
        assert_eq!(pins, vec![1, 2]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].0 == "Warning" && messages[0].1.starts_with("1 of 3 cells skipped"), "{messages:?}");
    }
    let (pins, messages) = run(&applied(&document, &[mask(0), mask(1), mask(2)]));
    assert!(pins.is_empty() && messages[0].0 == "Warning" && messages[0].1.starts_with("3 of 3 cells skipped"), "nothing left to apply: {messages:?}");
    let resize: crate::Grid3dMutation = crate::mutations::resize_grid(2, 3, 4);
    let tile: crate::Grid3dMutation = crate::mutations::create_tile(Grid3dTile { id: "zz-new".into(), label: None, weight: 1.0, media: Default::default() });
    let delete: crate::Grid3dMutation = crate::mutations::delete_tile(document.tiles[2].id.clone());
    for changed in [resize, tile, delete] {
        let (pins, messages) = run(&applied(&document, std::slice::from_ref(&changed)));
        assert!(pins.is_empty() && messages[0].0 == "Warning" && messages[0].1.contains("solve or select again"), "{messages:?}");
    }
}

/// 👥️ A second user's edits below and above a reverted step replay around it, and redo brings the same document back.
#[test]
fn replaying_with_and_without_a_step_keeps_the_other_users_edits() {
    use crate::schema::snapshot::{Grid3dCell, Grid3dPinnedCell};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    let tile = document.tiles[0].id.clone();
    let mine: Vec<crate::Grid3dMutation> = (0..3).map(|x| crate::mutations::pin_cell(Grid3dPinnedCell { x, y: 0, z: 0, tile_id: tile.clone() })).collect();
    let theirs: Vec<crate::Grid3dMutation> = vec![crate::mutations::pin_cell(Grid3dPinnedCell { x: 3, y: 0, z: 0, tile_id: tile.clone() })];
    let masking: Vec<crate::Grid3dMutation> = vec![crate::mutations::mask_cell(Grid3dCell { x: 0, y: 0, z: 0 })];
    let pinned = |state: &crate::Grid3dSnapshot| state.pinned.iter().map(|cell| cell.x).collect::<Vec<_>>();
    for log in [[&theirs, &mine], [&mine, &theirs]] {
        assert_eq!(pinned(&replayed(&document, &[log[0], log[1]])), vec![0, 1, 2, 3], "done and redone");
    }
    assert_eq!(pinned(&replayed(&document, &[&theirs])), vec![3], "undone");
    let below = replayed(&document, &[&masking, &mine]);
    assert_eq!((pinned(&below), below.masked.len()), (vec![1, 2], 1), "the masked cell is left out, the rest is pinned");
    let above = replayed(&document, &[&mine, &masking]);
    assert_eq!((pinned(&above), above.masked.len()), (vec![0, 1, 2], 0), "masking a pinned cell has no effect");
    assert_eq!(replayed(&document, &[&masking]).masked.len(), 1, "it takes effect once the pins are undone");
    let delete = vec![crate::mutations::delete_tile(tile)];
    let base = replayed(&document, &[&mine]);
    assert_eq!(replayed(&base, &[&masking]), base, "with the delete undone, masking a pinned cell has no effect");
    assert_eq!(replayed(&base, &[&delete, &masking]).masked.len(), 1, "redone, the cell is free and masked");
}

/// ⚖️ One person's edit taken back beside another's, for an edit that depends on it and one that lies elsewhere: both replicas
/// keep the same document and history.
#[semio_framework_async_macros::async_test]
async fn undo_keeps_the_replicas_of_two_people_converged() {
    let document = crate::examples::blocks::snapshot();
    let (first, second) = (document.tiles[0].id.clone(), document.tiles[1].id.clone());
    let restrict = Grid3dEditorCommand::RestrictCells { cells: vec!["1:0:0".into()], tile_ids: vec![first] };
    let release = Grid3dEditorCommand::ReleaseCells { cells: vec!["1:0:0".into()] };
    for (channel, cell) in [("mem://wfc-grid3d-undo-dependent", "1:0:0"), ("mem://wfc-grid3d-undo-elsewhere", "2:0:0")] {
        let pin = Grid3dEditorCommand::PinCells { cells: vec![cell.into()], tile_id: Some(second.clone()) };
        semio_plugin::artifact_app_laws::assert_undo_keeps_replicas_converged::<semio_plugin::EditorApp<Grid3dEditor>, _, _, _>(
            channel,
            || async { semio_plugin::App { definition: create_grid3d_editor(), examples: Vec::new() } },
            &semio_plugin::artifact_app_laws::UndoMergePair { setup: vec![restrict.clone()], first: release.clone(), second: pin },
            |app| app.snapshot().expect("snapshot"),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut semio_plugin::artifact_app_laws::fixture_identity(),
        )
        .await;
    }
}

/// 🙈️ A command over a selection with a masked cell is refused as a whole.
#[test]
fn pinning_a_selection_with_a_masked_cell_is_refused() {
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.restricted.clear();
    document.masked = vec![crate::schema::snapshot::Grid3dCell { x: 1, y: 0, z: 0 }];
    let history = semio_plugin::HistoryView::empty();
    let no_config = NoConfig::default();
    let view = ArtifactView::new(&document, &history);
    let selected = vec!["0:0:0".to_string(), "1:0:0".to_string()];
    let tile = document.tiles[0].id.clone();
    for command in [Grid3dEditorCommand::PinCells { cells: Vec::new(), tile_id: Some(tile.clone()) }, Grid3dEditorCommand::RestrictCells { cells: Vec::new(), tile_ids: vec![tile.clone()] }] {
        let refused = grid3d_command_emit(&command, &view, &ConfigView { snapshot: &no_config, window: None }, None, &selected, None);
        assert!(format!("{:?}", refused.err().expect("refused")).contains("wfc.grid3d.cell.masked"));
    }
}

/// 🚷️ Replacing the content cannot pin a tile the same content excludes.
#[test]
fn replacing_the_content_with_an_excluded_pin_is_refused_as_a_whole() {
    use crate::schema::snapshot::{Grid3dPinnedCell, Grid3dRestrictedCell};
    use crate::standards::v1::subsets::any::schema::mutations::replace_content::{replace_content, Grid3dContent};
    let mut document = crate::examples::blocks::snapshot();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    let mut content = Grid3dContent::of(&document);
    content.restricted = vec![Grid3dRestrictedCell { x: 0, y: 0, z: 0, tile_ids: vec![document.tiles[0].id.clone()] }];
    content.pinned = vec![Grid3dPinnedCell { x: 0, y: 0, z: 0, tile_id: document.tiles[1].id.clone() }];
    let replace: crate::Grid3dMutation = replace_content(content);
    let (unchanged, refusals) = vcs::apply_mutation(&document, &replace).expect("a refusal applies nothing");
    assert!(unchanged == document && !refusals.is_empty());
}

/// 🛑️ A live fill out of backtracks ends on a named danger step, its preview keeps every decided cell and Keep commits them in one transaction.
#[test]
fn a_run_out_of_backtracks_keeps_its_partial_result() {
    use crate::editor::grid3d::modes::edit::tools::fill::{Grid3dFillPayload, Grid3dFillRunJob};
    use crate::schema::snapshot::{Grid3dCell, Grid3dDirection, Grid3dPinnedCell, Grid3dRule, Grid3dSolver, Grid3dTile};
    let mut document = crate::examples::blocks::snapshot();
    (document.width, document.height, document.depth) = (3, 2, 1);
    (document.cell_sizes_x, document.cell_sizes_y, document.cell_sizes_z) = (vec![1.0; 3], vec![1.0; 2], vec![1.0]);
    (document.periodic_x, document.periodic_y, document.periodic_z) = (true, false, false);
    document.tiles = ["a", "b"].map(|id| Grid3dTile { id: id.into(), label: None, weight: 1.0, media: Default::default() }).to_vec();
    let rule = |direction: Grid3dDirection, at: usize, a: &str, b: &str| Grid3dRule { id: format!("{at}-{a}-{b}"), tile_a_id: a.into(), tile_b_id: b.into(), direction, allowed: true };
    document.rules = [("a", "b"), ("b", "a")].map(|(a, b)| rule(Grid3dDirection::Right, 0, a, b)).into_iter().chain([("a", "a"), ("a", "b"), ("b", "a"), ("b", "b")].map(|(a, b)| rule(Grid3dDirection::Top, 1, a, b))).collect();
    document.pinned = vec![Grid3dPinnedCell { x: 0, y: 1, z: 0, tile_id: "a".into() }];
    document.masked = vec![Grid3dCell { x: 2, y: 1, z: 0 }];
    document.restricted.clear();
    document.solver = Grid3dSolver { max_backtracks: Some(0), ..document.solver };

    let identity = semio_framework_tool_run::ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 90_007, run: 1 }, [7; 32]);
    let port = semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity, std::sync::Arc::new(document.clone()), port.clone());
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1));
    let mut danger = false;
    let last = (0..500_000)
        .find_map(|_| {
            let bytes = driver.step(&mut job, 64, |outcome| match outcome {
                Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Some((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
                _ => None,
            })?;
            let tick = semio_framework_tool_run::ToolRunTick::decode(&bytes).expect("tick decodes");
            danger |= tick.steps.iter().any(|step| step.kind == semio_framework_tool_run::ToolRunStepKind::Danger);
            tick.payload.as_ref().and_then(|bytes| Grid3dFillPayload::decode(bytes)).filter(|payload| payload.done)
        })
        .expect("the run ends");
    assert!((0..4096).any(|_| { driver.step(&mut job, 64, |_| ()); port.has_effects() }), "the partial collapse is stored");
    driver.close(&mut job);
    assert!(danger && !last.contradiction, "the run stops on a limit, not on a contradiction");
    let decided: Vec<_> = last.decided_assignments(&document).into_iter().map(|row| (row.x, row.y, row.tile_id)).collect();
    assert!(decided.contains(&(0, 1, "a".to_string())) && decided.contains(&(1, 1, "b".to_string())), "the propagated row is kept: {decided:?}");
    assert_eq!(decided.len(), last.decided as usize, "every decided cell is named");
    let kept = selected_emit(&document, &Grid3dEditorCommand::KeepPreview { cells: Vec::new() }, &[], Some(&last));
    assert!(kept.transaction.is_some(), "one undo step");
    assert_eq!(applied(&document, &kept.artifact_mutations).pinned.len(), decided.len());
}

#[test]
fn every_published_step_agrees_on_the_contradiction_mark_and_the_count() {
    use crate::editor::grid3d::modes::edit::tools::fill::{Grid3dFillPayload, Grid3dFillRunJob};
    use crate::editor::grid3d::modes::edit::windows::preview::shown_states;
    use crate::schema::scene_internals::volume::CellState;
    use semio_framework_job::JobOutcomeBorrow;
    use semio_framework_tool_run::ToolRunIdentity;
    use std::sync::Arc;
    use crate::schema::snapshot::{Grid3dDirection, Grid3dRule, Grid3dTile};
    let mut document = crate::examples::blocks::snapshot();
    (document.width, document.height, document.depth) = (3, 1, 1);
    (document.cell_sizes_x, document.cell_sizes_y, document.cell_sizes_z) = (vec![1.0; 3], vec![1.0], vec![1.0]);
    (document.periodic_x, document.periodic_y, document.periodic_z) = (true, false, false);
    document.tiles = ["a", "b"].map(|id| Grid3dTile { id: id.into(), label: None, weight: 1.0, media: Default::default() }).to_vec();
    document.rules = [("a", "b"), ("b", "a")].map(|(a, b)| Grid3dRule { id: format!("{a}-{b}"), tile_a_id: a.into(), tile_b_id: b.into(), direction: Grid3dDirection::Right, allowed: true }).to_vec();
    document.pinned.clear();
    document.masked.clear();
    document.restricted.clear();
    document.solver.max_backtracks = Some(64);
    let identity = ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 1, run: 1 }, [7; 32]);
    let port = semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity, Arc::new(document.clone()), port);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1));
    let mut marked = 0;
    for _ in 0..500_000 {
        let tick = driver.step(&mut job, 1, |outcome| match outcome {
            Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => Some((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
            _ => None,
        });
        let Some(payload) = tick.and_then(|bytes| semio_framework_tool_run::ToolRunTick::decode(&bytes).expect("tick decodes").payload).and_then(|bytes| Grid3dFillPayload::decode(&bytes)) else { continue };
        let (states, marks) = shown_states(&document, Some(&payload));
        if let Some(index) = payload.conflict.map(|index| index as usize) {
            marked += 1;
            let none_left = states[index] == CellState::Contradiction;
            assert_eq!(marks.contradiction, none_left.then_some(index));
            assert_eq!(marks.retracted, (!none_left).then_some(index));
        } else {
            assert_eq!((marks.contradiction, marks.retracted), (None, None));
        }
        if payload.done {
            break;
        }
    }
    assert!(marked > 0, "an odd ring of two alternating tiles runs into a contradiction");
    driver.close(&mut job);
}

/// 📥️ An opened file is one edit, and undoing it restores the whole earlier document.
#[test]
fn undoing_an_import_restores_the_document() {
    use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::io::exchange::export_file;
    let document = crate::examples::blocks::snapshot();
    let mut opened = document.clone();
    opened.seed += 1;
    opened.pinned.clear();
    let file = export_file(&opened, &Default::default(), "json").expect("json exports");
    let import = Grid3dEditorCommand::ImportMediaFile { name: file.name, payload: String::from_utf8(file.bytes).expect("utf-8") };
    let emit = selected_emit(&document, &import, &[], None);
    let [step] = emit.artifact_mutations.as_slice() else { panic!("one edit") };
    let imported = applied(&document, &emit.artifact_mutations);
    assert_eq!(imported, opened);
    let inverse = crate::mutations::inverse_grid3d_mutation(&document, step).expect("an import inverts");
    assert_eq!(applied(&imported, &inverse), document);
}

/// 📏️ The largest file the picker hands over and a full part of a solve fit the wire of their command; one byte more of file is refused before any command is built.
#[test]
fn the_largest_file_and_solve_fit_their_command_wire() {
    use crate::editor::grid3d::{grid3d_command_wire_maximum, Grid3dEditorCommand, Grid3dEditor};
    let file = <Grid3dEditor as semio_plugin::ArtifactEditor>::import_maximum_bytes("importMediaFile");
    let part = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;
    let commands = [
        Grid3dEditorCommand::ImportMediaFile { name: "\u{1d538}".repeat(255), payload: "a".repeat(file) },
        Grid3dEditorCommand::CommitFill { payload_json: "a".repeat(part + 4096) },
    ];
    for command in commands {
        let wire = protocol::OpBinary::encode_op(&command).expect("the command encodes").len();
        assert!(wire > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM && wire <= grid3d_command_wire_maximum(&command), "{wire}");
    }
    let mut staging = semio_framework::kernel::ImportStaging::default();
    let refusal = semio_framework::kernel::import_payload_chunks(&"a".repeat(file + 1))
        .iter()
        .find_map(|chunk| staging.admit_args(Some(&semio_framework::kernel::import_chunk_arguments("large.json", chunk, None)), file).err())
        .expect("one byte more is refused");
    assert_eq!(refusal.code(), "file-import.size");
}
