//! 🎛️ Command surface of the WFC bitmap editor: the command vocabulary with its wire ids and tool ids and the argument bridge that turns declared action arguments into commands. See [`super`].

use super::*;

/// 🪪️ This editor's controller id — the address every retained tool key is qualified under.
pub const BITMAP_EDITOR_CONTROLLER_ID: &str = "s.wfc.bitmap@1/*#editor";

//#region 🔖️Command
/// ✏️ The editor's typed command channel — one variant per real `BitmapMutation` kind an editor UI
/// can trigger, plus the non-document verbs this file's own doc comment accounts for. Row order IS
/// the binary variant ordinal: appending is safe, reordering is a wire-format break.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum BitmapEditorCommand {
    #[dsl(key = "change-seed")]
    ChangeSeed { seed: u64 },
    #[dsl(key = "change-solver")]
    ChangeSolver { heuristic: String, max_backtracks: Option<u64>, restart: String, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32 },
    #[dsl(key = "resize-input")]
    ResizeInput { width: u32, height: u32 },
    #[dsl(key = "set-input-pixels")]
    SetInputPixels { x: u32, y: u32, width: u32, height: u32, #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")] pixels: Vec<u8> },
    #[dsl(key = "add-palette-color")]
    AddPaletteColor { index: usize, r: u32, g: u32, b: u32, a: u32 },
    #[dsl(key = "change-palette-color")]
    ChangePaletteColor { index: usize, r: u32, g: u32, b: u32, a: u32 },
    #[dsl(key = "remove-palette-color")]
    RemovePaletteColor { index: usize },
    #[dsl(key = "resize-output")]
    ResizeOutput { width: u32, height: u32, periodic: bool },
    #[dsl(key = "change-model")]
    ChangeModel { pattern_size: u32, symmetry: u32, periodic_input: bool, ground: Option<u32> },
    #[dsl(key = "pin-cells")]
    PinCells { cells: Vec<String>, color: u32 },
    #[dsl(key = "pin-candidate")]
    PinCandidate { slot: u32 },
    #[dsl(key = "restrict-cells")]
    RestrictCells { cells: Vec<String>, colors: Vec<u32> },
    #[dsl(key = "release-cells")]
    ReleaseCells { cells: Vec<String> },
    #[dsl(key = "keep-preview")]
    KeepPreview { cells: Vec<String>, pixels: Option<String>, contradiction: bool },
    #[dsl(key = "collapse-selected")]
    CollapseSelected { cells: Vec<String> },
    #[dsl(key = "select-step")]
    SelectStep { action: String },
    #[dsl(key = "select-all-cells")]
    SelectAllCells,
    #[dsl(key = "set-active-color")]
    SetActiveColor { index: u32 },
    #[dsl(key = "paint-stroke")]
    PaintStroke { xs: Vec<u32>, ys: Vec<u32>, color: Option<u32>, phase: Option<String>, reason: Option<String> },
    #[dsl(key = "solve")]
    Solve,
    #[dsl(key = "commit-fill-solve")]
    CommitFillSolve { pixels: String, decided: String, contradiction: bool, width: u32, height: u32, source_revision: String, part: u32, parts: u32 },
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    /// 🖱️ A canvas press in world coordinates: on the input surface a primary press opens a brush stroke, with alt it selects sample pixels.
    #[dsl(key = "canvasPointerDown")]
    CanvasPointerDown { surface_id: String, world_x: Option<f64>, world_y: Option<f64>, button: u32, shift: bool, toggle: bool, alt: bool },
    /// 🖱️ A batch of canvas samples in world coordinates: streams the open brush stroke, a hover otherwise.
    #[dsl(key = "canvasPointerMove")]
    CanvasPointerMove { surface_id: String, world_xs: Vec<f64>, world_ys: Vec<f64> },
    /// 🖱️ A canvas release in world coordinates: commits the open brush stroke, or selects the output pixels of the click or
    /// marquee. `press_dx`/`press_dy` lead from the release back to the press in surface pixels.
    #[dsl(key = "canvasPointerUp")]
    CanvasPointerUp { surface_id: String, world_x: Option<f64>, world_y: Option<f64>, cancelled: bool, shift: bool, toggle: bool, press_dx: Option<f64>, press_dy: Option<f64> },
    /// 🖱️ A canvas double click: declared so it is never refused, inert on every bitmap pane.
    #[dsl(key = "canvasDoubleClick")]
    CanvasDoubleClick,
    /// 🎥️ The canvas host's debounced camera echo, kept per output window so a marquee maps to the pixels the user sees.
    #[dsl(key = "setCamera")]
    SyncCamera { surface_id: String, x: Option<f64>, y: Option<f64>, zoom: Option<f64> },
    /// 💧️ Arms the palette colour under one input cell as the window's brush colour.
    #[dsl(key = "pick-color")]
    PickColor { x: u32, y: u32 },
    /// 🪣️ Floods the 4-connected input region around one cell with a palette colour, the armed one when absent.
    #[dsl(key = "fill-region")]
    FillRegion { x: u32, y: u32, color: Option<u32> },
    /// 📤️ Downloads the document or the solved output in one format.
    #[dsl(key = "exportMedia")]
    ExportMedia { format: String },
    /// 📂️ Opens the host's file picker.
    #[dsl(key = "loadMediaRequest")]
    LoadMediaRequest,
    /// 📥️ Imports one opened or dropped file.
    #[dsl(key = "importMediaFile")]
    ImportMediaFile { name: String, payload: String },
}

