//! 🌈️ `apply-filter` — one image filter on a layer's pixels, stated as its intent: the layer, the filter, its parameters and
//! the pixel selection it is clipped to. A filter changes colour channels, so it has no meaning on a mask's coverage. The filter
//! runs on every application through the ONE pixel engine of its family (`semio_framework_pixels::editing::PixelEditJob`, or
//! for the effect filters `semio_framework_pixels_adjust::EffectJob`, each byte-equal to its TypeScript twin), so a history edit
//! of the filter or a parameter replays onto whatever base it lands on. The filtered image is filed exactly like a painted
//! stroke's (`paint-stroke`'s canvas: a new content-addressed asset in the lossless image-pack carrier, the replaced image
//! released once nothing else shows it). Geometry that changes the image's extent (rotate, resize, crop) is not a filter.
//! Design §17.2, ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING.

use semio_s_artifact_raster_raster_diff::{canvas, computed_once, painted, painted_diff, Painted, Refusal};
use crate::paint_stroke::{painted_inverse, refused, selection_mask};
use crate::kernel_job::{RasterKernelIntent, RasterKernelJob};
use semio_s_artifact_raster_raster_model::{adjustment_parameter_names, effect_from_lookup, Effect, RasterSelectionSpans};
use semio_framework_value::DslValue;
use semio_s_artifact_raster_raster_diff::RasterDiff;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework_pixels::editing::{PixelEditError, PixelEditJob, PixelOperation, PixelProgress};
use semio_framework_pixels::decontaminate::DecontaminateJob;
use semio_framework_pixels::gaussian::{GaussianJob, Sharpening};
use semio_framework_pixels::RasterImage;

//#region 🔖️Payload
/// 🌈️ Every filter a layer image takes in place, with the closed range of its one `amount` parameter; a filter without a
/// range takes no amount. Posterize levels and the blur radius are whole numbers. The effect filters take the named integer
/// parameters of their adjustment kind instead.
pub const RASTER_FILTERS: &[(&str, Option<(f64, f64)>)] = &[
    ("invert", None),
    ("grayscale", None),
    ("clear", None),
    ("flipHorizontal", None),
    ("flipVertical", None),
    ("brightness", Some((-1.0, 1.0))),
    ("contrast", Some((-1.0, 1.0))),
    ("saturation", Some((-1.0, 1.0))),
    ("gamma", Some((0.01, 10.0))),
    ("blur", Some((0.0, 16.0))),
    ("sharpen", Some((0.0, 5.0))),
    ("gaussianBlur", Some((0.0, 100.0))),
    ("unsharpMask", None),
    ("decontaminate", Some((1.0, 16.0))),
    ("levels", None),
    ("curves", None),
    ("hueSaturation", None),
    ("colorBalance", None),
    ("threshold", None),
    ("posterize", None),
    ("noise", None),
    ("exposure", None),
    ("vibrance", None),
    ("lut", None),
];

/// 🔪️ The optional parameters of `unsharpMask`: name, least, most and the value of an absent one; `amount` is a percentage and
/// `radius` the standard deviation in pixels. Only `radius` may be a fraction.
pub const RASTER_UNSHARP_PARAMETERS: [(&str, f64, f64, f64); 3] = [("amount", 0.0, 500.0, 100.0), ("radius", 0.1, 100.0, 1.0), ("threshold", 0.0, 255.0, 0.0)];

/// 🎛️ The filters that run as a pixel effect over the adjustment parameters of their kind.
pub const RASTER_EFFECT_FILTERS: [&str; 10] = ["levels", "curves", "hueSaturation", "colorBalance", "threshold", "posterize", "noise", "exposure", "vibrance", "lut"];

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ApplyFilter {
    pub layer_id: String,
    pub filter: String,
    pub params: DslValue,
    pub selection: Option<RasterSelectionSpans>,
}

