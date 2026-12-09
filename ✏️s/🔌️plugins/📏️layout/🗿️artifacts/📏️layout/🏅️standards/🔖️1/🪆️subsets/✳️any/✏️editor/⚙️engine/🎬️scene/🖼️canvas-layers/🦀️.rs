//! 🖼️ Converts Layout display-list pieces into the host canvas layer format.

pub use super::display_list_and_hit_testing::CanvasChrome;
use serde_json::{json, Value};

pub fn rect_segments(x: f64, y: f64, width: f64, height: f64) -> Value {
    rotated_rect_segments(x, y, width, height, 0.0)
}

fn rotated_rect_segments(x: f64, y: f64, width: f64, height: f64, rotation: f64) -> Value {
    if rotation.abs() < 1.0e-6 {
        return json!([
            { "kind": "move", "to": [x, y] },
            { "kind": "line", "to": [x + width, y] },
            { "kind": "line", "to": [x + width, y + height] },
            { "kind": "line", "to": [x, y + height] },
            { "kind": "close" },
        ]);
    }
    let cx = x + width * 0.5;
    let cy = y + height * 0.5;
    let (sin, cos) = rotation.sin_cos();
    let corners = [(x, y), (x + width, y), (x + width, y + height), (x, y + height)];
    let mapped: Vec<[f64; 2]> = corners.iter().map(|(px, py)| {
        let dx = px - cx;
        let dy = py - cy;
        [cx + dx * cos - dy * sin, cy + dx * sin + dy * cos]
    }).collect();
    json!([
        { "kind": "move", "to": mapped[0] },
        { "kind": "line", "to": mapped[1] },
        { "kind": "line", "to": mapped[2] },
        { "kind": "line", "to": mapped[3] },
        { "kind": "close" },
    ])
}

fn rotate_mark_points(mark: &mut Value, cx: f64, cy: f64, rotation: f64) {
    let (sin, cos) = rotation.sin_cos();
    let Some(steps) = mark.as_array_mut() else { return };
    for step in steps {
        let Some(to) = step.get_mut("to").and_then(Value::as_array_mut) else { continue };
        if to.len() != 2 { continue }
        let x = to[0].as_f64().unwrap_or(0.0);
        let y = to[1].as_f64().unwrap_or(0.0);
        let dx = x - cx;
        let dy = y - cy;
        to[0] = json!(cx + dx * cos - dy * sin);
        to[1] = json!(cy + dx * sin + dy * cos);
    }
}


fn rotated_proxy_layer(image: &super::display_list_and_hit_testing::DisplayImage) -> Option<Value> {
    let data_url = image.proxy_data_url.as_deref()?;
    let payload = data_url.strip_prefix("data:image/png;base64,")?;
    let bytes = decode_base64(payload).ok()?;
    let source = semio_framework_pixels::decode_png(&bytes).ok()?;
    let expected = (source.width as usize).checked_mul(source.height as usize)?.checked_mul(4)?;
    if source.width == 0 || source.height == 0 || source.pixels.len() != expected {
        return None;
    }
    let x = image.x as f64;
    let y = image.y as f64;
    let width = image.width as f64;
    let height = image.height as f64;
    if width < 1.0e-6 || height < 1.0e-6 {
        return None;
    }
    let rotation = image.rotation as f64;
    let (sin, cos) = rotation.sin_cos();
    let cx = x + width * 0.5;
    let cy = y + height * 0.5;
    let corners = [(x, y), (x + width, y), (x + width, y + height), (x, y + height)];
    let mapped: Vec<(f64, f64)> = corners.iter().map(|(px, py)| {
        let dx = px - cx;
        let dy = py - cy;
        (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
    }).collect();
    let min_x = mapped.iter().map(|point| point.0).fold(f64::INFINITY, f64::min);
    let min_y = mapped.iter().map(|point| point.1).fold(f64::INFINITY, f64::min);
    let max_x = mapped.iter().map(|point| point.0).fold(f64::NEG_INFINITY, f64::max);
    let max_y = mapped.iter().map(|point| point.1).fold(f64::NEG_INFINITY, f64::max);
    let box_width = (max_x - min_x).max(1.0e-6);
    let box_height = (max_y - min_y).max(1.0e-6);
    let density_x = source.width as f64 / width;
    let density_y = source.height as f64 / height;
    let rotated_density_x = (density_x * cos).hypot(density_y * sin);
    let rotated_density_y = (density_x * sin).hypot(density_y * cos);
    let out_width = (box_width * rotated_density_x).round().clamp(1.0, 128.0) as u32;
    let out_height = (box_height * rotated_density_y).round().clamp(1.0, 128.0) as u32;
    let mut pixels = vec![0u8; (out_width as usize) * (out_height as usize) * 4];
    for row in 0..out_height {
        for column in 0..out_width {
            let sample_x = min_x + (column as f64 + 0.5) / out_width as f64 * box_width;
            let sample_y = min_y + (row as f64 + 0.5) / out_height as f64 * box_height;
            let local_x = (sample_x - cx) * cos + (sample_y - cy) * sin;
            let local_y = -(sample_x - cx) * sin + (sample_y - cy) * cos;
            let u = (local_x + width * 0.5) / width;
            let v = (local_y + height * 0.5) / height;
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            let source_x = (u * source.width as f64).min(source.width as f64 - 1.0) as u32;
            let source_y = (v * source.height as f64).min(source.height as f64 - 1.0) as u32;
            let from = ((source_y * source.width + source_x) * 4) as usize;
            let to = ((row * out_width + column) * 4) as usize;
            pixels[to..to + 4].copy_from_slice(&source.pixels[from..from + 4]);
        }
    }
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: out_width, height: out_height, pixels }).ok()?;
    Some(json!({
        "id": format!("{}.image", image.object_id),
        "kind": "image",
        "x": min_x,
        "y": min_y,
        "width": box_width,
        "height": box_height,
        "dataUrl": format!("data:image/png;base64,{}", base64_encode(&png)),
    }))
}

pub fn decode_base64(value: &str) -> Result<Vec<u8>, ()> {
    if value.len() % 4 != 0 {
        return Err(());
    }
    let mut result = Vec::with_capacity(value.len() / 4 * 3);
    for quartet in value.as_bytes().chunks_exact(4) {
        let a = base64_value(quartet[0])?;
        let b = base64_value(quartet[1])?;
        let c = base64_value(quartet[2])?;
        let d = base64_value(quartet[3])?;
        result.push(a << 2 | b >> 4);
        if c != 64 {
            result.push(b << 4 | c >> 2);
        }
        if d != 64 {
            result.push(c << 6 | d);
        }
    }
    Ok(result)
}

fn base64_value(byte: u8) -> Result<u8, ()> {
    match byte {
        b'A'..=b'Z' => Ok(byte - b'A'),
        b'a'..=b'z' => Ok(byte - b'a' + 26),
        b'0'..=b'9' => Ok(byte - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        b'=' => Ok(64),
        _ => Err(()),
    }
}

pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        out.push(TABLE[(a >> 2) as usize] as char);
        out.push(TABLE[((a & 3) << 4 | b >> 4) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((b & 15) << 2 | c >> 6) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(c & 63) as usize] as char } else { '=' });
    }
    out
}

fn stroke_segments(points: &[(f32, f32)], closed: bool) -> Value {
    let mut segments = Vec::with_capacity(points.len() + usize::from(closed));
    for (index, (x, y)) in points.iter().enumerate() {
        let kind = if index == 0 { "move" } else { "line" };
        segments.push(json!({ "kind": kind, "to": [*x as f64, *y as f64] }));
    }
    if closed {
        segments.push(json!({ "kind": "close" }));
    }
    Value::Array(segments)
}

fn push_plan_stroke(layers: &mut Vec<Value>, stroke: &super::display_list_and_hit_testing::DisplayStroke, id: String) {
    if stroke.points.len() < 2 {
        return;
    }
    layers.push(host_layer(id, &stroke_segments(&stroke.points, stroke.closed), stroke.fill, Some((stroke.color, stroke.width as f64, None))));
}

fn line_segments(x0: f64, y0: f64, x1: f64, y1: f64) -> Value {
    json!([
        { "kind": "move", "to": [x0, y0] },
        { "kind": "line", "to": [x1, y1] },
    ])
}

