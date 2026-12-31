//! 🖼️ Owned inputs for the mounted drawing's controlled scene wire.

use semio_framework_pack_json::JsonWriteNode;
use semio_framework_pixels::png_encoding::PagedPngDataUri;
use semio_framework_value::paged::Utf8Text;

/// 🪪️ A URI retained for the exact prepared plan's asset index.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct RasterText {
    pub(super) index: usize,
    pub(super) uri: Option<PagedPngDataUri>,
    pub(super) baseline: Option<usize>,
}

/// 🔠️ Borrowed scalar or exact semantic object keys in scene schema order.
pub(super) enum SceneJsonValue<'a> {
    Node(JsonWriteNode<'a>),
    Object(&'static [&'static str]),
}

/// 📐️ The resolved frame and its authored extent, if the document supplied one.
#[derive(Clone, Copy)]
pub(super) struct SceneFrame {
    pub(super) dimensions: [f64; 2],
    pub(super) authored: Option<[f64; 2]>,
}

impl SceneFrame {
    pub(super) fn new(width: f64, height: f64) -> Self {
        Self { dimensions: [width, height], authored: None }
    }

    pub(super) fn with_authored(mut self, dimensions: Option<[f64; 2]>) -> Self {
        self.authored = dimensions;
        self
    }
}

use semio_framework_pack_json::JsonWriteSource;
use semio_framework_value::{Number, ValueError};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent, DocumentSceneNode};

use super::scene_bindings::SceneBindings;
use super::{DocumentScenePlan, PublicationPlan};

#[path = "🎨️paint-fields/🦀️.rs"]
mod paint_fields;

const FRAME_KEYS: &[&str] = &["id", "role", "transform", "segments", "fill", "stroke", "opacity", "blendMode", "visible", "fillRule", "framing"];
const DRAW_FIELDS: &[&str] = &["id", "groups", "transform", "segments", "opacity", "blendMode", "visible"];
const GROUP_KEYS: &[&str] = &["id", "opacity", "blendMode"];
const EFFECT_GROUP_KEYS: &[&str] = &["id", "opacity", "blendMode", "effect"];
const EFFECT_KEYS: &[&str] = &["blur", "shadow"];
const SHADOW_KEYS: &[&str] = &["dx", "dy", "blur", "color"];
const IMAGE_KEYS: &[&str] = &["assetId", "width", "height"];
const CROPPED_IMAGE_KEYS: &[&str] = &["assetId", "width", "height", "crop"];
const FRAME_FILL: [f64; 4] = [0.969, 0.953, 0.890, 1.0];
const FRAME_STROKE: [f64; 4] = [0.198, 0.223, 0.205, 0.55];

pub(super) struct SceneJsonSource<'a> {
    plan: PublicationPlan<'a>,
    assets: &'a [RasterText],
    baseline: Option<(&'a DocumentScenePlan, &'a [RasterText])>,
    bindings: &'a SceneBindings,
    frame: Option<&'a SceneFrame>,
    assets_only: bool,
}

impl<'a> SceneJsonSource<'a> {
    pub(super) fn new(plan: PublicationPlan<'a>, assets: &'a [RasterText], bindings: &'a SceneBindings, frame: Option<&'a SceneFrame>, assets_only: bool) -> Result<Self, ValueError> {
        Self::new_reusing(plan, assets, bindings, frame, assets_only, None)
    }

    pub(super) fn new_reusing(plan: PublicationPlan<'a>, assets: &'a [RasterText], bindings: &'a SceneBindings, frame: Option<&'a SceneFrame>, assets_only: bool, baseline: Option<(&'a DocumentScenePlan, &'a [RasterText])>) -> Result<Self, ValueError> {
        if !assets_only && frame.is_none() {
            return Err(ValueError::invariant("drawing.viewer.json-frame-missing"));
        }
        Ok(Self { plan, assets, baseline, bindings, frame, assets_only })
    }