/// 🏗️ Builder — wraps an unclipped filter in its dispatch variant.
pub fn apply_filter<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::apply_filter::ApplyFilter> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(layer_id: impl Into<String>, filter: &str, params: DslValue) -> Op {
    Op::from(ApplyFilter { layer_id: layer_id.into(), filter: filter.to_string(), params, selection: None })
}

/// 🔢️ The parameters of an amount filter: `{"amount": amount}`.
pub fn amount_params(amount: f64) -> DslValue {
    DslValue::Object(vec![("amount".to_string(), DslValue::float(amount))])
}

/// 🫙️ The parameters of a filter that takes none.
pub fn no_params() -> DslValue {
    DslValue::Object(Vec::new())
}

/// 🎯️ The target every filter repaints: the layer's own pixels.
const FILTER_TARGET: &str = "pixels";
//#endregion 🔖️Payload

//#region 🌈️Filter
/// 🧯️ The payload-intrinsic laws the schema states (vocabulary, per-filter parameters, a flip takes no selection, ordered
/// selection runs), checked again before any pixel moves; the first one broken, as the field it names.
pub fn invalid_field(payload: &ApplyFilter) -> Option<&'static str> {
    let Some((_, range)) = RASTER_FILTERS.iter().find(|(filter, _)| *filter == payload.filter) else {
        return Some("filter");
    };
    let Some(entries) = payload.params.as_object() else {
        return Some("params");
    };
    let admitted = if RASTER_EFFECT_FILTERS.contains(&payload.filter.as_str()) {
        let names = adjustment_parameter_names(&payload.filter);
        entries.iter().enumerate().all(|(index, (name, _))| names.contains(&name.as_str()) && entries[..index].iter().all(|(other, _)| other != name)) && effect(payload).is_some()
    } else if payload.filter == "unsharpMask" {
        entries.iter().enumerate().all(|(index, (name, _))| RASTER_UNSHARP_PARAMETERS.iter().any(|parameter| parameter.0 == name) && entries[..index].iter().all(|(other, _)| other != name)) && unsharp(&payload.params).is_some()
    } else {
        match range {
            None => entries.is_empty(),
            Some((min, max)) => entries.len() == 1 && amount(payload).is_some_and(|amount| amount.is_finite() && amount >= *min && amount <= *max && (!matches!(payload.filter.as_str(), "blur" | "decontaminate") || amount.fract() == 0.0)),
        }
    };
    if !admitted {
        return Some("params");
    }
    if payload.selection.is_some() && matches!(payload.filter.as_str(), "flipHorizontal" | "flipVertical") {
        return Some("selection");
    }
    None
}

/// 🧯️ The first broken law as its field and message.
pub fn invariant_fields(payload: &ApplyFilter) -> Result<(), (&'static str, String)> {
    match invalid_field(payload) {
        Some("filter") => Err(("filter", format!("\"{}\" is not a filter.", payload.filter))),
        Some("params") => Err(("params", format!("The {} filter does not take these parameters.", payload.filter))),
        Some(_) => Err(("selection", "A flip mirrors the whole image; it takes no selection.".to_string())),
        None => Ok(()),
    }
}

/// 🧯️ Complete intrinsic filter validation for cold application.
pub fn invariant(payload: &ApplyFilter) -> Result<(), (&'static str, String)> {
    invariant_fields(payload)
}

/// 🔢️ The stated `amount`, if the parameters hold one.
pub fn amount(payload: &ApplyFilter) -> Option<f64> {
    payload.params.get("amount").and_then(DslValue::as_f64)
}

/// ✨️ The pixel effect an effect filter means; `None` for the other filters and for parameters its kind refuses.
pub fn effect(payload: &ApplyFilter) -> Option<Effect> {
    if !RASTER_EFFECT_FILTERS.contains(&payload.filter.as_str()) {
        return None;
    }
    effect_from_lookup(&payload.filter, &|name| payload.params.get(name)).ok()
}

/// 🔪️ The amount, radius and threshold `params` mean; `None` when one is outside its range.
pub fn unsharp(params: &DslValue) -> Option<(u32, f64, u8)> {
    let [amount, radius, threshold] = RASTER_UNSHARP_PARAMETERS.map(|(name, least, most, default)| {
        let value = match params.get(name) {
            Some(value) => value.as_f64(),
            None => Some(default),
        };
        value.filter(|value| (least..=most).contains(value) && (name == "radius" || value.fract() == 0.0))
    });
    Some((amount? as u32, radius?, threshold? as u8))
}

/// 🌫️ The standard deviation and sharpening of a filter that reads a neighbourhood through the Gaussian engine.
pub fn neighbourhood(payload: &ApplyFilter) -> Option<(f64, Sharpening)> {
    match payload.filter.as_str() {
        "gaussianBlur" => Some((amount(payload)?, Sharpening::None)),
        "unsharpMask" => unsharp(&payload.params).map(|(amount, radius, threshold)| (radius, Sharpening::Unsharp { amount, threshold })),
        _ => None,
    }
}

/// 🎛️ The pixel-engine operation `payload` names; `None` for an effect filter and for a name no filter has.
pub fn operation(payload: &ApplyFilter) -> Option<PixelOperation> {
    let amount = amount(payload).unwrap_or(0.0);
    Some(match payload.filter.as_str() {
        "invert" => PixelOperation::Invert,
        "grayscale" => PixelOperation::Grayscale,
        "clear" => PixelOperation::Clear,
        "flipHorizontal" => PixelOperation::FlipHorizontal,
        "flipVertical" => PixelOperation::FlipVertical,
        "brightness" => PixelOperation::Brightness(amount),
        "contrast" => PixelOperation::Contrast(amount),
        "saturation" => PixelOperation::Saturation(amount),
        "gamma" => PixelOperation::Gamma(amount),
        "blur" => PixelOperation::Blur(amount as u8),
        "sharpen" => PixelOperation::Sharpen(amount),
        _ => return None,
    })
}

/// 🚫️ The typed refusal of a name the pixel engine has no operation for.
pub fn unknown_filter(filter: &str) -> Refusal {
    Refusal::Fatal("mutation.invariant", format!("\"{filter}\" is not a filter."))
}

/// 🏘️ Whether the filter reads the pixels around each pixel through its own job instead of the pixel engine.
pub fn reads_neighbours(payload: &ApplyFilter) -> bool {
    matches!(payload.filter.as_str(), "gaussianBlur" | "unsharpMask" | "decontaminate")
}

/// 🧵️ One neighbourhood filter with an explicit pixel grant per turn, the one route of the commit, the preview and the
/// retained pixel computation; dropping it cancels it.
pub enum NeighbourhoodJob {
    Unchanged(Option<RasterImage>, usize),
    Gaussian(GaussianJob),
    Decontaminate(DecontaminateJob),
}

impl NeighbourhoodJob {
    pub fn new(payload: &ApplyFilter, image: RasterImage, selection: Option<Vec<u8>>) -> Result<Self, PixelEditError> {
        let pixels = image.width as usize * image.height as usize;
        if payload.filter == "decontaminate" {
            return match selection {
                Some(coverage) => DecontaminateJob::new(image, coverage, amount(payload).unwrap_or(1.0) as u32).map(Self::Decontaminate),
                None => Ok(Self::Unchanged(Some(image), pixels)),
            };
        }
        match neighbourhood(payload) {
            Some((sigma, sharpening)) if sigma > 0.0 => GaussianJob::new(image, sigma, sharpening, selection).map(Self::Gaussian),
            _ => Ok(Self::Unchanged(Some(image), pixels)),
        }
    }

