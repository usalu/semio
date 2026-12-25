//! 🧪️ Editor surface — the manifest it declares, and that every typed command reaches exactly the
//! mutation it claims to.

use crate::editor::bitmap::commands::set_active_example;
use crate::editor::bitmap::modes::edit;
use crate::editor::bitmap::modes::edit::tools::fill as fill_tool;
use crate::{editor::bitmap::modes::edit::windows::input, editor::bitmap::modes::edit::windows::output};
use crate::{editor::bitmap::transient::BitmapTransient, editor::bitmap::transient::BitmapTransientMutation, editor::bitmap::transient::SetSolve};
use crate::{WFC_BITMAP_DIALECT, WFC_BITMAP_DOCUMENT_SCHEMA};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::NoConfig;
use crate::editor::bitmap::*;
use crate::{BitmapMutation, BitmapSnapshot};
use crate::standards::v1::subsets::any::io::text::snapshot::encode_base64;
use semio_framework_test_fixtures::fixture_text;

fn commands() -> Vec<(BitmapEditorCommand, &'static str)> {
    vec![
        (BitmapEditorCommand::ChangeSeed { seed: 99 }, "change-seed"),
        (BitmapEditorCommand::ChangeSolver { heuristic: "mrv".into(), max_backtracks: Some(50), restart: "geometric".into(), restart_base: Some(4), restart_factor: Some(1.5), max_attempts: 3 }, "change-solver"),
        (BitmapEditorCommand::ResizeInput { width: 6, height: 4 }, "resize-input"),
        (BitmapEditorCommand::SetInputPixels { x: 0, y: 0, width: 1, height: 1, pixels: ([1]).to_vec() }, "set-input-pixels"),
        (BitmapEditorCommand::AddPaletteColor { index: 2, r: 1, g: 2, b: 3, a: 255 }, "add-palette-color"),
        (BitmapEditorCommand::ChangePaletteColor { index: 0, r: 9, g: 9, b: 9, a: 255 }, "change-palette-color"),
        (BitmapEditorCommand::RemovePaletteColor { index: 1 }, "remove-palette-color"),
        (BitmapEditorCommand::ResizeOutput { width: 8, height: 8, periodic: true }, "resize-output"),
        (BitmapEditorCommand::ChangeModel { pattern_size: 3, symmetry: 4, periodic_input: false, ground: None }, "change-model"),
    ]
}

#[test]
fn the_manifest_binds_both_windows_and_a_row_layout() {
    let definition = create_bitmap_editor();
    assert_eq!(definition.id, "s.wfc.bitmap@1/*#editor");
    assert!(definition.window_kinds.iter().any(|window| window.id == input::WFC_BITMAP_WINDOW_INPUT));
    assert!(definition.window_kinds.iter().any(|window| window.id == output::WFC_BITMAP_WINDOW_OUTPUT));
    assert_eq!(definition.window_kinds.len(), 2);
}

#[test]
fn the_editor_boots_the_committed_example_rather_than_an_empty_default() {
    let snapshot = <BitmapEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    assert_eq!(snapshot, crate::examples::rooms_16::snapshot());
    assert!(snapshot.input.indices().is_some());
}

#[test]
fn every_command_round_trips_its_binary_op() {
    for (command, _) in commands() {
        let bytes = protocol::OpBinary::encode_op(&command).expect("command encodes");
        assert_eq!(<BitmapEditorCommand as protocol::OpBinary>::decode_op(&bytes).expect("command decodes"), command);
    }
    for command in non_document_commands() {
        let bytes = protocol::OpBinary::encode_op(&command).expect("command encodes");
        assert_eq!(<BitmapEditorCommand as protocol::OpBinary>::decode_op(&bytes).expect("command decodes"), command);
    }
}

/// 🧾️ The commands that are not one document mutation by themselves.
fn non_document_commands() -> Vec<BitmapEditorCommand> {
    let cells = vec!["0:0".to_string(), "1:0".to_string()];
    vec![
        BitmapEditorCommand::Solve,
        BitmapEditorCommand::PickColor { x: 0, y: 0 },
        BitmapEditorCommand::FillRegion { x: 0, y: 0, color: None },
        BitmapEditorCommand::PinCells { cells: cells.clone(), color: 1 },
        BitmapEditorCommand::PinCandidate { slot: 2 },
        BitmapEditorCommand::RestrictCells { cells: cells.clone(), colors: vec![0, 1] },
        BitmapEditorCommand::ReleaseCells { cells: Vec::new() },
        BitmapEditorCommand::KeepPreview { cells: cells.clone(), pixels: Some("AA==".into()), contradiction: false },
        BitmapEditorCommand::CollapseSelected { cells },
        BitmapEditorCommand::SelectStep { action: "extend-down".into() },
        BitmapEditorCommand::SelectAllCells,
        BitmapEditorCommand::SyncCamera { surface_id: "wfc.bitmap.output".into(), x: Some(2.0), y: Some(1.5), zoom: Some(12.0) },
        BitmapEditorCommand::CanvasPointerDown { surface_id: "wfc.bitmap.input".into(), world_x: Some(0.5), world_y: Some(0.5), button: 0, shift: true, toggle: false, alt: true },
        BitmapEditorCommand::CanvasPointerUp { surface_id: "wfc.bitmap.output".into(), world_x: Some(1.5), world_y: Some(0.5), cancelled: false, shift: false, toggle: true, press_dx: Some(-8.0), press_dy: Some(0.0) },
        BitmapEditorCommand::CommitFillSolve { pixels: String::new(), decided: String::new(), contradiction: false, width: 1, height: 1, source_revision: encode_base64(&[0; 32]), part: 0, parts: 0 },
        stroke(&[(1, 2), (3, 4)], Some(1), Some("stream")),
        stroke(&[], None, Some("abort")),
        BitmapEditorCommand::SetActiveColor { index: 1 },
    ]
}

/// 🖌️ A `paint-stroke` command — the brush tool's one verb — over `points`.
fn stroke(points: &[(u32, u32)], color: Option<u32>, phase: Option<&str>) -> BitmapEditorCommand {
    BitmapEditorCommand::PaintStroke { xs: points.iter().map(|point| point.0).collect(), ys: points.iter().map(|point| point.1).collect(), color, phase: phase.map(str::to_string), reason: None }
}

/// 🧭️ Every mutation kind is reachable from a window action: the verb of the same name, or — for the one leaf a
/// tool yields — the tool's verb (`paint-input-stroke` through the brush's `paint-stroke`).
#[test]
fn every_mutation_kind_is_reachable_from_a_window() {
    let definition = create_bitmap_editor();
    let declared: Vec<String> = definition.window_kinds.iter().flat_map(|window| window.actions.iter().map(|action| action.id.clone())).chain(definition.commands.iter().map(|command| command.id.clone())).collect();
    for kind in crate::mutations::KINDS {
        let verb = match *kind { "paint-input-stroke" => "paint-stroke", "restore-pins" | "pin-solution" => "keep-preview", "pin-pixel" => "pin-cells", "unpin-pixel" => "release-cells", "restrict-pixels" => "restrict-cells", _ => kind };
        assert!(declared.iter().any(|action| action == verb), "mutation '{kind}' is not reachable from any window action");
    }
    for verb in ["set-active-color", "solve", "paint-stroke"] {
        assert!(declared.iter().any(|action| action == verb), "non-document verb '{verb}' is not declared by any window");
    }
}

#[test]
fn every_typed_command_dispatches_to_the_mutation_it_names() {
    for (command, kind) in commands() {
        let mutation = BitmapEditor::command_mutation(&command).unwrap_or_else(|| panic!("command '{kind}' maps to a mutation"));
        assert_eq!(protocol::SemanticMutation::semantics(&mutation).kind, kind);
    }
    for command in non_document_commands() {
        assert!(BitmapEditor::command_mutation(&command).is_none(), "a non-document verb emits no artifact mutation");
    }
}

/// 🩺 `remove-palette-color` is legitimately refused against the boot
/// example — every colour is painted and nothing is pinned — but a refusal must SAY so.
#[test]
fn every_dispatched_mutation_either_moves_the_boot_example_or_says_why_not() {
    let base = <BitmapEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    for (command, kind) in commands() {
        let Some(mutation) = BitmapEditor::command_mutation(&command) else { continue };
        let outcome = <BitmapMutation as protocol::ColdMutation<BitmapSnapshot>>::diff(&mutation, &base);
        let mut snapshot = base.clone();
        vcs::apply_mutation(&snapshot, &mutation).map(|(applied_state, _)| { snapshot = applied_state; }).unwrap_or_else(|error| panic!("'{kind}' applies to the boot example: {error}"));
        if snapshot == base {
            assert!(!outcome.messages().is_empty(), "'{kind}' changed nothing and raised no diagnostic");
        }
    }
}

#[test]
fn the_dialect_is_shared_with_the_document_schema() {
    assert_eq!(<BitmapEditor as ArtifactEditor>::DIALECT, WFC_BITMAP_DIALECT);
    assert_eq!(<BitmapEditor as ArtifactEditor>::DOCUMENT_SCHEMA, WFC_BITMAP_DOCUMENT_SCHEMA);
}

