//! ✏️ `s.wfc.grid3d` editor — two `World3d` windows over one document: the GRID (the persisted
//! problem, one box instance per cell) and the PREVIEW (the inferred assignment). Every document
//! verb maps 1:1 onto a real `Grid3dMutation` builder from the schema tree — no synthetic
//! "set field" indirection, since this domain's own mutations are already exactly that granular.
//!
//! 🎯️ The by-hand verbs act on the cells they name, or else on the `cell` selection, restricted to the
//! layers the addressed window shows; one verb is one tool transaction and therefore one undo step.
//! `pick-cell` is the one verb whose meaning depends on the window's armed utility.

use crate::editor::grid3d::commands::cell_selection::{self, Cell, BATCH_CELL_LIMIT};
use crate::editor::grid3d::modes::edit;
use crate::editor::grid3d::panels::artifact as artifact_panel;
use crate::editor::grid3d::panels::inspection as inspection_panel;
use crate::editor::grid3d::modes::edit::tools::fill as fill_tool;
use crate::editor::grid3d::modes::edit::windows::{grid, preview};
use crate::editor::grid3d::window::{addressed_config, config_from_view, Grid3dWindowConfigMutation, Grid3dWindowConfig, Grid3dWindowConfigSetActiveTile, Grid3dWindowConfigSetCamera, Grid3dWindowConfigSetLayers};
use crate::standards::v1::subsets::any::schema::mutations::replace_content::{replace_content, Grid3dContent};
use crate::mutations::{change_cell_sizes, change_periodicity, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weight, rename_tile, create_rule, create_tile, delete_rule, delete_tile, resize_grid};
use crate::schema::scene_internals::volume::{cell_index, CellState};
use crate::schema::snapshot::{cell_key, tile_index, Grid3dAxis, Grid3dColor, Grid3dDirection, Grid3dHeuristic, Grid3dMesh, Grid3dRestart, Grid3dRestartKind, Grid3dRule, Grid3dSolver, Grid3dTile, Grid3dTileMedia};
use crate::{Grid3dMutation, Grid3dSnapshot, WFC_GRID3D_DIALECT, WFC_GRID3D_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::InteractionWrite;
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

#[path = "🎮️commands/📤️media/🦀️.rs"]
pub mod media;

//#region 🔖️Command
/// ✏️ The editor's typed command channel — one variant per document verb, plus the ones the surface owns:
/// picking, the armed tile, the camera, the shown layers and the selection helpers.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Grid3dEditorCommand {
    #[dsl(key = "change-seed")]
    ChangeSeed { seed: u64 },
    #[dsl(key = "resize-grid")]
    ResizeGrid { width: u32, height: u32, depth: u32 },
    #[dsl(key = "change-cell-sizes")]
    ChangeCellSizes { axis: Grid3dAxis, sizes: Vec<f64> },
    #[dsl(key = "change-periodicity")]
    ChangePeriodicity { periodic_x: bool, periodic_y: bool, periodic_z: bool },
    #[dsl(key = "change-solver")]
    ChangeSolver { heuristic: String, max_backtracks: Option<u64>, restart: String, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32 },
    #[dsl(key = "create-tile")]
    CreateTile { id: String, label: Option<String>, weight: f64, r: u32, g: u32, b: u32, a: u32 },
    #[dsl(key = "delete-tile")]
    DeleteTile { id: String },
    #[dsl(key = "change-tile-weight")]
    ChangeTileWeight { tile_id: String, weight: f64 },
    #[dsl(key = "change-tile-color")]
    ChangeTileColor { tile_id: String, r: u32, g: u32, b: u32, a: u32 },
    #[dsl(key = "change-tile-label")]
    ChangeTileLabel { tile_id: String, label: Option<String> },
    #[dsl(key = "rename-tile")]
    RenameTile { tile_id: String, new_id: String },
    #[dsl(key = "change-tile-shape")]
    ChangeTileShape { tile_id: String, shape: String },
    #[dsl(key = "change-rule")]
    ChangeRule { id: String, tile_a_id: Option<String>, tile_b_id: Option<String>, direction: Grid3dDirection, allowed: bool },
    #[dsl(key = "create-rule")]
    CreateRule { id: String, tile_a_id: String, tile_b_id: String, direction: Grid3dDirection, allowed: bool },
    #[dsl(key = "delete-rule")]
    DeleteRule { id: String },
    #[dsl(key = "pin-cells")]
    PinCells { cells: Vec<String>, tile_id: Option<String> },
    #[dsl(key = "restrict-cells")]
    RestrictCells { cells: Vec<String>, tile_ids: Vec<String> },
    #[dsl(key = "release-cells")]
    ReleaseCells { cells: Vec<String> },
    #[dsl(key = "mask-cells")]
    MaskCells { cells: Vec<String> },
    #[dsl(key = "unmask-cells")]
    UnmaskCells { cells: Vec<String> },
    #[dsl(key = "keep-preview")]
    KeepPreview { cells: Vec<String> },
    #[dsl(key = "collapse-selected")]
    CollapseSelected { cells: Vec<String> },
    #[dsl(key = "pick-cell")]
    PickCell { cell_id: String },
    #[dsl(key = "set-active-tile")]
    SetActiveTile { tile_id: String },
    #[dsl(key = "setCamera")]
    SetCamera { x: f64, y: f64, z: f64, target_x: f64, target_y: f64, target_z: f64, zoom: f64 },
    #[dsl(key = "set-layer")]
    SetLayer { axis: Grid3dAxis, layer: u32 },
    #[dsl(key = "next-layer")]
    NextLayer { axis: Grid3dAxis },
    #[dsl(key = "previous-layer")]
    PreviousLayer { axis: Grid3dAxis },
    #[dsl(key = "toggle-layer-ghost")]
    ToggleLayerGhost,
    #[dsl(key = "select-layer")]
    SelectLayer { axis: Grid3dAxis },
    #[dsl(key = "select-column")]
    SelectColumn { axis: Grid3dAxis },
    #[dsl(key = "select-neighbours")]
    SelectNeighbours,
    #[dsl(key = "select-step")]
    SelectStep { direction: u32, extend: bool },
    #[dsl(key = "select-all-cells")]
    SelectAllCells,
    #[dsl(key = "pin-candidate")]
    PinCandidate { slot: u32 },
    #[dsl(key = "setActiveExample")]
    SetActiveExample { example_id: String },
    /// 🏁 Starts the interactive fill tool run; the finished payload lands in the instance-local transient.
    #[dsl(key = "solve")]
    Solve,
    #[dsl(key="commit-fill")]
    CommitFill { payload_json:String },
    /// 📤️ Downloads the shown solve or the problem itself in one of the exchange formats.
    #[dsl(key = "exportMedia")]
    ExportMedia { format: String },
    /// 📂️ Asks the shell for a problem file.
    #[dsl(key = "loadMediaRequest")]
    LoadMediaRequest {},
    /// 📥️ Replaces the document with the opened file's problem.
    #[dsl(key = "importMediaFile")]
    ImportMediaFile { name: String, payload: String },
    /// 🖱️ The host's own instance-pick verb, dispatched when the scene declares no `domainId` — the
    /// lane a WRITING utility runs on. It is `pick-cell`'s twin rather than an alias, because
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

/// 🗿️ A unit-box tile in one colour — what `create-tile` and `change-tile-color` author, since the
/// editor has no mesh-authoring affordance of its own (a real mesh arrives through
/// `change-tile-media` with a `MeshChild` handle).
fn box_media(color: Grid3dColor) -> Grid3dTileMedia {
    Grid3dTileMedia::Mesh { mesh: Grid3dMesh { positions: Vec::new(), indices: Vec::new(), color: Some(color) } }
}

/// 🔷️ The primitive shapes a tile can take, by the id the `change-tile-shape` verb accepts.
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

/// 🚷️ The refusal of a pin that restrictions rule out, naming how many cells do.
fn excluded_fault(cells: usize) -> Fault {
    coded_fault("wfc.grid3d.pin.excluded", format!("{cells} cells do not allow this tile.")).with_param("cells", &cells.to_string())
}

/// 🙈️ Refuses to pin or restrict when any target is masked.
fn unmasked_only(document: &Grid3dSnapshot, cells: &[Cell]) -> Result<(), Fault> {
    let masked = cells.iter().filter(|&&(x, y, z)| crate::schema::snapshot::masked_index(document, x, y, z).is_some()).count();
    if masked > 0 {
        return Err(coded_fault("wfc.grid3d.cell.masked", format!("{masked} cells are masked.")).with_param("cells", &masked.to_string()));
    }
    Ok(())
}

/// 🔒️ The refusal of an edit that would drop the pin or restriction of some cells.
fn held_fault(code: &'static str, cells: usize) -> Fault {
    coded_fault(code, format!("{cells} cells hold a pin or restriction this edit would drop.")).with_param("cells", &cells.to_string())
}

/// 🎛️ The solver settings one `change-solver` form states: tokens are parsed, parameters the chosen restart kind does not take are dropped, and a missing base or factor falls back to `1` and `2.0`. Admissibility (`maxAttempts >= 1`, …) stays the mutation's own refusal.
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

//#endregion 🔖️Helpers

//#region 🔖️ActionBridge
/// 🧮️ Reads the `change-solver` argument bag. `heuristic`, `restart` and `maxAttempts` are required; an absent, null or blank optional number stays unset, and a stated number that is not a finite one (whole and non-negative for counts) is refused.
fn solver_command_from_args(args: Option<&semio_framework_value::DslValue>) -> Result<Grid3dEditorCommand, Fault> {
    let given = |key: &str| args.and_then(|value| value.get(key)).filter(|value| !value.is_null() && value.as_str() != Some(""));
    let missing = |key: &str| coded_fault("wfc.grid3d.solver.missing-argument", format!("change-solver needs \"{key}\"."));
    let invalid = |key: &str| coded_fault("wfc.grid3d.solver.invalid-argument", format!("change-solver cannot read \"{key}\"."));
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
/// 🖱️ Both pick lanes land on the same verb: `pick-cell` carries the cell key directly, while the
/// host's plugin-private `worldSelect` wraps it in a one-entry `ids` array.
pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Grid3dEditorCommand, Fault> {
    let edited = args.and_then(|value| value.get("field")).and_then(semio_framework_value::DslValue::as_str);
    let field = |key: &str| args.and_then(|found| found.get(if edited == Some(key) && found.get("value").is_some() { "value" } else { key }));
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
    let names = |key: &str| {
        field(key).map_or_else(Vec::new, |value| match value.as_array() {
            Some(values) => values.iter().filter_map(semio_framework_value::DslValue::as_str).map(str::to_string).collect::<Vec<_>>(),
            None => value.as_str().map_or_else(Vec::new, |list| list.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_string).collect()),
        })
    };
    let cells = || names("cells");
    let axis = || match text("axis") {
        None => Ok(Grid3dAxis::Z),
        Some(token) => [Grid3dAxis::X, Grid3dAxis::Y, Grid3dAxis::Z].into_iter().find(|axis| axis.label().eq_ignore_ascii_case(&token)).ok_or_else(|| missing("axis")),
    };
    match action {
        "change-seed" => Ok(Grid3dEditorCommand::ChangeSeed { seed: float("seed").filter(|seed| *seed >= 0.0).map(|seed| seed as u64).ok_or_else(|| missing("seed"))? }),
        "resize-grid" => Ok(Grid3dEditorCommand::ResizeGrid { width: count("width").ok_or_else(|| missing("width"))?, height: count("height").ok_or_else(|| missing("height"))?, depth: count("depth").ok_or_else(|| missing("depth"))? }),
        "change-cell-sizes" => {
            if text("axis").is_none() {
                return Err(missing("axis"));
            }
            Ok(Grid3dEditorCommand::ChangeCellSizes { axis: axis()?, sizes: floats("sizes").ok_or_else(|| missing("sizes"))? })
        }
        "change-periodicity" => Ok(Grid3dEditorCommand::ChangePeriodicity { periodic_x: flag("periodicX").unwrap_or_default(), periodic_y: flag("periodicY").unwrap_or_default(), periodic_z: flag("periodicZ").unwrap_or_default() }),
        "change-solver" => solver_command_from_args(args),
        "create-tile" => {
            let color = color("");
            Ok(Grid3dEditorCommand::CreateTile { id: text("id").ok_or_else(|| missing("id"))?, label: text("label"), weight: float("weight").unwrap_or(1.0), r: color.r, g: color.g, b: color.b, a: color.a })
        }
        "delete-tile" => Ok(Grid3dEditorCommand::DeleteTile { id: text("id").ok_or_else(|| missing("id"))? }),
        "change-tile-weight" => Ok(Grid3dEditorCommand::ChangeTileWeight { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, weight: float("weight").ok_or_else(|| missing("weight"))? }),
        "change-tile-color" => {
            let color = color("");
            Ok(Grid3dEditorCommand::ChangeTileColor { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, r: color.r, g: color.g, b: color.b, a: color.a })
        }
        "change-tile-label" => Ok(Grid3dEditorCommand::ChangeTileLabel { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, label: text("label").filter(|label| !label.trim().is_empty()) }),
        "rename-tile" => Ok(Grid3dEditorCommand::RenameTile { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, new_id: text("newId").ok_or_else(|| missing("newId"))? }),
        "change-tile-shape" => Ok(Grid3dEditorCommand::ChangeTileShape { tile_id: text("tileId").or_else(|| text("id")).ok_or_else(|| missing("tileId"))?, shape: text("shape").ok_or_else(|| missing("shape"))? }),
        "change-rule" => Ok(Grid3dEditorCommand::ChangeRule {
            id: text("id").ok_or_else(|| missing("id"))?,
            tile_a_id: text("tileAId").filter(|tile| !tile.is_empty()),
            tile_b_id: text("tileBId").filter(|tile| !tile.is_empty()),
            direction: text("direction").and_then(|token| Grid3dDirection::ALL.into_iter().find(|direction| direction.label().eq_ignore_ascii_case(&token))).ok_or_else(|| missing("direction"))?,
            allowed: flag("allowed").unwrap_or(true),
        }),
        "create-rule" => Ok(Grid3dEditorCommand::CreateRule {
            id: text("id").ok_or_else(|| missing("id"))?,
            tile_a_id: text("tileAId").ok_or_else(|| missing("tileAId"))?,
            tile_b_id: text("tileBId").ok_or_else(|| missing("tileBId"))?,
            direction: text("direction").and_then(|token| Grid3dDirection::ALL.into_iter().find(|direction| direction.label().eq_ignore_ascii_case(&token))).ok_or_else(|| missing("direction"))?,
            allowed: flag("allowed").unwrap_or(true),
        }),
        "delete-rule" => Ok(Grid3dEditorCommand::DeleteRule { id: text("id").ok_or_else(|| missing("id"))? }),
        "pin-cells" => Ok(Grid3dEditorCommand::PinCells { cells: cells(), tile_id: text("tileId").filter(|tile| !tile.is_empty()) }),
        "restrict-cells" => {
            let tile_ids = names("tileIds");
            let tile_ids = if tile_ids.is_empty() { text("tileId").into_iter().collect() } else { tile_ids };
            if tile_ids.is_empty() {
                return Err(missing("tileIds"));
            }
            Ok(Grid3dEditorCommand::RestrictCells { cells: cells(), tile_ids })
        }
        "release-cells" => Ok(Grid3dEditorCommand::ReleaseCells { cells: cells() }),
        "mask-cells" => Ok(Grid3dEditorCommand::MaskCells { cells: cells() }),
        "unmask-cells" => Ok(Grid3dEditorCommand::UnmaskCells { cells: cells() }),
        "keep-preview" => Ok(Grid3dEditorCommand::KeepPreview { cells: cells() }),
        "collapse-selected" => Ok(Grid3dEditorCommand::CollapseSelected { cells: cells() }),
        "set-layer" => Ok(Grid3dEditorCommand::SetLayer { axis: axis()?, layer: count("layer").ok_or_else(|| missing("layer"))? }),
        "next-layer" => Ok(Grid3dEditorCommand::NextLayer { axis: axis()? }),
        "previous-layer" => Ok(Grid3dEditorCommand::PreviousLayer { axis: axis()? }),
        "toggle-layer-ghost" => Ok(Grid3dEditorCommand::ToggleLayerGhost),
        "select-layer" => Ok(Grid3dEditorCommand::SelectLayer { axis: axis()? }),
        "select-column" => Ok(Grid3dEditorCommand::SelectColumn { axis: axis()? }),
        "select-neighbours" => Ok(Grid3dEditorCommand::SelectNeighbours),
        "select-all-cells" => Ok(Grid3dEditorCommand::SelectAllCells),
        step if STEP_IDS.iter().any(|(id, ..)| *id == step) => Ok(STEP_IDS.iter().find(|(id, ..)| *id == step).map_or(Grid3dEditorCommand::SelectAllCells, |&(_, direction, extend)| Grid3dEditorCommand::SelectStep { direction, extend })),
        pin if CANDIDATE_IDS.contains(&pin) => Ok(Grid3dEditorCommand::PinCandidate { slot: CANDIDATE_IDS.iter().position(|id| *id == pin).map_or(1, |index| index as u32 + 1) }),
        "set-active-tile" => Ok(Grid3dEditorCommand::SetActiveTile { tile_id: text("tileId").or_else(|| text("id")).unwrap_or_default() }),
        "setCamera" => {
            let pose = field("camera");
            let point = |key: &str| pose.and_then(|pose| pose.get(key)).and_then(semio_framework_value::DslValue::as_array).and_then(|values| values.iter().map(semio_framework_value::DslValue::as_f64).collect::<Option<Vec<_>>>()).and_then(|values| <[f64; 3]>::try_from(values).ok()).filter(|point| point.iter().all(|number| number.is_finite()));
            let [x, y, z] = point("position").ok_or_else(|| missing("camera.position"))?;
            let [target_x, target_y, target_z] = point("target").ok_or_else(|| missing("camera.target"))?;
            let zoom = pose.and_then(|pose| pose.get("zoom")).and_then(semio_framework_value::DslValue::as_f64).filter(|zoom| zoom.is_finite() && *zoom > 0.0).unwrap_or(1.0);
            Ok(Grid3dEditorCommand::SetCamera { x, y, z, target_x, target_y, target_z, zoom })
        }
        "pick-cell" => Ok(Grid3dEditorCommand::PickCell { cell_id: text("cellId").or_else(|| text("id")).unwrap_or_default() }),
        grid::ACTION_SET_HOVER => Ok(Grid3dEditorCommand::SetHover { object_id: text("objectId").or_else(|| text("id")) }),
        grid::ACTION_WORLD_PICK => Ok(Grid3dEditorCommand::WorldPick { object_id: text("objectId") }),
        grid::ACTION_WORLD_SELECT => Ok(Grid3dEditorCommand::WorldSelect {
            cell_id: field("ids").and_then(semio_framework_value::DslValue::as_array).and_then(|ids| ids.first()).and_then(semio_framework_value::DslValue::as_str).map(str::to_string).or_else(|| text("id")).unwrap_or_default(),
        }),
        grid::ACTION_SET_ACTIVE_EXAMPLE => Ok(Grid3dEditorCommand::SetActiveExample {
            example_id: text("exampleId").or_else(|| text("id")).or_else(|| text("value")).unwrap_or_else(|| crate::examples::blocks::ID.to_string()),
        }),
        "solve" => Ok(Grid3dEditorCommand::Solve),
        "exportMedia" => Ok(Grid3dEditorCommand::ExportMedia { format: text("format").ok_or_else(|| missing("format"))? }),
        "loadMediaRequest" => Ok(Grid3dEditorCommand::LoadMediaRequest {}),
        "importMediaFile" => Ok(Grid3dEditorCommand::ImportMediaFile { name: text("name").unwrap_or_default(), payload: text("payload").unwrap_or_default() }),
        "commit-fill" => Ok(Grid3dEditorCommand::CommitFill {payload_json:text("payloadJson").ok_or_else(||missing("payloadJson"))?}),
        _ => Err(coded_fault("app.command.unsupported", format!("grid3d has no action \"{action}\"."))),
    }
}
//#endregion 🔖️ActionBridge

/// 🪪️ The editor id every cell tool transaction is scoped by: `<appId>#<utility>`.
pub const GRID3D_EDITOR_APP_ID: &str = "s.wfc.grid3d@1/*#editor";

//#region 🔖️Reducer
/// 🧾️ The one-step tool transaction of `leaves` under `verb`; no leaf leaves no trace.
fn transaction(verb: &str, doc: &ArtifactView<'_, Grid3dSnapshot>, leaves: Vec<Grid3dMutation>) -> Result<Emit<Grid3dMutation>, Fault> {
    if leaves.len() > 2 * BATCH_CELL_LIMIT {
        return Err(coded_fault("wfc.grid3d.selection.too-large", format!("{verb} would edit more than {BATCH_CELL_LIMIT} cells.")));
    }
    Ok(Emit::tool_once(GRID3D_EDITOR_APP_ID, verb, doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), leaves))
}

