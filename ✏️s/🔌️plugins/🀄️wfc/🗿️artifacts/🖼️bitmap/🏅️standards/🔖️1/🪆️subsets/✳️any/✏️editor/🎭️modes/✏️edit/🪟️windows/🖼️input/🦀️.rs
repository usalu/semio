//! 🖼️ Bitmap editor — the INPUT window: the authored sample bitmap, painted directly. A canvas-2d
//! surface whose layers are run-merged pixel rectangles filled with the document's own palette
//! colours, so what the pane shows is the exact index buffer the overlapping model will learn from.
//!
//! Why canvas-2d and not paint-2d: `Paint2dScene`'s host contract is a raster DOCUMENT (layer tree
//! plus base64 PNG assets in `assetsJson`), which would force this artifact to carry a PNG encoder
//! purely to display a palette-indexed buffer it already holds exactly. The canvas host's own layer
//! record renders a filled path with an explicit `fill.color`, which reproduces palette indices
//! byte-for-byte with no encoder at all.

use crate::editor::bitmap::modes::edit::windows::input::config::BitmapInputWindowConfig;
use crate::editor::bitmap::modes::edit::windows::output::board::{append_layers, board_layers, Board};
use crate::editor::bitmap::transient::BitmapTransient;
use crate::editor::bitmap::{interaction, propagation};
use crate::protocol::DomainSelection;
use crate::BitmapSnapshot;
use semio_plugin::scene_surface;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionKind;
use semio_plugin::ArgSchema;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const WFC_BITMAP_WINDOW_INPUT: &str = "wfc-bitmap-input";
pub const BODY_KEY: &str = "wfc.bitmap.input";
const SURFACE_ID: &str = "wfc.bitmap.input";
//#endregion 🔖️Constants

//#region 🖱️Canvas
/// 🪪️ Whether a dispatched `surfaceId` names THIS pane — the published id, or the `window:<window-kind-id>` the React
/// host stamps its scene nodes with.
pub fn owns_surface(surface_id: &str) -> bool {
    surface_id == SURFACE_ID || surface_id.ends_with(WFC_BITMAP_WINDOW_INPUT)
}

/// 🖱️ The pointer and camera verbs both canvas hosts dispatch at a `Canvas2d` surface unprompted. Every bitmap pane
/// declares them, or the shell refuses each hover with `undeclared-action`; on the input pane they drive the brush.
/// A press can fill a region and a release commits the stroke, so those two are mutations.
pub fn canvas_actions() -> Vec<ActionDefinition> {
    let canvas = |id: &str, label: LocalizedLabel| ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(id, label, ActionKind::View) };
    vec![
        ActionDefinition { kind: ActionKind::Mutation, ..canvas("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Leinwand gedrückt")) },
        canvas("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Leinwand bewegt")),
        ActionDefinition { kind: ActionKind::Mutation, ..canvas("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Leinwand losgelassen")) },
        canvas("canvasDoubleClick", LocalizedLabel::native("Canvas Double Click", "Leinwand-Doppelklick")),
        canvas("setCamera", LocalizedLabel::native("Sync Camera", "Kamera abgleichen")),
    ]
}
//#endregion 🖱️Canvas

//#region 🔖️ActionArgs
/// 📝️ A brush stroke's arguments: its sampled cells in drawing order (each `{x, y}`), and an optional palette
/// colour that defaults to the window's armed one. The host gesture protocol (`phase`, `reason`) is not a palette
/// argument.
fn stroke_args() -> Vec<ActionArgDef> {
    let mut points = ActionArgDef::text("points", LocalizedLabel::native("Stroke Points", "Strichpunkte")).required();
    points.schema = ArgSchema::Array {
        items: Box::new(ArgSchema::Object { fields: vec![ActionArgDef::index("x", LocalizedLabel::native("X", "X")).required(), ActionArgDef::index("y", LocalizedLabel::native("Y", "Y")).required()] }),
        min_items: Some(1),
        max_items: Some(crate::mutations::BITMAP_STROKE_MAXIMUM_POINTS as u32),
    };
    vec![points, ActionArgDef::index("color", LocalizedLabel::native("Colour", "Farbe"))]
}

/// 📍️ One input cell — the eyedropper's arguments.
fn cell_args() -> Vec<ActionArgDef> {
    vec![ActionArgDef::index("x", LocalizedLabel::native("X", "X")).required(), ActionArgDef::index("y", LocalizedLabel::native("Y", "Y")).required()]
}

/// 🪣️ One input cell plus an optional palette colour that defaults to the window's armed one — the flood fill's arguments.
fn fill_args() -> Vec<ActionArgDef> {
    let mut args = cell_args();
    args.push(ActionArgDef::index("color", LocalizedLabel::native("Colour", "Farbe")));
    args
}