    /// 📏️ Bytes admitting the job reserves, the copies of the image and selection it takes included.
    pub fn capacity_bytes(payload: &ApplyFilter, width: u32, height: u32, selected: bool) -> usize {
        let pixels = width as usize * height as usize;
        let taken = pixels * 4 + if selected { pixels } else { 0 };
        taken + if payload.filter == "decontaminate" {
            if selected { DecontaminateJob::capacity_bytes(width, height) } else { 0 }
        } else {
            neighbourhood(payload).filter(|(sigma, _)| *sigma > 0.0).map_or(0, |(sigma, _)| GaussianJob::capacity_bytes(width, height, sigma))
        }
    }

    pub fn advance(&mut self, budget: usize) -> Result<PixelProgress, PixelEditError> {
        match self {
            Self::Unchanged(_, pixels) => Ok(PixelProgress { completed: *pixels, total: *pixels, done: true }),
            Self::Gaussian(job) => job.advance(budget),
            Self::Decontaminate(job) => job.advance(budget),
        }
    }

    pub fn finish(self) -> Result<RasterImage, PixelEditError> {
        match self {
            Self::Unchanged(image, _) => image.ok_or(PixelEditError::Incomplete),
            Self::Gaussian(job) => job.finish(),
            Self::Decontaminate(job) => job.finish(),
        }
    }
}

/// 🧮️ The pixels `payload` turns `image` into where `selection` covers it: the one kernel route of the commit and of a
/// preview.
pub fn filtered_pixels(payload: &ApplyFilter, image: RasterImage, selection: Option<Vec<u8>>) -> Result<Vec<u8>, Refusal> {
    let rasterize = |error: semio_framework_pixels::editing::PixelEditError| Refusal::Fatal("mutation.apply.rasterize", error.to_string());
    Ok(if reads_neighbours(payload) {
        let mut job = NeighbourhoodJob::new(payload, image, selection).map_err(rasterize)?;
        while !job.advance(65_536).map_err(rasterize)?.done {}
        job.finish().map_err(rasterize)?.pixels
    } else if let Some(effect) = effect(payload) {
        RasterKernelJob::run(&RasterKernelIntent::Effect(effect), image.width, image.height, image.pixels, selection).map_err(|error| Refusal::Fatal("mutation.apply.rasterize", error.to_string()))?
    } else {
        let operation = operation(payload).ok_or_else(|| unknown_filter(&payload.filter))?;
        let mut job = PixelEditJob::new(image, operation, selection).map_err(rasterize)?;
        while !job.advance(65_536).map_err(rasterize)?.done {}
        job.into_result().map_err(rasterize)?.pixels
    })
}

/// 🫥️ Whether `filter` takes transparency away or moves it, which a locked layer refuses.
pub fn moves_alpha(filter: &str) -> bool {
    matches!(filter, "clear" | "flipHorizontal" | "flipVertical")
}

/// 🌈️ Runs `payload` on `base`'s target image through the pixel engine; `Ok(None)` when no pixel changes.
fn filter(payload: &ApplyFilter, base: &RasterSnapshot) -> Result<Option<Painted>, Refusal> {
    computed_once(payload, canvas(&payload.layer_id, FILTER_TARGET, base)?, |canvas| {
        if canvas.alpha_locked && moves_alpha(&payload.filter) {
            return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{}\" has its transparent pixels locked.", payload.layer_id)));
        }
        let Some(frame) = canvas.source.frames.first() else { return Err(Refusal::Fatal("mutation.apply.image-invalid", "The target image has no frame.".to_string())) };
        let image = RasterImage { width: canvas.source.width, height: canvas.source.height, pixels: frame.rgba8.clone() };
        let selection = match &payload.selection {
            Some(spans) => Some(selection_mask(spans, image.pixels.len() / 4).ok_or_else(|| Refusal::Error("mutation.target-mismatch", format!("The selection reaches past the {}×{} image.", image.width, image.height)))?),
            None => None,
        };
        let filtered = filtered_pixels(payload, image, selection)?;
        if canvas.source.frames.first().is_some_and(|frame| frame.rgba8 == filtered) {
            return Ok(None);
        }
        Ok(Some(painted(canvas, filtered, &payload.layer_id)))
    })
}