/// 🎯️ The visible cells a by-hand verb acts on: the ones it names, else the selected ones.
/// 🔢️ The linear indices of the named cells, as a partial collapse takes them.
fn scope_indices(document: &Grid3dSnapshot, ids: &[String]) -> Vec<u32> {
    cell_selection::cells_of(document, ids, Default::default()).into_iter().map(|(x, y, z)| cell_index(document, x, y, z) as u32).collect()
}

fn target_cells(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, named: &[String], selected: &[String]) -> Result<Vec<Cell>, Fault> {
    let cells = cell_selection::cells_of(document, if named.is_empty() { selected } else { named }, config.layers());
    if cells.is_empty() {
        return Err(coded_fault("wfc.grid3d.selection.empty", "No visible cell is selected.".to_string()));
    }
    if cells.len() > BATCH_CELL_LIMIT {
        return Err(coded_fault("wfc.grid3d.selection.too-large", format!("At most {BATCH_CELL_LIMIT} cells can be edited at once.")));
    }
    Ok(cells)
}

fn known_tiles<'a>(document: &Grid3dSnapshot, ids: impl IntoIterator<Item = &'a String>) -> Result<(), Fault> {
    ids.into_iter().try_for_each(|id| tile_index(document, id).map(|_| ()).ok_or_else(|| coded_fault("wfc.grid3d.tile.unknown", format!("No tile with id \"{id}\" exists."))))
}

