//! ✏️ `s.wfc.grid3d` editor — two `World3d` windows over one document: the GRID (the persisted
//! problem, one box instance per cell) and the PREVIEW (the inferred assignment). Every document
//! verb maps 1:1 onto a real `Grid3dMutation` builder from the schema tree — no synthetic
//! "set field" indirection, since this domain's own mutations are already exactly that granular.
//!
//! 🖱️ `pickCell` is the one verb whose meaning depends on state: it reads the ARMED UTILITY of the
//! window it was dispatched in (`active_utility_by_window_id` first, focused window second — the
//! `🗒️note` fallback chain) and turns one pick into `pin-cell`, `mask-cell`, or nothing at all.

use crate::editor::grid3d::modes::edit;
use crate::editor::grid3d::panels::artifact as artifact_panel;
use crate::editor::grid3d::modes::edit::tools::fill as fill_tool;
use crate::editor::grid3d::modes::edit::windows::{grid, preview};
use crate::editor::grid3d::window::{addressed_config, config_from_view, Grid3dWindowConfigMutation, Grid3dWindowConfigSetActiveTile, Grid3dWindowConfigSetCamera};
use crate::mutations::{change_cell_sizes, change_periodicity, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weight, rename_tile, create_rule, create_tile, delete_rule, delete_tile, mask_cell, pin_cell, resize_grid, unmask_cell, unpin_cell};
use crate::schema::snapshot::{tile_index, Grid3dAxis, Grid3dCell, Grid3dColor, Grid3dDirection, Grid3dHeuristic, Grid3dMesh, Grid3dPinnedCell, Grid3dRestart, Grid3dRestartKind, Grid3dRule, Grid3dSolver, Grid3dTile, Grid3dTileMedia};
use crate::{Grid3dMutation, Grid3dSnapshot, WFC_GRID3D_DIALECT, WFC_GRID3D_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::ToolRef;
use semio_plugin::ToolRunJob;
use semio_plugin::ToolRunJobRequest;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_2d_compute::EngineHandles;

use crate::editor::grid3d::transient::{Grid3dTransient,Grid3dTransientMutation,SetSolve};

//#region 🔖️Command
/// ✏️ The editor's typed command channel — one variant per document verb, plus the three the surface
/// itself owns: `pickCell` (utility-dependent), `setActiveTile` and `setCamera`, which write the
/// per-window config rather than the document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Grid3dEditorCommand {
    #[dsl(key = "changeSeed")]
    ChangeSeed { seed: u64 },
    #[dsl(key = "resizeGrid")]
    ResizeGrid { width: u32, height: u32, depth: u32 },
    #[dsl(key = "changeCellSizes")]
    ChangeCellSizes { axis: Grid3dAxis, sizes: Vec<f64> },
    #[dsl(key = "changePeriodicity")]
    ChangePeriodicity { periodic_x: bool, periodic_y: bool, periodic_z: bool },
    #[dsl(key = "changeSolver")]
    ChangeSolver { heuristic: String, max_backtracks: Option<u64>, restart: String, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32 },
    #[dsl(key = "createTile")]
    CreateTile { id: String, label: Option<String>, weight: f64, r: u32, g: u32, b: u32, a: u32 },
    #[dsl(key = "deleteTile")]
    DeleteTile { id: String },
    #[dsl(key = "changeTileWeight")]
    ChangeTileWeight { tile_id: String, weight: f64 },
    #[dsl(key = "changeTileColor")]
    ChangeTileColor { tile_id: String, r: u32, g: u32, b: u32, a: u32 },
    #[dsl(key = "changeTileLabel")]
    ChangeTileLabel { tile_id: String, label: Option<String> },
    #[dsl(key = "renameTile")]
    RenameTile { tile_id: String, new_id: String },
    #[dsl(key = "changeTileShape")]
    ChangeTileShape { tile_id: String, shape: String },
    #[dsl(key = "changeRule")]
    ChangeRule { id: String, tile_a_id: Option<String>, tile_b_id: Option<String>, direction: Grid3dDirection, allowed: bool },
    #[dsl(key = "createRule")]
    CreateRule { id: String, tile_a_id: String, tile_b_id: String, direction: Grid3dDirection, allowed: bool },
    #[dsl(key = "deleteRule")]
    DeleteRule { id: String },
    #[dsl(key = "pinCell")]
    PinCell { x: u32, y: u32, z: u32, tile_id: String },
    #[dsl(key = "unpinCell")]
    UnpinCell { x: u32, y: u32, z: u32 },
    #[dsl(key = "maskCell")]
    MaskCell { x: u32, y: u32, z: u32 },
    #[dsl(key = "unmaskCell")]
    UnmaskCell { x: u32, y: u32, z: u32 },
    #[dsl(key = "pickCell")]
    PickCell { cell_id: String },
    #[dsl(key = "setActiveTile")]
    SetActiveTile { tile_id: String },
    #[dsl(key = "setCamera")]
    SetCamera { x: f64, y: f64, z: f64, target_x: f64, target_y: f64, target_z: f64, zoom: f64 },
    #[dsl(key = "setActiveExample")]
    SetActiveExample { example_id: String },
    /// 🏁 Starts the interactive fill tool run; the finished payload lands in the instance-local transient.
    #[dsl(key = "solve")]
    Solve,
    #[dsl(key="commit-fill")]
    CommitFill { payload_json:String },
    /// 🖱️ The host's own instance-pick verb, dispatched when the scene declares no `domainId` — the
    /// lane a WRITING utility runs on. It is `pickCell`'s twin rather than an alias, because
    /// `dispatch_typed_command_inner` rejects a command whose `command_id` is not the action it was
    /// admitted under.
    #[dsl(key = "worldSelect")]
    WorldSelect { cell_id: String },
    /// 🖱️ The host's DOMAINLESS hover lane, dispatched on every pointer move over a domainless scene.
    /// It is inert on purpose: a hover is per-frame state and writing it to the window config would put
    /// a store write on the pointer path. Declaring it is not optional — an undeclared `setHover` is
    /// refused once per pointer move and floods the console.
    #[dsl(key = "setHover")]
    SetHover { object_id: Option<String> },
    /// 🖱️ The domainless lane's OTHER pick verb: a click that hit no instance (the host clears the
    /// selection with `id: null`) or a sub-object component hit. Both are inert here — this window's
    /// meshes are whole cells with no addressable components, and clicking empty space is not an edit.
    #[dsl(key = "worldPick")]
    WorldPick { object_id: Option<String> },
}

impl protocol::OpBinary for Grid3dEditorCommand {
    /// 🧵️ The list `validate_tool_job_rows` joins against: `TOOL_JOB_IDS ∩ migrated` must EQUAL the
    /// `bounded_first_step_tool_proofs!` rows, or the app boots with `interactive-job.catalog-incomplete`.
    const TOOL_JOB_IDS: &'static [&'static str] = GRID3D_RETAINED_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
//#endregion 🔖️Command

//#region 🔖️Helpers
/// 🧰️ The utility armed for the window being dispatched: the React host arms utilities PER WINDOW
/// INSTANCE (`active_utility_by_window_id`) and mirrors only the shell's ACTIVE window into the flat
/// `active_utility_id`, so a pane that is not the active window would otherwise read `None` and run
/// every pick as a plain select (`🗒️note`'s precedent, ticket 26/09/17/NOTE-PLUGIN-END-TO-END).
pub fn grid3d_active_utility(view: Option<&semio_plugin::ViewModel>) -> &str {
    let Some(view) = view else { return grid::UTILITY_SELECT };
    view.contextual_utility()
        .unwrap_or(grid::UTILITY_SELECT)
}

/// 🧊️ Splits a `x:y:z` cell key back into coordinates. A key the grid never emitted answers `None`,
/// so a forged pick refuses instead of writing a cell outside the grid.
pub fn parse_cell_id(cell_id: &str) -> Option<(u32, u32, u32)> {
    let mut parts = cell_id.split(':');
    let x = parts.next()?.parse().ok()?;
    let y = parts.next()?.parse().ok()?;
    let z = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((x, y, z))
}

