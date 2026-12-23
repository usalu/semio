//! 🧵️ The paint-2d on-canvas text field: the published overlay opens the shell's canvas text field, and the typed draft is
//! broken into lines, given caret stops and painted in the shell face, because the raster engine paints no draft.
use semio_renderer_wgpu_engine_registry::engine_surface_registry::engine_camera_from_json;
use semio_renderer_wgpu_scene_state::{canvas_text_clock_ms, canvas_text_draft, canvas_text_quads, canvas_text_sync};
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_declaration::ui::UiComponentSceneNode;
use semio_ui_draw_contract::DrawList;
use semio_ui_scene_plane::{TextOverlay, TextOverlayAlign, TextOverlayLine, TextOverlayStop};
use semio_ui_text::{FontAtlas, TextFace};
use semio_ui_theme::geometry::Rect;
use semio_ui_theme::Rgba;
use semio_ui_wgpu_input::InputState;
use std::ops::Range;

/// 📏️ The smallest and largest pixel size a draft glyph is rasterised at before it is scaled to the field.
const GLYPH_PIXELS: (f64, f64) = (8.0, 96.0);
const SELECTION_ALPHA: f32 = 0.35;

/// 🧾️ One laid-out line of the draft: its bytes in the value and its caret stops.
struct DraftLine {
    bytes: Range<usize>,
    line: TextOverlayLine,
}

fn rows(value: &str, width: Option<f64>, advance: &mut dyn FnMut(Option<char>, char) -> f64) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    let mut offset = 0;
    for paragraph in value.split('\n') {
        let (mut start, mut used, mut space, mut previous) = (0, 0.0, None, None);
        for (index, scalar) in paragraph.char_indices() {
            let mut step = advance(previous, scalar);
            if !scalar.is_whitespace() && index > start && width.is_some_and(|width| used + step > width) {
                let end = space.filter(|end| *end > start).unwrap_or(index);
                rows.push(offset + start..offset + end);
                (start, space, previous, used) = (end, None, None, 0.0);
                for carried in paragraph[start..index].chars() {
                    used += advance(previous, carried);
                    previous = Some(carried);
                }
                step = advance(previous, scalar);
            }
            used += step;
            previous = Some(scalar);
            if scalar.is_whitespace() {
                space = Some(index + scalar.len_utf8());
            }
        }
        rows.push(offset + start..offset + paragraph.len());
        offset += paragraph.len() + 1;
    }
    rows
}

/// 🧵️ Breaks `value` as the field shows it: at line breaks, and at spaces inside a boxed field's `width`. Trailing
/// spaces hang outside the alignment, `advance` measures one scalar after the one before it on its line.
fn layout(value: &str, overlay: &TextOverlay, advance: &mut dyn FnMut(Option<char>, char) -> f64) -> Vec<DraftLine> {
    let height = overlay.style.font_size * overlay.style.line_height;
    let (mut byte, mut units) = (0, 0_u32);
    rows(value, overlay.width, advance)
        .into_iter()
        .enumerate()
        .map(|(index, bytes)| {
            units += value[byte..bytes.start].encode_utf16().count() as u32;
            byte = bytes.start;
            let mut stops = vec![TextOverlayStop { offset: units, x: 0.0, frame: None }];
            let (mut offset, mut x, mut inked, mut previous) = (units, 0.0, 0.0, None);
            for scalar in value[bytes.clone()].chars() {
                x += advance(previous, scalar);
                offset += scalar.len_utf16() as u32;
                previous = Some(scalar);
                if !scalar.is_whitespace() {
                    inked = x;
                }
                stops.push(TextOverlayStop { offset, x, frame: None });
            }
            let left = match (overlay.style.align, overlay.width) {
                (TextOverlayAlign::Start, _) => 0.0,
                (TextOverlayAlign::Center, None) => -inked / 2.0,
                (TextOverlayAlign::Center, Some(width)) => (width - inked) / 2.0,
                (TextOverlayAlign::End, None) => -inked,
                (TextOverlayAlign::End, Some(width)) => width - inked,
            };
            stops.iter_mut().for_each(|stop| stop.x += left);
            DraftLine { bytes, line: TextOverlayLine { top: index as f64 * height, height, stops } }
        })
        .collect()
}

/// 🖌️ Lays the typed `value` out and paints its glyphs under `matrix`, the field's screen placement; also answers whether
/// the draw list had room.
fn paint_draft(value: &str, overlay: &TextOverlay, matrix: [f64; 6], draw: &mut DrawList, atlas: &mut FontAtlas) -> (Vec<TextOverlayLine>, bool) {
    let [a, b, c, d, e, f] = matrix;
    let size = overlay.style.font_size;
    let pixels = (size * a.hypot(b)).clamp(GLYPH_PIXELS.0, GLYPH_PIXELS.1) as f32;
    let factor = size / f64::from(pixels);
    let mut pair = String::new();
    let mut advance = |previous: Option<char>, scalar: char| {
        pair.clear();
        let before = previous.map_or(0.0, |previous| {
            pair.push(previous);
            atlas.measure_text(&pair, pixels).0
        });
        pair.push(scalar);
        f64::from(atlas.measure_text(&pair, pixels).0 - before) * factor
    };
    let lines = layout(value, overlay, &mut advance);
    let fits = draw.try_reserve_retained_items(value.len() + 8).is_ok();
    if fits {
        let [red, green, blue, alpha] = overlay.style.color.map(|channel| channel as f32);
        let color = Rgba::new(red, green, blue, alpha);
        let matrix = [a * factor, b * factor, c * factor, d * factor, e, f].map(|value| value as f32);
        for DraftLine { bytes, line } in &lines {
            let Some(left) = line.stops.first() else { continue };
            let baseline = line.top + (line.height - size) / 2.0 + size * 0.8;
            let origin = ((left.x / factor) as f32, (baseline / factor) as f32);
            semio_ui_wgpu_widget_kit::draw_text_face_affine_on(draw, atlas, TextFace::Sans, &value[bytes.clone()], origin, pixels, color, matrix);
        }
    }
    (lines.into_iter().map(|line| line.line).collect(), fits)
}

/// 🔤️ Opens, paints and closes the field one paint-2d canvas publishes: the draft, then the selection, composition and
/// caret quads. `false` when the draw list is full.
pub fn canvas_text_paint2d(scene: &UiComponentSceneNode, bounds: Rect, draw: &mut DrawList, atlas: &mut FontAtlas, input: &mut InputState<ActionDescriptor>, accent: Rgba) -> bool {
    let Some(paint) = scene.paint_2d.as_ref() else { return true };
    let published = paint.text_edit.as_ref().and_then(|overlay| serde_json::to_value(overlay).ok());
    let camera = engine_camera_from_json(&paint.camera_json).map_or([0.0, 0.0, 1.0], |(x, y, zoom)| [x, y, zoom]);
    canvas_text_sync(&scene.controller_id, &scene.surface_id, published.as_ref(), camera, [bounds.x, bounds.y, bounds.w, bounds.h].map(f64::from), input);
    let painted = canvas_text_draft(&scene.surface_id, |value, overlay, matrix| paint_draft(value, overlay, matrix, draw, atlas)).unwrap_or(true);
    for (corners, [red, green, blue, alpha], caret) in canvas_text_quads(&scene.surface_id, canvas_text_clock_ms(), draw.reduced_motion()) {
        let color = if caret { Rgba::new(red as f32, green as f32, blue as f32, alpha as f32) } else { Rgba::new(accent.r, accent.g, accent.b, accent.a * SELECTION_ALPHA) };
        draw.push_triangle_fan(&corners, color);
    }
    painted
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
