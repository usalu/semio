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
pub fn canvas_actions() -> Vec<ActionDefinition> {
    let canvas = |id: &str, label: LocalizedLabel| ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(id, label, ActionKind::View) };
    vec![
        canvas("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Leinwand-Zeiger gedrückt")),
        canvas("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Leinwand-Zeiger bewegt")),
        canvas("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Leinwand-Zeiger gelöst")),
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
            args: vec![ActionArgDef::number("seed", LocalizedLabel::native("Seed", "Seed")).required().default_value(&1.0)],
            ..CommandDefinition::bounded_catalog("change-seed", LocalizedLabel::native("Change Seed", "Seed ändern"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::select("heuristic", LocalizedLabel::native("Heuristic", "Heuristik"), vec![
                    ActionArgOption::new("weighted-entropy", LocalizedLabel::native("Weighted entropy", "Gewichtete Entropie")),
                    ActionArgOption::new("mrv", LocalizedLabel::native("Fewest options first", "Wenigste Optionen zuerst")),
                    ActionArgOption::new("scanline", LocalizedLabel::native("Scanline", "Zeilenweise")),
                ]).required().default_value(&"weighted-entropy".to_string()),
                ActionArgDef::number("maxBacktracks", LocalizedLabel::native("Backtrack budget (empty = unlimited)", "Rücksprungbudget (leer = unbegrenzt)")),
                ActionArgDef::select("restart", LocalizedLabel::native("Restart schedule", "Neustartplan"), vec![
                    ActionArgOption::new("never", LocalizedLabel::native("Never", "Nie")),
                    ActionArgOption::new("fixed", LocalizedLabel::native("Fixed", "Fest")),
                    ActionArgOption::new("geometric", LocalizedLabel::native("Geometric", "Geometrisch")),
                    ActionArgOption::new("luby", LocalizedLabel::native("Luby", "Luby")),
                ]).required().default_value(&"never".to_string()),
                ActionArgDef::number("restartBase", LocalizedLabel::native("Restart base", "Neustart-Basis")),
                ActionArgDef::number("restartFactor", LocalizedLabel::native("Restart factor", "Neustart-Faktor")),
                ActionArgDef::number("maxAttempts", LocalizedLabel::native("Attempts", "Versuche")).required().default_value(&1.0),
            ],
            ..CommandDefinition::bounded_catalog("change-solver", LocalizedLabel::native("Change Solver", "Solver ändern"), "document", ActionKind::Mutation)
        }
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎬️ Encodes the authored sample behind the semantic surface contract. A document whose pixel
/// buffer does not decode renders as an EMPTY layer list rather than a plausible-looking wrong
/// image — the honest answer while the only way to reach that state is a hand-edited file.
pub fn render(document: &BitmapSnapshot, config: &BitmapInputWindowConfig, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let indices = document.input.indices().unwrap_or_default();
    let layers = crate::bitmap_layers_json("in", document.input.width, document.input.height, &document.input.palette, &indices, &[]);
    let scene = Canvas2dScene::base(0.0, 0.0, config.zoom, layers);
    scene_surface(SURFACE_ID, ContractSurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Input", "Eingabe"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
