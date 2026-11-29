//! 🧩 Bitmap editor — the OUTPUT window: the INFERRED bitmap, read-only. While a fill tool run is
//! live its tick payload is painted (with an explicit decided mask). Otherwise the pane reads the
//! SetSolve transient. A contradiction paints a labelled empty canvas rather than a silent black square.

use crate::editor::bitmap::modes::edit::tools::fill::{self as fill_tool, BitmapFillPayload};
use crate::editor::bitmap::modes::edit::windows::output::config::BitmapOutputWindowConfig;
use crate::editor::bitmap::transient::BitmapTransient;
use crate::schema::snapshot::{BitmapColor};
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_base64, encode_base64};
use crate::BitmapSnapshot;
use semio_plugin::scene_surface;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionDefinition;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::ToolRunView;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const WFC_BITMAP_WINDOW_OUTPUT: &str = "wfc-bitmap-output";
pub const BODY_KEY: &str = "wfc.bitmap.output";
const SURFACE_ID: &str = "wfc.bitmap.output";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧩 Stitched into the editor manifest by `crate::editor::bitmap::create_bitmap_editor`.
pub fn definition() -> WindowKindDefinition {
    let mut definition = WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_BITMAP_WINDOW_OUTPUT.into(),
        label: LocalizedLabel::native("Output", "Ausgabe"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "grid-3x3".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    };
    definition.actions.extend([
        ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("pin-preview", LocalizedLabel::native("Pin Solution", "Lösung anheften"), ActionKind::Mutation) },
        ActionDefinition::bounded_catalog("solve", LocalizedLabel::native("Solve", "Berechnen"), ActionKind::Mutation),
        ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("commit-fill-solve", LocalizedLabel::native("Commit Fill Solve", "Füllen übernehmen"), ActionKind::Mutation) },
    ]);
    definition.actions.extend(crate::editor::bitmap::modes::edit::windows::input::canvas_actions());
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
                ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required().default_value(&24.0),
                ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required().default_value(&24.0),
                ActionArgDef::toggle("periodic", LocalizedLabel::native("Periodic", "Periodisch")).default_value(&true),
            ],
            ..CommandDefinition::bounded_catalog("resize-output", LocalizedLabel::native("Resize Output", "Ausgabe skalieren"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&0.0),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&0.0),
                ActionArgDef::number("color", LocalizedLabel::native("Colour", "Farbe")).required().default_value(&0.0),
            ],
            ..CommandDefinition::bounded_catalog("pin-pixel", LocalizedLabel::native("Pin Pixel", "Pixel anheften"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&0.0),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&0.0),
            ],
            ..CommandDefinition::bounded_catalog("unpin-pixel", LocalizedLabel::native("Unpin Pixel", "Pixel lösen"), "document", ActionKind::Mutation)
        }
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎬️ Encodes the inferred bitmap behind the semantic surface contract. A live fill payload wins over
/// the finished SetSolve cache. A cached solve whose extent no longer matches the document's own
/// output spec is DISCARDED rather than reshaped.
pub fn render(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<&ToolRunView>, current_revision: Option<[u8; 32]>, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let scene = Canvas2dScene::base(0.0, 0.0, config.zoom, render_layers_fingerprint(document, transient, config, tool_run, current_revision));
    scene_surface(SURFACE_ID, ContractSurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Output", "Ausgabe"), None)
}

/// 🏃️ Non-terminal fill run whose tick payload still decodes.
pub fn live_fill_payload(tool_run: Option<&ToolRunView>) -> Option<BitmapFillPayload> {
    let run = tool_run.filter(|run| run.tool_id == fill_tool::TOOL_ID && !run.state.is_terminal())?;
    let bytes = run.payload.as_ref()?;
    let text = std::str::from_utf8(bytes).ok()?;
    BitmapFillPayload::decode_json(text)
}

/// 🎨 Paint decided cells, then the burst. A collapse paints its colour even before the cell is
/// singleton. A discard paints that tried colour as a marker, including when the search has already
/// undone it, so the thinking stays on screen.
pub fn layers_from_fill_payload(document: &BitmapSnapshot, payload: &BitmapFillPayload, pins: &[crate::schema::snapshot::BitmapPinnedPixel]) -> String {
    let (indices, mask) = payload.render_indices();
    let cells = (payload.width as usize).saturating_mul(payload.height as usize);
    if indices.len() != cells || mask.len() != cells || payload.width == 0 {
        return crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &[], pins);
    }
    let mut palette = document.input.palette.clone();
    let empty = u8::try_from(palette.len()).unwrap_or(u8::MAX);
    palette.push(BitmapColor { r: 0, g: 0, b: 0, a: 0 });
    let discard = u8::try_from(palette.len()).unwrap_or(u8::MAX);
    palette.push(BitmapColor { r: 255, g: 40, b: 160, a: 255 });
    let mut painted = vec![empty; cells];
    for (index, decided) in mask.iter().enumerate() {
        if *decided {
            painted[index] = indices[index];
        }
    }
    let mut markers = pins.to_vec();
    if !payload.done {
        let mut undone = vec![false; cells];
        for event in &payload.trace {
            let index = event.index as usize;
            if index >= cells {
                continue;
            }
            if event.color <= u32::from(u8::MAX) {
                painted[index] = event.color as u8;
            }
            undone[index] = event.discarded;
        }
        for (index, discarded) in undone.iter().enumerate() {
            if *discarded {
                let x = index as u32 % payload.width;
                let y = index as u32 / payload.width;
                markers.push(crate::schema::snapshot::BitmapPinnedPixel { x, y, color: u32::from(discard) });
            }
        }
    }
    crate::bitmap_layers_json("out", payload.width, payload.height, &palette, &painted, &markers)
}

