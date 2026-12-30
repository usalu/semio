//! 🌳️ Layer tree helpers: ids, names, protection, lookup, flattening, creation and cloning of layer nodes.

use super::*;

//#region 🔖️Tree
pub fn layer_node_id(layer: &RasterLayerNode) -> &str {
    match layer {
        RasterLayerNode::Pixel { id, .. } | RasterLayerNode::Group { id, .. } | RasterLayerNode::Adjustment { id, .. } => id,
    }
}

pub fn layer_name(layer: &RasterLayerNode) -> &str {
    match layer {
        RasterLayerNode::Pixel { name, .. } | RasterLayerNode::Group { name, .. } | RasterLayerNode::Adjustment { name, .. } => name,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all="camelCase")]
pub struct LayerProtection {pub locked:bool,pub inherited:bool,pub descendant:bool,pub editable:bool,pub structural:bool,pub can_change_lock:bool}
pub fn layer_locked(layer:&RasterLayerNode)->bool {match layer {RasterLayerNode::Pixel {locked,..}|RasterLayerNode::Group {locked,..}|RasterLayerNode::Adjustment {locked,..}=>*locked}}
/// ✂️ Whether a layer is clipped to the nearest unclipped layer below it in its group.
pub fn layer_clipping(layer:&RasterLayerNode)->bool {match layer {RasterLayerNode::Pixel {clipping,..}|RasterLayerNode::Group {clipping,..}|RasterLayerNode::Adjustment {clipping,..}=>*clipping}}
fn any_locked_layer(layers: &[RasterLayerNode]) -> bool {
    layers.iter().any(|layer| layer_locked(layer) || matches!(layer, RasterLayerNode::Group { children, .. } if any_locked_layer(children)))
}

/// 🔏️ Resolves protection for a known node and the lock inherited from its ancestors.
pub fn layer_protection_at(layer: &RasterLayerNode, inherited: bool) -> LayerProtection {
    let locked = layer_locked(layer);
    let descendant = matches!(layer, RasterLayerNode::Group { children, .. } if any_locked_layer(children));
    let editable = !locked && !inherited;
    LayerProtection { locked, inherited, descendant, editable, structural: editable && !descendant, can_change_lock: !inherited }
}

pub fn layer_protection(layers: &[RasterLayerNode], id: &str) -> Option<LayerProtection> {
    fn visit(layers: &[RasterLayerNode], id: &str, inherited: bool) -> Option<LayerProtection> {
        for layer in layers {
            if layer_node_id(layer) == id {
                return Some(layer_protection_at(layer, inherited));
            }
            if let RasterLayerNode::Group { children, locked, .. } = layer {
                if let Some(found) = visit(children, id, inherited || *locked) {
                    return Some(found);
                }
            }
        }
        None
    }
    visit(layers, id, false)
}

pub fn require_layer_edit(layers:&[RasterLayerNode],id:&str,structural:bool)->Result<(),&'static str> {
    let protection=layer_protection(layers,id).ok_or("raster-layer-not-found")?;
    if if structural {protection.structural}else{protection.editable} {Ok(())}else{Err("raster-layer-locked")}
}

pub fn layer_visible(layer: &RasterLayerNode) -> bool {
    match layer {
        RasterLayerNode::Pixel { visible, .. } | RasterLayerNode::Group { visible, .. } | RasterLayerNode::Adjustment { visible, .. } => *visible,
    }
}

pub fn layer_opacity(layer: &RasterLayerNode) -> f32 {
    match layer {
        RasterLayerNode::Pixel { opacity, .. } | RasterLayerNode::Group { opacity, .. } | RasterLayerNode::Adjustment { opacity, .. } => *opacity,
    }
}

pub fn layer_blend_mode(layer: &RasterLayerNode) -> RasterBlendMode {
    match layer {
        RasterLayerNode::Pixel { blend_mode, .. } | RasterLayerNode::Group { blend_mode, .. } | RasterLayerNode::Adjustment { blend_mode, .. } => *blend_mode,
    }
}

pub fn layer_transform(layer: &RasterLayerNode) -> &RasterTransform {
    match layer {
        RasterLayerNode::Pixel { transform, .. } | RasterLayerNode::Group { transform, .. } | RasterLayerNode::Adjustment { transform, .. } => transform,
    }
}

pub fn find_layer<'a>(layers: &'a [RasterLayerNode], target_id: &str) -> Option<&'a RasterLayerNode> {
    for layer in layers {
        if layer_node_id(layer) == target_id {
            return Some(layer);
        }
        if let RasterLayerNode::Group { children, .. } = layer {
            if let Some(found) = find_layer(children, target_id) {
                return Some(found);
            }
        }
    }
    None
}

/// 🧭️ Finds a layer's parent-group id (`None` at the root) and its index among its siblings.
pub fn locate_layer(layers: &[RasterLayerNode], target_id: &str) -> Option<(Option<String>, usize)> {
    fn walk(layers: &[RasterLayerNode], parent: Option<&str>, target_id: &str) -> Option<(Option<String>, usize)> {
        for (index, layer) in layers.iter().enumerate() {
            if layer_node_id(layer) == target_id {
                return Some((parent.map(str::to_string), index));
            }
            if let RasterLayerNode::Group { id, children, .. } = layer {
                if let Some(found) = walk(children, Some(id), target_id) {
                    return Some(found);
                }
            }
        }
        None
    }
    walk(layers, None, target_id)
}