fn view_required(view: Option<&semio_plugin::ViewModel>) -> Result<&semio_plugin::ViewModel, Fault> {
    view.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid3d.window.required"), "wfc.grid3d.window.required"))
}

/// 🏠️ The window a fill run lives in, one per view so that every window addresses the same run: the dispatching preview,
/// else the first preview, else (with no preview open) the dispatching or focused window.
fn run_window(view_state: Option<&semio_plugin::ViewModel>) -> Option<&str> {
    let view = view_state?;
    let dispatching = view.window_id.as_deref().or(view.focused_window_id.as_deref());
    let mut previews = view.window_instances.iter().filter(|window| window.window_kind_id == preview::WINDOW_KIND_ID).map(|window| window.id.as_str());
    let first = previews.clone().next();
    previews.find(|id| Some(*id) == dispatching).or(first).or(dispatching)
}

fn config_emit(view: Option<&semio_plugin::ViewModel>, mutation: Grid3dWindowConfigMutation) -> Result<Emit<Grid3dMutation>, Fault> {
    Ok(Emit { window_config_mutations: vec![addressed_config(view_required(view)?, mutation)?], ..Default::default() })
}

fn layer_emit(view: Option<&semio_plugin::ViewModel>, config: &Grid3dWindowConfig, document: &Grid3dSnapshot, axis: Grid3dAxis, next: impl FnOnce(u32, u32) -> u32) -> Result<Emit<Grid3dMutation>, Fault> {
    let mut layers = config.layers();
    let extent = cell_selection::extent(document, axis);
    let layer = match axis {
        Grid3dAxis::X => &mut layers.x,
        Grid3dAxis::Y => &mut layers.y,
        Grid3dAxis::Z => &mut layers.z,
    };
    *layer = next((*layer).min(extent), extent);
    config_emit(view, Grid3dWindowConfigMutation::SetLayers(Grid3dWindowConfigSetLayers { layer_x: layers.x, layer_y: layers.y, layer_z: layers.z, ghost: layers.ghost }))
}

fn select_emit(cells: Vec<Cell>) -> Result<Emit<Grid3dMutation>, Fault> {
    if cells.len() > BATCH_CELL_LIMIT {
        return Err(coded_fault("wfc.grid3d.selection.too-large", format!("At most {BATCH_CELL_LIMIT} cells can be selected at once.")));
    }
    Ok(Emit { interaction_writes: vec![InteractionWrite::replace(grid::INTERACTION_DOMAIN, grid::INTERACTION_GRANULARITY_CELL, cell_selection::ids(&cells))], ..Default::default() })
}

/// ✏️ Dispatches straight onto the schema tree's own mutation builders. `selected` is the `cell`
/// selection, `shown` the collapse result the windows show.
///
/// 🧵️ A free function rather than an inherent one, because BOTH dispatch routes call it: the direct
/// `ArtifactEditor::handle` and the retained `Grid3dCommandWork::step`, which is handed the view state
/// through its `ArtifactOwnedToolJobContext` and would otherwise have no way to reach it.
pub fn grid3d_command_emit(
    command: &Grid3dEditorCommand,
    doc: &ArtifactView<'_, Grid3dSnapshot>,
    cfg: &ConfigView<'_, NoConfig>,
    view_state: Option<&semio_plugin::ViewModel>,
    selected: &[String],
    shown: Option<&fill_tool::Grid3dFillPayload>,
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
        Grid3dEditorCommand::PinCells { cells, tile_id } => {
            let tile = tile_id.clone().unwrap_or_else(|| window_config.active_tile_id.clone());
            if tile.is_empty() {
                return Err(coded_fault("wfc.grid3d.tile.none-armed", "Arm a tile before pinning cells.".to_string()));
            }
            known_tiles(document, [&tile])?;
            let targets = target_cells(document, &window_config, cells, selected)?;
            unmasked_only(document, &targets)?;
            return transaction("pin-cells", doc, cell_selection::pin_batch(document, &targets, &tile).map_err(excluded_fault)?);
        }
        Grid3dEditorCommand::RestrictCells { cells, tile_ids } => {
            known_tiles(document, tile_ids)?;
            let targets = target_cells(document, &window_config, cells, selected)?;
            unmasked_only(document, &targets)?;
            return transaction("restrict-cells", doc, cell_selection::restrict_batch(document, &targets, tile_ids).map_err(|cells| held_fault("wfc.grid3d.restrict.pinned", cells))?);
        }
        Grid3dEditorCommand::ReleaseCells { cells } => {
            let targets = target_cells(document, &window_config, cells, selected)?;
            return transaction("release-cells", doc, cell_selection::release_batch(document, &targets));
        }
        Grid3dEditorCommand::MaskCells { cells } => {
            let targets = target_cells(document, &window_config, cells, selected)?;
            return transaction("mask-cells", doc, cell_selection::mask_batch(document, &targets).map_err(|cells| held_fault("wfc.grid3d.mask.held", cells))?);
        }
        Grid3dEditorCommand::UnmaskCells { cells } => {
            let targets = target_cells(document, &window_config, cells, selected)?;
            return transaction("unmask-cells", doc, cell_selection::unmask_batch(document, &targets));
        }
        Grid3dEditorCommand::KeepPreview { cells } => {
            let assignments = shown.map_or_else(Vec::new, |payload| payload.decided_assignments(document));
            if assignments.is_empty() {
                return Err(coded_fault("wfc.grid3d.keep.nothing-shown", "There is no collapsed cell to keep.".to_string()));
            }
            let chosen = if cells.is_empty() { selected } else { cells };
            let targets = cell_selection::cells_of(document, chosen, window_config.layers());
            return transaction("keep-preview", doc, cell_selection::keep_batch(document, &assignments, &targets, window_config.layers()));
        }
        Grid3dEditorCommand::CollapseSelected { cells } => {
            target_cells(document, &window_config, cells, selected)?;
            view_required(view_state)?;
            return Ok(Emit::effect(fill_tool::start_effect(run_window(view_state))));
        }
        Grid3dEditorCommand::PickCell { cell_id } | Grid3dEditorCommand::WorldSelect { cell_id } => {
            let Some(cell) = cell_selection::parse_cell(document, cell_id) else {
                return Err(coded_fault("wfc.grid3d.cell.unknown", format!("No cell \"{cell_id}\" lies in the grid.")));
            };
            let leaves = match grid3d_active_utility(view_state) {
                grid::UTILITY_PIN => {
                    if window_config.active_tile_id.is_empty() {
                        return Err(coded_fault("wfc.grid3d.tile.none-armed", "Arm a tile before pinning cells.".to_string()));
                    }
                    unmasked_only(document, &[cell])?;
                    cell_selection::pin_batch(document, &[cell], &window_config.active_tile_id).map_err(excluded_fault)?
                }
                grid::UTILITY_MASK => cell_selection::mask_batch(document, &[cell]).map_err(|cells| held_fault("wfc.grid3d.mask.held", cells))?,
                _ => return Ok(Emit::default()),
            };
            return transaction(grid3d_active_utility(view_state), doc, leaves);
        }
        Grid3dEditorCommand::SetActiveTile { tile_id } => return config_emit(view_state, Grid3dWindowConfigMutation::SetActiveTile(Grid3dWindowConfigSetActiveTile { tile_id: tile_id.clone() })),
        Grid3dEditorCommand::SetCamera { x, y, z, target_x, target_y, target_z, zoom } => {
            return config_emit(view_state, Grid3dWindowConfigMutation::SetCamera(Grid3dWindowConfigSetCamera { camera_x: *x, camera_y: *y, camera_z: *z, target_x: *target_x, target_y: *target_y, target_z: *target_z, zoom: *zoom }));
        }
        Grid3dEditorCommand::SetLayer { axis, layer } => return layer_emit(view_state, &window_config, document, *axis, |_, extent| (*layer).min(extent)),
        Grid3dEditorCommand::NextLayer { axis } => return layer_emit(view_state, &window_config, document, *axis, |now, extent| if now >= extent { 0 } else { now + 1 }),
        Grid3dEditorCommand::PreviousLayer { axis } => return layer_emit(view_state, &window_config, document, *axis, |now, extent| if now == 0 { extent } else { now - 1 }),
        Grid3dEditorCommand::ToggleLayerGhost => {
            let layers = window_config.layers();
            return config_emit(view_state, Grid3dWindowConfigMutation::SetLayers(Grid3dWindowConfigSetLayers { layer_x: layers.x, layer_y: layers.y, layer_z: layers.z, ghost: !layers.ghost }));
        }
        Grid3dEditorCommand::SelectLayer { axis } => {
            let anchors = target_cells(document, &window_config, &[], selected)?;
            return select_emit(cell_selection::layer_cells(document, *axis, &anchors, window_config.layers()));
        }
        Grid3dEditorCommand::SelectColumn { axis } => {
            let anchors = target_cells(document, &window_config, &[], selected)?;
            return select_emit(cell_selection::column_cells(document, *axis, &anchors, window_config.layers()));
        }
        Grid3dEditorCommand::SelectStep { direction, extend } => {
            return select_emit(cell_selection::step(document, selected, *direction as usize, *extend, window_config.layers()));
        }
        Grid3dEditorCommand::SelectAllCells => return select_emit(cell_selection::every(document, window_config.layers())),
        Grid3dEditorCommand::PinCandidate { slot } => {
            let cursor = cell_selection::cursor(document, selected, window_config.layers()).ok_or_else(|| coded_fault("wfc.grid3d.selection.empty", "No visible cell is selected.".to_string()))?;
            let states = crate::schema::scene_internals::volume::document_states(document);
            let tile = (*slot as usize).checked_sub(1).and_then(|index| cell_selection::candidates(document, &states, cursor).get(index).copied()).and_then(|tile| document.tiles.get(tile)).ok_or_else(|| coded_fault("wfc.grid3d.tile.unknown", format!("The cell has no candidate {slot}.")))?;
            return grid3d_command_emit(&Grid3dEditorCommand::PinCells { cells: Vec::new(), tile_id: Some(tile.id.clone()) }, doc, cfg, view_state, selected, shown);
        }
        Grid3dEditorCommand::SelectNeighbours => {
            let anchors = target_cells(document, &window_config, &[], selected)?;
            return select_emit(cell_selection::neighbour_cells(document, &anchors, window_config.layers()));
        }
        Grid3dEditorCommand::SetHover { .. } | Grid3dEditorCommand::WorldPick { .. } => return Ok(Emit::default()),
        Grid3dEditorCommand::CommitFill {payload_json}=>{
            let payload=fill_tool::Grid3dFillPayload::decode(payload_json.as_bytes()).filter(|payload|payload.done).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("wfc.grid3d.fill.invalid"),"wfc.grid3d.fill.invalid"))?;
            if !preview::source_matches(&payload.source_revision,doc.operation_optional().map(|operation|&operation.canonical_base_revision)){return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("wfc.grid3d.fill.stale"),"wfc.grid3d.fill.stale"));}
            return Ok(Emit::default());
        },
        Grid3dEditorCommand::Solve => {
            return Ok(Emit::effect(fill_tool::start_effect(run_window(view_state))));
        }
        Grid3dEditorCommand::ExportMedia { format } => return media::export(document, &shown_tiles(document, shown), format, view_state.map(|view| view.locale)),
        Grid3dEditorCommand::LoadMediaRequest {} => return Ok(media::request()),
        Grid3dEditorCommand::ImportMediaFile { name, payload } => return media::import(document, name, payload),
        Grid3dEditorCommand::SetActiveExample { example_id } => {
            let Some(next_document) = example_snapshot(example_id) else {
                return Err(coded_fault("wfc.grid3d.example.unknown", format!("No bundled example named \"{example_id}\" exists.")));
            };
            if &next_document == document {
                return Ok(Emit::default());
            }
            return Ok(Emit::tool_once(GRID3D_EDITOR_APP_ID, "load-example", doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), vec![replace_content(Grid3dContent::of(&next_document))]));
        }
    };
    Ok(Emit::mutations(vec![mutation]))
}
//#endregion 🔖️Reducer