/// 🩺 Contradiction answer: extent plus a distinct overlay id the empty canvas does not carry.
pub fn contradiction_layers(document: &BitmapSnapshot, pins: &[crate::schema::snapshot::BitmapPinnedPixel]) -> String {
    let mut layers = crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &[], pins);
    if layers.ends_with(']') {
        layers.pop();
        if layers.len() > 1 && !layers.ends_with('[') {
            layers.push(',');
        }
        layers.push_str(r#"{"id":"out-contradiction","kind":"path","segments":[],"fill":{"kind":"solid","color":[0.85,0.2,0.2,0.35]}}]"#);
    }
    layers
}

/// 🧷️ Reconstructs a complete authored output without treating holes or conflicting pins as pixels.
fn complete_pinned_indices(document: &BitmapSnapshot) -> Option<Vec<u8>> {
    let width = document.output.width as usize;
    let count = width.checked_mul(document.output.height as usize)?;
    if count == 0 || document.pinned.len() != count {
        return None;
    }
    let mut indices = vec![0; count];
    let mut seen = vec![false; count];
    for pin in &document.pinned {
        if pin.x >= document.output.width || pin.y >= document.output.height || pin.color as usize >= document.input.palette.len() {
            return None;
        }
        let index = pin.y as usize * width + pin.x as usize;
        if seen[index] {
            return None;
        }
        seen[index] = true;
        indices[index] = u8::try_from(pin.color).ok()?;
    }
    Some(indices)
}

/// 🧪 Layer JSON fingerprint used by tests to tell empty, partial and finished paints apart.
pub fn render_layers_fingerprint(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<&ToolRunView>, current_revision: Option<[u8; 32]>) -> String {
    let pins: &[crate::schema::snapshot::BitmapPinnedPixel] = if config.show_pins { &document.pinned } else { &[] };
    if let Some(payload) = live_fill_payload(tool_run.filter(|run| current_revision == Some(run.identity.base_revision))) {
        return layers_from_fill_payload(document, &payload, pins);
    }
    let fresh = current_revision.is_some_and(|revision| transient.source_revision == encode_base64(&revision)) && transient.output_width == document.output.width && transient.output_height == document.output.height;
    if fresh && transient.contradiction && transient.output_pixels.is_none() {
        return contradiction_layers(document, pins);
    }
    let indices = if fresh { transient.output_pixels.as_deref().and_then(decode_base64) } else { None }.or_else(|| complete_pinned_indices(document)).unwrap_or_default();
    crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &indices, pins)
}
//#endregion 🔖️Render

//#region 🧪Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪Tests
