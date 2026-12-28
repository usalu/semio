//! 🔤️ Text and shape layer commands: the four payloads and the pure planning of the content and placement they mean.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_framework_schema as schema;
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔤️add-text-layer/🦀️.rs"]
pub mod add_text_layer;
#[path = "../🔷️add-shape-layer/🦀️.rs"]
pub mod add_shape_layer;
#[path = "../✏️edit-layer-content/🦀️.rs"]
pub mod edit_layer_content;
#[path = "../🧱️rasterize-layer/🦀️.rs"]
pub mod rasterize_layer;
#[path = "../✅️commit-text-edit/🦀️.rs"]
pub mod commit_text_edit;

use add_shape_layer::AddShapeLayer;
use add_text_layer::AddTextLayer;
use commit_text_edit::CommitTextEdit;
use edit_layer_content::EditLayerContent;
use semio_s_artifact_raster_raster_content::{RasterFontFamily, RasterLayerContent, RasterPoint, RasterShape, RasterStroke, RasterStrokePosition, RasterTextAlignment, DEFAULT_POLYGON_SIDES, REGULAR_FONT_WEIGHT};
use semio_s_artifact_raster_raster_model::RasterTransform;

/// 📏️ Side of a shape created by a click instead of a drag, in canvas pixels.
pub const DEFAULT_SHAPE_SIDE: f64 = 128.0;
/// 📏️ Font size of a new text.
pub const DEFAULT_TEXT_SIZE: f64 = 48.0;
/// 📏️ Line advance of a new text in font sizes.
pub const DEFAULT_LINE_HEIGHT: f64 = 1.25;
/// 📏️ Stroke width of a new line or of a stroke that names none.
pub const DEFAULT_STROKE_WIDTH: f64 = 4.0;

const CONTENT_INVALID: &str = "raster.content.geometry-invalid";
const POINT_COUNT_INVALID: &str = "raster.content.point-count-invalid";

/// 🌱️ New content and the canvas point its layer-local origin stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedContent {
    pub content: RasterLayerContent,
    pub anchor: [f64; 2],
}

/// 📍️ Where a rendered content image lies against the content origin: its top left pixel and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentExtent {
    pub offset: [f64; 2],
    pub size: [f64; 2],
}

impl ContentExtent {
    fn center(&self) -> [f64; 2] {
        [self.offset[0] + self.size[0] / 2.0, self.offset[1] + self.size[1] / 2.0]
    }
}

fn opaque(paint: &str) -> String {
    if paint.len() == 7 { format!("{paint}ff") } else { paint.to_owned() }
}

fn family(name: &str) -> Result<RasterFontFamily, &'static str> {
    RasterFontFamily::ALL.into_iter().find(|family| family.name() == name).ok_or("raster.content.font-unknown")
}

fn alignment(name: &str) -> Result<RasterTextAlignment, &'static str> {
    match name {
        "left" => Ok(RasterTextAlignment::Left),
        "center" => Ok(RasterTextAlignment::Center),
        "right" => Ok(RasterTextAlignment::Right),
        _ => Err("raster.content.alignment-unknown"),
    }
}

fn admitted(content: RasterLayerContent) -> Result<RasterLayerContent, &'static str> {
    content.validate().map_err(|fault| fault.code())?;
    Ok(content)
}

/// 🔤️ The content and anchor `add-text-layer` means under the session paint colour.
pub fn text_content(payload: &AddTextLayer, paint: &str) -> Result<PlannedContent, &'static str> {
    if !payload.x.is_finite() || !payload.y.is_finite() {
        return Err(CONTENT_INVALID);
    }
    let content = RasterLayerContent::Text {
        text: payload.text.clone(),
        font_family: payload.font_family.as_deref().map_or(Ok(RasterFontFamily::default()), family)?,
        size: payload.size.unwrap_or(DEFAULT_TEXT_SIZE),
        weight: payload.weight.unwrap_or(REGULAR_FONT_WEIGHT),
        italic: payload.italic.unwrap_or(false),
        alignment: payload.alignment.as_deref().map_or(Ok(RasterTextAlignment::default()), alignment)?,
        color: payload.color.clone().unwrap_or_else(|| opaque(paint)),
        line_height: payload.line_height.unwrap_or(DEFAULT_LINE_HEIGHT),
        box_width: payload.box_width.filter(|width| *width != 0.0),
    };
    Ok(PlannedContent { content: admitted(content)?, anchor: [payload.x, payload.y] })
}

/// 🔷️ The content and anchor `add-shape-layer` means: rectangles and ellipses span the dragged box, a line its two ends,
/// a polygon its points, or without points a regular polygon of the payload's `sides` (else `sides`) filling the box;
/// a click without a drag makes a default shape centred on the point.
pub fn shape_content(payload: &AddShapeLayer, paint: &str, sides: u32) -> Result<PlannedContent, &'static str> {
    let ends = [payload.x1, payload.y1, payload.x2, payload.y2];
    if !ends.into_iter().chain(payload.xs.iter().chain(&payload.ys).copied()).all(f64::is_finite) || payload.xs.len() != payload.ys.len() {
        return Err(CONTENT_INVALID);
    }
    let clicked = (payload.x2 - payload.x1).abs() < 1.0 && (payload.y2 - payload.y1).abs() < 1.0;
    let [left, top, right, bottom] = if clicked {
        let half = DEFAULT_SHAPE_SIDE / 2.0;
        [payload.x1 - half, payload.y1 - half, payload.x1 + half, payload.y1 + half]
    } else {
        [payload.x1.min(payload.x2), payload.y1.min(payload.y2), payload.x1.max(payload.x2), payload.y1.max(payload.y2)]
    };
    let (width, height) = ((right - left).max(1.0), (bottom - top).max(1.0));
    let mut anchor = [left, top];
    let shape = match payload.shape.as_str() {
        "rectangle" => RasterShape::Rectangle { x: 0.0, y: 0.0, width, height },
        "roundedRectangle" => RasterShape::RoundedRectangle { x: 0.0, y: 0.0, width, height, radius: payload.radius.unwrap_or(width.min(height) / 8.0) },
        "ellipse" => RasterShape::Ellipse { x: 0.0, y: 0.0, width, height },
        "line" if clicked => RasterShape::Line { x1: 0.0, y1: height / 2.0, x2: width, y2: height / 2.0 },
        "line" => RasterShape::Line { x1: payload.x1 - left, y1: payload.y1 - top, x2: payload.x2 - left, y2: payload.y2 - top },
        "polygon" if payload.xs.is_empty() => RasterShape::regular_polygon(payload.sides.unwrap_or(sides), [0.0, 0.0, width, height]).ok_or(POINT_COUNT_INVALID)?,
        "polygon" => {
            anchor = [payload.xs.iter().copied().fold(f64::INFINITY, f64::min), payload.ys.iter().copied().fold(f64::INFINITY, f64::min)];
            RasterShape::Polygon { points: payload.xs.iter().zip(&payload.ys).map(|(x, y)| RasterPoint { x: x - anchor[0], y: y - anchor[1] }).collect() }
        }
        _ => return Err("raster.content.shape-unknown"),
    };
    let line = matches!(shape, RasterShape::Line { .. });
    let stroke_color = payload.stroke.clone().filter(|color| !color.is_empty()).or_else(|| line.then(|| opaque(paint)));
    let content = RasterLayerContent::Shape {
        fill: match payload.fill.clone() {
            _ if line => None,
            Some(fill) => Some(fill).filter(|fill| !fill.is_empty()),
            None => Some(opaque(paint)),
        },
        stroke: stroke_color.map(|color| RasterStroke { color, width: payload.stroke_width.unwrap_or(DEFAULT_STROKE_WIDTH), position: Default::default() }),
        shape,
    };
    Ok(PlannedContent { content: admitted(content)?, anchor })
}