/// 🪟️ The tile each decided or pinned cell of the shown collapse holds, by cell key.
pub fn shown_tiles(document: &Grid3dSnapshot, shown: Option<&fill_tool::Grid3dFillPayload>) -> std::collections::BTreeMap<String, String> {
    let (states, _) = preview::shown_states(document, shown);
    let cells = (0..document.depth).flat_map(|z| (0..document.height).flat_map(move |y| (0..document.width).map(move |x| (x, y, z))));
    cells
        .filter_map(|(x, y, z)| match states.get(cell_index(document, x, y, z)) {
            Some(CellState::Decided(tile) | CellState::Pinned(tile)) => document.tiles.get(*tile).map(|tile| (cell_key(x, y, z), tile.id.clone())),
            _ => None,
        })
        .collect()
}

//#region 🧵️Retained
/// 🧵️ Every verb a pane may dispatch. `Migrated` is the only live classification, so EVERY dispatch
/// goes through the retained route: an id absent here carries no app-owned factory and answers
/// `interactive-job.missing-factory` — the verb is then dead in the running app however loudly the
/// window declares it.
/// ⌨️ The arrow-key actions as `(action id, direction, extends)`, directions in the engine's `+x −x +y −y +z −z` order.
pub const STEP_IDS: [(&str, u32, bool); 12] = [("select-right", 0, false), ("select-left", 1, false), ("select-up", 2, false), ("select-down", 3, false), ("select-back", 4, false), ("select-front", 5, false), ("extend-right", 0, true), ("extend-left", 1, true), ("extend-up", 2, true), ("extend-down", 3, true), ("extend-back", 4, true), ("extend-front", 5, true)];
/// ⌨️ The key of each [`STEP_IDS`] row.
const STEP_KEYS: [&str; 12] = ["arrowright", "arrowleft", "arrowup", "arrowdown", "alt+arrowup", "alt+arrowdown", "shift+arrowright", "shift+arrowleft", "shift+arrowup", "shift+arrowdown", "shift+alt+arrowup", "shift+alt+arrowdown"];
/// 🔢️ One action id per number key, since a keybinding carries no argument.
pub const CANDIDATE_IDS: [&str; 9] = ["pin-candidate-1", "pin-candidate-2", "pin-candidate-3", "pin-candidate-4", "pin-candidate-5", "pin-candidate-6", "pin-candidate-7", "pin-candidate-8", "pin-candidate-9"];

pub const GRID3D_RETAINED_TOOL_IDS: &[&str] = &[
    "change-seed",
    "resize-grid",
    "change-cell-sizes",
    "change-periodicity",
    "change-solver",
    "create-tile",
    "delete-tile",
    "change-tile-weight",
    "change-tile-color",
    "change-tile-label",
    "rename-tile",
    "change-tile-shape",
    "change-rule",
    "create-rule",
    "delete-rule",
    "pin-cells",
    "restrict-cells",
    "release-cells",
    "mask-cells",
    "unmask-cells",
    "keep-preview",
    "pick-cell",
    "collapse-selected",
    "set-active-tile",
    "setCamera",
    "set-layer",
    "next-layer",
    "previous-layer",
    "toggle-layer-ghost",
    "select-layer",
    "select-column",
    "select-neighbours",
    "select-right",
    "select-left",
    "select-up",
    "select-down",
    "select-back",
    "select-front",
    "extend-right",
    "extend-left",
    "extend-up",
    "extend-down",
    "extend-back",
    "extend-front",
    "select-all-cells",
    "pin-candidate-1",
    "pin-candidate-2",
    "pin-candidate-3",
    "pin-candidate-4",
    "pin-candidate-5",
    "pin-candidate-6",
    "pin-candidate-7",
    "pin-candidate-8",
    "pin-candidate-9",
    grid::ACTION_WORLD_SELECT,
    grid::ACTION_SET_HOVER,
    grid::ACTION_WORLD_PICK,
    grid::ACTION_SET_ACTIVE_EXAMPLE,
    "exportMedia",
    "loadMediaRequest",
    "importMediaFile",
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

/// 🕹️ One selection-write row.
const fn interaction_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Interaction] }
}