pub fn host_layer(id: impl Into<String>, segments: &Value, fill: Option<[f32; 4]>, stroke: Option<([f32; 4], f64, Option<[f64; 2]>)>) -> Value {
    let mut layer = json!({ "id": id.into(), "segments": segments });
    if let Some(color) = fill {
        layer["fill"] = json!({ "color": color });
    }
    if let Some((color, width, dash)) = stroke {
        let mut stroke_value = json!({ "color": color, "width": width });
        if let Some(dash) = dash {
            stroke_value["dash"] = json!(dash);
        }
        layer["stroke"] = stroke_value;
    }
    layer
}

/// 🧷️ A [`host_layer`] whose stroke is editor chrome: `screenSpace`, so it keeps its CSS pixel width at any zoom.
pub fn chrome_layer(id: impl Into<String>, segments: &Value, fill: Option<[f32; 4]>, stroke: Option<([f32; 4], f64, Option<[f64; 2]>)>) -> Value {
    screen_space_stroke(host_layer(id, segments, fill, stroke))
}

/// 📏️ Marks the stroke of an editor-chrome layer (selection, hover, guides, drop preview) as `screenSpace`: the host draws it `width` CSS pixels wide at any zoom, while document strokes keep their document width.
pub fn screen_space_stroke(mut layer: Value) -> Value {
    if let Some(stroke) = layer.get_mut("stroke").and_then(Value::as_object_mut) {
        stroke.insert("screenSpace".into(), Value::Bool(true));
    }
    layer
}

fn guide_stroke_color(kind: &str) -> [f32; 4] {
    match kind {
        "margin" => [0.75, 0.2, 0.2, 0.35],
        "column" => [0.2, 0.45, 0.85, 0.25],
        "baseline" => [0.5, 0.5, 0.5, 0.2],
        _ => [0.3, 0.3, 0.3, 0.3],
    }
}

pub fn drop_preview_fill(kind: &str) -> [f32; 4] {
    match kind {
        "rect" => [0.85, 0.88, 0.92, 0.45],
        "text" => [0.2, 0.55, 0.9, 0.25],
        "image" => [0.85, 0.45, 0.2, 0.25],
        _ => [0.5, 0.5, 0.5, 0.3],
    }
}

pub const LAYOUT_DROP_PREVIEW_WIDTH: f64 = 200.0;
pub const LAYOUT_DROP_PREVIEW_HEIGHT: f64 = 120.0;