/// ✏️ `current` with the members `payload` names replaced; members the content kind does not have are refused.
pub fn edited_content(payload: &EditLayerContent, current: &RasterLayerContent) -> Result<RasterLayerContent, &'static str> {
    let text_members = payload.text.is_some() || payload.font_family.is_some() || payload.size.is_some() || payload.italic.is_some() || payload.alignment.is_some() || payload.color.is_some() || payload.line_height.is_some() || payload.box_width.is_some() || payload.weight.is_some();
    let shape_members = payload.x.is_some() || payload.y.is_some() || payload.width.is_some() || payload.height.is_some() || payload.radius.is_some() || payload.x2.is_some() || payload.y2.is_some() || payload.fill.is_some() || payload.stroke.is_some() || payload.stroke_width.is_some() || payload.stroke_position.is_some() || payload.shape.is_some() || payload.sides.is_some();
    let next = match current.clone() {
        RasterLayerContent::Text { text, font_family, size, weight, italic, alignment: placed, color, line_height, box_width } => {
            if shape_members {
                return Err("raster.content.member-mismatch");
            }
            let font_family = payload.font_family.as_deref().map_or(Ok(font_family), family)?;
            RasterLayerContent::Text {
                text: payload.text.clone().unwrap_or(text),
                size: payload.size.unwrap_or(size),
                weight: payload.weight.unwrap_or(weight),
                italic: payload.italic.unwrap_or(italic) && font_family.has_italic(),
                alignment: payload.alignment.as_deref().map_or(Ok(placed), alignment)?,
                color: payload.color.clone().unwrap_or(color),
                line_height: payload.line_height.unwrap_or(line_height),
                box_width: match payload.box_width {
                    Some(width) => Some(width).filter(|width| *width != 0.0),
                    None => box_width,
                },
                font_family,
            }
        }
        RasterLayerContent::Shape { shape, fill, stroke } => {
            if text_members {
                return Err("raster.content.member-mismatch");
            }
            let mut shape = match payload.shape.as_deref() {
                Some(kind) if kind != shape.parts().0 => converted(&shape, kind, payload.sides.unwrap_or(DEFAULT_POLYGON_SIDES))?,
                _ => shape,
            };
            reshape(&mut shape, payload)?;
            let fill = match &payload.fill {
                Some(fill) => Some(fill.clone()).filter(|fill| !fill.is_empty()),
                None => fill,
            };
            let width = payload.stroke_width.unwrap_or_else(|| stroke.as_ref().map_or(DEFAULT_STROKE_WIDTH, |stroke| stroke.width));
            let position = match &payload.stroke_position {
                Some(name) => RasterStrokePosition::ALL.into_iter().find(|row| row.name() == name).ok_or("raster.content.stroke-position-invalid")?,
                None => stroke.as_ref().map_or_else(Default::default, |stroke| stroke.position),
            };
            let color = match &payload.stroke {
                Some(color) => Some(color.clone()).filter(|color| !color.is_empty()),
                None => stroke.map(|stroke| stroke.color).or_else(|| fill.clone().filter(|_| payload.shape.is_some() && matches!(shape, RasterShape::Line { .. }))),
            };
            RasterLayerContent::Shape { shape, fill, stroke: color.map(|color| RasterStroke { color, width, position }) }
        }
    };
    admitted(next)
}

/// 🎯️ What a committed on-canvas edit means: a new text at a canvas point, or new text for one layer.
#[derive(Clone, Debug, PartialEq)]
pub enum TextCommit {
    Add(AddTextLayer),
    Edit(EditLayerContent),
    Nothing,
}

/// 🧷️ Reads the overlay id `new:<x>,<y>` or `layer:<id>`; blank text for a new layer leaves the document alone.
pub fn text_commit(payload: &CommitTextEdit) -> Result<TextCommit, &'static str> {
    if let Some(layer_id) = payload.id.strip_prefix("layer:").filter(|id| !id.is_empty()) {
        return Ok(TextCommit::Edit(EditLayerContent { layer_id: layer_id.to_owned(), text: Some(payload.value.clone()), ..Default::default() }));
    }
    let point = payload.id.strip_prefix("new:").and_then(|point| point.split_once(','));
    let (x, y) = point.and_then(|(x, y)| Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))).filter(|(x, y)| x.is_finite() && y.is_finite()).ok_or(CONTENT_INVALID)?;
    if payload.value.trim().is_empty() {
        return Ok(TextCommit::Nothing);
    }
    Ok(TextCommit::Add(AddTextLayer { x, y, text: payload.value.clone(), ..Default::default() }))
}