//#region 🖌️Gesture
/// 🖌️ The brush verb the input window advertises is answered by a typed command, `Migrated` (an unclassified verb is
/// dispatch-dead in the shell), and the window declares the brush utility it belongs to. The window config holds
/// no stroke scratch: a stroke in flight lives in the window's gesture slot of the runtime.
#[test]
fn the_brush_verb_and_utility_are_declared_and_answered() {
    let definition = create_bitmap_editor();
    let window = definition.window_kinds.iter().find(|window| window.id == input::WFC_BITMAP_WINDOW_INPUT).expect("the input window is declared");
    let action = window.actions.iter().find(|action| action.id == "paint-stroke").expect("'paint-stroke' is catalogued");
    assert_eq!(action.semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "'paint-stroke' would be dispatch-dead");
    assert!(action.args.iter().any(|arg| arg.id == "points" && arg.required && matches!(arg.schema, semio_plugin::ArgSchema::Array { .. })));
    assert!(window.utilities.iter().any(|utility| utility.as_str() == input::utilities::brush::UTILITY_ID));
    for retired in ["stroke-begin", "stroke-extend", "stroke-commit"] {
        assert!(!BITMAP_TOOL_IDS.contains(&retired), "'{retired}' was replaced by the brush tool");
    }
    let config = crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(&input::config::BitmapInputWindowConfig::default());
    assert!(!config.contains("stroke"), "the window config carries no stroke scratch: {config}");
}

/// 🌉️ The bridge reads a stroke's points as `{x, y}` objects or `[x, y]` pairs and refuses anything else.
#[test]
fn the_bridge_reads_stroke_points_in_both_spellings_and_refuses_garbage() {
    let objects = semio_framework_value::DslValue::from(&serde_json::json!({ "points": [{ "x": 1, "y": 2 }, { "x": 3, "y": 4 }], "color": 1 }));
    assert_eq!(<BitmapEditor as ArtifactEditor>::command_from_action("paint-stroke", &mut Some((objects).clone()), &mut None).expect("objects bridge"), stroke(&[(1, 2), (3, 4)], Some(1), None));
    let pairs = semio_framework_value::DslValue::from(&serde_json::json!({ "points": [[1, 2], [3, 4]], "phase": "stream" }));
    assert_eq!(<BitmapEditor as ArtifactEditor>::command_from_action("paint-stroke", &mut Some((pairs).clone()), &mut None).expect("pairs bridge"), stroke(&[(1, 2), (3, 4)], None, Some("stream")));
    for garbage in [serde_json::json!({ "points": [[1.5, 2]] }), serde_json::json!({ "points": [[-1, 2]] }), serde_json::json!({ "points": [[1]] }), serde_json::json!({ "points": "1,2" })] {
        assert!(<BitmapEditor as ArtifactEditor>::command_from_action("paint-stroke", &mut Some((semio_framework_value::DslValue::from(&garbage)).clone()), &mut None).is_err(), "{garbage} must be refused");
    }
}
//#endregion 🖌️Gesture

//#region 🚚️LiveDispatch
/// ✉️ The transient's own envelope must be publishable. `print_dsl` is what the framework's transient
/// publication calls, and a NON-DOTTED envelope id made its own `expect` PANIC the guest the first
/// time a solve was published — trapping every later dispatch in the live shell. Found on the
/// playground, not by any test that existed before this one.
#[test]
fn the_solve_transient_prints_and_packs_its_own_envelope() {
    use crate::editor::bitmap::transient::BitmapTransient;
    let transient = BitmapTransient { output_decided: None, output_pixels: Some(encode_base64(&[0, 1, 2, 1])), contradiction: false, output_width: 2, output_height: 2 , source_revision: encode_base64(&[0; 32]) };
    let text = <BitmapTransient as pack::snapshot::ArtifactDsl>::print_dsl(&transient);
    assert!(text.starts_with("semio wfc.bitmaptransient.dsl v1"), "unexpected transient preamble: {:?}", text.lines().next());
    assert_eq!(<BitmapTransient as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("the transient parses back"), transient);
    let packed = <BitmapTransient as pack::snapshot::ArtifactPack>::encode_pack(&transient);
    assert_eq!(<BitmapTransient as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("the transient unpacks"), transient);
}

/// 🫧️ The `Solve` verb's own transient write really carries a collapse — not a uniform square, not a
/// contradiction — for the boot example. This is the payload the output window renders.
#[test]
fn the_fill_payload_converts_a_real_collapse_on_the_transient_lane() {
    let snapshot = <BitmapEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let commit = crate::inferences::solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("test-only inference oracle");
    let assignments: Vec<_> = commit.pixels.iter().copied().enumerate().collect();
    let solve = crate::editor::bitmap::modes::edit::tools::fill::payload_from_assignment(snapshot.output.width, snapshot.output.height, &assignments, commit.contradiction, true).to_set_solve();
    assert!(!solve.contradiction, "the boot example must collapse");
    assert_eq!((solve.output_width, solve.output_height), (snapshot.output.width, snapshot.output.height));
    let pixels = crate::standards::v1::subsets::any::io::text::snapshot::decode_base64(solve.output_pixels.as_deref().expect("a solved output")).expect("the commit decodes");
    assert_eq!(pixels.len(), (snapshot.output.width as usize) * (snapshot.output.height as usize));
    assert!(pixels.iter().any(|index| *index != pixels[0]), "a uniform square is not a collapse");
}

/// 🧪️ The smallest complete argument object each verb needs — a verb whose arguments are all optional or absent by design answers `None`.
fn complete_args(action: &str) -> Option<serde_json::Value> {
    Some(match action {
        "change-seed" => serde_json::json!({ "seed": 1 }),
        "change-solver" => serde_json::json!({ "heuristic": "scanline", "maxBacktracks": null, "restart": "never", "maxAttempts": 1 }),
        "resize-input" => serde_json::json!({ "width": 2, "height": 2 }),
        "set-input-pixels" => serde_json::json!({ "x": 0, "y": 0, "width": 1, "height": 1, "pixels": "AA==" }),
        "add-palette-color" | "change-palette-color" => serde_json::json!({ "index": 0, "r": 0, "g": 0, "b": 0, "a": 255 }),
        "remove-palette-color" | "set-active-color" => serde_json::json!({ "index": 0 }),
        "resize-output" => serde_json::json!({ "width": 2, "height": 2, "periodic": true }),
        "change-model" => serde_json::json!({ "patternSize": 2, "symmetry": 1, "periodicInput": true, "ground": null }),
        "pin-cells" => serde_json::json!({ "color": 0 }),
        "restrict-cells" => serde_json::json!({ "colors": [0] }),
        "pick-color" | "fill-region" => serde_json::json!({ "x": 0, "y": 0 }),
        "commit-fill-solve" => serde_json::json!({ "pixels": "", "contradiction": false, "width": 1, "height": 1, "sourceRevision": "AA==" }),
        "importMediaFile" => serde_json::json!({ "name": "sample.png", "payload": "" }),
        _ => return None,
    })
}

/// 📜️ The required choices of a verb as the manifest declares them, each answered with its first option.
fn declared_args(action: &str) -> Option<serde_json::Value> {
    let definition = create_bitmap_editor();
    let command = definition.commands.iter().find(|command| command.id == action)?;
    let chosen: serde_json::Map<String, serde_json::Value> = command
        .args
        .iter()
        .filter(|arg| arg.required)
        .filter_map(|arg| match &arg.schema {
            semio_framework::ArgSchema::String { options, .. } => options.first().map(|option| (arg.id.clone(), option.value.clone().into())),
            _ => None,
        })
        .collect();
    (!chosen.is_empty()).then(|| chosen.into())
}

/// 🌉️ Every action the manifest declares must bridge through `command_from_action` to the command
/// whose id it is. `VcsArtifactApp::dispatch_action` resolves EVERY host action that way, so a
/// missing arm is a dispatch-dead verb no classification audit can see.
#[test]
fn every_declared_action_bridges_to_the_command_it_names() {
    for action in BITMAP_TOOL_IDS {
        let mut args = complete_args(action).or_else(|| declared_args(action)).map(|value| semio_framework_value::DslValue::from(&value));
        let command = <BitmapEditor as ArtifactEditor>::command_from_action(action, &mut args, &mut None).unwrap_or_else(|error| panic!("action '{action}' does not bridge: {}", error.message));
        assert_eq!(bitmap_command_id(&command), *action, "action '{action}' bridged to the wrong command");
    }
    assert!(<BitmapEditor as ArtifactEditor>::command_from_action("no-such-action", &mut None, &mut None).is_err());
}