/// 🗿️ A unit-box tile in one colour — what `createTile` and `changeTileColor` author, since the
/// editor has no mesh-authoring affordance of its own (a real mesh arrives through
/// `change-tile-media` with a `MeshChild` handle).
fn box_media(color: Grid3dColor) -> Grid3dTileMedia {
    Grid3dTileMedia::Mesh { mesh: Grid3dMesh { positions: Vec::new(), indices: Vec::new(), color: Some(color) } }
}

/// 🔷️ The primitive shapes a tile can take, by the id the `changeTileShape` verb accepts.
pub const TILE_SHAPES: [&str; 3] = ["box", "wedge", "pyramid"];

/// 🔷️ Unit-box triangle geometry of one primitive shape, tinted with `color`. The box stays the empty mesh every renderer already draws as a unit box.
pub fn shape_media(shape: &str, color: Option<Grid3dColor>) -> Option<Grid3dTileMedia> {
    let (positions, indices): (Vec<f64>, Vec<u32>) = match shape {
        "box" => (Vec::new(), Vec::new()),
        "wedge" => (
            vec![0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 0., 1., 0., 1., 0., 1., 1., 0.],
            vec![0, 2, 1, 0, 3, 2, 0, 1, 5, 0, 5, 4, 0, 4, 3, 1, 2, 5, 3, 4, 5, 3, 5, 2],
        ),
        "pyramid" => (vec![0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 0., 1., 0.5, 1., 0.5], vec![0, 2, 1, 0, 3, 2, 0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4]),
        _ => return None,
    };
    Some(Grid3dTileMedia::Mesh { mesh: Grid3dMesh { positions, indices, color } })
}