/// 🔀️ `shape` as `kind` in the same bounds: a line runs from the top left to the bottom right corner, and a side shorter
/// than one pixel takes the length of the other so that the new shape stays visible.
fn converted(shape: &RasterShape, kind: &str, sides: u32) -> Result<RasterShape, &'static str> {
    let [left, top, right, bottom] = shape.bounds();
    let side = |length: f64, other: f64| if length < 1.0 { other.max(1.0) } else { length };
    let (width, height) = (side(right - left, bottom - top), side(bottom - top, right - left));
    let (x, y) = (left - (width - (right - left)) / 2.0, top - (height - (bottom - top)) / 2.0);
    Ok(match kind {
        "rectangle" => RasterShape::Rectangle { x, y, width, height },
        "roundedRectangle" => RasterShape::RoundedRectangle { x, y, width, height, radius: width.min(height) / 8.0 },
        "ellipse" => RasterShape::Ellipse { x, y, width, height },
        "line" => RasterShape::Line { x1: left, y1: top, x2: right, y2: bottom },
        "polygon" => RasterShape::regular_polygon(sides, [x, y, width, height]).ok_or(POINT_COUNT_INVALID)?,
        _ => return Err("raster.content.shape-unknown"),
    })
}

fn reshape(shape: &mut RasterShape, payload: &EditLayerContent) -> Result<(), &'static str> {
    if payload.sides.is_some() && !matches!(shape, RasterShape::Polygon { .. }) {
        return Err("raster.content.member-mismatch");
    }
    let set = |member: &mut f64, value: Option<f64>| *member = value.unwrap_or(*member);
    let mismatch = Err("raster.content.member-mismatch");
    match shape {
        RasterShape::Rectangle { x, y, width, height } | RasterShape::Ellipse { x, y, width, height } => {
            if payload.radius.is_some() || payload.x2.is_some() || payload.y2.is_some() {
                return mismatch;
            }
            set(x, payload.x);
            set(y, payload.y);
            set(width, payload.width);
            set(height, payload.height);
        }
        RasterShape::RoundedRectangle { x, y, width, height, radius } => {
            if payload.x2.is_some() || payload.y2.is_some() {
                return mismatch;
            }
            set(x, payload.x);
            set(y, payload.y);
            set(width, payload.width);
            set(height, payload.height);
            set(radius, payload.radius);
        }
        RasterShape::Line { x1, y1, x2, y2 } => {
            if payload.width.is_some() || payload.height.is_some() || payload.radius.is_some() {
                return mismatch;
            }
            set(x1, payload.x);
            set(y1, payload.y);
            set(x2, payload.x2);
            set(y2, payload.y2);
        }
        RasterShape::Polygon { .. } => {
            if payload.x.is_some() || payload.y.is_some() || payload.width.is_some() || payload.height.is_some() || payload.radius.is_some() || payload.x2.is_some() || payload.y2.is_some() {
                return mismatch;
            }
            if let Some(sides) = payload.sides {
                let [left, top, right, bottom] = shape.bounds();
                *shape = RasterShape::regular_polygon(sides, [left, top, right - left, bottom - top]).ok_or(POINT_COUNT_INVALID)?;
            }
        }
    }
    Ok(())
}

/// 🌱️ The placement of a new layer: its image is centred on the layer origin, and the content origin stays on `anchor`.
pub fn new_placement(anchor: [f64; 2], extent: ContentExtent) -> RasterTransform {
    let center = extent.center();
    RasterTransform { x: anchor[0] + center[0], y: anchor[1] + center[1], ..Default::default() }
}

/// 🔁️ The placement and layer size after `before` became `after`: the content origin keeps its canvas position, and the
/// scale, rotation and skew the layer already has apply to the new image.
pub fn replaced_placement(transform: &RasterTransform, size: [u32; 2], before: ContentExtent, after: ContentExtent) -> (RasterTransform, [u32; 2]) {
    let scale = [f64::from(size[0]) / before.size[0], f64::from(size[1]) / before.size[1]];
    let (old, new) = (before.center(), after.center());
    let (dx, dy) = ((new[0] - old[0]) * scale[0], (new[1] - old[1]) * scale[1]);
    let next = RasterTransform { x: transform.x + transform.a * dx + transform.c * dy, y: transform.y + transform.b * dx + transform.d * dy, ..transform.clone() };
    let side = |length: f64, factor: f64| (length * factor).round().clamp(1.0, 16384.0) as u32;
    (next, [side(after.size[0], scale[0]), side(after.size[1], scale[1])])
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