/// 🛣️ One lane per route, read off each arm of `grid3d_command_emit`. The example picker rides the
/// artifact lane: a switch is one tool transaction of existing mutations, so it undoes as one row,
/// and re-picking the open example emits nothing and mints no phantom undo entry.
pub const GRID3D_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "commit-fill", lanes: &[semio_plugin::ArtifactToolPublicationLane::Transient] },
    artifact_route("change-seed"),
    artifact_route("resize-grid"),
    artifact_route("change-cell-sizes"),
    artifact_route("change-periodicity"),
    artifact_route("change-solver"),
    artifact_route("create-tile"),
    artifact_route("delete-tile"),
    artifact_route("change-tile-weight"),
    artifact_route("change-tile-color"),
    artifact_route("change-tile-label"),
    artifact_route("rename-tile"),
    artifact_route("change-tile-shape"),
    artifact_route("change-rule"),
    artifact_route("create-rule"),
    artifact_route("delete-rule"),
    artifact_route("pin-cells"),
    artifact_route("restrict-cells"),
    artifact_route("release-cells"),
    artifact_route("mask-cells"),
    artifact_route("unmask-cells"),
    artifact_route("keep-preview"),
    artifact_route("pick-cell"),
    artifact_route(grid::ACTION_WORLD_SELECT),
    semio_plugin::ArtifactToolPublicationContract { tool_id: grid::ACTION_SET_HOVER, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: grid::ACTION_WORLD_PICK, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "collapse-selected", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    window_config_route("set-active-tile"),
    window_config_route("setCamera"),
    window_config_route("set-layer"),
    window_config_route("next-layer"),
    window_config_route("previous-layer"),
    window_config_route("toggle-layer-ghost"),
    interaction_route("select-layer"),
    interaction_route("select-column"),
    interaction_route("select-neighbours"),
    interaction_route("select-all-cells"),
    interaction_route("select-right"),
    interaction_route("select-left"),
    interaction_route("select-up"),
    interaction_route("select-down"),
    interaction_route("select-back"),
    interaction_route("select-front"),
    interaction_route("extend-right"),
    interaction_route("extend-left"),
    interaction_route("extend-up"),
    interaction_route("extend-down"),
    interaction_route("extend-back"),
    interaction_route("extend-front"),
    artifact_route("pin-candidate-1"),
    artifact_route("pin-candidate-2"),
    artifact_route("pin-candidate-3"),
    artifact_route("pin-candidate-4"),
    artifact_route("pin-candidate-5"),
    artifact_route("pin-candidate-6"),
    artifact_route("pin-candidate-7"),
    artifact_route("pin-candidate-8"),
    artifact_route("pin-candidate-9"),
    artifact_route(grid::ACTION_SET_ACTIVE_EXAMPLE),
    semio_plugin::ArtifactToolPublicationContract { tool_id: "exportMedia", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "loadMediaRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    artifact_route("importMediaFile"),
    semio_plugin::ArtifactToolPublicationContract { tool_id: "solve", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

/// 📏️ Every listed route is one bounded step whatever the document's size: an edit costs what it changes.
fn grid3d_retained_extent(command: &Grid3dEditorCommand) -> Option<usize> {
    GRID3D_RETAINED_TOOL_IDS.contains(&<Grid3dEditor as ArtifactEditor>::command_id(command)).then_some(1)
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
        _snapshot: &Grid3dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<Grid3dEditor>>>,
    ) -> Option<usize> {
        (!self.completed && <Grid3dEditor as ArtifactEditor>::command_id(command) == self.tool_id).then(|| grid3d_retained_extent(command)).flatten()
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
        let selected = input.interaction.selection.get(grid::INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
        let shown = match (input.command, input.context) {
            (Grid3dEditorCommand::KeepPreview { .. } | Grid3dEditorCommand::ExportMedia { .. }, Some(context)) => preview::shown_payload(context.transient.get(), context.original_tool_run(), Some(&input.operation.canonical_base_revision)),
            _ => None,
        };
        if let (Grid3dEditorCommand::KeepPreview { .. }, None, Some(context)) = (input.command, shown.as_ref(), input.context) {
            if preview::outdated(context.transient.get(), Some(&input.operation.canonical_base_revision)) {
                return Err(coded_fault("wfc.grid3d.preview.stale", "The document changed after this solve.".to_string()));
            }
        }
        let mut emit = grid3d_command_emit(
            input.command,
            &ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone()),
            &ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) },
            input.context.and_then(|context| context.view_state.as_deref()),
            selected,
            shown.as_ref(),
        )?;
        if let (Grid3dEditorCommand::Solve | Grid3dEditorCommand::CollapseSelected { .. }, Some(context)) = (input.command, input.context) {
            let scope = match input.command {
                Grid3dEditorCommand::CollapseSelected { cells } => {
                    let targets = target_cells(input.snapshot, &config_from_view(&ConfigView { snapshot: input.config, window: context.window_config.as_ref() }), cells, selected)?;
                    Some(scope_indices(input.snapshot, &cell_selection::ids(&targets)))
                }
                _ => None,
            };
            match context.original_tool_run().filter(|run| run.tool_id == fill_tool::TOOL_ID && !run.state.is_terminal()) {
                Some(run) if run.state == semio_framework_tool_run::ToolRunState::Aborting => return Err(coded_fault("wfc.grid3d.fill.closing", "The cancelled run is still closing.".to_string())),
                Some(run) => {
                    fill_tool::request_scope(run.identity.id.app_instance_id, run.identity.id.run, scope);
                    emit.effects.clear();
                    emit.effects.push(fill_tool::resume_effect());
                }
                None => fill_tool::plan_scope(input.operation.app_instance_id, scope),
            }
        }
        self.completed = true;
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: match input.command { Grid3dEditorCommand::CommitFill { payload_json } => vec![SetSolve { payload_json: fill_tool::joined_payload(input.context.map_or("", |context| context.transient.get().payload_json.as_str()), payload_json) }.into()], _ => Vec::new() }, window_transient: Vec::new() } })
    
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

/// 📏️ The most bytes the wire of one command may take: an opened file with its name, a part of a finished solve with its head up to what the route admits; everything else keeps the runtime's bound.
pub fn grid3d_command_wire_maximum(command: &Grid3dEditorCommand) -> usize {
    match command {
        Grid3dEditorCommand::ImportMediaFile { .. } => semio_s_plugin_wfc_engine::file_command_wire_bytes(media::GRID3D_FILE_BYTES as usize),
        Grid3dEditorCommand::CommitFill { .. } => GRID3D_RETAINED_RAW_BYTES,
        _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
    }
}

