//! 🌈️ `gradient-fill` — one linear or radial gradient drawn over a layer's pixels or blended into its mask, stated as its
//! intent: the layer, the target, the gradient in the target image's pixels and the pixel selection it is clipped to. The
//! gradient runs on every application through the pixel effect engine (`semio_framework_pixels_adjust`, byte-equal to its
//! TypeScript twin), so a history edit of an end point or a stop replays onto whatever base it lands on. On a mask the grey
//! level of each gradient colour becomes coverage, weighted by the colour's alpha.

use crate::kernel_job::{RasterKernelIntent, RasterKernelJob};
use crate::paint_stroke::{refused, repainted_diff, repainted_inverse, selection_mask, RASTER_PAINT_TARGETS};
use semio_s_artifact_raster_raster_diff::{canvas, computed_once, painted, Painted, RasterDiff, Refusal};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_framework_pixels_adjust::{Effect, GradientStop, Kernel, Shape};

//#region 🔖️Payload
/// 🛑️ One colour stop: its position in 65536ths of the way from start to end and its straight RGBA8 colour.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "gradient-stop")]
pub struct RasterGradientStop {
    pub at: u32,
    pub color: Vec<u32>,
}

/// 🌈️ A gradient: its shape (`linear` or `radial`), end points in whole pixels, stops, dithering and opacity out of 255.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "gradient")]
pub struct RasterGradient {
    pub shape: String,
    pub start: [i32; 2],
    pub end: [i32; 2],
    pub stops: Vec<RasterGradientStop>,
    pub dither: bool,
    pub opacity: u32,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct GradientFill {
    pub layer_id: String,
    pub target: String,
    pub gradient: RasterGradient,
    pub selection: Option<RasterSelectionSpans>,
}

/// 🏗️ Builder — wraps an unclipped gradient in its dispatch variant.
pub fn gradient_fill<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::gradient_fill::GradientFill> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(layer_id: impl Into<String>, target: &str, gradient: RasterGradient) -> Op {
    Op::from(GradientFill { layer_id: layer_id.into(), target: target.to_string(), gradient, selection: None })
}
//#endregion 🔖️Payload

//#region 🌈️Gradient
/// ✨️ The pixel effect `gradient` means, `None` when the effect engine refuses it.
pub fn effect(gradient: &RasterGradient) -> Option<Effect> {
    let shape = match gradient.shape.as_str() {
        "linear" => Shape::Linear,
        "radial" => Shape::Radial,
        _ => return None,
    };
    let stops = gradient.stops.iter().map(|stop| {
        let [red, green, blue, alpha] = stop.color.as_slice() else { return None };
        let byte = |value: &u32| u8::try_from(*value).ok();
        Some(GradientStop { at: stop.at, color: [byte(red)?, byte(green)?, byte(blue)?, byte(alpha)?] })
    }).collect::<Option<Vec<_>>>()?;
    let effect = Effect::Gradient { shape, start: gradient.start, end: gradient.end, stops, dither: gradient.dither, opacity: u8::try_from(gradient.opacity).ok()? };
    Kernel::new(&effect).is_ok().then_some(effect)
}

/// 🧯️ The payload-intrinsic laws, checked again before any pixel moves; the first one broken, as the field it names.
pub fn invariant(payload: &GradientFill) -> Result<(), (&'static str, String)> {
    if !RASTER_PAINT_TARGETS.contains(&payload.target.as_str()) {
        return Err(("target", format!("Gradient target \"{}\" is neither pixels nor mask.", payload.target)));
    }
    match effect(&payload.gradient) {
        Some(_) => Ok(()),
        None => Err(("gradient", "A gradient needs a known shape, two different end points, 2 to 16 ordered stops and channels within 0..255.".to_string())),
    }
}

/// 🎛️ The kernel intent an admitted `payload` means.
pub fn intent(payload: &GradientFill) -> Option<RasterKernelIntent> {
    let effect = effect(&payload.gradient)?;
    Some(if payload.target == "mask" { RasterKernelIntent::MaskGradient(effect) } else { RasterKernelIntent::Effect(effect) })
}

fn target(payload: &GradientFill) -> &str {
    &payload.target
}

fn name(payload: &GradientFill) -> (&'static str, &'static str) {
    match (payload.target.as_str(), payload.gradient.shape.as_str()) {
        ("mask", _) => ("Mask gradient", "Maskenverlauf"),
        (_, "radial") => ("Radial gradient", "Radialer Verlauf"),
        _ => ("Linear gradient", "Linearer Verlauf"),
    }
}
//#endregion 🌈️Gradient

/// 🏃️ Runs `payload` on `base`'s target image; `Ok(None)` when no pixel changes.
fn change(payload: &GradientFill, base: &RasterSnapshot) -> Result<Option<Painted>, Refusal> {
    computed_once(payload, canvas(&payload.layer_id, target(payload), base)?, |canvas| {
        let Some(frame) = canvas.source.frames.first() else { return Err(Refusal::Fatal("mutation.apply.image-invalid", "The target image has no frame.".to_string())) };
        let (width, height, pixels) = (canvas.source.width, canvas.source.height, frame.rgba8.clone());
        let selection = match &payload.selection {
            Some(spans) => Some(selection_mask(spans, pixels.len() / 4).ok_or_else(|| Refusal::Error("mutation.target-mismatch", format!("The selection reaches past the {width}×{height} image.")))?),
            None => None,
        };
        let Some(intent) = intent(payload) else { return Ok(None) };
        let changed = RasterKernelJob::run(&intent, width, height, pixels, selection).map_err(|error| Refusal::Fatal("mutation.apply.rasterize", error.to_string()))?;
        if canvas.source.frames.first().is_some_and(|frame| frame.rgba8 == changed) {
            return Ok(None);
        }
        Ok(Some(painted(canvas, changed, &payload.layer_id)))
    })
}

//#region 🔖️Diff
/// 🔺️ The diff on `base`: the changed image filed under its content key and the layer (or its mask) pointed at it, the replaced image
/// released when nothing else shows it.
pub fn diff(payload: &GradientFill, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    if let Err((field, message)) = invariant(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [field.to_string()]);
    }
    match change(payload, base) {
        Ok(Some(changed)) => repainted_diff(changed, base, &payload.layer_id, target(payload)),
        Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Nothing changes on layer \"{}\".", payload.layer_id)),
        Err(refusal) => refused(refusal, &payload.layer_id),
    }
}
//#endregion 🔖️Diff

//#region 🔖️Inverse
/// ↩️ The steps that undo it on `base` — the same restoration a painted stroke's inverse runs. Nothing when it changed nothing.
pub fn inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::gradient_fill::GradientFill> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &GradientFill, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if invariant(payload).is_err() {
        return Ok(Vec::new());
    }
    let Ok(Some(changed)) = change(payload, base) else { return Ok(Vec::new()) };
    repainted_inverse(changed, base, &payload.layer_id, target(payload))
}
//#endregion 🔖️Inverse

//#region 🔖️Kind
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for GradientFill where Op: protocol::Mutation<RasterSnapshot, Diff = RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::gradient_fill::GradientFill> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "paint", entity: "gradient", kind: "gradient-fill", record: "PaintedGradient" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = name(self);
        let layer = &self.layer_id;
        semio_ui_locale::LocalizedLabel::native(&format!("{en} on layer {layer}"), &format!("{de} auf Ebene {layer}"))
    }

    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for GradientFill where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::gradient_fill::GradientFill> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse(self, base)
    }
}
//#endregion 🔖️Kind