pub fn flatten_raster_layers(layers: &[RasterLayerNode]) -> Vec<&RasterLayerNode> {
    let mut out = Vec::new();
    fn visit<'a>(layers: &'a [RasterLayerNode], out: &mut Vec<&'a RasterLayerNode>) {
        for layer in layers {
            out.push(layer);
            if let RasterLayerNode::Group { children, .. } = layer {
                visit(children, out);
            }
        }
    }
    visit(layers, &mut out);
    out
}
//#endregion 🔖️Tree
/// 🗂️ Creates an empty group with a fresh layer identity.
pub fn create_group_layer() -> RasterLayerNode {
    RasterLayerNode::Group { id: create_raster_id("group"), name: "Group".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: RasterBlendMode::Normal, transform: RasterTransform::default(), mask: None, children: Vec::new(), style: None }
}

fn create_adjustment_layer(kind: &str) -> RasterLayerNode {
    let name = match kind {
        "levels" => "Levels",
        "curves" => "Curves",
        "hueSaturation" => "Hue/Saturation",
        "colorBalance" => "Color Balance",
        "threshold" => "Threshold",
        "posterize" => "Posterize",
        "noise" => "Noise",
        "exposure" => "Exposure",
        "vibrance" => "Vibrance",
        "lut" => "Colour Lookup",
        _ => "Adjustment",
    };
    RasterLayerNode::Adjustment {
        id: create_raster_id("adjust"),
        name: name.into(),
        visible: true, locked: false, clipping: false,
        opacity: 1.0,
        blend_mode: RasterBlendMode::Normal,
        transform: RasterTransform::default(),
        adjustment_kind: kind.into(),
        params: default_adjustment_params(kind),
    }
}

/// 🚫️ A layer kind no layer has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownLayerKind(pub String);

impl std::fmt::Display for UnknownLayerKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "\"{}\" is not a layer kind.", self.0)
    }
}

impl std::error::Error for UnknownLayerKind {}

/// 🧱️ A new layer of `kind`: `pixel`, `group`, `adjustment` or one adjustment kind.
pub fn create_layer_of_kind(kind: &str) -> Result<RasterLayerNode, UnknownLayerKind> {
    Ok(match kind {
        "pixel" => create_pixel_layer("Layer", 512, 512),
        "group" => create_group_layer(),
        "adjustment" => create_adjustment_layer("brightnessContrast"),
        kind if RASTER_ADJUSTMENT_KINDS.contains(&kind) => create_adjustment_layer(kind),
        unknown => return Err(UnknownLayerKind(unknown.to_string())),
    })
}
/// 📚️ The committed example document behind one registered example id, or `None` when the id is not
/// one this subset registers — the lookup `🎮️commands/🎬️set-active-example` resolves against.


/// 📄️ Duplicates a layer subtree with freshly minted ids (a new document node, not an operation inverse).
pub fn clone_layer(layer: &RasterLayerNode) -> RasterLayerNode {
    match layer {
        RasterLayerNode::Pixel { name, visible, locked, clipping, alpha_locked, opacity, blend_mode, transform, mask, width, height, image_key, content, style, .. } => RasterLayerNode::Pixel {
            id: create_raster_id("layer"),
            name: format!("{name} copy"),
            visible: *visible,
            locked: *locked,
            clipping: *clipping,
            alpha_locked: *alpha_locked,
            opacity: *opacity,
            blend_mode: *blend_mode,
            transform: transform.clone(),
            mask: mask.clone(),
            width: *width,
            height: *height,
            image_key: image_key.clone(),
            content: content.clone(),
            style: style.clone(),
        },
        RasterLayerNode::Group { name, visible, locked, clipping, opacity, blend_mode, transform, mask, children, style, .. } => RasterLayerNode::Group {
            id: create_raster_id("group"),
            name: format!("{name} copy"),
            visible: *visible,
            locked: *locked,
            clipping: *clipping,
            opacity: *opacity,
            blend_mode: *blend_mode,
            transform: transform.clone(),
            mask: mask.clone(),
            children: children.iter().map(clone_layer).collect(),
            style: style.clone(),
        },
        RasterLayerNode::Adjustment { name, visible, locked, clipping, opacity, blend_mode, transform, adjustment_kind, params, .. } => RasterLayerNode::Adjustment {
            id: create_raster_id("adjust"),
            name: format!("{name} copy"),
            visible: *visible,
            locked: *locked,
            clipping: *clipping,
            opacity: *opacity,
            blend_mode: *blend_mode,
            transform: transform.clone(),
            adjustment_kind: adjustment_kind.clone(),
            params: params.clone(),
        },
    }
}
pub fn create_pixel_layer(name: &str, width: u32, height: u32) -> RasterLayerNode {
    RasterLayerNode::Pixel { id: create_raster_id("layer"), name: name.into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: RasterBlendMode::Normal, transform: RasterTransform::default(), mask: None, width: Some(width), height: Some(height), image_key: None, content: None, style: None}
}