impl protocol::OpBinary for BitmapEditorCommand {
    /// 🎯️ The typed tool ids this command channel generates. WITHOUT this the trait default
    /// (`["typed-command"]`) makes `validate_tool_job_rows` compute an EMPTY expected set and every
    /// bounded-first-step proof below is rejected with `interactive-job.catalog-authority`.
    const TOOL_JOB_IDS: &'static [&'static str] = BITMAP_TOOL_IDS;
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🏷️ Every manifest action id this editor dispatches, in `BitmapEditorCommand` row order. The
/// `#[dsl(key)]` spelling IS the manifest action id for every document/gesture verb; only
/// `setActiveExample` is a framework-owned camelCase id (the shell's navbar picker dispatches that
/// exact string).
pub const BITMAP_TOOL_IDS: &[&str] = &[
    "change-seed",
    "change-solver",
    "resize-input",
    "set-input-pixels",
    "add-palette-color",
    "change-palette-color",
    "remove-palette-color",
    "resize-output",
    "change-model",
    "pin-cells",
    "pin-candidate-1",
    "pin-candidate-2",
    "pin-candidate-3",
    "pin-candidate-4",
    "pin-candidate-5",
    "pin-candidate-6",
    "pin-candidate-7",
    "pin-candidate-8",
    "pin-candidate-9",
    "restrict-cells",
    "release-cells",
    "keep-preview",
    "collapse-selected",
    "select-left",
    "select-right",
    "select-up",
    "select-down",
    "extend-left",
    "extend-right",
    "extend-up",
    "extend-down",
    "select-all-cells",
    "set-active-color",
    "paint-stroke",
    "solve",
    "commit-fill-solve",
    "setActiveExample",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "canvasDoubleClick",
    "setCamera",
    "pick-color",
    "fill-region",
    "exportMedia",
    "loadMediaRequest",
    "importMediaFile",
];