/// 🚨️ An app fault whose code selects the localized notice in `fault_notices`; the message stays the neutral English diagnostic.
fn coded_fault(code: &'static str, message: String) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}

/// 🎛️ The solver settings one `changeSolver` form states: tokens are parsed, parameters the chosen restart kind does not take are dropped, and a missing base or factor falls back to `1` and `2.0`. Admissibility (`maxAttempts >= 1`, …) stays the mutation's own refusal.
pub fn solver_from_command(heuristic: &str, max_backtracks: Option<u64>, restart: &str, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32) -> Result<Grid3dSolver, Fault> {
    let heuristic = Grid3dHeuristic::parse(heuristic).ok_or_else(|| coded_fault("wfc.grid3d.solver.unknown-heuristic", format!("Unknown solver heuristic \"{heuristic}\".")))?;
    let kind = Grid3dRestartKind::parse(restart).ok_or_else(|| coded_fault("wfc.grid3d.solver.unknown-restart", format!("Unknown restart schedule \"{restart}\".")))?;
    let base = restart_base.unwrap_or(1);
    let restart = match kind {
        Grid3dRestartKind::Never => Grid3dRestart { kind, base: None, factor: None },
        Grid3dRestartKind::Fixed | Grid3dRestartKind::Luby => Grid3dRestart { kind, base: Some(base), factor: None },
        Grid3dRestartKind::Geometric => Grid3dRestart { kind, base: Some(base), factor: Some(restart_factor.unwrap_or(2.0)) },
    };
    Ok(Grid3dSolver { heuristic, max_backtracks, restart, max_attempts })
}

/// 📚️ The registered example an id names, or `None` for an id this artifact never published. An
/// empty id selects the boot document; an unknown id FAULTS rather than silently opening an empty grid — the navbar picker sends the id it
/// read off the manifest, so a mismatch is a real registration bug and has to be loud.
pub fn example_snapshot(example_id: &str) -> Option<Grid3dSnapshot> {
    match example_id {
        "" | crate::examples::blocks::ID => Some(crate::examples::blocks::snapshot()),
        crate::examples::pipes_3d::ID => Some(crate::examples::pipes_3d::snapshot()),
        _ => None,
    }
}

/// 🌱️ The mutation batch that turns `current` into `target`: unmask, drop every tile (cascading its rules and pins), set the scalars, solver settings and axes that differ, then create the example's tiles, rules, pins and masks. Applied as ONE tool transaction it is one undoable history row, like grid2d's `example_load_mutations`.
pub fn example_load_mutations(current: &Grid3dSnapshot, target: &Grid3dSnapshot) -> Vec<Grid3dMutation> {
    let mut steps: Vec<Grid3dMutation> = Vec::new();
    steps.extend(current.masked.iter().map(|cell| unmask_cell(cell.x, cell.y, cell.z)));
    steps.extend(current.tiles.iter().map(|tile| delete_tile(tile.id.clone())));
    let resized = (current.width, current.height, current.depth) != (target.width, target.height, target.depth);
    if resized {
        steps.push(resize_grid(target.width, target.height, target.depth));
    }
    if current.seed != target.seed {
        steps.push(change_seed(target.seed));
    }
    if current.solver != target.solver {
        steps.push(change_solver(target.solver.clone()));
    }
    for (axis, now, wanted, extent_changed) in [
        (Grid3dAxis::X, &current.cell_sizes_x, &target.cell_sizes_x, current.width != target.width),
        (Grid3dAxis::Y, &current.cell_sizes_y, &target.cell_sizes_y, current.height != target.height),
        (Grid3dAxis::Z, &current.cell_sizes_z, &target.cell_sizes_z, current.depth != target.depth),
    ] {
        if now != wanted || extent_changed {
            steps.push(change_cell_sizes(axis, wanted.clone()));
        }
    }
    if (current.periodic_x, current.periodic_y, current.periodic_z) != (target.periodic_x, target.periodic_y, target.periodic_z) {
        steps.push(change_periodicity(target.periodic_x, target.periodic_y, target.periodic_z));
    }
    steps.extend(target.tiles.iter().cloned().map(create_tile));
    steps.extend(target.rules.iter().cloned().map(create_rule));
    steps.extend(target.pinned.iter().cloned().map(pin_cell));
    steps.extend(target.masked.iter().cloned().map(mask_cell));
    steps
}
//#endregion 🔖️Helpers

//#region 🔖️ActionBridge
/// 🧮️ Reads the `changeSolver` argument bag. `heuristic`, `restart` and `maxAttempts` are required; an absent, null or blank optional number stays unset, and a stated number that is not a finite one (whole and non-negative for counts) is refused.
fn solver_command_from_args(args: Option<&semio_framework_value::DslValue>) -> Result<Grid3dEditorCommand, Fault> {
    let given = |key: &str| args.and_then(|value| value.get(key)).filter(|value| !value.is_null() && value.as_str() != Some(""));
    let missing = |key: &str| coded_fault("wfc.grid3d.solver.missing-argument", format!("changeSolver needs \"{key}\"."));
    let invalid = |key: &str| coded_fault("wfc.grid3d.solver.invalid-argument", format!("changeSolver cannot read \"{key}\"."));
    let token = |key: &str| -> Result<String, Fault> { given(key).ok_or_else(|| missing(key))?.as_str().map(str::to_string).ok_or_else(|| invalid(key)) };
    let whole = |key: &str, maximum: u64| {
        given(key).map(|value| value.as_f64().filter(|number| number.fract() == 0.0 && *number >= 0.0 && *number <= maximum as f64).map(|number| number as u64).ok_or_else(|| invalid(key))).transpose()
    };
    Ok(Grid3dEditorCommand::ChangeSolver {
        heuristic: token("heuristic")?,
        max_backtracks: whole("maxBacktracks", u64::MAX)?,
        restart: token("restart")?,
        restart_base: whole("restartBase", u64::MAX)?,
        restart_factor: given("restartFactor").map(|value| value.as_f64().filter(|number| number.is_finite()).ok_or_else(|| invalid("restartFactor"))).transpose()?,
        max_attempts: whole("maxAttempts", u64::from(u32::MAX))?.ok_or_else(|| missing("maxAttempts"))? as u32,
    })
}

/// 🎯️ The one boundary that reads the host's transport shape. React and wgpu dispatch a manifest
/// ACTION ID plus a `DslValue` argument bag; the trait default refuses every one of them
/// (`app.command.unsupported`), so without this bridge the whole declared action vocabulary — all
/// seventeen document verbs, the example picker and the world pick — is unreachable from the browser
/// and only the crate's own typed tests can drive the editor.
/// 🖱️ Both pick lanes land on the same verb: `pickCell` carries the cell key directly, while the
/// host's plugin-private `worldSelect` wraps it in a one-entry `ids` array.
pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Grid3dEditorCommand, Fault> {
    let field = |key: &str| args.and_then(|value| value.get(key));
    let text = |key: &str| field(key).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
    let float = |key: &str| field(key).and_then(semio_framework_value::DslValue::as_f64).filter(|number| number.is_finite());
    let count = |key: &str| float(key).filter(|number| *number >= 0.0).map(|number| number as u32);
    let flag = |key: &str| field(key).and_then(semio_framework_value::DslValue::as_bool);
    let floats = |key: &str| field(key).and_then(semio_framework_value::DslValue::as_array).map(|values| values.iter().filter_map(semio_framework_value::DslValue::as_f64).collect::<Vec<f64>>());
    let missing = |what: &str| coded_fault("wfc.grid3d.action.missing-argument", format!("{action} needs \"{what}\".")).with_param("arg", what);
    let color = |prefix: &str| Grid3dColor {
        r: count(&format!("{prefix}r")).unwrap_or(255),
        g: count(&format!("{prefix}g")).unwrap_or(255),
        b: count(&format!("{prefix}b")).unwrap_or(255),
        a: count(&format!("{prefix}a")).unwrap_or(255),
    };
    match action {
        "changeSeed" => Ok(Grid3dEditorCommand::ChangeSeed { seed: float("seed").filter(|seed| *seed >= 0.0).map(|seed| seed as u64).ok_or_else(|| missing("seed"))? }),
        "resizeGrid" => Ok(Grid3dEditorCommand::ResizeGrid { width: count("width").ok_or_else(|| missing("width"))?, height: count("height").ok_or_else(|| missing("height"))?, depth: count("depth").ok_or_else(|| missing("depth"))? }),
        "changeCellSizes" => {
            let axis = text("axis").and_then(|token| [Grid3dAxis::X, Grid3dAxis::Y, Grid3dAxis::Z].into_iter().find(|axis| axis.label().eq_ignore_ascii_case(&token))).ok_or_else(|| missing("axis"))?;
            Ok(Grid3dEditorCommand::ChangeCellSizes { axis, sizes: floats("sizes").ok_or_else(|| missing("sizes"))? })
        }
        "changePeriodicity" => Ok(Grid3dEditorCommand::ChangePeriodicity { periodic_x: flag("periodicX").unwrap_or_default(), periodic_y: flag("periodicY").unwrap_or_default(), periodic_z: flag("periodicZ").unwrap_or_default() }),
        "changeSolver" => solver_command_from_args(args),
        "createTile" => {
            let color = color("");
            Ok(Grid3dEditorCommand::CreateTile { id: text("id").ok_or_else(|| missing("id"))?, label: text("label"), weight: float("weight").unwrap_or(1.0), r: color.r, g: color.g, b: color.b, a: color.a })
        }
        "deleteTile" => Ok(Grid3dEditorCommand::DeleteTile { id: text("id").ok_or_else(|| missing("id"))? }),
        "changeTileWeight" => Ok(Grid3dEditorCommand::ChangeTileWeight { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, weight: float("weight").ok_or_else(|| missing("weight"))? }),
        "changeTileColor" => {
            let color = color("");
            Ok(Grid3dEditorCommand::ChangeTileColor { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, r: color.r, g: color.g, b: color.b, a: color.a })
        }
        "changeTileLabel" => Ok(Grid3dEditorCommand::ChangeTileLabel { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, label: text("label").filter(|label| !label.trim().is_empty()) }),
        "renameTile" => Ok(Grid3dEditorCommand::RenameTile { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, new_id: text("newId").ok_or_else(|| missing("newId"))? }),
        "changeTileShape" => Ok(Grid3dEditorCommand::ChangeTileShape { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, shape: text("shape").ok_or_else(|| missing("shape"))? }),
        "changeRule" => Ok(Grid3dEditorCommand::ChangeRule {
            id: text("id").ok_or_else(|| missing("id"))?,
            tile_a_id: text("tileAId").filter(|tile| !tile.is_empty()),
            tile_b_id: text("tileBId").filter(|tile| !tile.is_empty()),
            direction: text("direction").and_then(|token| Grid3dDirection::ALL.into_iter().find(|direction| direction.label().eq_ignore_ascii_case(&token))).ok_or_else(|| missing("direction"))?,
            allowed: flag("allowed").unwrap_or(true),
        }),
        "createRule" => Ok(Grid3dEditorCommand::CreateRule {
            id: text("id").ok_or_else(|| missing("id"))?,
            tile_a_id: text("tileAId").ok_or_else(|| missing("tileAId"))?,
            tile_b_id: text("tileBId").ok_or_else(|| missing("tileBId"))?,
            direction: text("direction").and_then(|token| Grid3dDirection::ALL.into_iter().find(|direction| direction.label().eq_ignore_ascii_case(&token))).ok_or_else(|| missing("direction"))?,
            allowed: flag("allowed").unwrap_or(true),
        }),
        "deleteRule" => Ok(Grid3dEditorCommand::DeleteRule { id: text("id").ok_or_else(|| missing("id"))? }),
        "pinCell" => Ok(Grid3dEditorCommand::PinCell { x: count("x").ok_or_else(|| missing("x"))?, y: count("y").ok_or_else(|| missing("y"))?, z: count("z").ok_or_else(|| missing("z"))?, tile_id: text("tileId").ok_or_else(|| missing("tileId"))? }),
        "unpinCell" => Ok(Grid3dEditorCommand::UnpinCell { x: count("x").ok_or_else(|| missing("x"))?, y: count("y").ok_or_else(|| missing("y"))?, z: count("z").ok_or_else(|| missing("z"))? }),
        "maskCell" => Ok(Grid3dEditorCommand::MaskCell { x: count("x").ok_or_else(|| missing("x"))?, y: count("y").ok_or_else(|| missing("y"))?, z: count("z").ok_or_else(|| missing("z"))? }),
        "unmaskCell" => Ok(Grid3dEditorCommand::UnmaskCell { x: count("x").ok_or_else(|| missing("x"))?, y: count("y").ok_or_else(|| missing("y"))?, z: count("z").ok_or_else(|| missing("z"))? }),
        "setActiveTile" => Ok(Grid3dEditorCommand::SetActiveTile { tile_id: text("tileId").or_else(|| text("id")).unwrap_or_default() }),
        "setCamera" => Ok(Grid3dEditorCommand::SetCamera {
            x: float("x").unwrap_or_default(),
            y: float("y").unwrap_or_default(),
            z: float("z").unwrap_or_default(),
            target_x: float("targetX").unwrap_or_default(),
            target_y: float("targetY").unwrap_or_default(),
            target_z: float("targetZ").unwrap_or_default(),
            zoom: float("zoom").unwrap_or(1.0),
        }),
        "pickCell" => Ok(Grid3dEditorCommand::PickCell { cell_id: text("cellId").or_else(|| text("id")).unwrap_or_default() }),
        grid::ACTION_SET_HOVER => Ok(Grid3dEditorCommand::SetHover { object_id: text("objectId").or_else(|| text("id")) }),
        grid::ACTION_WORLD_PICK => Ok(Grid3dEditorCommand::WorldPick { object_id: text("objectId") }),
        grid::ACTION_WORLD_SELECT => Ok(Grid3dEditorCommand::WorldSelect {
            cell_id: field("ids").and_then(semio_framework_value::DslValue::as_array).and_then(|ids| ids.first()).and_then(semio_framework_value::DslValue::as_str).map(str::to_string).or_else(|| text("id")).unwrap_or_default(),
        }),
        grid::ACTION_SET_ACTIVE_EXAMPLE => Ok(Grid3dEditorCommand::SetActiveExample {
            example_id: text("exampleId").or_else(|| text("id")).or_else(|| text("value")).unwrap_or_else(|| crate::examples::blocks::ID.to_string()),
        }),
        "solve" => Ok(Grid3dEditorCommand::Solve),
        "commit-fill" => Ok(Grid3dEditorCommand::CommitFill {payload_json:text("payloadJson").ok_or_else(||missing("payloadJson"))?}),
        _ => Err(coded_fault("app.command.unsupported", format!("grid3d has no action \"{action}\"."))),
    }
}
//#endregion 🔖️ActionBridge

/// 🪪️ The editor id every cell tool transaction is scoped by: `<appId>#<utility>`.
pub const GRID3D_EDITOR_APP_ID: &str = "s.wfc.grid3d@1/*#editor";

//#region 🔖️Reducer
/// ✏️ Dispatches straight onto the schema tree's own mutation builders. `setActiveTile` and
/// `setCamera` never touch the document — they address the exact window instance's own config — and a
/// pick resolves to a real document verb only when a writing utility is armed.
///
/// 🧵️ A free function rather than an inherent one, because BOTH dispatch routes call it: the direct
/// `ArtifactEditor::handle` and the retained `Grid3dCommandWork::step`, which is handed the view state
/// through its `ArtifactOwnedToolJobContext` and would otherwise have no way to reach it.
pub fn grid3d_command_emit(
    command: &Grid3dEditorCommand,
    doc: &ArtifactView<'_, Grid3dSnapshot>,
    cfg: &ConfigView<'_, NoConfig>,
    view_state: Option<&semio_plugin::ViewModel>,
) -> Result<Emit<Grid3dMutation>, Fault> {
    let document = doc.snapshot;
    let window_config = config_from_view(cfg);
    let mutation = match command {
        Grid3dEditorCommand::ChangeSeed { seed } => change_seed(*seed),
        Grid3dEditorCommand::ResizeGrid { width, height, depth } => resize_grid(*width, *height, *depth),
        Grid3dEditorCommand::ChangeCellSizes { axis, sizes } => change_cell_sizes(*axis, sizes.clone()),
        Grid3dEditorCommand::ChangePeriodicity { periodic_x, periodic_y, periodic_z } => change_periodicity(*periodic_x, *periodic_y, *periodic_z),
        Grid3dEditorCommand::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => change_solver(solver_from_command(heuristic, *max_backtracks, restart, *restart_base, *restart_factor, *max_attempts)?),
        Grid3dEditorCommand::CreateTile { id, label, weight, r, g, b, a } => {
            create_tile(Grid3dTile { id: id.clone(), label: label.clone(), weight: *weight, media: box_media(Grid3dColor { r: *r, g: *g, b: *b, a: *a }) })
        }
        Grid3dEditorCommand::DeleteTile { id } => delete_tile(id.clone()),
        Grid3dEditorCommand::ChangeTileWeight { tile_id, weight } => change_tile_weight(tile_id.clone(), *weight),
        Grid3dEditorCommand::ChangeTileColor { tile_id, r, g, b, a } => {
            let color = Grid3dColor { r: *r, g: *g, b: *b, a: *a };
            let media = match tile_index(document, tile_id).map(|index| &document.tiles[index].media) {
                Some(Grid3dTileMedia::Mesh { mesh }) => Grid3dTileMedia::Mesh { mesh: Grid3dMesh { positions: mesh.positions.clone(), indices: mesh.indices.clone(), color: Some(color) } },
                Some(Grid3dTileMedia::MeshChild { .. }) => {
                    return Err(coded_fault(
                        "wfc.grid3d.tile.colour-needs-inline-mesh",
                        format!("Tile \"{tile_id}\" uses a composed mesh child whose colours come from that child; change its shape first to recolour it."),
                    ));
                }
                None => box_media(color),
            };
            change_tile_media(tile_id.clone(), media)
        }
        Grid3dEditorCommand::ChangeTileLabel { tile_id, label } => change_tile_label(tile_id.clone(), label.clone()),
        Grid3dEditorCommand::RenameTile { tile_id, new_id } => rename_tile(tile_id.clone(), new_id.clone()),
        Grid3dEditorCommand::ChangeTileShape { tile_id, shape } => {
            let color = match tile_index(document, tile_id).map(|index| &document.tiles[index].media) {
                Some(Grid3dTileMedia::Mesh { mesh }) => mesh.color,
                _ => None,
            };
            let media = shape_media(shape, color).ok_or_else(|| coded_fault("wfc.grid3d.tile.unknown-shape", format!("Unknown tile shape \"{shape}\"; use one of {}.", TILE_SHAPES.join(", "))))?;
            change_tile_media(tile_id.clone(), media)
        }
        Grid3dEditorCommand::ChangeRule { id, tile_a_id, tile_b_id, direction, allowed } => {
            let existing = document.rules.iter().find(|rule| &rule.id == id);
            let resolve = |given: &Option<String>, current: Option<&String>| given.clone().or_else(|| current.cloned());
            let (Some(tile_a_id), Some(tile_b_id)) = (resolve(tile_a_id, existing.map(|rule| &rule.tile_a_id)), resolve(tile_b_id, existing.map(|rule| &rule.tile_b_id))) else {
                return Err(coded_fault("wfc.grid3d.rule.unknown", format!("No rule with id \"{id}\" exists.")));
            };
            change_rule(id.clone(), tile_a_id, tile_b_id, *direction, *allowed)
        }
        Grid3dEditorCommand::CreateRule { id, tile_a_id, tile_b_id, direction, allowed } => {
            create_rule(Grid3dRule { id: id.clone(), tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone(), direction: *direction, allowed: *allowed })
        }
        Grid3dEditorCommand::DeleteRule { id } => delete_rule(id.clone()),
        Grid3dEditorCommand::PinCell { x, y, z, tile_id } => pin_cell(Grid3dPinnedCell { x: *x, y: *y, z: *z, tile_id: tile_id.clone() }),
        Grid3dEditorCommand::UnpinCell { x, y, z } => unpin_cell(*x, *y, *z),
        Grid3dEditorCommand::MaskCell { x, y, z } => mask_cell(Grid3dCell { x: *x, y: *y, z: *z }),
        Grid3dEditorCommand::UnmaskCell { x, y, z } => unmask_cell(*x, *y, *z),
        Grid3dEditorCommand::PickCell { cell_id } | Grid3dEditorCommand::WorldSelect { cell_id } => {
            let Some((x, y, z)) = parse_cell_id(cell_id) else {
                return Err(Fault::from(format!("wfc.grid3d.cell.unknown-cell '{cell_id}'")));
            };
            let utility = grid3d_active_utility(view_state);
            let leaf = match utility {
                grid::UTILITY_PIN => {
                    if window_config.active_tile_id.is_empty() {
                        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid3d.tile.none-armed"), "wfc.grid3d.tile.none-armed"));
                    }
                    pin_cell(Grid3dPinnedCell { x, y, z, tile_id: window_config.active_tile_id })
                }
                grid::UTILITY_MASK => mask_cell(Grid3dCell { x, y, z }),
                _ => return Ok(Emit::default()),
            };
            return Ok(Emit::tool_once(GRID3D_EDITOR_APP_ID, utility, doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), vec![leaf]));
        }
        Grid3dEditorCommand::SetActiveTile { tile_id } => {
            let view = view_state.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid3d.window.required"), "wfc.grid3d.window.required"))?;
            return Ok(Emit { window_config_mutations: vec![addressed_config(view, Grid3dWindowConfigMutation::SetActiveTile(Grid3dWindowConfigSetActiveTile { tile_id: tile_id.clone() }))?], ..Default::default() });
        }
        Grid3dEditorCommand::SetCamera { x, y, z, target_x, target_y, target_z, zoom } => {
            let view = view_state.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid3d.window.required"), "wfc.grid3d.window.required"))?;
            return Ok(Emit { window_config_mutations: vec![addressed_config(view, Grid3dWindowConfigMutation::SetCamera(Grid3dWindowConfigSetCamera { camera_x: *x, camera_y: *y, camera_z: *z, target_x: *target_x, target_y: *target_y, target_z: *target_z, zoom: *zoom }))?], ..Default::default() });
        }
        Grid3dEditorCommand::SetHover { .. } | Grid3dEditorCommand::WorldPick { .. } => return Ok(Emit::default()),
        Grid3dEditorCommand::CommitFill {payload_json}=>{
            let payload=fill_tool::Grid3dFillPayload::decode(payload_json.as_bytes()).filter(|payload|payload.done).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("wfc.grid3d.fill.invalid"),"wfc.grid3d.fill.invalid"))?;
            if !preview::source_matches(&payload.source_revision,doc.operation_optional().map(|operation|&operation.canonical_base_revision)){return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("wfc.grid3d.fill.stale"),"wfc.grid3d.fill.stale"));}
            return Ok(Emit::default());
        },
        Grid3dEditorCommand::Solve => {
            return Ok(Emit::effect(fill_tool::start_effect()));
        }
        Grid3dEditorCommand::SetActiveExample { example_id } => {
            let Some(next_document) = example_snapshot(example_id) else {
                return Err(coded_fault("wfc.grid3d.example.unknown", format!("No bundled example named \"{example_id}\" exists.")));
            };
            if &next_document == document {
                return Ok(Emit::default());
            }
            return Ok(Emit::tool_once(GRID3D_EDITOR_APP_ID, "load-example", doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), example_load_mutations(document, &next_document)));
        }
    };
    Ok(Emit::mutations(vec![mutation]))
}
//#endregion 🔖️Reducer