/// 🎨️ One palette entry — index plus the four 0..255 channels.
fn palette_color_args() -> Vec<ActionArgDef> {
    vec![
        ActionArgDef::number("index", LocalizedLabel::native("Index", "Index")).required().default_value(&0.0),
        ActionArgDef::number("r", LocalizedLabel::native("Red", "Rot")).required().default_value(&0.0),
        ActionArgDef::number("g", LocalizedLabel::native("Green", "Grün")).required().default_value(&0.0),
        ActionArgDef::number("b", LocalizedLabel::native("Blue", "Blau")).required().default_value(&0.0),
        ActionArgDef::number("a", LocalizedLabel::native("Alpha", "Alpha")).required().default_value(&255.0),
    ]
}
//#endregion 🔖️ActionArgs

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `crate::editor::bitmap::create_bitmap_editor`.
pub fn definition() -> WindowKindDefinition {
    let mut definition = WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_BITMAP_WINDOW_INPUT.into(),
        label: LocalizedLabel::native("Input", "Eingabe"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "image".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: vec![semio_plugin::UtilityRef::new(super::utilities::brush::UTILITY_ID)],
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    };
    definition.actions.extend([
        ActionDefinition {
            args: vec![ActionArgDef::number("index", LocalizedLabel::native("Colour", "Farbe")).required().default_value(&0.0)],
            ..ActionDefinition::bounded_catalog("set-active-color", LocalizedLabel::native("Set Active Colour", "Aktive Farbe setzen"), ActionKind::Mutation)
        },
        ActionDefinition { args: stroke_args(), ..ActionDefinition::bounded_catalog("paint-stroke", LocalizedLabel::native("Paint Stroke", "Strich malen"), ActionKind::Mutation) },
        ActionDefinition { args: cell_args(), ..ActionDefinition::bounded_catalog("pick-color", LocalizedLabel::native("Pick Colour", "Farbe aufnehmen"), ActionKind::Mutation) },
        ActionDefinition { args: fill_args(), ..ActionDefinition::bounded_catalog("fill-region", LocalizedLabel::native("Fill Region", "Fläche füllen"), ActionKind::Mutation) },
    ]);
    definition.actions.extend(canvas_actions());
    for action in &mut definition.actions {
        action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    definition
}

/// 🧱️ The whole-artifact verbs of this window: commands every window of the artifact resolves, every one `Migrated`.
pub fn commands() -> Vec<CommandDefinition> {
    let mut commands = vec![
        CommandDefinition {
            args: vec![
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&0.0),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&0.0),
                ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required().default_value(&1.0),
                ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required().default_value(&1.0),
                ActionArgDef::text("pixels", LocalizedLabel::native("Pixels (base64)", "Pixel (Base64)")).required(),
            ],
            ..CommandDefinition::bounded_catalog("set-input-pixels", LocalizedLabel::native("Paint Pixels", "Pixel malen"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required().default_value(&16.0),
                ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required().default_value(&16.0),
            ],
            ..CommandDefinition::bounded_catalog("resize-input", LocalizedLabel::native("Resize Input", "Eingabe skalieren"), "document", ActionKind::Mutation)
        },
        CommandDefinition { args: palette_color_args(), ..CommandDefinition::bounded_catalog("add-palette-color", LocalizedLabel::native("Add Palette Colour", "Palettenfarbe hinzufügen"), "document", ActionKind::Mutation) },
        CommandDefinition { args: palette_color_args(), ..CommandDefinition::bounded_catalog("change-palette-color", LocalizedLabel::native("Change Palette Colour", "Palettenfarbe ändern"), "document", ActionKind::Mutation) },
        CommandDefinition {
            args: vec![ActionArgDef::number("index", LocalizedLabel::native("Index", "Index")).required().default_value(&0.0)],
            ..CommandDefinition::bounded_catalog("remove-palette-color", LocalizedLabel::native("Remove Palette Colour", "Palettenfarbe entfernen"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::number("patternSize", LocalizedLabel::native("Pattern Size", "Mustergröße")).required().default_value(&3.0),
                ActionArgDef::number("symmetry", LocalizedLabel::native("Symmetry", "Symmetrie")).required().default_value(&8.0),
                ActionArgDef::toggle("periodicInput", LocalizedLabel::native("Periodic Input", "Periodische Eingabe")).default_value(&true),
                ActionArgDef::number("ground", LocalizedLabel::native("Ground", "Boden")),
            ],
            ..CommandDefinition::bounded_catalog("change-model", LocalizedLabel::native("Change Model", "Modell ändern"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![ActionArgDef::number("seed", LocalizedLabel::native("Seed", "Startwert")).required().default_value(&1.0)],
            ..CommandDefinition::bounded_catalog("change-seed", LocalizedLabel::native("Change Seed", "Startwert ändern"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::select("heuristic", LocalizedLabel::native("Heuristic", "Zellwahl"), vec![
                    ActionArgOption::new("weighted-entropy", LocalizedLabel::native("Weighted entropy", "Gewichtete Entropie")),
                    ActionArgOption::new("mrv", LocalizedLabel::native("Fewest options first", "Wenigste Optionen zuerst")),
                    ActionArgOption::new("scanline", LocalizedLabel::native("Scanline", "Zeilenweise")),
                ]).required().default_value(&"weighted-entropy".to_string()),
                ActionArgDef::number("maxBacktracks", LocalizedLabel::native("Backtrack budget (empty = unlimited)", "Rücksprungbudget (leer = unbegrenzt)")),
                ActionArgDef::select("restart", LocalizedLabel::native("Restart schedule", "Neustartplan"), vec![
                    ActionArgOption::new("never", LocalizedLabel::native("Never", "Nie")),
                    ActionArgOption::new("fixed", LocalizedLabel::native("Fixed", "Fest")),
                    ActionArgOption::new("geometric", LocalizedLabel::native("Geometric", "Geometrisch")),
                    ActionArgOption::new("luby", LocalizedLabel::native("Luby", "Luby-Folge")),
                ]).required().default_value(&"never".to_string()),
                ActionArgDef::number("restartBase", LocalizedLabel::native("Restart base", "Neustart-Basis")),
                ActionArgDef::number("restartFactor", LocalizedLabel::native("Restart factor", "Neustart-Faktor")),
                ActionArgDef::number("maxAttempts", LocalizedLabel::native("Attempts", "Versuche")).required().default_value(&1.0),
            ],
            ..CommandDefinition::bounded_catalog("change-solver", LocalizedLabel::native("Change Solver", "Löser ändern"), "document", ActionKind::Mutation)
        }
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔎️ Linked views reach back into the sample for at most this many selected output pixels.
const LINKED_MAXIMUM_PIXELS: usize = 256;

/// 🔗️ The marks over the sample: selected sample pixels and palette colours, and where the remaining patterns of the selected output pixels come from.
pub fn linked_board(document: &BitmapSnapshot, transient: &BitmapTransient, revision: Option<[u8; 32]>, selection: Option<&DomainSelection>) -> Board {
    let (width, height) = (document.input.width, document.input.height);
    let mut board = Board { width, height, ..Default::default() };
    let samples = interaction::selected_samples(selection);
    let colors = interaction::selected_colors(selection);
    let indices = document.input.indices().unwrap_or_default();
    board.selected = samples.iter().filter(|(x, y)| *x < width && *y < height).map(|(x, y)| y * width + x).collect();
    board.selected.extend(indices.iter().enumerate().filter(|(_, color)| colors.contains(&u32::from(**color))).map(|(index, _)| index as u32));
    let pixels = interaction::selected_pixels(document, selection);
    if !pixels.is_empty() && pixels.len() <= LINKED_MAXIMUM_PIXELS {
        let assigned = propagation::shown_assignment(document, transient, revision);
        if let Some(found) = propagation::candidates(document, assigned.as_deref(), revision) {
            board.linked = propagation::linked_samples(document, &found, &pixels).into_iter().map(|(x, y)| y * width + x).collect();
        }
    }
    board
}

/// 🖱️ Without this record a canvas host keeps the secondary button for itself and the colour pick never arrives.
const POINTER_META: &str = r#"{"role":"meta","secondaryPresses":true}"#;

/// 🗂️ The layer list of the sample: the pointer record first, then the painted pixels and the linked marks over them.
pub fn input_layers(document: &BitmapSnapshot, board: &Board, zoom: f64) -> String {
    let indices = document.input.indices().unwrap_or_default();
    let painted = crate::bitmap_layers_json("in", document.input.width, document.input.height, &document.input.palette, &indices, &[]);
    let layers = append_layers(painted, board_layers(board, zoom));
    let rest = layers.strip_prefix('[').unwrap_or("]");
    let separator = if rest.starts_with(']') { "" } else { "," };
    format!("[{POINTER_META}{separator}{rest}")
}

/// 🎬️ Encodes the authored sample behind the semantic surface contract. A document whose pixel
/// buffer does not decode renders as an EMPTY layer list rather than a plausible-looking wrong
/// image — the honest answer while the only way to reach that state is a hand-edited file.
pub fn render(document: &BitmapSnapshot, config: &BitmapInputWindowConfig, locale: semio_ui_locale::Locale, transient: &BitmapTransient, revision: Option<[u8; 32]>, selection: Option<&DomainSelection>) -> UiAssemblyResult<BuiltNode> {
    let layers = input_layers(document, &linked_board(document, transient, revision, selection), config.zoom);
    let scene = Canvas2dScene::base(f64::from(document.input.width) * 0.5, f64::from(document.input.height) * 0.5, config.zoom, layers);
    scene_surface(SURFACE_ID, ContractSurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Input", "Eingabe"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