pub(crate) fn append_piece_layers(layers:&mut Vec<Value>,piece:super::display_list_and_hit_testing::StackPiece<'_>,blueprint:bool,chrome:CanvasChrome,plan_index:&mut usize,frame_index:&mut usize){
        match piece {
            super::display_list_and_hit_testing::StackPiece::Stroke(stroke) => {
                push_plan_stroke(layers, stroke, format!("drawing.plan.{plan_index}"));
                *plan_index += 1;
            }
            super::display_list_and_hit_testing::StackPiece::FrameStroke(stroke) => {
                push_plan_stroke(layers, stroke, format!("drawing.frame.{frame_index}"));
                *frame_index += 1;
            }
            super::display_list_and_hit_testing::StackPiece::Rect(rect) => {
                let segments = rotated_rect_segments(rect.x as f64, rect.y as f64, rect.width as f64, rect.height as f64, rect.rotation as f64);
                let fill = rect.fill.as_ref().map(|color| color.0);
                let dash = (blueprint && chrome.inherited_frames && rect.inherited).then_some([4.0, 3.0]);
                let stroke = if let Some(stroke_color) = &rect.stroke {
                    let width = if rect.selected { 2.5 } else if rect.hovered { 1.75 } else { 1.0 };
                    Some((stroke_color.0, width, dash))
                } else if rect.selected && blueprint {
                    Some(([0.1, 0.45, 0.95, 1.0], 2.0, None))
                } else if rect.hovered && blueprint {
                    Some(([0.95, 0.72, 0.15, 1.0], 1.5, None))
                } else {
                    None
                };
                let layer = host_layer(rect.object_id.clone(), &segments, fill, stroke);
                layers.push(if (rect.selected || rect.hovered) && (rect.stroke.is_some() || blueprint) { screen_space_stroke(layer) } else { layer });
            }
            super::display_list_and_hit_testing::StackPiece::Image(image) => {
                let rotation = image.rotation as f64;
                let upright = rotation.abs() < 1.0e-6;
                if let Some(data_url) = &image.proxy_data_url {
                    if upright {
                        layers.push(json!({ "id": format!("{}.image", image.object_id), "kind": "image", "x": image.x, "y": image.y, "width": image.width, "height": image.height, "dataUrl": data_url }));
                        return;
                    }
                    if let Some(layer) = rotated_proxy_layer(image) {
                        layers.push(layer);
                        return;
                    }
                }
                let color = if image.placeholder { [0.92, 0.88, 0.84, 1.0] } else { [0.85, 0.85, 0.85, 1.0] };
                let segments = rotated_rect_segments(image.x as f64, image.y as f64, image.width as f64, image.height as f64, rotation);
                let stroke = image.placeholder.then_some(([0.75, 0.35, 0.2, 1.0], 1.0, None));
                layers.push(host_layer(format!("{}.image", image.object_id), &segments, Some(color), stroke));
                if !image.preview.is_empty() {
                    let x = image.x as f64;
                    let y = image.y as f64;
                    let w = image.width as f64;
                    let h = image.height as f64;
                    let cx = x + w * 0.5;
                    let cy = y + h * 0.5;
                    let mut mark = match image.preview.as_str() {
                        "page" => json!([{ "kind": "move", "to": [x + 4.0, y + h * 0.35] }, { "kind": "line", "to": [x + w - 4.0, y + h * 0.35] }, { "kind": "move", "to": [x + 4.0, y + h * 0.6] }, { "kind": "line", "to": [x + w - 4.0, y + h * 0.6] }]),
                        "stroke" => line_segments(x + 4.0, y + h - 4.0, x + w - 4.0, y + 4.0),
                        "map" => json!([{ "kind": "move", "to": [x + w * 0.5, y + 4.0] }, { "kind": "line", "to": [x + w * 0.5, y + h - 4.0] }, { "kind": "move", "to": [x + 4.0, y + h * 0.5] }, { "kind": "line", "to": [x + w - 4.0, y + h * 0.5] }]),
                        "curve" => json!([{ "kind": "move", "to": [x + 4.0, y + h - 4.0] }, { "kind": "line", "to": [x + w * 0.5, y + 4.0] }, { "kind": "line", "to": [x + w - 4.0, y + h * 0.6] }]),
                        _ => json!([{ "kind": "move", "to": [x + 4.0, y + 4.0] }, { "kind": "line", "to": [x + w - 4.0, y + h - 4.0] }, { "kind": "move", "to": [x + w - 4.0, y + 4.0] }, { "kind": "line", "to": [x + 4.0, y + h - 4.0] }]),
                    };
                    if !upright {
                        rotate_mark_points(&mut mark, cx, cy, rotation);
                    }
                    layers.push(host_layer(format!("{}.preview", image.object_id), &mark, None, Some(([0.25, 0.25, 0.28, 0.9], 1.0, None))));
                }
            }
            super::display_list_and_hit_testing::StackPiece::Text(run) => {
                if run.content.is_empty() {
                    return;
                }
                layers.push(json!({ "id": format!("{}.text", run.object_id), "kind": "text", "x": run.origin_x, "y": run.origin_y, "width": run.font_size * run.content.chars().count() as f32 * 0.6, "height": run.font_size, "text": { "content": run.content, "size": run.font_size }, "fill": { "color": run.color } }));
            }
        }
}

pub(crate) struct PageBackdropRow {
    id: &'static str,
    rect: [f64; 4],
    line: bool,
    fill: bool,
    color: [f32; 4],
}

impl PageBackdropRow {
    pub(crate) fn page(width: f32, height: f32, blueprint: bool) -> Self {
        let color = if blueprint { [0.97, 0.97, 0.98, 1.0] } else { [1.0, 1.0, 1.0, 1.0] };
        Self { id: "layout.page-bg", rect: [0.0, 0.0, width as f64, height as f64], line: false, fill: true, color }
    }

    pub(crate) fn guide(kind: &str, rect: &semio_s_artifact_layout_layout_model::LayoutRect) -> Self {
        let id = match kind {
            "margin" => "layout.guide.margin",
            "column" => "layout.guide.column",
            "baseline" => "layout.guide.baseline",
            _ => "layout.guide.guide",
        };
        Self { id, rect: [rect.x, rect.y, rect.width, rect.height], line: rect.height <= 0.0, fill: false, color: guide_stroke_color(kind) }
    }