//#region 🧵️Retained
/// 🧵️ Every verb a pane may dispatch. `Migrated` is the only live classification, so EVERY dispatch
/// goes through the retained route: an id absent here carries no app-owned factory and answers
/// `interactive-job.missing-factory` — the verb is then dead in the running app however loudly the
/// window declares it.
pub const GRID3D_RETAINED_TOOL_IDS: &[&str] = &[
    "changeSeed",
    "resizeGrid",
    "changeCellSizes",
    "changePeriodicity",
    "changeSolver",
    "createTile",
    "deleteTile",
    "changeTileWeight",
    "changeTileColor",
    "changeTileLabel",
    "renameTile",
    "changeTileShape",
    "changeRule",
    "createRule",
    "deleteRule",
    "pinCell",
    "unpinCell",
    "maskCell",
    "unmaskCell",
    "pickCell",
    grid::ACTION_WORLD_SELECT,
    grid::ACTION_SET_HOVER,
    grid::ACTION_WORLD_PICK,
    "setActiveTile",
    "setCamera",
    grid::ACTION_SET_ACTIVE_EXAMPLE,
    "solve",
    "commit-fill",
];

const GRID3D_RETAINED_PAYLOAD_SCHEMA: &str = "wfc.grid3d.tool-command.v1";
pub const GRID3D_RETAINED_RAW_BYTES: usize = 2 * semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX + 16_384;
pub const GRID3D_RETAINED_OUTPUT_BYTES: usize = 4 * semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX + 16_384;
const GRID3D_RETAINED_WORK_ITEMS: usize = 4_096;