/// 🛡️ A document verb with a missing argument is refused with the localized `wfc.bitmap.arg.missing` notice naming the argument — it never acts on a default.
#[test]
fn a_document_verb_with_a_missing_argument_is_refused_never_defaulted() {
    let notice = |code: &str| BitmapEditor::fault_notices().iter().find(|(known, _)| *known == code).map(|(_, label)| label.clone());
    assert!(notice("wfc.bitmap.arg.missing").is_some() && notice("wfc.bitmap.arg.invalid").is_some());
    for (action, first) in [("resize-input", "width"), ("change-seed", "seed"), ("change-solver", "heuristic"), ("remove-palette-color", "index"), ("add-palette-color", "index"), ("change-palette-color", "index"), ("resize-output", "width"), ("change-model", "patternSize"), ("pin-cells", "color"), ("restrict-cells", "colors"), ("set-input-pixels", "x"), ("set-active-color", "index"), ("pick-color", "x")] {
        let error = <BitmapEditor as ArtifactEditor>::command_from_action(action, &mut None, &mut None).expect_err("a bare verb is refused");
        assert_eq!(error.code.0, "wfc.bitmap.arg.missing", "{action}");
        assert_eq!(error.param("arg"), Some(first), "{action}");
    }
    let mut ground_absent = Some(semio_framework_value::DslValue::from(&serde_json::json!({ "patternSize": 2, "symmetry": 1, "periodicInput": true })));
    let error = <BitmapEditor as ArtifactEditor>::command_from_action("change-model", &mut ground_absent, &mut None).expect_err("an absent ground is not a clear");
    assert_eq!(error.param("arg"), Some("ground"));
    let mut negative = Some(semio_framework_value::DslValue::from(&serde_json::json!({ "width": -1, "height": 2 })));
    assert_eq!(<BitmapEditor as ArtifactEditor>::command_from_action("resize-input", &mut negative, &mut None).expect_err("negative").code.0, "wfc.bitmap.arg.invalid");
}

/// 🎛️ The solver arguments reach the command exactly: optional numbers are absent, null or empty for "not set", the select tokens are validated and the mutation carries the same settings.
#[test]
fn the_solver_arguments_bridge_to_one_typed_command_and_its_mutation() {
    let bridge = |value: serde_json::Value| <BitmapEditor as ArtifactEditor>::command_from_action("change-solver", &mut Some(semio_framework_value::DslValue::from(&value)), &mut None);
    let command = bridge(serde_json::json!({ "heuristic": "mrv", "maxBacktracks": "18446744073709551615", "restart": "geometric", "restartBase": 4, "restartFactor": "1.5", "maxAttempts": 3 })).expect("a full solver bridges");
    assert_eq!(command, BitmapEditorCommand::ChangeSolver { heuristic: "mrv".into(), max_backtracks: Some(u64::MAX), restart: "geometric".into(), restart_base: Some(4), restart_factor: Some(1.5), max_attempts: 3 });
    let mutation = BitmapEditor::command_mutation(&command).expect("a document verb");
    assert_eq!(mutation, crate::mutations::change_solver(crate::schema::snapshot::BitmapSolver { heuristic: crate::schema::snapshot::BitmapHeuristic::Mrv, max_backtracks: Some(u64::MAX), restart: crate::schema::snapshot::BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(4), factor: Some(1.5) }, max_attempts: 3 }));
    let unlimited = bridge(serde_json::json!({ "heuristic": "scanline", "maxBacktracks": "", "restart": "never", "restartBase": null, "maxAttempts": 1 })).expect("empty means unlimited");
    assert_eq!(unlimited, BitmapEditorCommand::ChangeSolver { heuristic: "scanline".into(), max_backtracks: None, restart: "never".into(), restart_base: None, restart_factor: None, max_attempts: 1 });
    for (bad, key) in [(serde_json::json!({ "heuristic": "random", "restart": "never", "maxAttempts": 1 }), "heuristic"), (serde_json::json!({ "heuristic": "mrv", "restart": "spiral", "maxAttempts": 1 }), "restart"), (serde_json::json!({ "heuristic": "mrv", "restart": "never", "maxAttempts": -1 }), "maxAttempts"), (serde_json::json!({ "heuristic": "mrv", "restart": "never", "maxBacktracks": -3, "maxAttempts": 1 }), "maxBacktracks")] {
        let error = bridge(bad).expect_err("a malformed solver argument is refused");
        assert_eq!((error.code.0.as_str(), error.param("arg")), ("wfc.bitmap.arg.invalid", Some(key)));
    }
}

/// 🔢️ A seed above 2^53 reaches the command exactly instead of rounding through a float.
#[test]
fn a_large_seed_survives_the_bridge_exactly() {
    for seed in [9_007_199_254_740_993u64, u64::MAX] {
        let mut args = Some(semio_framework_value::DslValue::from(&serde_json::json!({ "seed": seed })));
        assert_eq!(<BitmapEditor as ArtifactEditor>::command_from_action("change-seed", &mut args, &mut None).expect("exact seed"), BitmapEditorCommand::ChangeSeed { seed });
    }
}

/// 🧾️ The retained roster is ONE list spelled in four places — the command channel's `TOOL_JOB_IDS`,
/// the owned factory's `TOOL_IDS`, its publication contracts and the bounded-first-step proofs. The
/// framework joins all four at registration and fails closed on any disagreement.
#[test]
fn the_retained_tool_roster_agrees_with_itself_and_with_the_manifest() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    assert_eq!(<BitmapEditorCommand as protocol::OpBinary>::TOOL_JOB_IDS, BITMAP_TOOL_IDS);
    assert_eq!(<BitmapCommandJobFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS, BITMAP_TOOL_IDS);
    let contracts: Vec<&str> = <BitmapCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(contracts, BITMAP_TOOL_IDS.to_vec());
    assert!(<BitmapCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().all(|contract| !contract.lanes.is_empty()));
    let proofs: Vec<&str> = <BitmapEditor as ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(semio_plugin::ArtifactBoundedFirstStepProof::tool_id).collect();
    assert_eq!(proofs, BITMAP_TOOL_IDS.to_vec());

    let definition = create_bitmap_editor();
    let declared: std::collections::BTreeSet<String> = definition
        .window_kinds
        .iter()
        .flat_map(|window| semio_framework::window_kind_actions(&definition, window))
        .map(|action| action.id.clone())
        .chain(definition.commands.iter().map(|command| command.id.clone()))
        .collect();
    for action in BITMAP_TOOL_IDS {
        assert!(declared.contains(*action), "retained tool '{action}' is not declared by any window kind");
    }
}

/// 🎬️ The example picker's verb is declared, classified and offers both bundled examples — the exact
/// three facts the shell's boot announcement and navbar combobox need.
#[test]
fn the_example_picker_verb_is_declared_with_both_examples() {
    let definition = create_bitmap_editor();
    let command = definition.commands.iter().find(|command| command.id == "setActiveExample").expect("the app declares the setActiveExample command");
    assert_eq!(command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    let arg = command.args.first().expect("setActiveExample offers an example argument");
    assert_eq!(arg.id, "exampleId");
    assert!(arg.required);
    assert_eq!(arg.default.as_ref().and_then(semio_framework_value::DslValue::as_str), Some(set_active_example::BITMAP_EXAMPLE_BOOT_ID));
    for window in &definition.window_kinds {
        assert!(!window.actions.iter().any(|action| action.id == "setActiveExample"), "window '{}' never declares setActiveExample", window.id);
    }
}
//#endregion 🚚️LiveDispatch


//#region 🌡Fill
#[test]
fn the_manifest_declares_the_fill_tool_on_edit_mode() {
    use crate::editor::bitmap::modes::edit;
    use crate::editor::bitmap::modes::edit::tools::fill as fill_tool;
    let definition = create_bitmap_editor();
    assert!(definition.tools.iter().any(|tool| tool.id == fill_tool::TOOL_ID));
    let mode = definition.modes.iter().find(|mode| mode.id == edit::WFC_BITMAP_MODE_EDIT).expect("edit mode");
    assert!(mode.tools.iter().any(|tool| tool.as_str() == fill_tool::TOOL_ID));
}

#[test]
fn solve_starts_the_fill_run_instead_of_writing_set_solve() {
    use semio_plugin::{AppOperationContext, Effect, HistoryView};
    let snapshot = <BitmapEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let history = HistoryView::empty();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "wfc-bitmap-fill".into(), operation_id: 1, generation: 0, canonical_base_revision: [0; 32], retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "authoring-seed-test".into() };
    let config = NoConfig {};
    let emit = BitmapEditor::dispatch(&BitmapEditorCommand::Solve, &ArtifactView::with_operation(&snapshot, &history, operation), &ConfigView { snapshot: &config, window: None }, None, None).expect("solve dispatches");
    assert!(emit.effects.iter().any(|effect| matches!(effect, Effect::DispatchAction { action, .. } if action == semio_framework_tool_run::TOOL_RUN_START_ACTION_ID)));
}