    fn as_value(&self, id: impl Into<String>) -> Value {
        let [x, y, width, height] = self.rect;
        let segments = if self.line { line_segments(x, y, x + width, y) } else { rect_segments(x, y, width, height) };
        screen_space_stroke(host_layer(id, &segments, self.fill.then_some(self.color), (!self.fill).then_some((self.color, 1.0, None))))
    }

    /// 🧱 Writes one bounded path without allocating a temporary JSON tree.
    pub(crate) fn write_json(&self, out: &mut impl std::io::Write) -> std::io::Result<()> {
        let [x, y, width, height] = self.rect;
        let points = [[x, y], [x + width, y], [x + width, y + height], [x, y + height]];
        write!(out, r#"{{"id":"{}","segments":[{{"kind":"move","to":"#, self.id)?;
        serde_json::to_writer(&mut *out, &points[0]).map_err(std::io::Error::other)?;
        out.write_all(b"}")?;
        for point in &points[1..if self.line { 2 } else { 4 }] {
            out.write_all(br#",{"kind":"line","to":"#)?;
            serde_json::to_writer(&mut *out, point).map_err(std::io::Error::other)?;
            out.write_all(b"}")?;
        }
        if !self.line {
            out.write_all(br#",{"kind":"close"}"#)?;
        }
        let paint = if self.fill { br#"],"fill":{"color":"#.as_slice() } else { br#"],"stroke":{"color":"#.as_slice() };
        out.write_all(paint)?;
        serde_json::to_writer(&mut *out, &self.color.map(f64::from)).map_err(std::io::Error::other)?;
        if !self.fill { out.write_all(br#", "width":1.0,"screenSpace":true"#)?; }
        out.write_all(b"}}")
    }
}

pub(crate) fn page_layers(list: &super::display_list_and_hit_testing::DisplayList, blueprint: bool, chrome: CanvasChrome) -> Vec<Value> {
    let page = PageBackdropRow::page(list.page_width, list.page_height, blueprint);
    let mut layers = vec![page.as_value(page.id)];
    if blueprint {
        layers.extend(list.guides.iter().filter(|guide| chrome.shows_guide(&guide.kind)).map(|guide| PageBackdropRow::guide(&guide.kind, &guide.rect)
            .as_value(format!("layout.guide.{}", guide.kind))));
    }
    layers
}

/// 🖼️ Projects an ordered display list to the host canvas.
pub fn display_list_to_host_layers(list: &super::display_list_and_hit_testing::DisplayList, blueprint: bool, chrome: CanvasChrome, drop_preview: &semio_s_artifact_layout_layout_model::LayoutDropPreviewState) -> Vec<Value> {
    let mut layers = page_layers(list, blueprint, chrome);
    let mut plan_index = 0usize;
    let mut frame_index = 0usize;
    for piece in super::display_list_and_hit_testing::stack_pieces(list){append_piece_layers(&mut layers,piece,blueprint,chrome,&mut plan_index,&mut frame_index);}

    if blueprint && !drop_preview.kind.is_empty() && drop_preview.kind != "page" {
        let segments = rect_segments(drop_preview.x, drop_preview.y, LAYOUT_DROP_PREVIEW_WIDTH, LAYOUT_DROP_PREVIEW_HEIGHT);
        let fill = drop_preview_fill(&drop_preview.kind);
        layers.push(chrome_layer("layout.drop-preview", &segments, Some(fill), Some(([0.1, 0.45, 0.95, 0.85], 2.0, None))));
    }

    layers
}

/// 👁️ Projects a read-only page without selection, guides or utility overlays.
pub fn preview_layers(
    document: &semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot,
    page: &semio_s_artifact_layout_layout_model::Page,
    camera: &semio_s_artifact_layout_layout_model::LayoutCamera,
) -> String {
    let list = super::layout_engine_and_views::build_interactive_display_list(document, page, &page.id, &[], None, false, camera.x, camera.y, camera.zoom, None);
    serde_json::to_string(&display_list_to_host_layers(&list, false, CanvasChrome::default(), &Default::default())).unwrap_or_else(|_| "[]".into())
}