impl ArtifactEditor for Grid3dEditor {
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            let mut notices = vec![
            ("wfc.grid3d.selection.empty", LocalizedLabel::native("Select at least one visible cell first.", "Zuerst mindestens eine sichtbare Zelle auswählen.")),
            ("wfc.grid3d.selection.too-large", LocalizedLabel::native("Too many cells at once; narrow the selection or show one layer.", "Zu viele Zellen auf einmal; die Auswahl verkleinern oder eine Ebene anzeigen.")),
            ("wfc.grid3d.tile.unknown", LocalizedLabel::native("This tile does not exist.", "Diese Kachel existiert nicht.")),
            ("wfc.grid3d.pin.excluded", LocalizedLabel::native("Cells that do not allow this tile: {cells}. Change or lift the restriction first.", "Zellen, die diese Kachel nicht erlauben: {cells}. Zuerst die Einschränkung ändern oder aufheben.")),
            ("wfc.grid3d.cell.masked", LocalizedLabel::native("Masked cells cannot be pinned or restricted: {cells}. Unmask them or leave them out.", "Ausgeblendete Zellen können weder angeheftet noch eingeschränkt werden: {cells}. Zuerst einblenden oder abwählen.")),
            ("wfc.grid3d.restrict.pinned", LocalizedLabel::native("Cells pinned to a tile these exclude: {cells}. Unpin them first.", "Zellen, die an eine hier ausgeschlossene Kachel angeheftet sind: {cells}. Zuerst die Anheftung lösen.")),
            ("wfc.grid3d.mask.held", LocalizedLabel::native("Pinned or restricted cells cannot be masked: {cells}. Release them first.", "Angeheftete oder eingeschränkte Zellen können nicht ausgeblendet werden: {cells}. Zuerst freigeben.")),
            ("wfc.grid3d.cell.unknown", LocalizedLabel::native("This cell does not lie in the grid.", "Diese Zelle liegt nicht im Raster.")),
            ("wfc.grid3d.fill.closing", LocalizedLabel::native("The cancelled run is still closing. Start again in a moment.", "Der abgebrochene Lauf wird noch beendet. In einem Moment erneut starten.")),
            ("wfc.grid3d.keep.nothing-shown", LocalizedLabel::native("Collapse some cells before keeping the result.", "Vor dem Übernehmen zuerst Zellen kollabieren.")),
            ("wfc.grid3d.fill.invalid", LocalizedLabel::native("The fill result is invalid.", "Das Füllergebnis ist ungültig.")),
            ("wfc.grid3d.preview.stale", LocalizedLabel::native("The document changed after this solve. Solve again, then keep the result.", "Das Dokument wurde nach dieser Lösung geändert. Erneut lösen und das Ergebnis dann übernehmen.")),
            ("wfc.grid3d.fill.stale", LocalizedLabel::native("This fill belongs to an older document revision.", "Dieses Füllergebnis gehört zu einem älteren Dokumentstand.")),
            ("wfc.grid3d.window.required", LocalizedLabel::native("This action needs an open grid window.", "Diese Aktion braucht ein geöffnetes Rasterfenster.")),
            ("wfc.grid3d.window.kind-required", LocalizedLabel::native("This action is not available in this window.", "Diese Aktion ist in diesem Fenster nicht verfügbar.")),
            ("wfc.grid3d.tile.none-armed", LocalizedLabel::native("Arm a tile before pinning a cell.", "Vor dem Anheften einer Zelle eine Kachel wählen.")),
            ("wfc.grid3d.tile.colour-needs-inline-mesh", LocalizedLabel::native("This tile uses a composed mesh child whose colours come from that child; change its shape first to recolour it.", "Diese Kachel nutzt ein eingebundenes Netz-Kind, dessen Farben vom Kind stammen; zum Umfärben zuerst die Form ändern.")),
            ("wfc.grid3d.tile.unknown-shape", LocalizedLabel::native("This tile shape is not known; use box, wedge or pyramid.", "Diese Kachelform ist unbekannt; erlaubt sind Quader, Keil und Pyramide.")),
            ("wfc.grid3d.example.unknown", LocalizedLabel::native("This example does not exist.", "Dieses Beispiel existiert nicht.")),
            ("wfc.grid3d.rule.unknown", LocalizedLabel::native("This rule does not exist.", "Diese Regel existiert nicht.")),
            ("wfc.grid3d.action.missing-argument", LocalizedLabel::native("This action needs the argument {arg}.", "Diese Aktion braucht das Argument {arg}.")),
            ("wfc.grid3d.solver.missing-argument", LocalizedLabel::native("The solver settings are incomplete; choose a cell choice, a restart schedule and the number of attempts.", "Die Löser-Einstellungen sind unvollständig; Zellwahl, Neustart und Anzahl der Versuche angeben.")),
            ("wfc.grid3d.solver.invalid-argument", LocalizedLabel::native("A solver setting is not a valid value; budgets, bases and attempts need whole numbers of at least zero.", "Eine Löser-Einstellung hat keinen gültigen Wert; Budgets, Basen und Versuche brauchen ganze Zahlen ab null.")),
            ("wfc.grid3d.solver.unknown-heuristic", LocalizedLabel::native("This cell choice is not known; use weighted entropy, fewest options first or scanline.", "Diese Zellwahl ist unbekannt; erlaubt sind gewichtete Entropie, wenigste Optionen zuerst und zeilenweise.")),
            ("wfc.grid3d.solver.unknown-restart", LocalizedLabel::native("This restart schedule is not known; use never, fixed, geometric or Luby.", "Dieser Neustartplan ist unbekannt; erlaubt sind nie, fest, geometrisch und Luby.")),
            ("wfc.grid3d.retained.route", LocalizedLabel::native("This action cannot run this way; start it again from the grid.", "Diese Aktion kann so nicht ausgeführt werden; erneut vom Raster aus starten.")),
            ("app.command.unsupported", LocalizedLabel::native("This action is not known here.", "Diese Aktion ist hier nicht bekannt.")),
            ];
            notices.extend(semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::io::exchange::REFUSALS.iter().map(|(code, en, de)| (*code, LocalizedLabel::native(*en, *de))));
            notices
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
            Grid3dEditorCommand::ExportMedia { .. } => "exportMedia",
            Grid3dEditorCommand::LoadMediaRequest {} => "loadMediaRequest",
            Grid3dEditorCommand::ImportMediaFile { .. } => "importMediaFile",
            Grid3dEditorCommand::ChangeSeed { .. } => "change-seed",
            Grid3dEditorCommand::ResizeGrid { .. } => "resize-grid",
            Grid3dEditorCommand::ChangeCellSizes { .. } => "change-cell-sizes",
            Grid3dEditorCommand::ChangePeriodicity { .. } => "change-periodicity",
            Grid3dEditorCommand::ChangeSolver { .. } => "change-solver",
            Grid3dEditorCommand::CreateTile { .. } => "create-tile",
            Grid3dEditorCommand::DeleteTile { .. } => "delete-tile",
            Grid3dEditorCommand::ChangeTileWeight { .. } => "change-tile-weight",
            Grid3dEditorCommand::ChangeTileColor { .. } => "change-tile-color",
            Grid3dEditorCommand::ChangeTileLabel { .. } => "change-tile-label",
            Grid3dEditorCommand::RenameTile { .. } => "rename-tile",
            Grid3dEditorCommand::ChangeTileShape { .. } => "change-tile-shape",
            Grid3dEditorCommand::ChangeRule { .. } => "change-rule",
            Grid3dEditorCommand::CreateRule { .. } => "create-rule",
            Grid3dEditorCommand::DeleteRule { .. } => "delete-rule",
            Grid3dEditorCommand::PinCells { .. } => "pin-cells",
            Grid3dEditorCommand::RestrictCells { .. } => "restrict-cells",
            Grid3dEditorCommand::ReleaseCells { .. } => "release-cells",
            Grid3dEditorCommand::MaskCells { .. } => "mask-cells",
            Grid3dEditorCommand::UnmaskCells { .. } => "unmask-cells",
            Grid3dEditorCommand::KeepPreview { .. } => "keep-preview",
            Grid3dEditorCommand::CollapseSelected { .. } => "collapse-selected",
            Grid3dEditorCommand::PickCell { .. } => "pick-cell",
            Grid3dEditorCommand::SetActiveTile { .. } => "set-active-tile",
            Grid3dEditorCommand::SetCamera { .. } => "setCamera",
            Grid3dEditorCommand::SetLayer { .. } => "set-layer",
            Grid3dEditorCommand::NextLayer { .. } => "next-layer",
            Grid3dEditorCommand::PreviousLayer { .. } => "previous-layer",
            Grid3dEditorCommand::ToggleLayerGhost => "toggle-layer-ghost",
            Grid3dEditorCommand::SelectLayer { .. } => "select-layer",
            Grid3dEditorCommand::SelectColumn { .. } => "select-column",
            Grid3dEditorCommand::SelectNeighbours => "select-neighbours",
            Grid3dEditorCommand::SelectAllCells => "select-all-cells",
            Grid3dEditorCommand::SelectStep { direction, extend } => STEP_IDS.iter().find(|(_, token, extends)| token == direction && extends == extend).map_or(STEP_IDS[0].0, |(id, ..)| id),
            Grid3dEditorCommand::PinCandidate { slot } => CANDIDATE_IDS[((*slot).clamp(1, 9) - 1) as usize],
            Grid3dEditorCommand::WorldSelect { .. } => grid::ACTION_WORLD_SELECT,
            Grid3dEditorCommand::SetHover { .. } => grid::ACTION_SET_HOVER,
            Grid3dEditorCommand::WorldPick { .. } => grid::ACTION_WORLD_PICK,
            Grid3dEditorCommand::SetActiveExample { .. } => grid::ACTION_SET_ACTIVE_EXAMPLE,
            Grid3dEditorCommand::Solve => "solve",
        }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Grid3dEditorCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, grid3d_command_wire_maximum))
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importMediaFile" { media::GRID3D_FILE_BYTES as usize } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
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
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent / ursprüngliche Anfrage des gehaltenen Erzeugers fehlt"))?;
        if !GRID3D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = <Self as ArtifactEditor>::command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC grid 3D command does not match its exact registered tool / Befehl des WFC-3D-Rasters passt nicht zu seinem registrierten Werkzeug").into());
        }
        if grid3d_retained_extent(&original.command).is_none() {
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
            "select-right", "select-left", "select-up", "select-down", "select-back", "select-front", "extend-right", "extend-left", "extend-up", "extend-down", "extend-back", "extend-front", "select-all-cells", "pin-candidate-1", "pin-candidate-2", "pin-candidate-3", "pin-candidate-4", "pin-candidate-5", "pin-candidate-6", "pin-candidate-7", "pin-candidate-8", "pin-candidate-9", "change-seed", "resize-grid", "change-cell-sizes", "change-periodicity", "change-solver", "create-tile", "delete-tile", "change-tile-weight", "change-tile-color", "change-tile-label", "rename-tile", "change-tile-shape", "change-rule", "create-rule", "delete-rule", "pin-cells", "restrict-cells", "release-cells", "mask-cells", "unmask-cells", "keep-preview", "pick-cell", "collapse-selected", "set-active-tile", "setCamera", "set-layer", "next-layer", "previous-layer", "toggle-layer-ghost", "select-layer", "select-column", "select-neighbours", "worldSelect", "setHover", "worldPick", "setActiveExample", "exportMedia", "loadMediaRequest", "importMediaFile", "solve", "commit-fill"
        ]
    }

    /// ✏️ Every dispatch route — the direct one and the retained one — runs the very same reducer,
    /// so a verb cannot mean two things depending on how it arrived.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        let shown = preview::shown_payload(&Grid3dTransient::default(), doc.original_tool_run(), doc.operation_optional().map(|operation| &operation.canonical_base_revision));
        grid3d_command_emit(command, doc, cfg, view_state, &interaction.selection(grid::INTERACTION_DOMAIN).ids, shown.as_ref())
    }

    fn render(body_key:&str,doc:&ArtifactView<'_,Self::Snapshot>,cfg:&ConfigView<'_,Self::Config>,view_state:&semio_plugin::ViewModel)->semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>{
        Self::render_bodies(body_key,doc,cfg,view_state,&Grid3dTransient::default(),&[])
    }

    fn render_with_request_context(
        _owner:&semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key:&str,
        doc:&ArtifactView<'_,Self::Snapshot>,
        cfg:&ConfigView<'_,Self::Config>,
        view_state:&semio_plugin::ViewModel,
        transient:&semio_plugin::TransientView<'_,Self::Transient>,
        interaction:&semio_plugin::app::InteractionView<'_>,
        _cx:&mut semio_plugin::StepContext<'_>,
    )->semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree>{
        Self::render_bodies(body_key,doc,cfg,view_state,transient.snapshot,&interaction.selection(grid::INTERACTION_DOMAIN).ids).map(Some).map_err(Into::into)
    }

}
impl Grid3dEditor {
    fn render_bodies(body_key:&str,doc:&ArtifactView<'_,Grid3dSnapshot>,cfg:&ConfigView<'_,NoConfig>,view_state:&semio_plugin::ViewModel,transient:&Grid3dTransient,selected:&[String])->semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>{
        let window_config=config_from_view(cfg);
        let revision=doc.render_operation_ref().map(|operation|&operation.canonical_base_revision);
        let shown=||preview::shown_payload(transient,doc.original_tool_run(),revision);
        match body_key {
            artifact_panel::WFC_GRID3D_BODY_ARTIFACT=>artifact_panel::render(doc.snapshot,view_state).map(semio_plugin::built_to_component_tree),
            inspection_panel::WFC_GRID3D_BODY_INSPECTION=>inspection_panel::render(doc.snapshot,&window_config,selected,shown().as_ref(),view_state).map(semio_plugin::built_to_component_tree),
            grid::BODY_KEY=>grid::render(doc.snapshot,&window_config,selected,None,grid3d_active_utility(Some(view_state)),view_state.locale,semio_plugin::WindowResourceRequests::scene(view_state,grid::BODY_KEY)).map(semio_plugin::built_to_component_tree),
            preview::BODY_KEY=>preview::render(doc.snapshot,&window_config,selected,shown().as_ref(),view_state.locale,semio_plugin::WindowResourceRequests::scene(view_state,preview::BODY_KEY)).map(semio_plugin::built_to_component_tree),
            _=>semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
/// 📷️ The pose a world viewport of either window publishes after a turn, pan or zoom; view state of that window.
fn camera_action() -> semio_plugin::ActionDefinition {
    let mut action = semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog("setCamera", semio_ui_locale::LocalizedLabel::native("Set Camera", "Kamera setzen"), semio_plugin::ActionKind::View).describe(semio_ui_locale::LocalizedLabel::native("Stores the camera position, target and zoom of one window. The document is not changed.", "Speichert Kameraposition, Ziel und Zoom eines Fensters. Das Dokument ändert sich nicht.")) };
    action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    action
}

/// 🏁️ The hidden `commit-fill` action that stores a completed fill in the editor's transient state.
fn commit_fill_action() -> semio_plugin::ActionDefinition {
    let mut action = semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog("commit-fill", semio_ui_locale::LocalizedLabel::native("Commit Fill", "Füllen übernehmen"), semio_plugin::ActionKind::Mutation).describe(semio_ui_locale::LocalizedLabel::native("A fill run delivers its result through this verb itself; do not call it. Run Fill, then keep the shown result with keep-preview. The document is not changed.", "Ein Füll-Lauf liefert sein Ergebnis selbst über dieses Verb; nicht aufrufen. Füllen ausführen und das angezeigte Ergebnis mit keep-preview übernehmen. Das Dokument ändert sich nicht.")) };
    action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    action
}

fn grid3d_media_command(id: &'static str, en: &'static str, de: &'static str, kind: semio_plugin::ActionKind) -> semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition::bounded_catalog(id, semio_ui_locale::LocalizedLabel::native(en, de), "document", kind)
}

pub fn create_grid3d_editor() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(WFC_GRID3D_DIALECT).document(["semio", "wfc", "grid3d"]).artifact_kind(crate::artifact_kind()).icon_id("box").interaction(grid::interaction());
    for utility in grid::utilities() {
        builder = builder.utility(utility);
    }
    builder = grid::commands().into_iter().fold(builder, |builder, command| builder.command(command));
    builder = STEP_IDS.iter().zip(STEP_KEYS).fold(builder, |builder, (&(id, ..), keys)| builder.keybinding(keys, id));
    builder = CANDIDATE_IDS.iter().zip(1..).fold(builder, |builder, (&id, slot): (&&str, u32)| builder.keybinding(slot.to_string(), id));
    builder = builder.keybinding("mod+a", "select-all-cells").keybinding("delete,backspace", "release-cells").keybinding("shift+u", "release-cells").keybinding("shift+enter", "collapse-selected").keybinding("shift+k", "keep-preview");
    builder
        .action_with(commit_fill_action())
        .action_with(camera_action())
        .panel_tab_def(artifact_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .mode_def(edit::definition())
        .default_mode_id(edit::GRID3D_EDIT_MODE_ID)
        .window_kind_def(grid::definition())
        .window_kind_def(preview::definition())
        .window_kind_utilities(grid::WINDOW_KIND_ID, vec![grid::UTILITY_SELECT.into(), grid::UTILITY_LASSO.into(), grid::UTILITY_PIN.into(), grid::UTILITY_MASK.into()])
        .tool(fill_tool::definition(&[preview::WINDOW_KIND_ID, grid::WINDOW_KIND_ID]))
        .mode_tools(edit::GRID3D_EDIT_MODE_ID, vec![::semio_framework_async::poll::resolve_ready(ToolRef::new(fill_tool::TOOL_ID))])
        .default_layout(edit::layout())
        .action_destructive("delete-tile")
        .action_destructive("delete-rule")
        .action_destructive(grid::ACTION_SET_ACTIVE_EXAMPLE)
        .action_describe("change-seed", semio_ui_locale::LocalizedLabel::native("Sets the random seed the 3D solve starts from; the same seed, tiles and rules always produce the same block arrangement.", "Legt den Zufallsstartwert des 3D-Lösers fest; derselbe Startwert mit denselben Kacheln und Regeln ergibt immer dieselbe Blockanordnung."))
        .action_describe("resize-grid", semio_ui_locale::LocalizedLabel::native("Sets the 3D grid to the given width, height and depth in cells; refused when a pinned or masked cell would fall outside the new extent.", "Setzt das 3D-Raster auf die angegebene Breite, Höhe und Tiefe in Zellen; wird abgelehnt, wenn eine angeheftete oder ausgeblendete Zelle außerhalb läge."))
        .action_describe("change-cell-sizes", semio_ui_locale::LocalizedLabel::native("Rewrites the per-cell sizes along one axis, which makes the 3D grid non-uniform; the list must have one size per cell of that axis.", "Schreibt die Zellgrößen entlang einer Achse neu und macht das 3D-Raster damit ungleichmäßig; die Liste braucht genau eine Größe pro Zelle dieser Achse."))
        .action_describe("change-periodicity", semio_ui_locale::LocalizedLabel::native("Sets whether the 3D grid wraps around along x, y and z, so blocks on one face must fit the blocks on the opposite face.", "Legt fest, ob das 3D-Raster entlang x, y und z umläuft, sodass Blöcke an einer Seite zu denen an der gegenüberliegenden Seite passen müssen."))
        .action_describe("change-solver", semio_ui_locale::LocalizedLabel::native("Sets how the 3D solve searches: which cell it decides next, how many backtracks it may spend, when it restarts and how many attempts it makes.", "Legt fest, wie der 3D-Löser sucht: welche Zelle er als Nächstes entscheidet, wie viele Rücksprünge er machen darf, wann er neu startet und wie viele Versuche er unternimmt."))
        .action_describe("create-tile", semio_ui_locale::LocalizedLabel::native("Adds a new block tile with the given id, label, weight and RGBA colour to the tile set the 3D solve may place.", "Fügt dem Kachelsatz des 3D-Lösers eine neue Blockkachel mit der angegebenen Id, Bezeichnung, Gewichtung und RGBA-Farbe hinzu."))
        .action_describe("delete-tile", semio_ui_locale::LocalizedLabel::native("Removes a block tile together with every adjacency rule and every cell pin that names it.", "Entfernt eine Blockkachel samt aller Nachbarschaftsregeln und Zellanheftungen, die sie nennen."))
        .action_describe("change-tile-weight", semio_ui_locale::LocalizedLabel::native("Sets how strongly the 3D solve favours one tile when several fit a cell; a higher weight makes it more frequent.", "Legt fest, wie stark der 3D-Löser eine Kachel bevorzugt, wenn mehrere in eine Zelle passen; ein höheres Gewicht macht sie häufiger."))
        .action_describe("change-tile-color", semio_ui_locale::LocalizedLabel::native("Recolours one block tile to the given RGBA value, keeping its mesh if it has one; its id, weight and rules stay unchanged.", "Färbt eine Blockkachel auf den angegebenen RGBA-Wert um und behält ein vorhandenes Netz bei; Id, Gewicht und Regeln bleiben unverändert."))
        .action_describe("change-tile-label", semio_ui_locale::LocalizedLabel::native("Sets or clears the display label of one block tile; its id, weight, colour and rules stay unchanged.", "Setzt oder entfernt die Anzeigebezeichnung einer Blockkachel; Id, Gewicht, Farbe und Regeln bleiben unverändert."))
        .action_describe("rename-tile", semio_ui_locale::LocalizedLabel::native("Gives a block tile a new id and updates every adjacency rule and cell pin that names it; refused when the new id is taken.", "Gibt einer Blockkachel eine neue Id und aktualisiert alle Nachbarschaftsregeln und Zellanheftungen, die sie nennen; abgelehnt, wenn die neue Id vergeben ist."))
        .action_describe("change-tile-shape", semio_ui_locale::LocalizedLabel::native("Replaces a tile's geometry with one primitive shape (box, wedge or pyramid), keeping its colour; this also replaces a composed mesh child.", "Ersetzt die Geometrie einer Kachel durch eine Grundform (Quader, Keil oder Pyramide) und behält ihre Farbe; ersetzt auch ein eingebundenes Netz-Kind."))
        .action_describe("change-rule", semio_ui_locale::LocalizedLabel::native("Edits one existing adjacency rule in place: its direction, whether it allows or forbids the pair, and optionally its two tiles.", "Bearbeitet eine bestehende Nachbarschaftsregel an Ort und Stelle: Richtung, ob sie das Paar erlaubt oder verbietet, und optional ihre beiden Kacheln."))
        .action_describe("create-rule", semio_ui_locale::LocalizedLabel::native("Allows or forbids tile B on one of the six faces of tile A; pairs no rule mentions are forbidden, so the rules are a closed allow-list.", "Erlaubt oder verbietet Kachel B an einer der sechs Seiten von Kachel A; Paare ohne Regel sind verboten, die Regeln bilden also eine geschlossene Positivliste."))
        .action_describe("delete-rule", semio_ui_locale::LocalizedLabel::native("Removes one adjacency rule by id; since unmentioned pairs are forbidden, deleting an allowing rule narrows what the solve may place.", "Entfernt eine Nachbarschaftsregel anhand ihrer Id; da nicht genannte Paare verboten sind, schränkt das Löschen einer erlaubenden Regel den Löser ein."))
        .action_describe("pin-cells", semio_ui_locale::LocalizedLabel::native("Pins the named or selected cells to one tile, by default the armed one; refused when a cell is masked or its restriction excludes the tile.", "Heftet die genannten oder ausgewählten Zellen an eine Kachel an, ohne Angabe an die gewählte; wird abgelehnt, wenn eine Zelle ausgeblendet ist oder ihre Einschränkung die Kachel ausschließt."))
        .action_describe("restrict-cells", semio_ui_locale::LocalizedLabel::native("Limits the named or selected cells to a set of candidate tiles, so the collapse may only choose among them; pins there are released.", "Beschränkt die genannten oder ausgewählten Zellen auf eine Menge möglicher Kacheln, sodass der Kollaps nur unter diesen wählt; Anheftungen dort werden gelöst."))
        .action_describe("release-cells", semio_ui_locale::LocalizedLabel::native("Drops every pin and restriction of the named or selected cells, so any tile may be placed there again.", "Entfernt alle Anheftungen und Einschränkungen der genannten oder ausgewählten Zellen, sodass dort wieder jede Kachel möglich ist."))
        .action_describe("mask-cells", semio_ui_locale::LocalizedLabel::native("Carves the named or selected cells out of the grid so the collapse leaves them empty, which shapes non-box volumes.", "Nimmt die genannten oder ausgewählten Zellen aus dem Raster, sodass der Kollaps sie leer lässt, womit sich Nicht-Quader-Formen bilden."))
        .action_describe("unmask-cells", semio_ui_locale::LocalizedLabel::native("Puts the carved-out named or selected cells back into the grid.", "Nimmt die herausgenommenen genannten oder ausgewählten Zellen wieder ins Raster auf."))
        .action_describe("keep-preview", semio_ui_locale::LocalizedLabel::native("Turns the collapse result the preview shows, partial or complete, into pins, for the selected cells or for every visible cell.", "Übernimmt das in der Vorschau gezeigte Kollaps-Ergebnis, teilweise oder vollständig, als Anheftungen, für die ausgewählten oder alle sichtbaren Zellen."))
        .action_describe("collapse-selected", semio_ui_locale::LocalizedLabel::native("Runs the collapse for the named or selected cells only; the other cells stay undecided and the document is unchanged until the result is kept.", "Führt den Kollaps nur für die genannten oder ausgewählten Zellen aus; die übrigen bleiben offen und das Dokument ändert sich erst beim Übernehmen."))
        .action_describe("set-layer", semio_ui_locale::LocalizedLabel::native("Shows one layer of the grid along an axis in this window, or all of them with layer 0.", "Zeigt in diesem Fenster eine Ebene des Rasters entlang einer Achse, oder mit Ebene 0 alle."))
        .action_describe("next-layer", semio_ui_locale::LocalizedLabel::native("Steps this window to the next shown layer along an axis, returning to all layers after the last.", "Blättert in diesem Fenster zur nächsten Ebene entlang einer Achse und kehrt nach der letzten zu allen Ebenen zurück."))
        .action_describe("previous-layer", semio_ui_locale::LocalizedLabel::native("Steps this window to the previous shown layer along an axis.", "Blättert in diesem Fenster zur vorherigen Ebene entlang einer Achse."))
        .action_describe("toggle-layer-ghost", semio_ui_locale::LocalizedLabel::native("Keeps the hidden layers of this window as faint ghosts or removes them.", "Zeigt die verborgenen Ebenen dieses Fensters schwach an oder entfernt sie."))
        .action_describe("select-layer", semio_ui_locale::LocalizedLabel::native("Extends the selection to every visible cell of the layers the selected cells lie in.", "Erweitert die Auswahl auf alle sichtbaren Zellen der Ebenen, in denen die ausgewählten Zellen liegen."))
        .action_describe("select-column", semio_ui_locale::LocalizedLabel::native("Extends the selection to the columns running along an axis through the selected cells.", "Erweitert die Auswahl auf die Säulen entlang einer Achse durch die ausgewählten Zellen."))
        .action_describe("select-neighbours", semio_ui_locale::LocalizedLabel::native("Adds the visible face neighbours of the selected cells to the selection.", "Fügt der Auswahl die sichtbaren Flächennachbarn der ausgewählten Zellen hinzu."))
        .action_describe("select-all-cells", semio_ui_locale::LocalizedLabel::native("Selects every visible cell.", "Wählt alle sichtbaren Zellen aus."))
        .action_describe("select-right", semio_ui_locale::LocalizedLabel::native("Moves the cell selection one step.", "Bewegt die Zellauswahl um einen Schritt."))
        .action_describe("select-left", semio_ui_locale::LocalizedLabel::native("Moves the cell selection one step.", "Bewegt die Zellauswahl um einen Schritt."))
        .action_describe("select-up", semio_ui_locale::LocalizedLabel::native("Moves the cell selection one step.", "Bewegt die Zellauswahl um einen Schritt."))
        .action_describe("select-down", semio_ui_locale::LocalizedLabel::native("Moves the cell selection one step.", "Bewegt die Zellauswahl um einen Schritt."))
        .action_describe("select-back", semio_ui_locale::LocalizedLabel::native("Moves the cell selection one step.", "Bewegt die Zellauswahl um einen Schritt."))
        .action_describe("select-front", semio_ui_locale::LocalizedLabel::native("Moves the cell selection one step.", "Bewegt die Zellauswahl um einen Schritt."))
        .action_describe("extend-right", semio_ui_locale::LocalizedLabel::native("Adds the next cell in that direction to the selection.", "Nimmt die nächste Zelle in dieser Richtung in die Auswahl auf."))
        .action_describe("extend-left", semio_ui_locale::LocalizedLabel::native("Adds the next cell in that direction to the selection.", "Nimmt die nächste Zelle in dieser Richtung in die Auswahl auf."))
        .action_describe("extend-up", semio_ui_locale::LocalizedLabel::native("Adds the next cell in that direction to the selection.", "Nimmt die nächste Zelle in dieser Richtung in die Auswahl auf."))
        .action_describe("extend-down", semio_ui_locale::LocalizedLabel::native("Adds the next cell in that direction to the selection.", "Nimmt die nächste Zelle in dieser Richtung in die Auswahl auf."))
        .action_describe("extend-back", semio_ui_locale::LocalizedLabel::native("Adds the next cell in that direction to the selection.", "Nimmt die nächste Zelle in dieser Richtung in die Auswahl auf."))
        .action_describe("extend-front", semio_ui_locale::LocalizedLabel::native("Adds the next cell in that direction to the selection.", "Nimmt die nächste Zelle in dieser Richtung in die Auswahl auf."))
        .action_describe("pin-candidate-1", semio_ui_locale::LocalizedLabel::native("Pins candidate 1 of the current cell on the selection.", "Heftet Kandidat 1 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-2", semio_ui_locale::LocalizedLabel::native("Pins candidate 2 of the current cell on the selection.", "Heftet Kandidat 2 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-3", semio_ui_locale::LocalizedLabel::native("Pins candidate 3 of the current cell on the selection.", "Heftet Kandidat 3 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-4", semio_ui_locale::LocalizedLabel::native("Pins candidate 4 of the current cell on the selection.", "Heftet Kandidat 4 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-5", semio_ui_locale::LocalizedLabel::native("Pins candidate 5 of the current cell on the selection.", "Heftet Kandidat 5 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-6", semio_ui_locale::LocalizedLabel::native("Pins candidate 6 of the current cell on the selection.", "Heftet Kandidat 6 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-7", semio_ui_locale::LocalizedLabel::native("Pins candidate 7 of the current cell on the selection.", "Heftet Kandidat 7 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-8", semio_ui_locale::LocalizedLabel::native("Pins candidate 8 of the current cell on the selection.", "Heftet Kandidat 8 der aktuellen Zelle an die Auswahl an."))
        .action_describe("pin-candidate-9", semio_ui_locale::LocalizedLabel::native("Pins candidate 9 of the current cell on the selection.", "Heftet Kandidat 9 der aktuellen Zelle an die Auswahl an."))
        .action_describe("set-active-tile", semio_ui_locale::LocalizedLabel::native("Arms the tile the grid window's Pin utility places; only this window's state changes, not the document.", "Wählt die Kachel, die das Hilfsmittel Anheften im Rasterfenster setzt; nur der Zustand dieses Fensters ändert sich, nicht das Dokument."))
        .action_describe("pick-cell", semio_ui_locale::LocalizedLabel::native("Applies the grid window's armed utility to one cell given as x:y:z: Pin fixes the armed tile there, Mask carves the cell out, Select changes nothing.", "Wendet das gewählte Hilfsmittel des Rasterfensters auf eine als x:y:z angegebene Zelle an: Anheften setzt die gewählte Kachel, Ausblenden nimmt die Zelle heraus, Auswählen ändert nichts."))
        .action_describe("setActiveExample", semio_ui_locale::LocalizedLabel::native("Replaces the whole document (grid, cell sizes, tiles, rules, pins, masks, seed and solver settings) with one of the plugin's bundled 3D grid examples, by example id.", "Ersetzt das gesamte Dokument (Raster, Zellgrößen, Kacheln, Regeln, Anheftungen, Ausblendungen, Startwert und Löser-Einstellungen) durch eines der mitgelieferten 3D-Raster-Beispiele, anhand der Beispiel-Id."))
        .action_describe("solve", semio_ui_locale::LocalizedLabel::native("Starts the fill tool run that fills the 3D grid from its tiles, rules, pins and masks; the result is a preview in the grid window and does not change the document.", "Startet den Füll-Werkzeuglauf, der das 3D-Raster aus Kacheln, Regeln, Anheftungen und Ausblendungen füllt; das Ergebnis ist eine Vorschau im Rasterfenster und ändert das Dokument nicht."))
        .command(grid3d_media_command("exportMedia", "Export…", "Exportieren …", semio_plugin::ActionKind::View))
        .command_args("exportMedia", vec![semio_plugin::ActionArgDef::select("format", semio_ui_locale::LocalizedLabel::native("Format", "Format"), ["glb", "gltf", "obj", "stl", "ply", "png", "json", "txt"].into_iter().map(|format| semio_plugin::ActionArgOption::new(format, semio_ui_locale::LocalizedLabel::native(format, format))).collect()).required()])
        .command(grid3d_media_command("loadMediaRequest", "Import…", "Importieren …", semio_plugin::ActionKind::View))
        .command(semio_plugin::CommandDefinition { in_palette: false, ..grid3d_media_command("importMediaFile", "Import File", "Datei importieren", semio_plugin::ActionKind::Mutation) })
        .action_destructive("importMediaFile")
        .action_interactive_job("exportMedia", semio_framework::InteractiveJobClassification::Migrated)
        .action_interactive_job("loadMediaRequest", semio_framework::InteractiveJobClassification::Migrated)
        .action_interactive_job("importMediaFile", semio_framework::InteractiveJobClassification::Migrated)
        .action_describe("exportMedia", semio_ui_locale::LocalizedLabel::native("Downloads the grid as the preview shows it (glb, gltf, obj, stl, ply, png; one mesh per placed tile, unsolved places left out with a notice) or the whole problem (json, txt); the document does not change.", "Lädt das Raster so herunter, wie die Vorschau es zeigt (glb, gltf, obj, stl, ply, png; ein Netz je platzierter Kachel, ungelöste Stellen mit Hinweis ausgelassen), oder das ganze Problem (json, txt); das Dokument ändert sich nicht."))
        .action_describe("loadMediaRequest", semio_ui_locale::LocalizedLabel::native("Opens a file picker for a json or txt problem file, which then replaces this document.", "Öffnet die Dateiauswahl für eine JSON- oder txt-Problemdatei, die dann dieses Dokument ersetzt."))
        .action_describe("importMediaFile", semio_ui_locale::LocalizedLabel::native("Takes the opened problem file and replaces the whole document with it as one undoable step; mesh and picture files are not read, because they carry no slots or rules.", "Übernimmt die geöffnete Problemdatei und ersetzt damit das ganze Dokument in einem rückgängig machbaren Schritt; Netz- und Bilddateien werden nicht gelesen, weil sie weder Plätze noch Regeln enthalten."))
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
        export_stdio_kinds: crate::schema::snapshot::WFC_GRID3D_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: crate::schema::snapshot::WFC_GRID3D_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems2

#[cfg(test)]
#[path="🧪️tests/🔬️render-source/🦀️.rs"]
mod render_source_laws;

#[cfg(test)]
#[path="🧪️tests/🎞️mounted-run/🦀️.rs"]
mod mounted_run_laws;