#[test]
fn a_partial_fill_render_differs_from_empty_and_finished() {
    use crate::editor::bitmap::modes::edit::tools::fill::payload_from_assignment;
    use crate::editor::bitmap::modes::edit::windows::output::{self, config::BitmapOutputWindowConfig};
    use crate::editor::bitmap::transient::BitmapTransient;
    use semio_plugin::ToolRunView;
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};

    let snapshot = <BitmapEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let empty = output::render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    let finished_pixels = crate::inferences::solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("oracle");
    let finished = BitmapTransient {
            output_decided: None,
        output_pixels: if finished_pixels.contradiction { None } else { Some(crate::standards::v1::subsets::any::io::text::snapshot::encode_base64(&finished_pixels.pixels)) },
        contradiction: finished_pixels.contradiction,
        output_width: snapshot.output.width,
        output_height: snapshot.output.height, source_revision: encode_base64(&[0; 32]),
    };
    let finished_layers = output::render_layers_fingerprint(&snapshot, &finished, &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    assert_ne!(empty, finished_layers);

    let partial = payload_from_assignment(snapshot.output.width, snapshot.output.height, &[(0, 1)], false, false);
    let mut run = ToolRunView::new(fill_tool::TOOL_ID, ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 3 }, [0; 32]), ToolRunState::Running);
    run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(partial.encode_json().into_bytes()));
    let partial_layers = output::render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), Some((&partial,[0; 32])), Some([0; 32]));
    retire_run(run);
    assert_ne!(partial_layers, empty);
    assert_ne!(partial_layers, finished_layers);
}

#[test]
fn a_contradiction_transient_paints_a_distinct_overlay() {
    use crate::editor::bitmap::modes::edit::windows::output::{self, config::BitmapOutputWindowConfig};
    use crate::editor::bitmap::transient::BitmapTransient;
    let snapshot = <BitmapEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let empty = output::render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    let contradiction = BitmapTransient { output_decided: None, output_pixels: None, contradiction: true, output_width: snapshot.output.width, output_height: snapshot.output.height , source_revision: encode_base64(&[0; 32]) };
    let layers = output::render_layers_fingerprint(&snapshot, &contradiction, &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    assert!(layers.contains("out-contradiction"));
    assert_ne!(layers, empty);
}

#[test]
fn the_python_oracle_vector_matches_the_rust_payload_shape() {
    use crate::editor::bitmap::modes::edit::tools::fill::{payload_from_assignment, BitmapFillPayload};
    let text = fixture_text!("../../../../🎭️modes/✏️edit/🛠️tools/🌡️fill/🧪️tests/🧫️fixtures/🐍️python-fill-oracle/🔣️.json");
    let payload = BitmapFillPayload::decode_json(text).expect("vector decodes");
    assert_eq!(payload.width, 2);
    assert_eq!(payload.height, 2);
    assert_eq!(payload.decided_count(), 2);
    assert!(!payload.done);
    let expected = payload_from_assignment(2, 2, &[(0, 0), (3, 1)], false, false);
    assert_eq!(payload.pixels, expected.pixels);
    assert_eq!(payload.decided, expected.decided);
    assert!(payload.trace.iter().any(|event| event.discarded), "the vector keeps a cell the search undid");
}
//#endregion 🌡Fill

/// 🎯️ LAW: the editor declares the artifact kind it edits (the artifact's own `artifact_kind()`), which is
/// what the hub's one open-target rule (`app_opens_kind`, `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🦀️.rs`)
/// pairs with this editor and the viewer of its dialect — so a WFC bitmap can be created and opened as a hub document.
#[test]
fn the_editor_declares_the_artifact_kind_it_edits() {
    assert_eq!(create_bitmap_editor().artifact_kinds, vec![crate::artifact_kind()]);
}

semio_plugin::history_edit_acceptance_law!("wfc", crate::editor::bitmap::BitmapEditor, || semio_plugin::App { definition: crate::editor::bitmap::create_bitmap_editor(), examples: Vec::new() }, "../../../../..");


/// 🎬️ Bitmap selection follows the shared picker cases without an unknown-id fallback.
#[test]
fn the_example_picker_obeys_the_language_neutral_selection_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️example-selection/🔣️.json")).expect("selection contract");
    let artifact = fixture["artifacts"].as_array().unwrap().iter().find(|row| row["id"] == "bitmap").unwrap();
    let snapshot = BitmapSnapshot::reference_scene();
    let history = semio_plugin::HistoryView::empty();
    let document = ArtifactView::new(&snapshot, &history);
    for case in fixture["cases"].as_array().unwrap() {
        let input = case["input"].as_str().unwrap_or_else(|| artifact["examples"][case["exampleIndex"].as_u64().unwrap() as usize].as_str().unwrap());
        let result = set_active_example::handle(&set_active_example::SetActiveExample { example_id: input.to_string() }, &document).expect("picker handles");
        if case["select"] == "refuse" {
            assert!(result.effects.is_empty() && result.artifact_mutations.is_empty(), "{}", case["id"]);
        } else {
            let expected = if case["select"] == "default" { crate::examples::rooms_16::snapshot() } else { crate::examples::flowers_24::snapshot() };
            assert!(result.effects.is_empty(), "{}", case["id"]);
            let loaded = result.artifact_mutations.iter().fold(snapshot.clone(), |state, mutation| vcs::apply_mutation(&state, mutation).expect("the switch applies").0);
            assert_eq!(loaded, expected, "{}", case["id"]);
        }
    }
}

