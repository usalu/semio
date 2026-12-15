//! 👁️ Bitmap viewer — the `view` mode: the same 50/50 row the editor uses, so a document reads the
//! same way whichever surface opened it.

use crate::viewer::bitmap::modes::view::windows::{input, output};
use semio_plugin::{create_default_layout, Axis};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ModeDefinition;
use semio_plugin::WindowLayout;

pub const WFC_BITMAP_MODE_VIEW: &str = "view";

//#region 🔖️Definition
/// 🧱️ Stitched into the viewer manifest by `crate::viewer::bitmap::create_bitmap_viewer`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: WFC_BITMAP_MODE_VIEW.into(), label: LocalizedLabel::native("View", "Ansicht"), icon_id: "eye".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ A row split, 50/50.
pub fn layout() -> WindowLayout {
    create_default_layout(&[input::WFC_BITMAP_VIEW_WINDOW_INPUT.into(), output::WFC_BITMAP_VIEW_WINDOW_OUTPUT.into()], Axis::Horizontal, Some(&[0.5, 0.5]), Some(&["Input".into(), "Output".into()]))
}
//#endregion 🔖️Definition

//#region 🧩️ArtifactItems3
pub mod artifact_items_3 {
use crate::{schema::snapshot::BitmapColor, schema::snapshot::BitmapPinnedPixel};

//#region 🎨️CanvasLayers
/// 🚚️ Bounds the allocation and paint cost of the run-merged bitmap sample.
/// Authored pin markers travel through the addressed canvas layer resource.
pub const BITMAP_LAYERS_JSON_BUDGET_BYTES: usize = 24 * 1024;

/// 🎨️ Builds one canvas-2d layer list for a palette-indexed bitmap: a background rectangle for the
/// whole extent, one filled path per horizontal run of equal indices, and one outlined marker per
/// pinned cell. Shared by both surfaces from the ARTIFACT root so the read-only viewer never has to
/// import through the editor to draw the same pixels.
///
/// An empty `indices` slice draws the extent and the pins only — the honest rendering of an output
/// nobody has collapsed yet, and the reason a window is never structurally empty.
pub fn bitmap_layers_json(prefix: &str, width: u32, height: u32, palette: &[BitmapColor], indices: &[u8], pins: &[BitmapPinnedPixel]) -> String {
    let mut block = 1u32;
    loop {
        let last = block >= width.max(height).max(1);
        if let Some(layers) = layers_within(prefix, width, height, palette, indices, block, (!last).then_some(BITMAP_LAYERS_JSON_BUDGET_BYTES)) {
            let mut text = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(layers));
            let mut markers = bitmap_pin_layers(prefix, width, height, palette, pins).peekable();
            if markers.peek().is_some() {
                text.pop();
                for marker in markers {
                    text.push(',');
                    text.push_str(&semio_framework_pack_json::to_string(&marker));
                }
                text.push(']');
            }
            return text;
        }
        block *= 2;
    }
}

pub fn bitmap_rect_layer(id: &str, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) -> semio_framework_pack_json::Value {
    let segments = semio_framework_pack_json::array(vec![
        semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from("move")), ("to".to_string(), semio_framework_pack_json::array(vec![semio_framework_pack_json::Value::from(x), semio_framework_pack_json::Value::from(y)]))]),
        semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from("line")), ("to".to_string(), semio_framework_pack_json::array(vec![semio_framework_pack_json::Value::from(x + w), semio_framework_pack_json::Value::from(y)]))]),
        semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from("line")), ("to".to_string(), semio_framework_pack_json::array(vec![semio_framework_pack_json::Value::from(x + w), semio_framework_pack_json::Value::from(y + h)]))]),
        semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from("line")), ("to".to_string(), semio_framework_pack_json::array(vec![semio_framework_pack_json::Value::from(x), semio_framework_pack_json::Value::from(y + h)]))]),
        semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from("close"))]),
    ]);
    let fill = semio_framework_pack_json::object([
        ("kind".to_string(), semio_framework_pack_json::Value::from("solid")),
        ("color".to_string(), semio_framework_pack_json::array(color.iter().map(|channel| semio_framework_pack_json::Value::from(*channel)).collect::<Vec<_>>())),
    ]);
    semio_framework_pack_json::object([("id".to_string(), semio_framework_pack_json::Value::from(id)), ("kind".to_string(), semio_framework_pack_json::Value::from("path")), ("segments".to_string(), segments), ("fill".to_string(), fill)])
}

pub fn bitmap_layers_at_block(prefix: &str, width: u32, height: u32, palette: &[BitmapColor], indices: &[u8], pins: &[BitmapPinnedPixel], block: u32) -> Vec<semio_framework_pack_json::Value> {
    let mut layers = layers_within(prefix, width, height, palette, indices, block, None).unwrap_or_default();
    layers.extend(bitmap_pin_layers(prefix, width, height, palette, pins));
    layers
}

/// 🧮️ The run layers of one block size, abandoned as soon as their serialized size passes `budget` — a block size
/// that cannot fit costs at most the budget, never the whole bitmap.
fn layers_within(prefix: &str, width: u32, height: u32, palette: &[BitmapColor], indices: &[u8], block: u32, budget: Option<usize>) -> Option<Vec<semio_framework_pack_json::Value>> {
    let mut layers = vec![bitmap_rect_layer(&format!("{prefix}-extent"), 0.0, 0.0, f64::from(width), f64::from(height), [0.09, 0.10, 0.12, 1.0])];
    let mut spent = budget.map(|_| semio_framework_pack_json::to_string(&layers[0]).len());
    let cells = (width as usize) * (height as usize);
    if indices.len() == cells {
        for y in (0..height).step_by(block as usize) {
            let mut x = 0u32;
            while x < width {
                let index = indices[(y * width + x) as usize];
                let mut run = block.min(width - x);
                while x + run < width && indices[(y * width + x + run) as usize] == index {
                    run += block.min(width - x - run);
                }
                if let Some(color) = palette.get(usize::from(index)) {
                    let layer = bitmap_rect_layer(&format!("{prefix}-{x}-{y}"), f64::from(x), f64::from(y), f64::from(run), f64::from(block.min(height - y)), color.to_unit_rgba());
                    if let (Some(limit), Some(total)) = (budget, spent.as_mut()) {
                        *total += semio_framework_pack_json::to_string(&layer).len() + 1;
                        if *total + 2 > limit {
                            return None;
                        }
                    }
                    layers.push(layer);
                }
                x += run;
            }
        }
    }
    Some(layers)
}

/// 🧷️ Projects the exact authored pin coordinates and colors in their persisted order.
fn bitmap_pin_layers<'a>(prefix: &'a str, width: u32, height: u32, palette: &'a [BitmapColor], pins: &'a [BitmapPinnedPixel]) -> impl Iterator<Item = semio_framework_pack_json::Value> + 'a {
    pins.iter().filter(move |pin| pin.x < width && pin.y < height).map(move |pin| {
        let color = palette.get(pin.color as usize).map_or([1.0, 1.0, 1.0, 1.0], |color| color.to_unit_rgba());
        bitmap_rect_layer(&format!("{prefix}-pin-{}-{}", pin.x, pin.y), f64::from(pin.x) + 0.2, f64::from(pin.y) + 0.2, 0.6, 0.6, color)
    })
}
//#endregion 🎨️CanvasLayers
}
//#endregion 🧩️ArtifactItems3
