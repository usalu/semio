//! 🖼️ 🖼️ Raster play app commands command — `patch-layer`.

use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations_layers::move_layer as spatial_move_layer;
use semio_s_artifact_raster_raster_mutations_layers::{rename_layer, resize_layer};
use semio_s_artifact_raster_raster_mutations_layer_props::{change_layer_adjustment_kind, change_layer_blend_mode, change_layer_opacity, change_layer_visible};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::{find_layer, layer_opacity, layer_transform, layer_visible};
use semio_s_artifact_raster_raster_model::{adjustment_parameter_names, RasterAdjustmentValue, RasterLayerMask, RasterLayerNode, RasterTransform, RASTER_ADJUSTMENT_KINDS};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework_pack_json::Value;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_raster_raster_editor_controls::placement::{pinned, pivot_point, proportional, skewed_vertically};
use semio_s_artifact_raster_raster_editor_controls::{parameter_of, parameter_value};

//#region 🔖️Shared
/// 🧭️ Converts a validated property edit into its semantic document mutation.
fn raster_mutation_for_field(layer_id: &str, field: &str, value: &Value, prior: &RasterLayerNode) -> Option<RasterMutation> {
    match field {
        "name" => Some(RasterMutation::RenameLayer(rename_layer::mutation::RenameLayer { layer_id: layer_id.into(), new_name: value.as_str().unwrap_or("").into() })),
        "clipping" => Some(RasterMutation::ChangeLayerClipping(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping::ChangeLayerClipping { layer_id: layer_id.into(), clipping: value.as_bool()? })),
        "alphaLocked" => matches!(prior, RasterLayerNode::Pixel { .. }).then_some(value.as_bool()).flatten().map(|alpha_locked| RasterMutation::ChangeLayerAlphaLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked::ChangeLayerAlphaLocked { layer_id: layer_id.into(), alpha_locked })),
        "locked"=>Some(RasterMutation::ChangeLayerLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_locked::ChangeLayerLocked {layer_id:layer_id.into(),expected:semio_s_artifact_raster_raster_model::layer_locked(prior),locked:value.as_bool()?})),
        "visible" => Some(RasterMutation::ChangeLayerVisible(change_layer_visible::mutation::ChangeLayerVisible { layer_id: layer_id.into(), new_visible: value.as_bool().unwrap_or_else(|| !layer_visible(prior)) })),
        "opacity" => Some(RasterMutation::ChangeLayerOpacity(change_layer_opacity::mutation::ChangeLayerOpacity { layer_id: layer_id.into(), new_opacity: value.as_f64().unwrap_or(layer_opacity(prior) as f64) as f32 })),
        "blendMode" => Some(RasterMutation::ChangeLayerBlendMode(change_layer_blend_mode::mutation::ChangeLayerBlendMode { layer_id: layer_id.into(), new_blend_mode: value.as_str()?.parse().ok()? })),
        "transformX" => {
            let transform = layer_transform(prior);
            Some(RasterMutation::MoveLayer(spatial_move_layer::mutation::MoveLayer { layer_id: layer_id.into(), new_x: value.as_f64().unwrap_or(transform.x), new_y: transform.y }))
        }
        "transformY" => {
            let transform = layer_transform(prior);
            Some(RasterMutation::MoveLayer(spatial_move_layer::mutation::MoveLayer { layer_id: layer_id.into(), new_x: transform.x, new_y: value.as_f64().unwrap_or(transform.y) }))
        }
        "transformScaleX"|"transformScaleY"|"transformRotation"|"transformShearX"=>{
            let expected=layer_transform(prior).clone();let mut controls=semio_framework_pixels::compositing::frames::decompose(expected.as_affine()).ok()?;
            match field {"transformScaleX"=>controls.scale_x=value.as_f64()?,"transformScaleY"=>controls.scale_y=value.as_f64()?,"transformRotation"=>controls.rotation=value.as_f64()?,_=>controls.shear_x=value.as_f64()?}
            let transform=RasterTransform::from_affine(semio_framework_pixels::compositing::frames::compose(controls).ok()?);
            Some(RasterMutation::ChangeLayerTransform(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform {layer_id:layer_id.into(),expected,transform}))
        }
        "transformSkewY"=>{
            let expected=layer_transform(prior).clone();
            let transform=RasterTransform::from_affine(skewed_vertically(expected.as_affine(),value.as_f64()?)?);
            Some(RasterMutation::ChangeLayerTransform(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform {layer_id:layer_id.into(),expected,transform}))
        }
        "width" => {
            let (width, height) = pixel_extent(prior);
            Some(RasterMutation::ResizeLayer(resize_layer::mutation::ResizeLayer { layer_id: layer_id.into(), new_width: value.as_f64().unwrap_or(f64::from(width)) as u32, new_height: height }))
        }
        "height" => {
            let (width, height) = pixel_extent(prior);
            Some(RasterMutation::ResizeLayer(resize_layer::mutation::ResizeLayer { layer_id: layer_id.into(), new_width: width, new_height: value.as_f64().unwrap_or(f64::from(height)) as u32 }))
        }
        "maskPresent" | "maskEnabled" | "maskInvert" | "maskLinked" | "maskX" | "maskY" | "maskScaleX" | "maskScaleY" | "maskRotation" | "maskShearX" | "maskWidth" | "maskHeight" => {
            let (RasterLayerNode::Pixel { mask: expected, .. } | RasterLayerNode::Group { mask: expected, .. }) = prior else { return None; };
            let mut mask = expected.clone();
            match field {
                "maskPresent" if !value.as_bool()? => mask = None,
                "maskPresent" => { mask.get_or_insert_with(|| RasterLayerMask { enabled: true, linked: true, invert: false, width: None, height: None, image_key: None, transform: RasterTransform::default() }); }
                "maskEnabled" => mask.as_mut()?.enabled = value.as_bool()?,
                "maskInvert" => mask.as_mut()?.invert = value.as_bool()?,
                "maskX" => mask.as_mut()?.transform.x = value.as_f64()?,
                "maskY" => mask.as_mut()?.transform.y = value.as_f64()?,
                "maskLinked" => {
                    let mask=mask.as_mut()?;let linked=value.as_bool()?;
                    if mask.linked!=linked {
                        let layer=layer_transform(prior).as_affine();let identity=[1.0,0.0,0.0,1.0,0.0,0.0];
                        mask.transform=RasterTransform::from_affine(semio_framework_pixels::compositing::frames::reframe(mask.transform.as_affine(),if mask.linked {layer}else{identity},if linked {layer}else{identity}).ok()?);
                        mask.linked=linked;
                    }
                }
                "maskScaleX" | "maskScaleY" | "maskRotation" | "maskShearX" => {
                    let mask=mask.as_mut()?;let mut controls=semio_framework_pixels::compositing::frames::decompose(mask.transform.as_affine()).ok()?;
                    match field {"maskScaleX"=>controls.scale_x=value.as_f64()?,"maskScaleY"=>controls.scale_y=value.as_f64()?,"maskRotation"=>controls.rotation=value.as_f64()?,_=>controls.shear_x=value.as_f64()?}
                    mask.transform=RasterTransform::from_affine(semio_framework_pixels::compositing::frames::compose(controls).ok()?);
                }
                "maskWidth" => mask.as_mut()?.width = Some(value.as_f64()? as u32),
                "maskHeight" => mask.as_mut()?.height = Some(value.as_f64()? as u32),
                _ => return None,
            }
            Some(RasterMutation::ChangeLayerMask(semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask { layer_id: layer_id.into(), expected: expected.clone(), mask }))
        }
        "adjustmentKind" => Some(RasterMutation::ChangeLayerAdjustmentKind(change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind { layer_id: layer_id.into(), new_adjustment_kind: value.as_str().unwrap_or("brightnessContrast").into(), params: None })),
        _ if is_adjustment_parameter(parameter_of(field)) => {
            let RasterLayerNode::Adjustment {adjustment_kind,params,..}=prior else {return None;};
            let name=parameter_of(field);
            let next=if value.is_null() {None} else {Some(RasterAdjustmentValue::new(parameter_value(adjustment_kind,params.get(name),field,semio_framework_pack_json::to_dsl_value(value))?))};
            Some(RasterMutation::ChangeLayerAdjustmentParameter(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter {layer_id:layer_id.into(),parameter:name.into(),expected:params.get(name).cloned().map(RasterAdjustmentValue::new),value:next}))
        }
        _ => None,
    }
}