/// ♻️ Retires the run's cold shared storages (its provisional entities and payload) so no original alias drops live.
fn retire_run(run: semio_plugin::ToolRunView) {
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    let semio_plugin::ToolRunView { provisional_entities, payload, .. } = run;
    if let SharedOriginalRelease::Original(mut original) = provisional_entities.retire() {
        drop(original.take_value());
    }
    if let Some(storage) = payload {
        if let SharedOriginalRelease::Original(mut original) = storage.retire() {
            drop(original.take_value());
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    use semio_plugin::PluginApp as _;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<semio_plugin::EditorApp<crate::editor::bitmap::BitmapEditor>>(|| semio_plugin::App { definition: crate::editor::bitmap::create_bitmap_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, "wfc.bitmap.artifact", &view, scope.cx()).await.expect("the artifact body renders");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

//#region 🧹️PinsAndTools
fn authored() -> BitmapSnapshot {
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.pinned = vec![crate::schema::snapshot::BitmapPinnedPixel { x: 0, y: 0, color: 0 }, crate::schema::snapshot::BitmapPinnedPixel { x: 1, y: 0, color: 1 }];
    snapshot
}

fn emitted(command: &BitmapEditorCommand, snapshot: &BitmapSnapshot) -> Vec<BitmapMutation> {
    let history = semio_plugin::HistoryView::empty();
    let config = NoConfig {};
    BitmapEditor::dispatch(command, &ArtifactView::new(snapshot, &history), &ConfigView { snapshot: &config, window: None }, None, None).expect("the verb dispatches").artifact_mutations
}

#[test]
fn releasing_without_a_selection_frees_everything_in_one_undoable_event() {
    let snapshot = authored();
    let release = BitmapEditorCommand::ReleaseCells { cells: Vec::new() };
    let events = emitted(&release, &snapshot);
    assert_eq!(events.len(), 1);
    let cleared = vcs::apply_mutation(&snapshot, &events[0]).expect("clears").0;
    assert!(cleared.pinned.is_empty());
    let inverse = crate::mutations::inverse_bitmap_mutation(&snapshot, &events[0]).expect("inverts");
    let restored = inverse.iter().fold(cleared, |state, mutation| vcs::apply_mutation(&state, mutation).expect("restores").0);
    assert_eq!(restored, snapshot);
    let mut bare = restored;
    bare.pinned.clear();
    assert!(emitted(&release, &bare).is_empty());
}

#[test]
fn flood_fill_repaints_exactly_the_connected_region_and_undoes() {
    let mut snapshot = BitmapSnapshot::reference_scene();
    snapshot.input.pixels = vec![0, 0, 1, 0, 1, 1, 0, 0, 1, 0, 1, 0];
    let command = BitmapEditorCommand::FillRegion { x: 0, y: 0, color: Some(1) };
    let events = emitted(&command, &snapshot);
    assert_eq!(events.len(), 1);
    let filled = vcs::apply_mutation(&snapshot, &events[0]).expect("fills").0;
    assert_eq!(filled.input.pixels, vec![1, 1, 1, 0, 1, 1, 0, 0, 1, 0, 1, 0]);
    let inverse = crate::mutations::inverse_bitmap_mutation(&snapshot, &events[0]).expect("inverts");
    assert_eq!(inverse.iter().fold(filled, |state, mutation| vcs::apply_mutation(&state, mutation).expect("undoes").0), snapshot);
    assert!(emitted(&BitmapEditorCommand::FillRegion { x: 0, y: 0, color: Some(0) }, &snapshot).is_empty(), "a region already holding the colour is no edit");
    let history = semio_plugin::HistoryView::empty();
    let config = NoConfig {};
    let outside = BitmapEditor::dispatch(&BitmapEditorCommand::FillRegion { x: 9, y: 9, color: Some(1) }, &ArtifactView::new(&snapshot, &history), &ConfigView { snapshot: &config, window: None }, None, None);
    assert_eq!(outside.err().expect("outside").code.0, "wfc.bitmap.input.cell-outside");
}

#[test]
fn a_press_and_a_release_select_instead_of_editing() {
    let snapshot = authored();
    let history = semio_plugin::HistoryView::empty();
    let config = NoConfig {};
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let press = |surface: &str, x: f64, y: f64, button: u32, alt: bool| BitmapEditorCommand::CanvasPointerDown { surface_id: surface.into(), world_x: Some(x), world_y: Some(y), button, shift: false, toggle: false, alt };
    let click = |x: f64, y: f64, toggle: bool| BitmapEditorCommand::CanvasPointerUp { surface_id: "wfc.bitmap.output".into(), world_x: Some(x), world_y: Some(y), cancelled: false, shift: false, toggle, press_dx: Some(0.0), press_dy: Some(0.0) };
    let handled = |command: &BitmapEditorCommand| BitmapEditor::surface_click(command, &doc, &cfg, None, None).expect("handled");
    assert!(handled(&press("wfc.bitmap.output", 0.5, 0.5, 0, false)).is_none(), "an output press edits nothing");
    let chosen = handled(&click(1.5, 2.5, false)).expect("a release selects");
    assert!(chosen.artifact_mutations.is_empty());
    assert_eq!(chosen.interaction_writes.len(), 1);
    assert!(handled(&click(-3.0, 0.5, true)).expect("handled").interaction_writes.is_empty(), "a modified click beside the bitmap keeps the selection");
    assert_eq!(handled(&press("wfc.bitmap.input", 0.5, 0.5, 0, true)).expect("alt selects a sample pixel").interaction_writes.len(), 1);
    assert!(handled(&press("wfc.bitmap.input", 0.5, 0.5, 0, false)).is_none(), "the primary press on the input stays the brush's");
    assert!(handled(&press("wfc.bitmap.input", 0.5, 0.5, 1, false)).is_some(), "the middle press floods");
    assert!(handled(&press("wfc.bitmap.input", 999.5, 0.5, 1, false)).is_none(), "a press past the sample means nothing");
}
//#endregion 🧹️PinsAndTools

/// 📢️ The published notice table keeps every framework rule, so the component's `describe` never refuses it.
#[test]
fn the_fault_notice_table_is_publishable() {
    let table = semio_framework::fault_notice_definitions(<BitmapEditor as semio_plugin::ArtifactEditor>::fault_notices());
    assert_eq!(semio_framework::validate_fault_notices(&table), []);
}

/// 🪪️ The component's own registration of this editor accepts its notices and every tool's cancellation proof, so `describe` never refuses it.
#[test]
fn the_editor_registers_like_the_component_does() {
    let _registration = semio_plugin::plugin_app_close_prelude::editor_registration::<crate::editor::bitmap::BitmapEditor>(crate::editor::bitmap::create_bitmap_editor());
}

/// ⌨️ One shortcut scheme for every WFC editor, and a digit key for each of the first nine colours.
#[test]
fn the_keyboard_scheme_is_the_shared_one() {
    let definition = create_bitmap_editor();
    let bound: std::collections::BTreeSet<(String, String)> = definition.keybindings.iter().map(|binding| (binding.keys.clone(), binding.action.action.clone())).collect();
    for (key, command) in [("shift+enter", "collapse-selected"), ("shift+k", "keep-preview"), ("delete,backspace", "release-cells"), ("shift+u", "release-cells"), ("mod+a", "select-all-cells"), ("1", "pin-candidate-1"), ("9", "pin-candidate-9")] {
        assert!(bound.contains(&(key.to_string(), command.to_string())), "{key} {command}: {bound:?}");
    }
    assert!(!bound.iter().any(|(key, _)| key == "enter" || key == "p"), "{bound:?}");
}

/// 📢️ Every stop a headless solve can report has a published notice.
#[test]
fn every_headless_stop_has_a_notice() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🏠️host/💡️inferences/🧪️tests/🧫️refusals/🔣️.json")).expect("refusal cases");
    let notices = <BitmapEditor as semio_plugin::ArtifactEditor>::fault_notices();
    for case in fixture["cases"].as_array().expect("cases") {
        assert!(notices.iter().any(|(code, _)| Some(*code) == case["notice"].as_str()), "{}", case["notice"]);
    }
}

/// 🤝️ Undo beside another person's pin keeps both replicas alike: when that pin needs the restriction the undo brings back,
/// and when it lies elsewhere.
#[semio_framework_async_macros::async_test]
async fn undo_keeps_replicas_converged_beside_another_users_pin() {
    use crate::editor::bitmap::BitmapEditorCommand as Command;
    let manifest = || async { semio_plugin::App { definition: crate::editor::bitmap::create_bitmap_editor(), examples: Vec::new() } };
    for (channel, second) in [("mem://wfc-bitmap-undo-merge-dependent", "0:0"), ("mem://wfc-bitmap-undo-merge-independent", "1:1")] {
        let pair = semio_plugin::artifact_app_laws::UndoMergePair {
            setup: vec![Command::RestrictCells { cells: vec!["0:0".into()], colors: vec![0] }],
            first: Command::ReleaseCells { cells: vec!["0:0".into()] },
            second: Command::PinCells { cells: vec![second.into()], color: 1 },
        };
        semio_plugin::artifact_app_laws::assert_undo_keeps_replicas_converged::<semio_plugin::EditorApp<crate::editor::bitmap::BitmapEditor>, _, _, _>(
            channel,
            manifest,
            &pair,
            |app| app.snapshot().expect("snapshot"),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut semio_plugin::artifact_app_laws::fixture_identity(),
        )
        .await;
    }
}

//#region 🎬️MountedRun
use semio_plugin::PluginApp as _;

type MountedApp = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<BitmapEditor>>;

/// 📬️ One host turn of a mounted editor: maintenance, publication, result pages and effects; returns the result of every run that was delivered.
async fn host_turn(app: &mut MountedApp, meta: &semio_plugin::ActionMeta, cx: &mut semio_framework_job::StepContext<'_>, downloads: &mut Vec<(String, String)>, notices: &mut Vec<String>) -> Vec<semio_framework_value::DslValue> {
    use semio_plugin::artifact_app_laws as laws;
    laws::fixture_next_host_turn(cx).expect("fresh host turn");
    let stock = laws::OriginalFixtureCaller::event_stock();
    if cx.original_total_retained_grant().maximum_copy_bytes <= stock.maximum_copy_bytes / 4 {
        laws::fixture_succeed_event_stock(cx, stock).expect("successor event stock");
        laws::fixture_next_host_turn(cx).expect("funded host turn");
    }
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut receipts = Vec::new();
    laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("host receipts");
    app.maintenance_step(cx, policy.maintenance).expect("maintenance grant");
    laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("maintenance receipts");
    laws::fixture_next_host_turn(cx).expect("publication grant");
    let grant = cx.retained_grant().restricted_by(policy.preparation);
    laws::fixture_renew_turn(cx, laws::OriginalFixtureCaller::turn_fuel(), grant).expect("publication turn");
    app.advance_typed_operation_publication(&mut laws::fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("driver turn faulted: {fault:?}"));
    laws::retain_original_ownership_receipts(app, policy, &mut receipts).expect("publication receipts");
    laws::fixture_next_host_turn(cx).expect("page turn");
    while let Some(mut page) = laws::take_fixture_result_page(app, meta.instance_id, policy.preparation, cx).expect("result page") {
        assert!(page.lane != semio_plugin::app::TypedOperationResultLane::Fault, "typed operation fault: {}", String::from_utf8_lossy(page.bytes()));
        let token = laws::close_fixture_result_page(&mut page, policy.close, cx).expect("close result page");
        assert!(app.acknowledge_typed_operation_result(token).expect("result ack"), "the exact result ack is admitted");
    }
    let mut effects = app.pending_effects(None, cx).await.expect("pending effects").unwrap_or_default();
    while let Some(effect) = app.take_typed_operation_effect() {
        effects.push(effect);
    }
    while app.take_typed_operation_event().is_some() {}
    while app.take_typed_operation_ui_scope().is_some() {}
    while app.take_typed_operation_completion().await.expect("completion").is_some() {}
    while app.take_local_interaction_query_reply().is_some() {}
    let mut results = Vec::new();
    for effect in effects {
        if let semio_plugin::Effect::DownloadMediaExport { filename, data, .. } = &effect {
            downloads.push((filename.clone(), data.clone()));
        }
        if let semio_plugin::Effect::Notify { message } = &effect {
            notices.push(message.clone());
        }
        if let semio_plugin::Effect::DispatchAction { action, args, .. } = effect {
            let result = action == fill_tool::COMMIT_SOLVE_ACTION_ID;
            if result || semio_plugin::is_tool_run_action_id(&action) {
                Box::pin(laws::dispatch_fixture_action(app, &action, args.clone(), meta, &mut laws::fixture_identity(), cx, policy.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
                results.extend(args.filter(|_| result));
            }
        }
    }
    results
}

/// 🔓️ The colour indices and the decided mask a run delivered.
fn delivered(result: &semio_framework_value::DslValue) -> (Vec<u8>, Vec<u8>, bool) {
    let semio_framework_value::DslValue::Object(entries) = result else { panic!("a run result is an object: {result:?}") };
    let field = |name: &str| entries.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).unwrap_or_else(|| panic!("a run result names {name}"));
    let bytes = |name: &str| match field(name) {
        semio_framework_value::DslValue::String(text) => crate::standards::v1::subsets::any::io::text::snapshot::decode_base64(&text).unwrap_or_default(),
        other => panic!("{name} is text: {other:?}"),
    };
    (bytes("pixels"), bytes("decided"), matches!(field("contradiction"), semio_framework_value::DslValue::Bool(true)))
}

/// 🎛️ A mounted editor on the boot example with its output window, the host that pumps it and every result its runs delivered.
struct Mounted {
    app: MountedApp,
    view: semio_plugin::ViewModel,
    meta: semio_plugin::ActionMeta,
    results: Vec<semio_framework_value::DslValue>,
    downloads: Vec<(String, String)>,
    notices: Vec<String>,
    scope: semio_plugin::artifact_app_laws::OriginalFixtureScope,
}

impl Mounted {
    async fn open() -> Self {
        use semio_plugin::artifact_app_laws as laws;
        let scope = laws::OriginalFixtureScope::admit();
        let mut app = laws::new_app_with_registry::<semio_plugin::EditorApp<BitmapEditor>>(
            || semio_plugin::App { definition: create_bitmap_editor(), examples: Vec::new() },
            semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut laws::fixture_identity(),
        )
        .await;
        static INSTANCES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
        let instance = INSTANCES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        app.bind_instance_id(instance).await;
        let window = output::WFC_BITMAP_WINDOW_OUTPUT;
        let view = semio_plugin::ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: "output-1".into(), window_kind_id: window.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance("output-1").expect("declared output window");
        let meta = semio_plugin::ActionMeta { instance_id: instance, view_state: Some(std::sync::Arc::new(view.clone())), ..laws::meta("local") };
        Self { app, view, meta, results: Vec::new(), downloads: Vec::new(), notices: Vec::new(), scope }
    }

    async fn turn(&mut self) {
        let results = host_turn(&mut self.app, &self.meta, self.scope.cx(), &mut self.downloads, &mut self.notices).await;
        self.results.extend(results);
    }

    async fn turns(&mut self, count: usize) {
        for _ in 0..count {
            self.turn().await;
        }
    }

    async fn until(&mut self, what: &str, holds: impl Fn(&Self) -> bool) {
        for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
            if holds(self) {
                return;
            }
            self.turn().await;
        }
        panic!("{what} never happened: the run is {:?}", self.run());
    }

    /// ⏳️ Pumps host turns until the body of `key` says `wanted`; else fails with what held the editor back.
    async fn shows(&mut self, key: &str, wanted: &str) {
        let mut body = self.body(key).await;
        for _ in 0..256 {
            if body.contains(wanted) {
                return;
            }
            self.turns(32).await;
            body = self.body(key).await;
        }
        panic!("{wanted} never shown; notices {:?}; {}; {body}", self.notices, self.app.typed_operation_diagnostic());
    }

    async fn act(&mut self, action: &str, args: Option<semio_framework_value::DslValue>) {
        use semio_plugin::artifact_app_laws as laws;
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        laws::dispatch_fixture_action(&mut self.app, action, args, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), policy.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    }

    /// ⌨️ Sends one window command the way the host does, by its command address.
    async fn command(&mut self, command: &str, args: Option<semio_framework_value::DslValue>) {
        use semio_plugin::artifact_app_laws as laws;
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: semio_plugin::ArtifactApp::instance_id(&self.app.app).await.to_string() }, command_id: command.into() };
        laws::dispatch_fixture_command(&mut self.app, &address, args, None, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{command}: {fault:?}"));
    }

    async fn edit(&mut self, command: &str, args: semio_framework_value::DslValue) {
        let revision = self.app.stores.store.content_revision_now();
        self.command(command, Some(args)).await;
        self.until(command, |mounted| mounted.app.stores.store.content_revision_now() != revision).await;
    }

    async fn start(&mut self) {
        let args = semio_framework::dsl_value!({ "toolId": fill_tool::TOOL_ID, "windowId": "output-1" });
        self.act(semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, Some(args)).await;
    }

    /// 🚦️ The state and the number of visible solve steps of the run the host would report to its peers.
    fn run(&self) -> (&'static str, u64) {
        self.app.tool_run_presence().map_or(("none", 0), |run| (run.state.wire_name(), run.completed))
    }

    async fn body(&mut self, key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app_over(&mut self.app, key, None, &self.view, self.scope.cx()).await.unwrap_or_else(|fault| panic!("{key} renders: {fault:?}"))
    }

    async fn picture(&mut self) -> String {
        let body = self.body(output::BODY_KEY).await;
        semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::Canvas2dScene>(&body).expect("canvas lanes").layers_json
    }

    async fn retained(&mut self) -> Option<String> {
        self.app.stores.transient_store.current().await.output_pixels.clone()
    }

    /// ⏸️ Starts a run, pauses it after its first visible step and lets the publication in flight arrive.
    async fn start_and_pause(&mut self) {
        self.start().await;
        self.until("a first visible step", |mounted| mounted.run().0 == "running" && mounted.run().1 > 0).await;
        self.act(semio_framework_tool_run::TOOL_RUN_PAUSE_ACTION_ID, None).await;
        assert_eq!(self.run().0, "paused", "pause answers in the same turn");
        self.turns(16).await;
    }

    /// 🏁️ Lets the live run finish and returns the result it delivered.
    async fn finish(&mut self) -> (Vec<u8>, Vec<u8>, bool) {
        let before = self.results.len();
        self.until("the end of the run", |mounted| mounted.results.len() > before && mounted.run().0 == "finalized").await;
        delivered(&self.results[before])
    }

    fn close(mut self) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.scope.cx()).expect("the mounted app closes");
    }
}