/// 🏷️ The manifest action id one command was declared under — command-log labelling and the
/// registry's kind-discipline lookup both read it.
pub fn bitmap_command_id(command: &BitmapEditorCommand) -> &'static str {
    match command {
        BitmapEditorCommand::ChangeSeed { .. } => "change-seed",
        BitmapEditorCommand::ChangeSolver { .. } => "change-solver",
        BitmapEditorCommand::ResizeInput { .. } => "resize-input",
        BitmapEditorCommand::SetInputPixels { .. } => "set-input-pixels",
        BitmapEditorCommand::AddPaletteColor { .. } => "add-palette-color",
        BitmapEditorCommand::ChangePaletteColor { .. } => "change-palette-color",
        BitmapEditorCommand::RemovePaletteColor { .. } => "remove-palette-color",
        BitmapEditorCommand::ResizeOutput { .. } => "resize-output",
        BitmapEditorCommand::ChangeModel { .. } => "change-model",
        BitmapEditorCommand::PinCells { .. } => "pin-cells",
        BitmapEditorCommand::PinCandidate { slot } => output::CANDIDATE_IDS[((*slot).clamp(1, 9) - 1) as usize],
        BitmapEditorCommand::RestrictCells { .. } => "restrict-cells",
        BitmapEditorCommand::ReleaseCells { .. } => "release-cells",
        BitmapEditorCommand::KeepPreview { .. } => "keep-preview",
        BitmapEditorCommand::CollapseSelected { .. } => "collapse-selected",
        BitmapEditorCommand::SelectStep { action } => output::STEP_ACTIONS.iter().map(|(id, ..)| *id).find(|id| id == action).unwrap_or(output::STEP_ACTIONS[0].0),
        BitmapEditorCommand::SelectAllCells => "select-all-cells",
        BitmapEditorCommand::SetActiveColor { .. } => "set-active-color",
        BitmapEditorCommand::PaintStroke { .. } => "paint-stroke",
        BitmapEditorCommand::Solve => "solve",
        BitmapEditorCommand::CommitFillSolve { .. } => "commit-fill-solve",
        BitmapEditorCommand::SetActiveExample { .. } => "setActiveExample",
        BitmapEditorCommand::CanvasPointerDown { .. } => "canvasPointerDown",
        BitmapEditorCommand::CanvasPointerMove { .. } => "canvasPointerMove",
        BitmapEditorCommand::CanvasPointerUp { .. } => "canvasPointerUp",
        BitmapEditorCommand::CanvasDoubleClick => "canvasDoubleClick",
        BitmapEditorCommand::SyncCamera { .. } => "setCamera",
        BitmapEditorCommand::PickColor { .. } => "pick-color",
        BitmapEditorCommand::FillRegion { .. } => "fill-region",
        BitmapEditorCommand::ExportMedia { .. } => "exportMedia",
        BitmapEditorCommand::LoadMediaRequest => "loadMediaRequest",
        BitmapEditorCommand::ImportMediaFile { .. } => "importMediaFile",
    }
}

/// 🎛️ Converts the solver command's selection tokens into the document's typed settings.
pub fn command_solver(heuristic: &str, max_backtracks: Option<u64>, restart: &str, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32) -> Option<crate::schema::snapshot::BitmapSolver> {
    use crate::schema::snapshot::{BitmapHeuristic, BitmapRestart, BitmapRestartKind, BitmapSolver};
    Some(BitmapSolver {
        heuristic: BitmapHeuristic::parse(heuristic)?,
        max_backtracks,
        restart: BitmapRestart { kind: BitmapRestartKind::parse(restart)?, base: restart_base, factor: restart_factor },
        max_attempts,
    })
}

impl BitmapEditorCommand {
    /// 🖱️ The brush pointer event a canvas verb on the INPUT surface carries; `None` for every other command and for a
    /// pointer verb on another pane.
    pub fn brush_pointer(&self) -> Option<BitmapBrushPointer> {
        let world = |x: &Option<f64>, y: &Option<f64>| x.zip(*y).map(|(x, y)| [x, y]);
        match self {
            Self::CanvasPointerDown { surface_id, world_x, world_y, button, alt: false, .. } if input::owns_surface(surface_id) => Some(BitmapBrushPointer::Down { world: world(world_x, world_y), button: *button }),
            Self::CanvasPointerMove { surface_id, world_xs, world_ys } if input::owns_surface(surface_id) => Some(BitmapBrushPointer::Move { samples: world_xs.iter().zip(world_ys).map(|(x, y)| [*x, *y]).collect() }),
            Self::CanvasPointerUp { surface_id, world_x, world_y, cancelled, .. } if input::owns_surface(surface_id) => Some(BitmapBrushPointer::Up { world: world(world_x, world_y), cancelled: *cancelled }),
            _ => None,
        }
    }
}
//#endregion 🔖️Command