    fn raster(&self, index: usize) -> Result<&'a RasterText, ValueError> {
        self.assets.get(index).ok_or_else(source_refused)
    }

    fn record(&self, row: usize) -> Result<(&'a DocumentSceneNode, Option<usize>), ValueError> {
        let index = row.checked_sub(1).ok_or_else(source_refused)?;
        let (node, raster) = self.bindings.row(index).ok_or_else(source_refused)?;
        Ok((self.plan.nodes.get(node).ok_or_else(source_refused)?, raster))
    }

    fn resolve(&self, path: &[usize]) -> Result<SceneJsonValue<'a>, ValueError> {
        let Some((&row, field)) = path.split_first() else {
            return Ok(SceneJsonValue::Node(JsonWriteNode::Array(if self.assets_only { self.assets.len() } else { self.bindings.row_count() + 1 })));
        };
        if self.assets_only {
            let resource = self.raster(row)?;
            let asset = self.plan.assets.get(resource.index).ok_or_else(source_refused)?;
            return match field {
                [] => Ok(SceneJsonValue::Node(JsonWriteNode::Array(2))),
                [0] => scalar(JsonWriteNode::String(&asset.id)),
                [1] => {
                    let uri = if let Some(uri) = resource.uri.as_ref() { uri } else {
                        let (base, texts) = self.baseline.ok_or_else(source_refused)?;
                        let previous = texts.get(resource.baseline.ok_or_else(source_refused)?).ok_or_else(source_refused)?;
                        let original = base.assets.get(previous.index).ok_or_else(source_refused)?;
                        if previous.index != resource.index || original.id != asset.id || !std::sync::Arc::ptr_eq(&original.image, &asset.image) { return Err(source_refused()); }
                        previous.uri.as_ref().ok_or_else(source_refused)?
                    };
                    scalar(JsonWriteNode::NativeString(uri))
                },
                _ => Err(source_refused()),
            };
        }
        if row == 0 {
            return artboard(self.frame.ok_or_else(source_refused)?, field);
        }
        let (node, asset) = self.record(row)?;
        let Some((&position, tail)) = field.split_first() else {
            return scalar(JsonWriteNode::Object(node_key_count(node)));
        };
        let key = node_key(node, position).ok_or_else(source_refused)?;
        match (key, tail) {
            ("id", []) => scalar(JsonWriteNode::String(&node.id)),
            ("opacity", []) => scalar(number(node.opacity)),
            ("blendMode", []) => scalar(JsonWriteNode::String(&node.blend_mode)),
            ("visible", []) => scalar(JsonWriteNode::Bool(node.visible)),
            ("transform", path) => numbers(&node.transform, path),
            ("groups", []) => scalar(JsonWriteNode::Array(node.groups.len())),
            ("groups", [index, fields @ ..]) => {
                let group = node.groups.get(*index).ok_or_else(source_refused)?;
                match fields {
                    [] => Ok(SceneJsonValue::Object(if group.effect.is_some() { EFFECT_GROUP_KEYS } else { GROUP_KEYS })),
                    [0] => scalar(JsonWriteNode::String(&group.id)),
                    [1] => scalar(number(group.opacity)),
                    [2] => scalar(JsonWriteNode::String(&group.blend_mode)),
                    [3, path @ ..] => effect_field(group.effect.as_ref().ok_or_else(source_refused)?, path),
                    _ => Err(source_refused()),
                }
            }
            ("image", path) => {
                let DocumentSceneContent::Image { width, height, crop, .. } = &node.content else {
                    return Err(source_refused());
                };
                let asset = self.plan.assets.get(asset.ok_or_else(source_refused)?).ok_or_else(source_refused)?;
                let crop = crop.map(|crop| semio_s_artifact_draw_drawing_scene::view::crop_fractions(crop, asset.extent()));
                image_field(&asset.id, *width, *height, crop.as_ref(), path)
            }
            (kind, path) => match &node.content {
                DocumentSceneContent::Path { segments, fill_rule, fill, stroke } | DocumentSceneContent::Glyphs { segments, fill_rule, fill, stroke, .. } => match (kind, path) {
                    ("segments", []) => scalar(JsonWriteNode::Array(segments.len())),
                    ("segments", [index, fields @ ..]) => paint_fields::segment(segments.get(*index).ok_or_else(source_refused)?, fields),
                    ("fill", fields) => paint_fields::fill(fill.as_ref().ok_or_else(source_refused)?, fields),
                    ("stroke", fields) => paint_fields::stroke(stroke.as_ref().ok_or_else(source_refused)?, fields),
                    ("fillRule", []) => scalar(JsonWriteNode::String(match fill_rule {
                        FillRule::Evenodd => "evenodd",
                        FillRule::Nonzero => "nonzero",
                    })),
                    _ => Err(source_refused()),
                },
                DocumentSceneContent::Image { .. } if kind == "segments" && path.is_empty() => scalar(JsonWriteNode::Array(0)),
                _ => Err(source_refused()),
            },
        }
    }
}

impl JsonWriteSource for SceneJsonSource<'_> {
    fn node_at_path(&self, path: &[usize]) -> Result<JsonWriteNode<'_>, ValueError> {
        Ok(match self.resolve(path)? {
            SceneJsonValue::Node(node) => node,
            SceneJsonValue::Object(keys) => JsonWriteNode::Object(keys.len()),
        })
    }

    fn object_key_at_path(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        if let [row] = path {
            if !self.assets_only && *row != 0 {
                return node_key(self.record(*row)?.0, index).ok_or_else(source_refused);
            }
        }
        match self.resolve(path)? {
            SceneJsonValue::Object(keys) => keys.get(index).copied().ok_or_else(source_refused),
            SceneJsonValue::Node(_) => Err(source_refused()),
        }
    }
}

fn image_field<'a>(asset: &'a str, width: f64, height: f64, crop: Option<&[f64; 4]>, path: &[usize]) -> Result<SceneJsonValue<'a>, ValueError> {
    match path {
        [] => Ok(SceneJsonValue::Object(if crop.is_some() { CROPPED_IMAGE_KEYS } else { IMAGE_KEYS })),
        [3, rest @ ..] => numbers(crop.ok_or_else(source_refused)?, rest),
        [0] => scalar(JsonWriteNode::String(asset)),
        [1] => scalar(number(width)),
        [2] => scalar(number(height)),
        _ => Err(source_refused()),
    }
}