/// 🎬️ The mounted output window shows one intermediate picture after the other while no result is retained.
#[semio_framework_async_macros::async_test]
async fn a_live_run_shows_successive_intermediate_pictures_before_anything_is_retained() {
    let mut mounted = Mounted::open().await;
    let idle = mounted.picture().await;
    mounted.start().await;
    let mut pictures: Vec<String> = Vec::new();
    let mut seen = 0;
    while pictures.len() < 3 {
        mounted.until("another visible step", |mounted| mounted.run().1 > seen).await;
        seen = mounted.run().1;
        let picture = mounted.picture().await;
        assert!(mounted.results.is_empty(), "the run ended after {} intermediate pictures", pictures.len());
        if picture != idle && pictures.last() != Some(&picture) {
            pictures.push(picture);
        }
    }
    assert!(mounted.retained().await.is_none(), "what is painted comes from the run, not from a retained result");
    mounted.close();
}

/// ⏯️ A paused run stands still, and resuming it delivers exactly what an uninterrupted run of the same seed delivers.
#[semio_framework_async_macros::async_test]
async fn a_paused_run_stands_still_and_resumes_to_the_result_of_an_uninterrupted_one() {
    let mut mounted = Mounted::open().await;
    mounted.start().await;
    let uninterrupted = mounted.finish().await;
    assert!(!uninterrupted.2);
    mounted.start_and_pause().await;
    let results = mounted.results.len();
    let (standing, picture) = (mounted.run(), mounted.picture().await);
    mounted.turns(64).await;
    assert_eq!(mounted.run(), standing);
    assert_eq!(standing.0, "paused");
    assert_eq!(mounted.picture().await, picture);
    assert_eq!(mounted.results.len(), results, "a paused run delivers nothing");
    mounted.act(semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID, None).await;
    assert_eq!(mounted.finish().await, uninterrupted);
    mounted.close();
}

/// ⏭️ Each step command advances the paused run by exactly one visible step, in the output window and in the inspector.
#[semio_framework_async_macros::async_test]
async fn each_step_command_advances_a_paused_run_by_exactly_one_visible_step() {
    let inspector_key = crate::editor::bitmap::panels::inspection::WFC_BITMAP_BODY_INSPECTION;
    let mut mounted = Mounted::open().await;
    mounted.start_and_pause().await;
    for _ in 0..3 {
        let before = mounted.run().1;
        let (picture, inspector) = (mounted.picture().await, mounted.body(inspector_key).await);
        mounted.act(semio_framework_tool_run::TOOL_RUN_STEP_ACTION_ID, None).await;
        mounted.until("the step", |mounted| mounted.run().1 > before).await;
        mounted.turns(16).await;
        assert_eq!(mounted.run(), ("paused", before + 1));
        assert_ne!(mounted.picture().await, picture);
        let after = mounted.body(inspector_key).await;
        assert!(after.contains("Running solve"), "{after}");
        assert_ne!(after, inspector);
    }
    mounted.close();
}