//#region 🌉️ActionBridge
/// 🌉️ Host args → typed command. `VcsArtifactApp::dispatch_action` resolves EVERY host action
/// through this function, and the trait default answers a hard `app.command.unsupported` fault — so
/// an editor without this bridge has a complete, correctly classified, completely dead action roster.
pub(super) mod args_bridge {
    use super::{output, BitmapEditorCommand, Fault};
    use semio_plugin::{FaultCode, FaultOrigin};

    fn field<'a>(args: Option<&'a semio_framework_value::DslValue>, key: &str) -> Option<&'a semio_framework_value::DslValue> {
        args?.get(key)
    }

    /// 🔤️ A string arg — also accepts a number, so a select whose option ids are numeric reads the
    /// same whether the host sends `"3"` or `3`.
    fn text(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<String> {
        let value = field(args, key)?;
        value.as_str().map(str::to_owned).or_else(|| value.as_u64().map(|number| number.to_string())).or_else(|| value.as_i64().map(|number| number.to_string())).or_else(|| value.as_f64().map(|number| number.to_string()))
    }

    /// 🔢️ A numeric arg — also accepts a numeric string, which is how select-sourced numbers arrive.
    fn number(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<f64> {
        let value = field(args, key)?;
        value.as_f64().or_else(|| value.as_str()?.parse().ok())
    }

    fn flag(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<bool> {
        let value = field(args, key)?;
        value.as_bool().or_else(|| value.as_str()?.parse().ok())
    }

    /// 🌍️ A canvas move's world samples — `worldSamples` (`[x, y]` pairs, oldest first), else its one `worldX` /
    /// `worldY` — split into two coordinate columns; a malformed pair is skipped.
    fn world_samples(args: Option<&semio_framework_value::DslValue>) -> (Vec<f64>, Vec<f64>) {
        let pairs: Vec<(f64, f64)> = match field(args, "worldSamples").and_then(semio_framework_value::DslValue::as_array) {
            Some(rows) => rows.iter().filter_map(|row| match row.as_array() {
                Some([x, y]) => x.as_f64().zip(y.as_f64()),
                _ => None,
            }).collect(),
            None => number(args, "worldX").zip(number(args, "worldY")).into_iter().collect(),
        };
        pairs.into_iter().unzip()
    }

    /// 📍️ The stroke points of a `paint-stroke` dispatch — each `{x, y}` or `[x, y]`, non-negative whole cells —
    /// split into the command's two coordinate columns; absent points are an empty stroke.
    fn points(args: Option<&semio_framework_value::DslValue>) -> Result<(Vec<u32>, Vec<u32>), Fault> {
        let invalid = || Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid"), "paint-stroke points must be {x, y} or [x, y] pairs of non-negative whole cells / Strichpunkte müssen {x, y}- oder [x, y]-Paare nicht negativer ganzer Zellen sein");
        let cell = |value: Option<&semio_framework_value::DslValue>| value.and_then(semio_framework_value::DslValue::as_f64).filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0 && *value <= f64::from(u32::MAX)).map(|value| value as u32);
        let Some(rows) = field(args, "points") else { return Ok((Vec::new(), Vec::new())) };
        let rows = rows.as_array().ok_or_else(invalid)?;
        let mut columns = (Vec::with_capacity(rows.len()), Vec::with_capacity(rows.len()));
        for row in rows {
            let (x, y) = match row.as_array() {
                Some([x, y]) => (cell(Some(x)), cell(Some(y))),
                Some(_) => (None, None),
                None => (cell(row.get("x")), cell(row.get("y"))),
            };
            columns.0.push(x.ok_or_else(invalid)?);
            columns.1.push(y.ok_or_else(invalid)?);
        }
        Ok(columns)
    }

    /// 🧭️ The `cell` ids an action names; absent or null is empty, anything but text is refused.
    fn ids(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<Vec<String>, Fault> {
        match field(args, key) {
            None | Some(semio_framework_value::DslValue::Null) => Ok(Vec::new()),
            Some(value) => value.as_array().and_then(|rows| rows.iter().map(|row| row.as_str().map(str::to_owned)).collect()).ok_or_else(|| refused("wfc.bitmap.arg.invalid", key)),
        }
    }

    fn numbers(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<Vec<u32>, Fault> {
        let rows = field(args, key).and_then(semio_framework_value::DslValue::as_array).ok_or_else(|| refused("wfc.bitmap.arg.missing", key))?;
        rows.iter().map(|row| row.as_u64().or_else(|| row.as_f64().filter(|number| *number >= 0.0 && number.fract() == 0.0).map(|number| number as u64)).and_then(|number| u32::try_from(number).ok()).ok_or_else(|| refused("wfc.bitmap.arg.invalid", key))).collect()
    }

    /// 🖱️ The press of a locally previewed drag relative to its release, both in surface pixels.
    fn press_offset(args: Option<&semio_framework_value::DslValue>) -> Option<(f64, f64)> {
        let press = field(args, "path")?.as_array()?.first()?.as_array()?;
        let [x, y] = press else { return None };
        Some((x.as_f64()? - number(args, "x")?, y.as_f64()? - number(args, "y")?))
    }

    fn unknown(action: &str) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new("app.command.unsupported"), format!("wfc bitmap has no command for action '{action}' / WFC-Bitmap kennt keinen Befehl für die Aktion '{action}'"))
    }

    /// 🚫️ A refused action argument — absent or malformed — answered by name so the shell shows the localized notice instead of acting on a guess.
    fn refused(code: &'static str, key: &str) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new(code), code).with_param("arg", key)
    }

    /// 🔢️ A required whole non-negative argument: a JSON integer, or an integer string, never rounded through a float.
    fn whole<T: TryFrom<u64>>(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<T, Fault> {
        let value = field(args, key).filter(|value| !matches!(value, semio_framework_value::DslValue::Null)).ok_or_else(|| refused("wfc.bitmap.arg.missing", key))?;
        let exact = value.as_u64().or_else(|| value.as_str().and_then(|text| text.trim().parse::<u64>().ok())).or_else(|| value.as_f64().filter(|number| number.is_finite() && *number >= 0.0 && number.fract() == 0.0 && *number <= 9_007_199_254_740_991.0).map(|number| number as u64));
        exact.and_then(|number| T::try_from(number).ok()).ok_or_else(|| refused("wfc.bitmap.arg.invalid", key))
    }

    fn required_flag(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<bool, Fault> {
        flag(args, key).ok_or_else(|| refused(if field(args, key).is_some() { "wfc.bitmap.arg.invalid" } else { "wfc.bitmap.arg.missing" }, key))
    }

    /// 🔢️ An optional whole argument: absent, `null` and the empty string all mean "not set"; anything else must be a whole number.
    fn optional_whole<T: TryFrom<u64>>(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<Option<T>, Fault> {
        match field(args, key) {
            None | Some(semio_framework_value::DslValue::Null) => Ok(None),
            Some(value) if value.as_str().is_some_and(|text| text.trim().is_empty()) => Ok(None),
            Some(_) => whole::<T>(args, key).map(Some),
        }
    }

    /// 🔢️ An optional decimal argument with the same "not set" spellings as [`optional_whole`], finite when present.
    fn optional_decimal(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<Option<f64>, Fault> {
        match field(args, key) {
            None | Some(semio_framework_value::DslValue::Null) => Ok(None),
            Some(value) if value.as_str().is_some_and(|text| text.trim().is_empty()) => Ok(None),
            Some(_) => number(args, key).filter(|value| value.is_finite()).map(Some).ok_or_else(|| refused("wfc.bitmap.arg.invalid", key)),
        }
    }

    /// 🎛️ A required select token that must be one of the known spellings.
    fn token(args: Option<&semio_framework_value::DslValue>, key: &str, known: fn(&str) -> bool) -> Result<String, Fault> {
        let value = required_text(args, key)?;
        if known(&value) { Ok(value) } else { Err(refused("wfc.bitmap.arg.invalid", key)) }
    }

    fn required_text(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<String, Fault> {
        text(args, key).ok_or_else(|| refused("wfc.bitmap.arg.missing", key))
    }

    /// 🌱️ The ground: a palette index, or an explicit `null` that switches it off; an absent key is refused, never read as "clear".
    fn ground(args: Option<&semio_framework_value::DslValue>) -> Result<Option<u32>, Fault> {
        match field(args, "ground") {
            None => Err(refused("wfc.bitmap.arg.missing", "ground")),
            Some(semio_framework_value::DslValue::Null) => Ok(None),
            Some(_) => whole::<u32>(args, "ground").map(Some),
        }
    }

    pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<BitmapEditorCommand, Fault> {
        let u32_or = |key: &str, fallback: u32| number(args, key).map_or(fallback, |value| value.max(0.0) as u32);
        let bool_or = |key: &str, fallback: bool| flag(args, key).unwrap_or(fallback);
        Ok(match action {
            "change-seed" => BitmapEditorCommand::ChangeSeed { seed: whole(args, "seed")? },
            "change-solver" => BitmapEditorCommand::ChangeSolver {
                heuristic: token(args, "heuristic", |value| crate::schema::snapshot::BitmapHeuristic::parse(value).is_some())?,
                max_backtracks: optional_whole(args, "maxBacktracks")?,
                restart: token(args, "restart", |value| crate::schema::snapshot::BitmapRestartKind::parse(value).is_some())?,
                restart_base: optional_whole(args, "restartBase")?,
                restart_factor: optional_decimal(args, "restartFactor")?,
                max_attempts: whole(args, "maxAttempts")?,
            },
            "resize-input" => BitmapEditorCommand::ResizeInput { width: whole(args, "width")?, height: whole(args, "height")? },
            "set-input-pixels" => BitmapEditorCommand::SetInputPixels {
                x: whole(args, "x")?,
                y: whole(args, "y")?,
                width: whole(args, "width")?,
                height: whole(args, "height")?,
                pixels: crate::standards::v1::subsets::any::io::text::snapshot::decode_pixel_text(&required_text(args, "pixels")?).map_err(|error| Fault::from(error.to_string()))?,
            },
            "add-palette-color" => BitmapEditorCommand::AddPaletteColor { index: whole(args, "index")?, r: whole(args, "r")?, g: whole(args, "g")?, b: whole(args, "b")?, a: whole(args, "a")? },
            "change-palette-color" => BitmapEditorCommand::ChangePaletteColor { index: whole(args, "index")?, r: whole(args, "r")?, g: whole(args, "g")?, b: whole(args, "b")?, a: whole(args, "a")? },
            "remove-palette-color" => BitmapEditorCommand::RemovePaletteColor { index: whole(args, "index")? },
            "resize-output" => BitmapEditorCommand::ResizeOutput { width: whole(args, "width")?, height: whole(args, "height")?, periodic: required_flag(args, "periodic")? },
            "change-model" => BitmapEditorCommand::ChangeModel { pattern_size: whole(args, "patternSize")?, symmetry: whole(args, "symmetry")?, periodic_input: required_flag(args, "periodicInput")?, ground: ground(args)? },
            "pin-cells" => BitmapEditorCommand::PinCells { cells: ids(args, "cells")?, color: whole(args, "color")? },
            digit if output::CANDIDATE_IDS.contains(&digit) => BitmapEditorCommand::PinCandidate { slot: output::CANDIDATE_IDS.iter().zip(1..).find(|(id, _)| **id == digit).map_or(1, |(_, slot)| slot) },
            "restrict-cells" => BitmapEditorCommand::RestrictCells { cells: ids(args, "cells")?, colors: numbers(args, "colors")? },
            "release-cells" => BitmapEditorCommand::ReleaseCells { cells: ids(args, "cells")? },
            "keep-preview" => BitmapEditorCommand::KeepPreview { cells: ids(args, "cells")?, pixels: text(args, "pixels"), contradiction: bool_or("contradiction", false) },
            "collapse-selected" => BitmapEditorCommand::CollapseSelected { cells: ids(args, "cells")? },
            step if output::STEP_ACTIONS.iter().any(|(id, ..)| *id == step) => BitmapEditorCommand::SelectStep { action: step.to_string() },
            "select-all-cells" => BitmapEditorCommand::SelectAllCells,
            "pick-color" => BitmapEditorCommand::PickColor { x: whole(args, "x")?, y: whole(args, "y")? },
            "fill-region" => BitmapEditorCommand::FillRegion { x: whole(args, "x")?, y: whole(args, "y")?, color: match field(args, "color") { None => None, Some(_) => Some(whole(args, "color")?) } },
            "set-active-color" => BitmapEditorCommand::SetActiveColor { index: whole(args, "index")? },
            "paint-stroke" => {
                let (xs, ys) = points(args)?;
                BitmapEditorCommand::PaintStroke { xs, ys, color: match field(args, "color") { None => None, Some(_) => Some(whole(args, "color")?) }, phase: text(args, "phase"), reason: text(args, "reason") }
            }
            "solve" => BitmapEditorCommand::Solve,
            "exportMedia" => BitmapEditorCommand::ExportMedia { format: text(args, "format").unwrap_or_else(|| "png".to_string()).trim().to_ascii_lowercase() },
            "loadMediaRequest" => BitmapEditorCommand::LoadMediaRequest,
            "importMediaFile" => BitmapEditorCommand::ImportMediaFile { name: required_text(args, "name").or_else(|_| required_text(args, "filename"))?, payload: required_text(args, "payload").or_else(|_| required_text(args, "contents"))? },
            "setActiveExample" => BitmapEditorCommand::SetActiveExample { example_id: text(args, "exampleId").unwrap_or_else(|| super::set_active_example::BITMAP_EXAMPLE_BOOT_ID.to_string()) },
            "commit-fill-solve" => BitmapEditorCommand::CommitFillSolve {
                pixels: text(args, "pixels").unwrap_or_default(),
                decided: text(args, "decided").unwrap_or_default(),
                contradiction: bool_or("contradiction", false),
                width: whole(args, "width")?,
                height: whole(args, "height")?,
                source_revision: required_text(args, "sourceRevision")?,
                part: whole(args, "part").unwrap_or_default(),
                parts: whole(args, "parts").unwrap_or_default(),
            },
            "canvasPointerDown" => BitmapEditorCommand::CanvasPointerDown { surface_id: text(args, "surfaceId").unwrap_or_default(), world_x: number(args, "worldX"), world_y: number(args, "worldY"), button: u32_or("button", 0), shift: bool_or("shift", false), toggle: bool_or("ctrl", false) || bool_or("meta", false), alt: bool_or("alt", false) },
            "canvasPointerMove" => {
                let (world_xs, world_ys) = world_samples(args);
                BitmapEditorCommand::CanvasPointerMove { surface_id: text(args, "surfaceId").unwrap_or_default(), world_xs, world_ys }
            }
            "canvasPointerUp" => {
                let press = press_offset(args);
                BitmapEditorCommand::CanvasPointerUp { surface_id: text(args, "surfaceId").unwrap_or_default(), world_x: number(args, "worldX"), world_y: number(args, "worldY"), cancelled: bool_or("cancelled", false), shift: bool_or("shift", false), toggle: bool_or("ctrl", false) || bool_or("meta", false), press_dx: press.map(|press| press.0), press_dy: press.map(|press| press.1) }
            }
            "canvasDoubleClick" => BitmapEditorCommand::CanvasDoubleClick,
            "setCamera" => {
                let camera = field(args, "camera");
                BitmapEditorCommand::SyncCamera { surface_id: text(args, "surfaceId").unwrap_or_default(), x: number(camera, "x"), y: number(camera, "y"), zoom: number(camera, "zoom") }
            }
            _ => return Err(unknown(action)),
        })
    }
}
//#endregion 🌉️ActionBridge