/// 🎛️ Whether a property names a parameter of some adjustment kind.
fn is_adjustment_parameter(field: &str) -> bool {
    RASTER_ADJUSTMENT_KINDS.iter().any(|kind| adjustment_parameter_names(kind).contains(&field))
}

/// 📐️ Current `(width, height)` for a `Pixel` layer, `(512, 512)` for any other kind — mirrors
/// `resize-layer`'s own inverse-side default.
fn pixel_extent(layer: &RasterLayerNode) -> (u32, u32) {
    match layer {
        RasterLayerNode::Pixel { width, height, .. } => (width.unwrap_or(512), height.unwrap_or(512)),
        _ => (512, 512),
    }
}

/// 🩹️ Builds the `RasterMutation`s for a `patchLayer`/`patchLayers` field write across ids — shared by
/// both payloads below (the only two consumers).
pub fn raster_patch_layer_operations(document: &RasterSnapshot, layer_ids: &[String], field: &str, value: &Value) -> Result<Vec<RasterMutation>, Fault> {
    let valid = match field {
        "name" => value.as_str().is_some(),
        "adjustmentKind" => value.as_str().is_some_and(|v| RASTER_ADJUSTMENT_KINDS.contains(&v)),
        "blendMode" => value.as_str().is_some_and(|v| v.parse::<semio_s_artifact_raster_raster_model::RasterBlendMode>().is_ok()),
        "visible" | "locked" | "clipping" | "alphaLocked" | "maskPresent" | "maskEnabled" | "maskInvert" | "maskLinked" => value.as_bool().is_some(),
        "brightness" | "contrast" => value.is_null() || value.as_f64().is_some_and(|v|v.is_finite()&&(-1.0..=1.0).contains(&v)),
        _ if is_adjustment_parameter(parameter_of(field)) => true,
        "opacity" => value.as_f64().is_some_and(|v| v.is_finite() && (0.0..=1.0).contains(&v)),
        "transformX" | "transformY" | "maskX" | "maskY" | "maskRotation" | "maskShearX" | "transformRotation" | "transformShearX" | "transformSkewY" => value.as_f64().is_some_and(f64::is_finite),
        "maskScaleX" | "maskScaleY" | "transformScaleX" | "transformScaleY" => value.as_f64().is_some_and(|v| v.is_finite() && v != 0.0),
        "width" | "height" | "maskWidth" | "maskHeight" => value.as_f64().is_some_and(|v| v.fract() == 0.0 && (1.0..=16384.0).contains(&v)),
        _ => false,
    };
    if !valid { return Err(Fault::from(if field == "blendMode" { "raster.blend.mode-unknown" } else { "raster-layer-property-invalid" })); }
    layer_ids.iter().map(|id| {
        let layer = find_layer(&document.layers, id).ok_or_else(|| Fault::from("raster-layer-not-found"))?;
        let protection=semio_s_artifact_raster_raster_model::layer_protection(&document.layers,id).unwrap();
        if field=="locked" {if !protection.can_change_lock{return Err(Fault::from("raster-layer-locked"));}}
        else if field!="visible" {semio_s_artifact_raster_raster_model::require_layer_edit(&document.layers,id,matches!(field,"transformX"|"transformY"|"transformScaleX"|"transformScaleY"|"transformRotation"|"transformShearX"|"transformSkewY"|"width"|"height")).map_err(Fault::from)?;}
        if matches!(field, "width" | "height") && !matches!(layer, RasterLayerNode::Pixel { .. }) { return Err(Fault::from("raster-layer-dimensions-require-pixels")); }
        let mutation = raster_mutation_for_field(id, field, value, layer).ok_or_else(|| Fault::from("raster-layer-property-unsupported"))?;
        if let RasterMutation::ChangeLayerAdjustmentParameter(payload)=&mutation {semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter::validate(payload,document).map_err(|code| Fault::from(code.as_str()))?;}
        if let RasterMutation::ChangeLayerTransform(payload)=&mutation {semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::validate(payload,document).map_err(|code| Fault::from(code.as_str()))?;}
        if let RasterMutation::ChangeLayerMask(payload) = &mutation {
            semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::validate(payload, document).map_err(|code| Fault::from(code.as_str()))?;
        }
        Ok(mutation)
    }).collect()
}