/// ⏹️ Cancelling ends the run, retains nothing, leaves the document alone and allows the next run.
#[semio_framework_async_macros::async_test]
async fn a_cancelled_run_retains_nothing_and_the_next_one_starts() {
    let mut mounted = Mounted::open().await;
    let document = mounted.app.snapshot().expect("document");
    let revision = mounted.app.stores.store.content_revision_now();
    let idle = mounted.picture().await;
    mounted.start().await;
    mounted.until("a first visible step", |mounted| mounted.run().0 == "running" && mounted.run().1 > 0).await;
    mounted.act(semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, None).await;
    assert_eq!(mounted.picture().await, idle, "cancel answers in the same turn");
    mounted.until("the end of the abort", |mounted| mounted.run().0 == "aborted").await;
    mounted.turns(32).await;
    assert!(mounted.results.is_empty());
    assert!(mounted.retained().await.is_none());
    assert_eq!(mounted.app.snapshot().expect("document"), document);
    assert_eq!(mounted.app.stores.store.content_revision_now(), revision);
    assert_eq!(mounted.picture().await, idle);
    mounted.start().await;
    assert!(!mounted.finish().await.2);
    mounted.close();
}

/// 🕰️ A run of an older revision paints nothing and delivers nothing once the document changed under it.
#[semio_framework_async_macros::async_test]
async fn a_run_the_document_changed_under_is_not_painted_any_more() {
    let mut mounted = Mounted::open().await;
    let idle = mounted.picture().await;
    mounted.start_and_pause().await;
    assert_ne!(mounted.picture().await, idle);
    let seed = mounted.app.snapshot().expect("document").seed + 1;
    mounted.edit("change-seed", semio_framework::dsl_value!({ "seed": seed })).await;
    mounted.turns(32).await;
    assert_eq!(mounted.picture().await, idle);
    assert!(!mounted.body(crate::editor::bitmap::panels::inspection::WFC_BITMAP_BODY_INSPECTION).await.contains("Running solve"));
    assert!(mounted.results.is_empty());
    mounted.close();
}

/// 📌️ A pixel pinned by hand while the run is paused is respected when the run continues. The pinned colour is one another
/// seed's solution gives that pixel, so a solution with the pin exists.
#[semio_framework_async_macros::async_test]
async fn a_pixel_pinned_while_the_run_is_paused_is_respected_when_it_continues() {
    let mut mounted = Mounted::open().await;
    let document = mounted.app.snapshot().expect("document");
    let solved = |seed: u64| crate::inferences::solve_with_clock(&BitmapSnapshot { seed, ..document.clone() }, semio_framework_job::logical_now_us).expect("test-only inference oracle").pixels;
    mounted.start().await;
    let unpinned = mounted.finish().await.0;
    let (index, color) = (1..=8)
        .find_map(|offset| solved(document.seed + offset).into_iter().zip(unpinned.iter()).enumerate().find(|(_, (other, own))| other != *own).map(|(index, (other, _))| (index, other)))
        .expect("another seed colours some pixel differently");
    let (x, y) = (index as u32 % document.output.width, index as u32 / document.output.width);
    mounted.start_and_pause().await;
    mounted.edit("pin-cells", semio_framework::dsl_value!({ "cells": [format!("{x}:{y}")], "color": u32::from(color) })).await;
    mounted.turns(32).await;
    assert_eq!(mounted.run().0, "paused", "an edit by hand keeps the run paused");
    let results = mounted.results.len();
    mounted.act(semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID, None).await;
    let (pixels, _, contradiction) = mounted.finish().await;
    assert_eq!(mounted.results.len(), results + 1, "the run of the older document delivers nothing");
    assert!(!contradiction);
    assert_eq!(pixels[index], color);
    mounted.close();
}
/// 🧷️ The pinned colours as row-major pixel index and colour.
fn pins(document: &BitmapSnapshot) -> Vec<(usize, u8)> {
    document.pinned.iter().map(|pin| ((pin.y * document.output.width + pin.x) as usize, pin.color as u8)).collect()
}

/// 🤝️ Keep preview during a pause pins exactly what the paused run shows, not an earlier finished solve and not a decision ahead.
#[semio_framework_async_macros::async_test]
async fn keeping_the_preview_of_a_paused_run_pins_exactly_what_it_shows() {
    let inspector_key = crate::editor::bitmap::panels::inspection::WFC_BITMAP_BODY_INSPECTION;
    let mut mounted = Mounted::open().await;
    mounted.start().await;
    let finished = mounted.finish().await.0;
    mounted.start_and_pause().await;
    mounted.picture().await;
    let inspector = mounted.body(inspector_key).await;
    mounted.edit("keep-preview", semio_framework::dsl_value!({})).await;
    let kept = pins(&mounted.app.snapshot().expect("document"));
    assert!(!kept.is_empty() && kept.len() < finished.len(), "{} of {} pixels", kept.len(), finished.len());
    assert!(inspector.contains(&format!("decided {}/{}", kept.len(), finished.len())), "{inspector}");
    assert!(kept.iter().all(|(index, color)| finished[*index] == *color));
    mounted.close();
}

/// 🧹️ After a cancel, keep preview pins the finished solve that is shown again, nothing of the cancelled run.
#[semio_framework_async_macros::async_test]
async fn keeping_the_preview_after_a_cancel_uses_only_the_retained_solve() {
    let mut mounted = Mounted::open().await;
    mounted.start().await;
    let finished = mounted.finish().await.0;
    let retained = mounted.picture().await;
    mounted.start_and_pause().await;
    assert_ne!(mounted.picture().await, retained);
    mounted.act(semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, None).await;
    mounted.until("the end of the abort", |mounted| mounted.run().0 == "aborted").await;
    mounted.turns(32).await;
    assert_eq!(mounted.picture().await, retained);
    mounted.edit("keep-preview", semio_framework::dsl_value!({})).await;
    let kept = pins(&mounted.app.snapshot().expect("document"));
    assert_eq!(kept.len(), finished.len());
    assert!(kept.iter().all(|(index, color)| finished[*index] == *color));
    mounted.close();
}
/// 🔎️ The verbs a projected body targets on `controller`, on rows and on controls.
fn offered_verbs(node: &serde_json::Value, controller: &str, into: &mut std::collections::BTreeSet<String>) {
    match node {
        serde_json::Value::Object(entries) => {
            if node["scope"].as_str() == Some(controller) {
                into.extend(["name", "activation"].iter().filter_map(|key| node[*key].as_str().map(str::to_string)));
            }
            entries.values().for_each(|value| offered_verbs(value, controller, into));
        }
        serde_json::Value::Array(values) => values.iter().for_each(|value| offered_verbs(value, controller, into)),
        _ => {}
    }
}