/// 📄️ One document-lane publication row.
const fn artifact_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] }
}

/// 🪟️ One per-window-instance config row — the camera pose and the armed tile are pane state, never
/// document state, and each belongs to exactly one window instance.
const fn window_config_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] }
}

/// 🛣️ One lane per route, read off each arm of `grid3d_command_emit`. The example picker rides the
/// artifact lane: a switch is one tool transaction of existing mutations, so it undoes as one row,
/// and re-picking the open example emits nothing and mints no phantom undo entry.
pub const GRID3D_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "commit-fill", lanes: &[semio_plugin::ArtifactToolPublicationLane::Transient] },
    artifact_route("changeSeed"),
    artifact_route("resizeGrid"),
    artifact_route("changeCellSizes"),
    artifact_route("changePeriodicity"),
    artifact_route("changeSolver"),
    artifact_route("createTile"),
    artifact_route("deleteTile"),
    artifact_route("changeTileWeight"),
    artifact_route("changeTileColor"),
    artifact_route("changeTileLabel"),
    artifact_route("renameTile"),
    artifact_route("changeTileShape"),
    artifact_route("changeRule"),
    artifact_route("createRule"),
    artifact_route("deleteRule"),
    artifact_route("pinCell"),
    artifact_route("unpinCell"),
    artifact_route("maskCell"),
    artifact_route("unmaskCell"),
    artifact_route("pickCell"),
    artifact_route(grid::ACTION_WORLD_SELECT),
    semio_plugin::ArtifactToolPublicationContract { tool_id: grid::ACTION_SET_HOVER, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: grid::ACTION_WORLD_PICK, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    window_config_route("setActiveTile"),
    window_config_route("setCamera"),
    artifact_route(grid::ACTION_SET_ACTIVE_EXAMPLE),
    semio_plugin::ArtifactToolPublicationContract { tool_id: "solve", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

/// 📏️ One bounded first step per route, admitted only while the whole addressable document plus this
/// edit fit inside `GRID3D_RETAINED_WORK_ITEMS`.
fn grid3d_retained_extent(command: &Grid3dEditorCommand, snapshot: &Grid3dSnapshot) -> Option<usize> {
    if !GRID3D_RETAINED_TOOL_IDS.contains(&<Grid3dEditor as ArtifactEditor>::command_id(command)) {
        return None;
    }
    let items = snapshot.tiles.len().checked_add(snapshot.rules.len())?.checked_add(snapshot.pinned.len())?.checked_add(snapshot.masked.len())?.checked_add(1)?;
    (items <= GRID3D_RETAINED_WORK_ITEMS).then_some(1)
}

/// 🧵️ The ONE bounded work step every grid3d route runs — the pure `grid3d_command_emit` reducer,
/// handed the view state through the job context so the pick verbs can still read the armed utility
/// and the config verbs can still address their own window instance.
struct Grid3dCommandWork {
    tool_id: &'static str,
    completed: bool,
}

impl semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<Grid3dEditor>> for Grid3dCommandWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &Grid3dEditorCommand,
        snapshot: &Grid3dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<Grid3dEditor>>>,
    ) -> Option<usize> {
        (!self.completed && <Grid3dEditor as ArtifactEditor>::command_id(command) == self.tool_id).then(|| grid3d_retained_extent(command, snapshot)).flatten()
    }

    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<Grid3dEditor>>,
    _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<semio_plugin::EditorApp<Grid3dEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.completed || <Grid3dEditor as ArtifactEditor>::command_id(input.command) != self.tool_id {
            return Err(Fault::from("wfc.grid3d.retained.route"));
        }
        let emit = grid3d_command_emit(
            input.command,
            &ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone()),
            &ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) },
            input.context.and_then(|context| context.view_state.as_deref()),
        )?;
        self.completed = true;
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: match input.command { Grid3dEditorCommand::CommitFill { payload_json } => vec![SetSolve { payload_json: payload_json.clone() }.into()], _ => Vec::new() }, window_transient: Vec::new() } })
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