/// 📌️ The transform edits of `field` with the chosen pivot kept in place and, if asked, proportions kept.
pub fn anchor_transforms(document: &RasterSnapshot, field: &str, config: &RasterConfig, mut operations: Vec<RasterMutation>) -> Result<Vec<RasterMutation>, Fault> {
    let options = &config.size_options;
    for operation in &mut operations {
        let RasterMutation::ChangeLayerTransform(payload) = operation else { continue };
        let layer = find_layer(&document.layers, &payload.layer_id).ok_or_else(|| Fault::from("raster-layer-not-found"))?;
        let (width, height) = if matches!(layer, RasterLayerNode::Pixel { .. }) { pixel_extent(layer) } else { (0, 0) };
        let pivot = pivot_point(&options.pivot, f64::from(width), f64::from(height)).ok_or_else(|| Fault::from("raster-layer-property-invalid"))?;
        let previous = payload.expected.as_affine();
        let mut next = payload.transform.as_affine();
        if options.constrain_transform {
            next = proportional(previous, next, field);
        }
        payload.transform = RasterTransform::from_affine(pinned(previous, next, pivot));
        semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::validate(payload, document).map_err(|code| Fault::from(code.as_str()))?;
    }
    Ok(operations)
}

/// 🩹️ Parses a `patchLayer`/`patchLayers` wire `value` as JSON text (falling back to a plain JSON string
/// when it isn't valid JSON) — mirrors `draw_ui::patch_value_json`.
pub fn patch_value_json(field: &str, value: &str) -> Value {
    if matches!(field, "name" | "blendMode" | "adjustmentKind") { Value::String(value.to_string()) } else { semio_framework_pack_json::parse(value, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| Value::String(value.to_string())) }
}
//#endregion 🔖️Shared

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-layer")]
pub struct PatchLayer {
    pub layer_id: String,
    pub field: String,
    pub value: String,
}

pub fn handle(payload: &PatchLayer, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let json_value = patch_value_json(&payload.field, &payload.value);
    let operations = raster_patch_layer_operations(doc.snapshot, std::slice::from_ref(&payload.layer_id), &payload.field, &json_value)?;
    let operations = anchor_transforms(doc.snapshot, &payload.field, cfg.snapshot, operations)?;
    if operations.is_empty() {
        Ok(Emit::default())
    } else {
        Ok(Emit::mutations(operations))
    }
}