/// 🖱️ Every verb the windows, the panels and the keys offer is one the UI dispatch takes: the shell sends a declared action
/// by its id and every other verb by its command address. The verbs the framework reserves never reach the editor's bridge.
#[semio_framework_async_macros::async_test]
async fn every_action_the_windows_and_panels_offer_is_accepted_by_the_ui_dispatch() {
    let mut mounted = Mounted::open().await;
    let definition = create_bitmap_editor();
    let mut offered: std::collections::BTreeSet<String> = definition.keybindings.iter().map(|binding| binding.action.action.clone()).collect();
    let keys = offered.len();
    for selection in ["select-all-cells", "select-right"] {
        mounted.act(selection, None).await;
        mounted.turns(16).await;
        for key in [crate::editor::bitmap::panels::inspection::WFC_BITMAP_BODY_INSPECTION, crate::editor::bitmap::panels::artifact::WFC_BITMAP_BODY_ARTIFACT, input::BODY_KEY, output::BODY_KEY] {
            let body: serde_json::Value = serde_json::from_str(&mounted.body(key).await).expect("projected tree");
            offered_verbs(&body, &definition.controller_id, &mut offered);
        }
    }
    assert!(offered.len() > keys && offered.contains("release-cells"), "the panels offer no verb: {offered:?}");
    for id in offered.iter().filter(|id| !semio_plugin::app::is_framework_reserved_action_id(id)) {
        let declared = definition.commands.iter().find(|command| &command.id == id).map(|command| command.semantics.execution.interactive_job);
        let declared = declared.or_else(|| definition.window_kinds.iter().flat_map(|window| window.actions.iter()).chain(definition.actions.iter()).find(|action| &action.id == id).map(|action| action.semantics.execution.interactive_job));
        assert_eq!(declared, Some(InteractiveJobClassification::Migrated), "{id}");
        if let Err(fault) = <BitmapEditor as ArtifactEditor>::command_from_action(id, &mut None, &mut None) {
            assert!(format!("{fault:?}").contains("wfc.bitmap.arg."), "{id}: {fault:?}");
        }
    }
    mounted.act(semio_framework::CLEAR_SELECTION_ACTION_ID, None).await;
    mounted.close();
}
/// 🙋️ A start against a live run is refused without a word, so Solve and Collapse Selected pressed during a pause resume the
/// paused run: Solve finishes it, Collapse Selected searches the selection anew and keeps what was shown.
#[semio_framework_async_macros::async_test]
async fn solve_and_collapse_selected_during_a_pause_take_over_the_paused_run() {
    let mut mounted = Mounted::open().await;
    let uninterrupted = {
        mounted.start().await;
        mounted.finish().await
    };
    mounted.start_and_pause().await;
    mounted.act("solve", None).await;
    assert_eq!(mounted.finish().await, uninterrupted, "Solve goes on where the run stood");
    mounted.start_and_pause().await;
    mounted.picture().await;
    let revision = mounted.app.stores.store.content_revision_now();
    let shown = fill_tool::BitmapFillFolds::assignment(mounted.meta.instance_id, revision).expect("a paused run shows pixels");
    let outside = shown.iter().position(Option::is_none).expect("the paused run has an open pixel");
    let width = mounted.app.snapshot().expect("document").output.width as usize;
    let cell = format!("{}:{}", outside % width, outside / width);
    mounted.command("collapse-selected", Some(semio_framework::dsl_value!({ "cells": [cell] }))).await;
    let (pixels, decided, contradiction) = mounted.finish().await;
    assert!(!contradiction);
    assert_eq!(decided[outside], 1, "the selected pixel is collapsed");
    assert!(shown.iter().enumerate().all(|(index, shown)| shown.is_none_or(|color| decided[index] == 1 && u32::from(pixels[index]) == color)), "what was shown stays");
    mounted.close();
}
/// 🎯️ There is one fill run: Collapse Selected runs it, the run panel cannot start a second one beside it, and a request
/// that arrives while a cancelled run closes is answered with a notice.
#[semio_framework_async_macros::async_test]
async fn collapse_selected_runs_the_one_fill_run_and_a_closing_run_says_so() {
    let mut mounted = Mounted::open().await;
    mounted.command("collapse-selected", Some(semio_framework::dsl_value!({ "cells": ["0:0"] }))).await;
    mounted.until("the collapse run", |mounted| mounted.run().0 == "running").await;
    let panel = mounted.body(semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await;
    assert!(!panel.contains("framework.toolRun.ready"), "{panel}");
    mounted.close();
    assert!(<BitmapEditor as semio_plugin::ArtifactEditor>::fault_notices().iter().any(|(code, _)| *code == "wfc.bitmap.solve.closing"));
}
/// 🔲️ Select All holds every output pixel; a plain click replaces the selection, a shift click adds and a command click removes.
#[semio_framework_async_macros::async_test]
async fn select_all_holds_every_pixel_and_clicks_replace_or_extend_the_selection() {
    let inspector_key = crate::editor::bitmap::panels::inspection::WFC_BITMAP_BODY_INSPECTION;
    let mut mounted = Mounted::open().await;
    let output = mounted.app.snapshot().expect("document").output.clone();
    mounted.act("select-all-cells", None).await;
    mounted.shows(inspector_key, &format!("{} pixels", output.width * output.height)).await;
    for (x, shift, toggle, heading) in [(0.5, false, false, "Pixel (0, 0)"), (1.5, true, false, "2 pixels"), (2.5, true, false, "3 pixels"), (2.5, false, true, "2 pixels"), (3.5, false, false, "Pixel (3, 0)")] {
        let args = semio_framework::dsl_value!({ "surfaceId": output::WFC_BITMAP_WINDOW_OUTPUT, "worldX": x, "worldY": 0.5, "shift": shift, "toggle": toggle });
        mounted.act("canvasPointerUp", Some(args)).await;
        mounted.shows(inspector_key, heading).await;
    }
    mounted.close();
}
/// 🫙️ No form of a verb that rewrites part of the document starts from a made-up value.
#[test]
fn document_verbs_declare_no_default_values() {
    use crate::editor::bitmap::modes::edit::windows::{input, output};
    let rewriting = ["resize-output", "resize-input", "add-palette-color", "change-palette-color", "remove-palette-color", "change-model", "change-seed", "change-solver"];
    let declared: Vec<_> = input::commands().into_iter().chain(output::commands()).filter(|command| rewriting.contains(&command.id.as_str())).collect();
    assert_eq!(declared.len(), rewriting.len());
    for command in declared {
        assert!(command.args.iter().all(|arg| arg.default.is_none()), "{}", command.id);
    }
}

/// ⏹️ Finalize ends a run where it stands: what was shown stays for the window and an export.
#[semio_framework_async_macros::async_test]
async fn finalize_keeps_the_shown_pixels() {
    let png = || Some(semio_framework::dsl_value!({ "format": "png" }));
    let opaque = |data: &str| {
        let bytes = crate::standards::v1::subsets::any::io::text::snapshot::decode_base64(data).expect("base64");
        image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).expect("the oracle reads the png").to_rgba8().pixels().filter(|pixel| pixel.0[3] > 0).count()
    };
    let mut mounted = Mounted::open().await;
    mounted.start_and_pause().await;
    mounted.picture().await;
    let revision = mounted.app.stores.store.content_revision_now();
    let shown = fill_tool::BitmapFillFolds::assignment(mounted.meta.instance_id, revision).expect("a paused run shows pixels").iter().filter(|color| color.is_some()).count();
    mounted.act(semio_framework_tool_run::TOOL_RUN_FINALIZE_ACTION_ID, None).await;
    mounted.turns(16).await;
    mounted.command("exportMedia", png()).await;
    mounted.until("the finalized export", |mounted| mounted.downloads.len() == 1).await;
    assert_eq!(opaque(&mounted.downloads[0].1), shown, "what was decided stays shown");
    mounted.close();
}

/// 📤️ An export writes what is shown without Keep: nothing solved is refused, a paused run is written with its open pixels
/// named, a finished solve is written whole.
#[semio_framework_async_macros::async_test]
async fn an_export_writes_what_is_shown_without_keep() {
    let mut mounted = Mounted::open().await;
    let cells = {
        let output = &mounted.app.snapshot().expect("document").output;
        (output.width * output.height) as usize
    };
    let png = || Some(semio_framework::dsl_value!({ "format": "png" }));
    let decoded = |data: &str| {
        let bytes = crate::standards::v1::subsets::any::io::text::snapshot::decode_base64(data).expect("base64");
        let (crate::standards::v1::subsets::any::io::exchange::Imported::Sample(picture), _) = crate::standards::v1::subsets::any::io::exchange::import_file("bitmap.png", &bytes).expect("a png") else { panic!("a png is a picture") };
        let (width, height) = (picture.width, picture.height);
        (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).map(|(x, y)| picture.palette[usize::from(picture.cell(x, y).expect("a cell"))].clone()).collect::<Vec<_>>()
    };
    mounted.start_and_pause().await;
    mounted.picture().await;
    let revision = mounted.app.stores.store.content_revision_now();
    let shown = fill_tool::BitmapFillFolds::assignment(mounted.meta.instance_id, revision).expect("a paused run shows pixels").iter().filter(|color| color.is_some()).count();
    mounted.command("exportMedia", png()).await;
    mounted.until("the paused export", |mounted| mounted.downloads.len() == 1).await;
    assert_eq!(decoded(&mounted.downloads[0].1).iter().filter(|color| color.a > 0).count(), shown);
    assert!(shown < cells);
    mounted.act(semio_framework_tool_run::TOOL_RUN_RESUME_ACTION_ID, None).await;
    let (pixels, ..) = mounted.finish().await;
    mounted.turns(16).await;
    mounted.command("exportMedia", png()).await;
    mounted.until("the finished export", |mounted| mounted.downloads.len() == 2).await;
    let palette = mounted.app.snapshot().expect("document").input.palette.clone();
    let expected: Vec<_> = pixels.iter().map(|index| palette[usize::from(*index)].clone()).collect();
    assert_eq!(decoded(&mounted.downloads[1].1), expected);
    mounted.close();
}

//#endregion 🎬️MountedRun

/// 📏️ The largest file the picker hands over and a full part of a solve fit the wire of their command; one byte more of file is refused before any command is built.
#[test]
fn the_largest_file_and_solve_fit_their_command_wire() {
    use crate::editor::bitmap::{bitmap_command_wire_maximum, BitmapEditorCommand, BitmapEditor};
    let file = <BitmapEditor as semio_plugin::ArtifactEditor>::import_maximum_bytes("importMediaFile");
    let part = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;
    let commands = [
        BitmapEditorCommand::ImportMediaFile { name: "\u{1d538}".repeat(255), payload: "a".repeat(file) },
        BitmapEditorCommand::CommitFillSolve { pixels: "a".repeat(part), decided: "a".repeat(part), contradiction: false, width: 256, height: 256, source_revision: "a".repeat(44), part: 0, parts: 2 },
        BitmapEditorCommand::KeepPreview { cells: Vec::new(), pixels: Some("a".repeat(65_536_usize.div_ceil(3) * 4)), contradiction: false },
    ];
    for command in commands {
        let wire = protocol::OpBinary::encode_op(&command).expect("the command encodes").len();
        assert!(wire > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM && wire <= bitmap_command_wire_maximum(&command), "{wire}");
    }
    let mut staging = semio_framework::kernel::ImportStaging::default();
    let refusal = semio_framework::kernel::import_payload_chunks(&"a".repeat(file + 1))
        .iter()
        .find_map(|chunk| staging.admit_args(Some(&semio_framework::kernel::import_chunk_arguments("large.json", chunk, None)), file).err())
        .expect("one byte more is refused");
    assert_eq!(refusal.code(), "file-import.size");
}