/// 🏭️ The app-owned retained command job factory — `factory_type:` in the proof block binds this exact
/// Rust type to `EditorApp<Grid3dEditor>`, which is what turns a bare (and therefore dispatch-dead)
/// bounded proof into an exact-owner proof.
pub struct Grid3dRetainedCommandJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl Grid3dRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: GRID3D_RETAINED_TOOL_IDS.iter().map(|tool_id| semio_framework::ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Grid3dRetainedCommandJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<Grid3dEditor>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<Grid3dEditor>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GRID3D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::bounded_first_step(GRID3D_RETAINED_RAW_BYTES, GRID3D_RETAINED_WORK_ITEMS, 1, GRID3D_RETAINED_OUTPUT_BYTES, 7_500)
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GRID3D_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for Grid3dRetainedCommandJobFactory {
    type Owner = semio_plugin::EditorApp<Grid3dEditor>;
    const TOOL_IDS: &'static [&'static str] = GRID3D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = WFC_GRID3D_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = GRID3D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️Retained

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct Grid3dEditor;

impl ArtifactEditor for Grid3dEditor {
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 14]> = std::sync::LazyLock::new(|| {
            [
            ("wfc.grid3d.fill.invalid", LocalizedLabel::native("The fill result is invalid.", "Das Füllergebnis ist ungültig.")),
            ("wfc.grid3d.fill.stale", LocalizedLabel::native("This fill belongs to an older document revision.", "Dieses Füllergebnis gehört zu einem älteren Dokumentstand.")),
            ("wfc.grid3d.window.required", LocalizedLabel::native("This action needs an open grid window.", "Diese Aktion braucht ein geöffnetes Rasterfenster.")),
            ("wfc.grid3d.window.kind-required", LocalizedLabel::native("This action is not available in this window.", "Diese Aktion ist in diesem Fenster nicht verfügbar.")),
            ("wfc.grid3d.tile.none-armed", LocalizedLabel::native("Arm a tile before pinning a cell.", "Vor dem Fixieren einer Zelle eine Kachel wählen.")),
            ("wfc.grid3d.tile.colour-needs-inline-mesh", LocalizedLabel::native("This tile uses a composed mesh child whose colours come from that child; change its shape first to recolour it.", "Diese Kachel nutzt ein eingebundenes Netz-Kind, dessen Farben vom Kind stammen; zum Umfärben zuerst die Form ändern.")),
            ("wfc.grid3d.tile.unknown-shape", LocalizedLabel::native("This tile shape is not known; use box, wedge or pyramid.", "Diese Kachelform ist unbekannt; erlaubt sind Quader, Keil und Pyramide.")),
            ("wfc.grid3d.example.unknown", LocalizedLabel::native("This example does not exist.", "Dieses Beispiel existiert nicht.")),
            ("wfc.grid3d.rule.unknown", LocalizedLabel::native("This rule does not exist.", "Diese Regel existiert nicht.")),
            ("wfc.grid3d.action.missing-argument", LocalizedLabel::native("This action needs the argument {arg}.", "Diese Aktion braucht das Argument {arg}.")),
            ("wfc.grid3d.solver.missing-argument", LocalizedLabel::native("The solver settings are incomplete; choose a cell choice, a restart schedule and the number of attempts.", "Die Solver-Einstellungen sind unvollständig; bitte Zellwahl, Neustart und Anzahl der Versuche angeben.")),
            ("wfc.grid3d.solver.invalid-argument", LocalizedLabel::native("A solver setting is not a valid value; budgets, bases and attempts need whole numbers of at least zero.", "Eine Solver-Einstellung hat keinen gültigen Wert; Budgets, Basen und Versuche brauchen ganze Zahlen ab null.")),
            ("wfc.grid3d.solver.unknown-heuristic", LocalizedLabel::native("This cell choice is not known; use weighted entropy, fewest options first or scanline.", "Diese Zellwahl ist unbekannt; erlaubt sind gewichtete Entropie, wenigste Optionen zuerst und zeilenweise.")),
            ("wfc.grid3d.solver.unknown-restart", LocalizedLabel::native("This restart schedule is not known; use never, fixed, geometric or Luby.", "Dieser Neustartplan ist unbekannt; erlaubt sind nie, fest, geometrisch und Luby.")),
            ]
        });
        &*NOTICES
    }

    type Snapshot = Grid3dSnapshot;
    type Mutation = Grid3dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = Grid3dTransient;
    type TransientMutation = Grid3dTransientMutation;
    type Command = Grid3dEditorCommand;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    const DIALECT: Dialect = WFC_GRID3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC_GRID3D_DOCUMENT_SCHEMA;

    /// 👥️🫧️ The close ladder retires the presence and transient ROOTS through installed factories and
    /// refuses to teardown without them; this editor carries no presence at all, so the `No*` factories
    /// are its exact terminal.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    /// 🗃️ The bounded retirement catalog every store lane is released THROUGH: a store built without
    /// owners answers `artifact store has no owner-supplied bounded disposer` the moment the close
    /// ladder reaches it, so the owners and the disposer below are one declaration in two halves.



    /// ♻️ The instance close ladder walks one owned store lane per stage and faults the whole close
    /// with `interactive-job.close-owned-disposer-missing` the moment a lane answers `None`, so an
    /// editor must declare how EVERY store it types is released, not only the ones it edits.
    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> { Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>()) }

    fn reference_birth()->Option<fn()->Result<Grid3dSnapshot,Fault>>{Some(||{
        Ok(crate::examples::blocks::snapshot())
    })}

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        crate::editor::grid3d::window::register_config(registry)
    }

    /// 🏷️ The manifest action id this command was declared under. The trait default answers one
    /// opaque `"typed-command"` for every variant, which makes a history row unaddressable and breaks
    /// the declared-action/command round trip.
    fn command_id(command: &Self::Command) -> &'static str {
        match command {
            Grid3dEditorCommand::CommitFill {..}=>"commit-fill",
            Grid3dEditorCommand::ChangeSeed { .. } => "changeSeed",
            Grid3dEditorCommand::ResizeGrid { .. } => "resizeGrid",
            Grid3dEditorCommand::ChangeCellSizes { .. } => "changeCellSizes",
            Grid3dEditorCommand::ChangePeriodicity { .. } => "changePeriodicity",
            Grid3dEditorCommand::ChangeSolver { .. } => "changeSolver",
            Grid3dEditorCommand::CreateTile { .. } => "createTile",
            Grid3dEditorCommand::DeleteTile { .. } => "deleteTile",
            Grid3dEditorCommand::ChangeTileWeight { .. } => "changeTileWeight",
            Grid3dEditorCommand::ChangeTileColor { .. } => "changeTileColor",
            Grid3dEditorCommand::ChangeTileLabel { .. } => "changeTileLabel",
            Grid3dEditorCommand::RenameTile { .. } => "renameTile",
            Grid3dEditorCommand::ChangeTileShape { .. } => "changeTileShape",
            Grid3dEditorCommand::ChangeRule { .. } => "changeRule",
            Grid3dEditorCommand::CreateRule { .. } => "createRule",
            Grid3dEditorCommand::DeleteRule { .. } => "deleteRule",
            Grid3dEditorCommand::PinCell { .. } => "pinCell",
            Grid3dEditorCommand::UnpinCell { .. } => "unpinCell",
            Grid3dEditorCommand::MaskCell { .. } => "maskCell",
            Grid3dEditorCommand::UnmaskCell { .. } => "unmaskCell",
            Grid3dEditorCommand::PickCell { .. } => "pickCell",
            Grid3dEditorCommand::WorldSelect { .. } => grid::ACTION_WORLD_SELECT,
            Grid3dEditorCommand::SetHover { .. } => grid::ACTION_SET_HOVER,
            Grid3dEditorCommand::WorldPick { .. } => grid::ACTION_WORLD_PICK,
            Grid3dEditorCommand::SetActiveTile { .. } => "setActiveTile",
            Grid3dEditorCommand::SetCamera { .. } => "setCamera",
            Grid3dEditorCommand::SetActiveExample { .. } => grid::ACTION_SET_ACTIVE_EXAMPLE,
            Grid3dEditorCommand::Solve => "solve",
        }
    }

    /// 🕹️ The `artifact` domain's addressable ids — the very row ids the artifact panel renders.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(artifact_panel::interaction_topology(doc.snapshot))
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        command_from_action(action, args)
    }

    /// 📬️ The document lane's one-item retained preparation. Without one, EVERY route declaring
    /// `ArtifactToolPublicationLane::Artifact` is registered with an unsupported publication contract
    /// and stays dispatch-dead — the live playground answers "typed command 'worldSelect' declares the
    /// unsupported artifact publication lane" on the first pick.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, semio_plugin::EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        fill_tool::build_run_job(request)
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Grid3dRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::app::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GRID3D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = <Self as ArtifactEditor>::command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC grid 3D command does not match its exact registered tool").into());
        }
        if grid3d_retained_extent(&original.command, &original.snapshot).is_none() {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "wfc.grid3d.retained.extent").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, <Self as ArtifactEditor>::command_id, GRID3D_RETAINED_RAW_BYTES, GRID3D_RETAINED_WORK_ITEMS, false, |request| Grid3dCommandWork { tool_id, completed: false })
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<Grid3dEditor>,
        owner_file: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.wfc.grid3d@1/*#editor",
        artifact_schema: "s.wfc.grid3d",
        factory: "Grid3dRetainedCommandJobFactory",
        factory_type: Grid3dRetainedCommandJobFactory,
        contract: semio_framework::ToolExecutionContract::bounded_first_step(GRID3D_RETAINED_RAW_BYTES, 4_096, 1, GRID3D_RETAINED_OUTPUT_BYTES, 7_500),
        tools: [
            "changeSeed", "resizeGrid", "changeCellSizes", "changePeriodicity", "changeSolver",
            "createTile", "deleteTile", "changeTileWeight", "changeTileColor", "changeTileLabel", "renameTile", "changeTileShape",
            "createRule", "changeRule", "deleteRule",
            "pinCell", "unpinCell", "maskCell", "unmaskCell",
            "pickCell", "worldSelect", "setHover", "worldPick", "setActiveTile", "setCamera", "setActiveExample", "solve", "commit-fill"
        ]
    }

    /// ✏️ Every dispatch route — the direct one and the retained one — runs the very same reducer,
    /// so a verb cannot mean two things depending on how it arrived.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        grid3d_command_emit(command, doc, cfg, view_state)
    }

    fn render(body_key:&str,doc:&ArtifactView<'_,Self::Snapshot>,cfg:&ConfigView<'_,Self::Config>,view_state:&semio_plugin::ViewModel)->semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>{
        Self::render_bodies(body_key,doc,cfg,view_state,&Grid3dTransient::default())
    }

    fn render_with_request_context(
        _owner:&semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key:&str,
        doc:&ArtifactView<'_,Self::Snapshot>,
        cfg:&ConfigView<'_,Self::Config>,
        view_state:&semio_plugin::ViewModel,
        transient:&semio_plugin::TransientView<'_,Self::Transient>,
        _interaction:&semio_plugin::app::InteractionView<'_>,
        _cx:&mut semio_plugin::StepContext<'_>,
    )->semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree>{
        Self::render_bodies(body_key,doc,cfg,view_state,transient.snapshot).map(Some).map_err(Into::into)
    }

}
impl Grid3dEditor {
    fn render_bodies(body_key:&str,doc:&ArtifactView<'_,Grid3dSnapshot>,cfg:&ConfigView<'_,NoConfig>,view_state:&semio_plugin::ViewModel,transient:&Grid3dTransient)->semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>{
        let window_config=config_from_view(cfg);
        match body_key {
            artifact_panel::WFC_GRID3D_BODY_ARTIFACT=>artifact_panel::render(doc.snapshot,view_state).map(semio_plugin::built_to_component_tree),
            grid::BODY_KEY=>grid::render(doc.snapshot,&window_config,&[],None,grid3d_active_utility(Some(view_state)),view_state.locale).map(semio_plugin::built_to_component_tree),
            preview::BODY_KEY=>preview::render(doc.snapshot,&window_config,transient,doc.original_tool_run(),doc.render_operation_ref().map(|operation|&operation.canonical_base_revision),view_state.locale).map(semio_plugin::built_to_component_tree),
            _=>semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
/// 🏁️ The hidden `commit-fill` action that stores a completed fill in the editor's transient state.
fn commit_fill_action() -> semio_plugin::ActionDefinition {
    let mut action = semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog("commit-fill", semio_ui_locale::LocalizedLabel::native("Commit Fill", "Füllen übernehmen"), semio_plugin::ActionKind::Mutation) };
    action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    action
}

pub fn create_grid3d_editor() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(WFC_GRID3D_DIALECT).document(["semio", "wfc", "grid3d"]).artifact_kind(crate::artifact_kind()).icon_id("box").interaction(grid::interaction());
    for utility in grid::utilities() {
        builder = builder.utility(utility);
    }
    builder = grid::commands().into_iter().fold(builder, |builder, command| builder.command(command));
    builder
        .action_with(commit_fill_action())
        .panel_tab_def(artifact_panel::definition())
        .interaction(artifact_panel::interaction())
        .mode_def(edit::definition())
        .default_mode_id(edit::GRID3D_EDIT_MODE_ID)
        .window_kind_def(grid::definition())
        .window_kind_def(preview::definition())
        .window_kind_utilities(grid::WINDOW_KIND_ID, vec![grid::UTILITY_SELECT.into(), grid::UTILITY_PIN.into(), grid::UTILITY_MASK.into()])
        .tool(fill_tool::definition(preview::WINDOW_KIND_ID))
        .mode_tools(edit::GRID3D_EDIT_MODE_ID, vec![::semio_framework_async::poll::resolve_ready(ToolRef::new(fill_tool::TOOL_ID))])
        .default_layout(edit::layout())
        .action_destructive("deleteTile")
        .action_destructive("deleteRule")
        .action_destructive(grid::ACTION_SET_ACTIVE_EXAMPLE)
        .action_describe("changeSeed", semio_ui_locale::LocalizedLabel::native("Sets the random seed the 3D solve starts from; the same seed, tiles and rules always produce the same block arrangement.", "Legt den Zufallsstartwert des 3D-Lösers fest; derselbe Startwert mit denselben Kacheln und Regeln ergibt immer dieselbe Blockanordnung."))
        .action_describe("resizeGrid", semio_ui_locale::LocalizedLabel::native("Sets the 3D grid to the given width, height and depth in cells; refused when a pinned or masked cell would fall outside the new extent.", "Setzt das 3D-Raster auf die angegebene Breite, Höhe und Tiefe in Zellen; wird abgelehnt, wenn eine angeheftete oder ausgeblendete Zelle außerhalb läge."))
        .action_describe("changeCellSizes", semio_ui_locale::LocalizedLabel::native("Rewrites the per-cell sizes along one axis, which makes the 3D grid non-uniform; the list must have one size per cell of that axis.", "Schreibt die Zellgrößen entlang einer Achse neu und macht das 3D-Raster damit ungleichmäßig; die Liste braucht genau eine Größe pro Zelle dieser Achse."))
        .action_describe("changePeriodicity", semio_ui_locale::LocalizedLabel::native("Sets whether the 3D grid wraps around along x, y and z, so blocks on one face must fit the blocks on the opposite face.", "Legt fest, ob das 3D-Raster entlang x, y und z umläuft, sodass Blöcke an einer Seite zu denen an der gegenüberliegenden Seite passen müssen."))
        .action_describe("changeSolver", semio_ui_locale::LocalizedLabel::native("Sets how the 3D solve searches: which cell it decides next, how many backtracks it may spend, when it restarts and how many attempts it makes.", "Legt fest, wie der 3D-Löser sucht: welche Zelle er als Nächstes entscheidet, wie viele Rückschritte er machen darf, wann er neu startet und wie viele Versuche er unternimmt."))
        .action_describe("createTile", semio_ui_locale::LocalizedLabel::native("Adds a new block tile with the given id, label, weight and RGBA colour to the tile set the 3D solve may place.", "Fügt dem Kachelsatz des 3D-Lösers eine neue Blockkachel mit der angegebenen Id, Bezeichnung, Gewichtung und RGBA-Farbe hinzu."))
        .action_describe("deleteTile", semio_ui_locale::LocalizedLabel::native("Removes a block tile together with every adjacency rule and every cell pin that names it.", "Entfernt eine Blockkachel samt aller Nachbarschaftsregeln und Zellanheftungen, die sie nennen."))
        .action_describe("changeTileWeight", semio_ui_locale::LocalizedLabel::native("Sets how strongly the 3D solve favours one tile when several fit a cell; a higher weight makes it more frequent.", "Legt fest, wie stark der 3D-Löser eine Kachel bevorzugt, wenn mehrere in eine Zelle passen; ein höheres Gewicht macht sie häufiger."))
        .action_describe("changeTileColor", semio_ui_locale::LocalizedLabel::native("Recolours one block tile to the given RGBA value, keeping its mesh if it has one; its id, weight and rules stay unchanged.", "Färbt eine Blockkachel auf den angegebenen RGBA-Wert um und behält ein vorhandenes Netz bei; Id, Gewicht und Regeln bleiben unverändert."))
        .action_describe("changeTileLabel", semio_ui_locale::LocalizedLabel::native("Sets or clears the display label of one block tile; its id, weight, colour and rules stay unchanged.", "Setzt oder entfernt die Anzeigebezeichnung einer Blockkachel; ID, Gewicht, Farbe und Regeln bleiben unverändert."))
        .action_describe("renameTile", semio_ui_locale::LocalizedLabel::native("Gives a block tile a new id and updates every adjacency rule and cell pin that names it; refused when the new id is taken.", "Gibt einer Blockkachel eine neue ID und aktualisiert alle Nachbarschaftsregeln und Zellanheftungen, die sie nennen; abgelehnt, wenn die neue ID vergeben ist."))
        .action_describe("changeTileShape", semio_ui_locale::LocalizedLabel::native("Replaces a tile's geometry with one primitive shape (box, wedge or pyramid), keeping its colour; this also replaces a composed mesh child.", "Ersetzt die Geometrie einer Kachel durch eine Grundform (Quader, Keil oder Pyramide) und behält ihre Farbe; ersetzt auch ein eingebundenes Netz-Kind."))
        .action_describe("changeRule", semio_ui_locale::LocalizedLabel::native("Edits one existing adjacency rule in place: its direction, whether it allows or forbids the pair, and optionally its two tiles.", "Bearbeitet eine bestehende Nachbarschaftsregel an Ort und Stelle: Richtung, ob sie das Paar erlaubt oder verbietet, und optional ihre beiden Kacheln."))
        .action_describe("createRule", semio_ui_locale::LocalizedLabel::native("Allows or forbids tile B on one of the six faces of tile A; pairs no rule mentions are forbidden, so the rules are a closed allow-list.", "Erlaubt oder verbietet Kachel B an einer der sechs Seiten von Kachel A; Paare ohne Regel sind verboten, die Regeln bilden also eine geschlossene Positivliste."))
        .action_describe("deleteRule", semio_ui_locale::LocalizedLabel::native("Removes one adjacency rule by id; since unmentioned pairs are forbidden, deleting an allowing rule narrows what the solve may place.", "Entfernt eine Nachbarschaftsregel anhand ihrer Id; da nicht genannte Paare verboten sind, schränkt das Löschen einer erlaubenden Regel den Löser ein."))
        .action_describe("pinCell", semio_ui_locale::LocalizedLabel::native("Fixes the cell at x, y, z to the given tile before solving; refused on a masked cell, and a pin already there is replaced.", "Legt die Zelle an x, y, z vor dem Lösen auf die angegebene Kachel fest; bei einer ausgeblendeten Zelle abgelehnt, eine vorhandene Anheftung wird ersetzt."))
        .action_describe("unpinCell", semio_ui_locale::LocalizedLabel::native("Releases the pin on the cell at x, y, z so the 3D solve may place any tile there again.", "Löst die Anheftung der Zelle an x, y, z, sodass der 3D-Löser dort wieder jede Kachel setzen darf."))
        .action_describe("maskCell", semio_ui_locale::LocalizedLabel::native("Carves the cell at x, y, z out of the grid so the 3D solve leaves it empty, which shapes non-box volumes; refused on a pinned cell.", "Nimmt die Zelle an x, y, z aus dem Raster, sodass der 3D-Löser sie leer lässt, womit sich Nicht-Quader-Formen bilden; bei einer angehefteten Zelle abgelehnt."))
        .action_describe("unmaskCell", semio_ui_locale::LocalizedLabel::native("Puts the carved-out cell at x, y, z back into the grid so the 3D solve fills it again.", "Nimmt die herausgenommene Zelle an x, y, z wieder ins Raster auf, sodass der 3D-Löser sie wieder füllt."))
        .action_describe("setActiveTile", semio_ui_locale::LocalizedLabel::native("Arms the tile the grid window's Pin utility places; only this window's state changes, not the document.", "Wählt die Kachel, die das Hilfsmittel Anheften im Rasterfenster setzt; nur der Zustand dieses Fensters ändert sich, nicht das Dokument."))
        .action_describe("pickCell", semio_ui_locale::LocalizedLabel::native("Applies the grid window's armed utility to one cell given as x:y:z: Pin fixes the armed tile there, Mask carves the cell out, Select changes nothing.", "Wendet das gewählte Hilfsmittel des Rasterfensters auf eine als x:y:z angegebene Zelle an: Anheften setzt die gewählte Kachel, Ausblenden nimmt die Zelle heraus, Auswählen ändert nichts."))
        .action_describe("setActiveExample", semio_ui_locale::LocalizedLabel::native("Replaces the whole document (grid, cell sizes, tiles, rules, pins, masks, seed and solver settings) with one of the plugin's bundled 3D grid examples, by example id.", "Ersetzt das gesamte Dokument (Raster, Zellgrößen, Kacheln, Regeln, Anheftungen, Ausblendungen, Startwert und Solver-Einstellungen) durch eines der mitgelieferten 3D-Raster-Beispiele, anhand der Beispiel-Id."))
        .action_describe("solve", semio_ui_locale::LocalizedLabel::native("Starts the fill tool run that fills the 3D grid from its tiles, rules, pins and masks; the result is a preview in the grid window and does not change the document.", "Startet den Füll-Werkzeuglauf, der das 3D-Raster aus Kacheln, Regeln, Anheftungen und Ausblendungen füllt; das Ergebnis ist eine Vorschau im Rasterfenster und ändert das Dokument nicht."))
        .action_audience("worldSelect", semio_plugin::CapabilityAudience::Input)
        .action_audience("setCamera", semio_plugin::CapabilityAudience::Chrome)
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems
pub mod artifact_items {
pub use crate::schema::snapshot::WFC_GRID3D_DOCUMENT_SCHEMA;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

//#region 🔖️Dialect
/// 🪪️ The canonical surface-id coordinate for this artifact's ONE subset (`✳️any`) —
/// `s.wfc.grid3d@1/*`. Lives at the ARTIFACT root (not under `✏️editor`/`👁️viewer`) so a viewer file
/// reads it without importing through the sibling editor module (`policyViewerPurityBreaches`).
/// NOT [`artifact_kind`]'s OS-level `"3d.wfcgrid3d"` kind id, which is a different namespace.
pub const WFC_GRID3D_DIALECT: Dialect = Dialect { artifact_kind: WFC_GRID3D_DOCUMENT_SCHEMA, standard: StandardId("1"), subset: SubsetId::ANY };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems

//#region 🧩️ArtifactItems2
pub mod artifact_items_2 {
pub use crate::schema::snapshot::WFC_GRID3D_DOCUMENT_SCHEMA;
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec` — a 3D document: its tiles are meshes and its preview is a
/// real instanced `World3d` scene, so `dimension`/`media_class`/`media_form` follow the
/// `puzzle.3d`/`remodeling` mesh precedent rather than assembly's headless `data` one.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "3d.wfcgrid3d".into(),
        label: semio_ui_locale::LocalizedLabel::native("3D Grid", "3D-Gitter"),
        source_format: WFC_GRID3D_DOCUMENT_SCHEMA.into(),
        component_kind: "wfcgrid3d".into(),
        dimension: "3d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
        schema: WFC_GRID3D_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec!["stdio.txt".into()],
        import_stdio_kinds: vec!["stdio.txt".into()],
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems2

#[cfg(test)]
#[path="🧪️tests/🔬️render-source/🦀️.rs"]
mod render_source_laws;

