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
/// 🚚️ Bounds the allocation and paint cost of the run-merged bitmap sample; every bundled sample and output is drawn pixel for pixel below it.
/// Authored pin markers travel through the addressed canvas layer resource.
pub const BITMAP_LAYERS_JSON_BUDGET_BYTES: usize = 192 * 1024;

/// 🎨️ Builds one canvas-2d layer list for a palette-indexed bitmap: a background rectangle for the
/// whole extent, one filled path per palette colour holding the horizontal runs of equal indices, and
/// one marker per pinned cell. Shared by both surfaces from the ARTIFACT root so the read-only viewer never has to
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
    filled_path_layer(id, rect_segments(x, y, w, h).into(), color)
}

/// 🟦️ The closed outline of one rectangle.
fn rect_segments(x: f64, y: f64, w: f64, h: f64) -> [semio_framework_pack_json::Value; 5] {
    let point = |kind: &str, x: f64, y: f64| semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from(kind)), ("to".to_string(), semio_framework_pack_json::array(vec![semio_framework_pack_json::Value::from(x), semio_framework_pack_json::Value::from(y)]))]);
    [point("move", x, y), point("line", x + w, y), point("line", x + w, y + h), point("line", x, y + h), semio_framework_pack_json::object([("kind".to_string(), semio_framework_pack_json::Value::from("close"))])]
}

/// 🖌️ One path layer of `segments` in one solid colour.
fn filled_path_layer(id: &str, segments: Vec<semio_framework_pack_json::Value>, color: [f64; 4]) -> semio_framework_pack_json::Value {
    let fill = semio_framework_pack_json::object([
        ("kind".to_string(), semio_framework_pack_json::Value::from("solid")),
        ("color".to_string(), semio_framework_pack_json::array(color.iter().map(|channel| semio_framework_pack_json::Value::from(*channel)).collect::<Vec<_>>())),
    ]);
    semio_framework_pack_json::object([("id".to_string(), semio_framework_pack_json::Value::from(id)), ("kind".to_string(), semio_framework_pack_json::Value::from("path")), ("segments".to_string(), semio_framework_pack_json::array(segments)), ("fill".to_string(), fill)])
}

pub fn bitmap_layers_at_block(prefix: &str, width: u32, height: u32, palette: &[BitmapColor], indices: &[u8], pins: &[BitmapPinnedPixel], block: u32) -> Vec<semio_framework_pack_json::Value> {
    let mut layers = layers_within(prefix, width, height, palette, indices, block, None).unwrap_or_default();
    layers.extend(bitmap_pin_layers(prefix, width, height, palette, pins));
    layers
}

/// 🧮️ The extent and one path per palette colour holding its runs at one block size, abandoned as soon as the runs'
/// serialized size passes `budget` — a block size that cannot fit costs at most the budget, never the whole bitmap.
fn layers_within(prefix: &str, width: u32, height: u32, palette: &[BitmapColor], indices: &[u8], block: u32, budget: Option<usize>) -> Option<Vec<semio_framework_pack_json::Value>> {
    let mut layers = vec![bitmap_rect_layer(&format!("{prefix}-extent"), 0.0, 0.0, f64::from(width), f64::from(height), [0.09, 0.10, 0.12, 1.0])];
    let mut runs: std::collections::BTreeMap<u8, Vec<semio_framework_pack_json::Value>> = std::collections::BTreeMap::new();
    let mut spent = 0usize;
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
                if usize::from(index) < palette.len() {
                    let segments = rect_segments(f64::from(x), f64::from(y), f64::from(run), f64::from(block.min(height - y)));
                    if let Some(limit) = budget {
                        spent += segments.iter().map(|segment| semio_framework_pack_json::to_string(segment).len() + 1).sum::<usize>();
                        if spent > limit {
                            return None;
                        }
                    }
                    runs.entry(index).or_default().extend(segments);
                }
                x += run;
            }
        }
    }
    layers.extend(runs.into_iter().map(|(index, segments)| filled_path_layer(&format!("{prefix}-color-{index}"), segments, palette[usize::from(index)].to_unit_rgba())));
    Some(layers)
}

/// 🧷️ Projects the exact authored pin coordinates and colors in their persisted order.
fn bitmap_pin_layers<'a>(prefix: &'a str, width: u32, height: u32, palette: &'a [BitmapColor], pins: &'a [BitmapPinnedPixel]) -> impl Iterator<Item = semio_framework_pack_json::Value> + 'a {
    pins.iter().filter(move |pin| pin.x < width && pin.y < height).map(move |pin| {
        let color = palette.get(pin.color as usize).map_or([1.0, 1.0, 1.0, 1.0], |color| color.to_unit_rgba());
        let mut marker = filled_path_layer(&format!("{prefix}-pin-{}-{}", pin.x, pin.y), rect_segments(f64::from(pin.x) + 0.2, f64::from(pin.y) + 0.2, 0.6, 0.6).into(), color);
        if let semio_framework_pack_json::Value::Object(fields) = &mut marker {
            fields.insert("stroke".to_string(), pin_outline(color));
        }
        marker
    })
}

/// 🔲️ A thin black or white outline, whichever stands out: a pin marker has the colour of the pixel it pins.
fn pin_outline(color: [f64; 4]) -> semio_framework_pack_json::Value {
    let ink = if 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2] > 0.4 { 0.0 } else { 1.0 };
    semio_framework_pack_json::object([
        ("color".to_string(), semio_framework_pack_json::array([ink, ink, ink, 1.0].map(semio_framework_pack_json::Value::from).to_vec())),
        ("width".to_string(), semio_framework_pack_json::Value::from(1.0)),
        ("screenSpace".to_string(), semio_framework_pack_json::Value::from(true)),
    ])
}
//#endregion 🎨️CanvasLayers
}
//#endregion 🧩️ArtifactItems3