/// 🏷️ The filter's English and German name.
fn filter_name(filter: &str) -> (&'static str, &'static str) {
    match filter {
        "invert" => ("Invert", "Invertieren"),
        "grayscale" => ("Grayscale", "Graustufen"),
        "clear" => ("Clear", "Leeren"),
        "flipHorizontal" => ("Flip horizontally", "Horizontal spiegeln"),
        "flipVertical" => ("Flip vertically", "Vertikal spiegeln"),
        "brightness" => ("Brightness", "Helligkeit"),
        "contrast" => ("Contrast", "Kontrast"),
        "saturation" => ("Saturation", "Sättigung"),
        "gamma" => ("Gamma", "Gamma"),
        "levels" => ("Levels", "Tonwertkorrektur"),
        "curves" => ("Curves", "Gradationskurven"),
        "hueSaturation" => ("Hue/Saturation", "Farbton/Sättigung"),
        "colorBalance" => ("Colour balance", "Farbbalance"),
        "noise" => ("Noise", "Rauschen"),
        "exposure" => ("Exposure", "Belichtung"),
        "vibrance" => ("Vibrance", "Dynamik"),
        "lut" => ("Colour lookup", "Farbtabelle"),
        "threshold" => ("Threshold", "Schwellenwert"),
        "posterize" => ("Posterize", "Tontrennung"),
        "blur" => ("Blur", "Weichzeichnen"),
        "sharpen" => ("Sharpen", "Schärfen"),
        "gaussianBlur" => ("Gaussian blur", "Gaußscher Weichzeichner"),
        "unsharpMask" => ("Unsharp mask", "Unscharf maskieren"),
        "decontaminate" => ("Decontaminate colours", "Farbsäume entfernen"),
        _ => ("Filter", "Filter"),
    }
}
//#endregion 🌈️Filter

//#region 🔖️Diff
/// 🔺️ The filter's diff on `base`: the filtered image filed under its content key, the layer (or its mask) pointed at it,
/// the replaced image released when nothing else shows it.
pub fn diff(payload: &ApplyFilter, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    if let Err((field, message)) = invariant(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [field.to_string()]);
    }
    match filter(payload, base) {
        Ok(Some(filtered)) => painted_diff(filtered, base, &payload.layer_id, FILTER_TARGET, None),
        Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The {} filter changes no pixel of layer \"{}\".", payload.filter, payload.layer_id)),
        Err(refusal) => refused(refusal, &payload.layer_id),
    }
}
//#endregion 🔖️Diff

//#region 🔖️Inverse
/// ↩️ The steps that undo the filter on `base` — the same restoration a painted stroke's inverse runs. Nothing when the
/// filter changed nothing.
pub fn inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::apply_filter::ApplyFilter> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &ApplyFilter, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
    if invariant(payload).is_err() {
        return Ok(Vec::new());
    }
    let Ok(Some(filtered)) = filter(payload, base) else { return Ok(Vec::new() )};
    painted_inverse(filtered, base, &payload.layer_id, FILTER_TARGET, None)?

    })
}
//#endregion 🔖️Inverse

//#region 🔖️Kind
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ApplyFilter where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::apply_filter::ApplyFilter> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {

    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "apply", entity: "filter", kind: "apply-filter", record: "FilteredImage" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = filter_name(&self.filter);
        let (en, de) = match amount(self) {
            Some(amount) => (format!("{en} {amount}"), format!("{de} {amount}")),
            None => (en.to_string(), de.to_string()),
        };
        let layer = &self.layer_id;
        semio_ui_locale::LocalizedLabel::native(&format!("{en} on layer {layer}"), &format!("{de} auf Ebene {layer}"))
    }

    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ApplyFilter where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::apply_filter::ApplyFilter> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Kind

//#region 🧪️Tests
//#endregion 🧪️Tests