fn effect_field(effect: &semio_s_artifact_draw_drawing_model::DrawingSceneEffect, path: &[usize]) -> Result<SceneJsonValue<'static>, ValueError> {
    match path {
        [] => Ok(SceneJsonValue::Object(if effect.shadow.is_some() { EFFECT_KEYS } else { &EFFECT_KEYS[..1] })),
        [0] => scalar(number(effect.blur)),
        [1, path @ ..] => {
            let shadow = effect.shadow.as_ref().ok_or_else(source_refused)?;
            match path {
                [] => Ok(SceneJsonValue::Object(SHADOW_KEYS)),
                [0] => scalar(number(shadow.dx)),
                [1] => scalar(number(shadow.dy)),
                [2] => scalar(number(shadow.blur)),
                [3, path @ ..] => numbers(&shadow.color, path),
                _ => Err(source_refused()),
            }
        }
        _ => Err(source_refused()),
    }
}

fn source_refused() -> ValueError {
    ValueError::invariant("drawing.viewer.json-source-path")
}

fn scalar(node: JsonWriteNode<'_>) -> Result<SceneJsonValue<'_>, ValueError> {
    Ok(SceneJsonValue::Node(node))
}

fn number(value: f64) -> JsonWriteNode<'static> {
    if value.is_finite() {
        JsonWriteNode::Number(Number::Float(value))
    } else {
        JsonWriteNode::Null
    }
}

fn numbers(values: &[f64], path: &[usize]) -> Result<SceneJsonValue<'static>, ValueError> {
    match path {
        [] => scalar(JsonWriteNode::Array(values.len())),
        [index] => scalar(number(*values.get(*index).ok_or_else(source_refused)?)),
        _ => Err(source_refused()),
    }
}

fn additional_keys(node: &DocumentSceneNode) -> [Option<&'static str>; 3] {
    match &node.content {
        DocumentSceneContent::Path { fill, stroke, .. } | DocumentSceneContent::Glyphs { fill, stroke, .. } => [fill.as_ref().map(|_| "fill"), stroke.as_ref().map(|_| "stroke"), Some("fillRule")],
        DocumentSceneContent::Image { .. } => [Some("image"), None, None],
        _ => [None; 3],
    }
}

fn node_key_count(node: &DocumentSceneNode) -> usize {
    DRAW_FIELDS.len() + additional_keys(node).into_iter().flatten().count()
}

fn node_key(node: &DocumentSceneNode, index: usize) -> Option<&'static str> {
    if let Some(key) = DRAW_FIELDS.get(index) {
        return Some(key);
    }
    additional_keys(node).into_iter().flatten().nth(index - DRAW_FIELDS.len())
}

fn artboard(frame: &SceneFrame, path: &[usize]) -> Result<SceneJsonValue<'static>, ValueError> {
    match path {
        [] => Ok(SceneJsonValue::Object(FRAME_KEYS)),
        [0] => scalar(JsonWriteNode::String("artboard:frame")),
        [1] => scalar(JsonWriteNode::String("overlay")),
        [2, axes @ ..] => numbers(&[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], axes),
        [3] => scalar(JsonWriteNode::Array(5)),
        [3, segment, fields @ ..] => artboard_segment(frame.dimensions, *segment, fields),
        [4] => Ok(SceneJsonValue::Object(&["kind", "color"])),
        [4, 0] => scalar(JsonWriteNode::String("solid")),
        [4, 1, axes @ ..] => numbers(&FRAME_FILL, axes),
        [5] => Ok(SceneJsonValue::Object(&["color", "width", "cap", "join"])),
        [5, 0, axes @ ..] => numbers(&FRAME_STROKE, axes),
        [5, 1] | [6] => scalar(number(1.0)),
        [5, 2 | 3] => scalar(JsonWriteNode::String("round")),
        [7] => scalar(JsonWriteNode::String("normal")),
        [8] => scalar(JsonWriteNode::Bool(true)),
        [9] => scalar(JsonWriteNode::String("evenodd")),
        [10] => scalar(JsonWriteNode::Bool(true)),
        _ => Err(source_refused()),
    }
}

fn artboard_segment([width, height]: [f64; 2], segment: usize, path: &[usize]) -> Result<SceneJsonValue<'static>, ValueError> {
    let width = width.max(1.0);
    let height = height.max(1.0);
    match (segment, path) {
        (0..=3, []) => Ok(SceneJsonValue::Object(&["kind", "to"])),
        (4, []) => Ok(SceneJsonValue::Object(&["kind"])),
        (0, [0]) => scalar(JsonWriteNode::String("move")),
        (1..=3, [0]) => scalar(JsonWriteNode::String("line")),
        (4, [0]) => scalar(JsonWriteNode::String("close")),
        (0, [1, axes @ ..]) => numbers(&[0.0, 0.0], axes),
        (1, [1, axes @ ..]) => numbers(&[width, 0.0], axes),
        (2, [1, axes @ ..]) => numbers(&[width, height], axes),
        (3, [1, axes @ ..]) => numbers(&[0.0, height], axes),
        _ => Err(source_refused()),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
