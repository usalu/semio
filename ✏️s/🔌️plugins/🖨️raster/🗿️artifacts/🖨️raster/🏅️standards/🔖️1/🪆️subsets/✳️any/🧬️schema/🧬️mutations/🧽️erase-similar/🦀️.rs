//! 🧽️ `erase-similar` — one magic eraser click stated as its intent: the layer, the target, the seed pixel, the colour
//! tolerance, whether only the connected region is taken, and the pixel selection that clips it. The similar pixels are found
//! and erased on every application by the deterministic kernel `semio_framework_pixels::editing::similar`, so a history edit
//! of the seed, the tolerance or the contiguity replays onto whatever base it lands on. The result is filed like a painted
//! stroke's.

use crate::fill_region::RasterSeed;
use crate::paint_stroke::{repainted_diff, repainted_inverse, refused, selection_mask, RASTER_PAINT_TARGETS};
use semio_s_artifact_raster_raster_diff::{canvas, computed_once, painted, Painted, Refusal, RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_framework_pixels::editing::similar::{erase_in_place, similar_selection};
use semio_framework_pixels::RasterImage;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct EraseSimilar {
    pub layer_id: String,
    pub target: String,
    pub seed: RasterSeed,
    pub tolerance: u32,
    pub contiguous: bool,
    pub selection: Option<RasterSelectionSpans>,
}
//#endregion 🔖️Payload

//#region 🧽️Erase
/// 🧯️ The payload-intrinsic laws the schema states, checked before any pixel moves.
pub fn invariant(payload: &EraseSimilar) -> Result<(), (&'static str, String)> {
    if !RASTER_PAINT_TARGETS.contains(&payload.target.as_str()) {
        return Err(("target", format!("Erase target \"{}\" is neither pixels nor mask.", payload.target)));
    }
    if payload.tolerance > 255 {
        return Err(("tolerance", format!("A colour tolerance lies within 0..255, not {}.", payload.tolerance)));
    }
    Ok(())
}

/// 🧽️ Erases `payload` on `base`; `Ok(None)` when no pixel changes (the region is already transparent).
fn erase(payload: &EraseSimilar, base: &RasterSnapshot) -> Result<Option<Painted>, Refusal> {
    computed_once(payload, canvas(&payload.layer_id, &payload.target, base)?, |canvas| {
        if canvas.alpha_locked {
            return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{}\" has its transparent pixels locked.", payload.layer_id)));
        }
        let Some(frame) = canvas.source.frames.first() else { return Err(Refusal::Fatal("mutation.apply.image-invalid", "The target image has no frame.".to_string())) };
        let mut image = RasterImage { width: canvas.source.width, height: canvas.source.height, pixels: frame.rgba8.clone() };
        if payload.seed.x >= image.width || payload.seed.y >= image.height {
            return Err(Refusal::Error("mutation.target-mismatch", format!("The seed ({}, {}) lies outside the {}×{} image.", payload.seed.x, payload.seed.y, image.width, image.height)));
        }
        let selection = match &payload.selection {
            Some(spans) => Some(selection_mask(spans, image.pixels.len() / 4).ok_or_else(|| Refusal::Error("mutation.target-mismatch", format!("The selection reaches past the {}×{} image.", image.width, image.height)))?),
            None => None,
        };
        let region = similar_selection(&image, payload.seed.x, payload.seed.y, payload.tolerance as u8, payload.contiguous, selection.as_deref()).map_err(|error| Refusal::Fatal("mutation.apply.rasterize", error.to_string()))?;
        if !erase_in_place(&mut image, &region, payload.target == "mask").map_err(|error| Refusal::Fatal("mutation.apply.rasterize", error.to_string()))? {
            return Ok(None);
        }
        Ok(Some(painted(canvas, image.pixels, &payload.layer_id)))
    })
}
//#endregion 🧽️Erase

//#region 🔖️Diff
/// 🔺️ The erasure's diff on `base`, filed like a repaint.
pub fn diff(payload: &EraseSimilar, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    if let Err((field, message)) = invariant(payload) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [field.to_string()]);
    }
    match erase(payload, base) {
        Ok(Some(erased)) => repainted_diff(erased, base, &payload.layer_id, &payload.target),
        Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The magic eraser changes no pixel of layer \"{}\".", payload.layer_id)),
        Err(refusal) => refused(refusal, &payload.layer_id),
    }
}
//#endregion 🔖️Diff

//#region 🔖️Inverse
/// ↩️ The steps that restore the erased pixels on `base`; nothing when the click changed nothing.
pub fn inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::erase_similar::EraseSimilar> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &EraseSimilar, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if invariant(payload).is_err() {
        return Ok(Vec::new());
    }
    let Ok(Some(erased)) = erase(payload, base) else { return Ok(Vec::new()) };
    repainted_inverse(erased, base, &payload.layer_id, &payload.target)
}
//#endregion 🔖️Inverse

//#region 🔖️Kind
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for EraseSimilar where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::erase_similar::EraseSimilar> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "clear", entity: "region", kind: "erase-similar", record: "ClearedSimilar" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = match self.target.as_str() {
            "mask" => ("Magic mask eraser", "Magischer Maskenradierer"),
            _ => ("Magic eraser", "Magischer Radierer"),
        };
        let (x, y) = (self.seed.x, self.seed.y);
        semio_ui_locale::LocalizedLabel::native(&format!("{en} at ({x}, {y}) on layer {}", self.layer_id), &format!("{de} bei ({x}, {y}) auf Ebene {}", self.layer_id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for EraseSimilar where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::erase_similar::EraseSimilar> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse(self, base)
    }
}
//#endregion 🔖️Kind
