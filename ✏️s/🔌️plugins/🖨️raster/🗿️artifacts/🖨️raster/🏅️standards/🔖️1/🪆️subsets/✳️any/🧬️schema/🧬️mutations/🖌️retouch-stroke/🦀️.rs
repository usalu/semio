//! 🖌️ `retouch-stroke` — one clone, heal, smudge, dodge or burn stroke on a layer's pixels, stated as its intent: the layer,
//! the brush, the stroke in sixteenths of a pixel and the pixel selection it is clipped to. A retouch changes colour, so it
//! has no meaning on a mask's coverage. The stroke runs on every application through the retouch engine
//! (`semio_framework_pixels_adjust`, byte-equal to its TypeScript twin), so a history edit replays onto whatever base it
//! lands on. Only the clone and heal source offset enters the document; the picked source point stays with its author.

use crate::kernel_job::{RasterKernelIntent, RasterKernelJob};
use crate::paint_stroke::{refused, repainted_diff, repainted_inverse, selection_mask};
use semio_s_artifact_raster_raster_diff::{canvas, computed_once, painted, Painted, RasterDiff, Refusal};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_framework_pixels_adjust::{stroke_dabs, Retouch, Stroke, TonalRange, MAXIMUM_SIDE};

//#region 🔖️Payload
/// 🪄️ The retouch brush: `clone`, `heal`, `smudge`, `dodge` or `burn`, the source offset in pixels of clone and heal and
/// the tonal range of dodge and burn.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "retouch")]
pub struct RasterRetouch {
    pub kind: String,
    pub offset: [i32; 2],
    pub range: String,
}

/// ✏️ The brush path: points and diameter in sixteenths of a pixel, hardness and strength out of 255.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "retouch-path")]
pub struct RasterRetouchPath {
    pub points: Vec<[i32; 2]>,
    pub size: u32,
    pub hardness: u32,
    pub strength: u32,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RetouchStroke {
    pub layer_id: String,
    pub retouch: RasterRetouch,
    pub stroke: RasterRetouchPath,
    pub selection: Option<RasterSelectionSpans>,
}

/// 🎯️ A retouch repaints the layer's own pixels.
const TARGET: &str = "pixels";
//#endregion 🔖️Payload

//#region 🖌️Retouch
/// 🪄️ The engine brush `retouch` means, `None` for an unknown kind or range and an offset past the image limit.
pub fn brush(retouch: &RasterRetouch) -> Option<Retouch> {
    let offset = retouch.offset;
    let range = match retouch.range.as_str() {
        "shadows" => TonalRange::Shadows,
        "midtones" => TonalRange::Midtones,
        "highlights" => TonalRange::Highlights,
        "all" => TonalRange::All,
        _ => return None,
    };
    if offset.iter().any(|value| value.unsigned_abs() > MAXIMUM_SIDE) {
        return None;
    }
    Some(match retouch.kind.as_str() {
        "clone" => Retouch::Clone { offset },
        "heal" => Retouch::Heal { offset },
        "smudge" => Retouch::Smudge,
        "dodge" => Retouch::Dodge { range },
        "burn" => Retouch::Burn { range },
        _ => return None,
    })
}

/// ✏️ The engine stroke `path` means, `None` when the engine refuses it.
pub fn stroke(path: &RasterRetouchPath) -> Option<Stroke> {
    let stroke = Stroke { points: path.points.clone(), size: path.size, hardness: u8::try_from(path.hardness).ok()?, strength: u8::try_from(path.strength).ok()? };
    stroke_dabs(&stroke).is_ok().then_some(stroke)
}

/// 🧯️ The payload-intrinsic laws, checked again before any pixel moves; the first one broken, as the field it names.
pub fn invariant(payload: &RetouchStroke) -> Result<(), (&'static str, String)> {
    if brush(&payload.retouch).is_none() {
        return Err(("retouch", "A retouch needs a known brush and tonal range and a source offset within the image limit.".to_string()));
    }
    if stroke(&payload.stroke).is_none() {
        return Err(("stroke", "A retouch stroke needs 1 to 8192 points, a diameter of 1 to 1024 pixels and hardness and strength within 0..255.".to_string()));
    }
    Ok(())
}

/// 🎛️ The kernel intent an admitted `payload` means.
pub fn intent(payload: &RetouchStroke) -> Option<RasterKernelIntent> {
    Some(RasterKernelIntent::Retouch(brush(&payload.retouch)?, stroke(&payload.stroke)?))
}

fn target(_: &RetouchStroke) -> &'static str {
    TARGET
}

fn name(payload: &RetouchStroke) -> (&'static str, &'static str) {
    match payload.retouch.kind.as_str() {
        "clone" => ("Clone stamp", "Kopierstempel"),
        "heal" => ("Healing brush", "Reparaturpinsel"),
        "smudge" => ("Smudge", "Wischfinger"),
        "dodge" => ("Dodge", "Abwedeln"),
        _ => ("Burn", "Nachbelichten"),
    }
}
//#endregion 🖌️Retouch

/// 🏃️ Runs `payload` on `base`'s target image; `Ok(None)` when no pixel changes.
fn change(payload: &RetouchStroke, base: &RasterSnapshot) -> Result<Option<Painted>, Refusal> {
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
/// 🔺️ The diff on `base`: the changed image filed under its content key and the layer pointed at it, the replaced image
/// released when nothing else shows it.
pub fn diff(payload: &RetouchStroke, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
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
pub fn inverse<Op: From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::retouch_stroke::RetouchStroke> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion>>(payload: &RetouchStroke, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if invariant(payload).is_err() {
        return Ok(Vec::new());
    }
    let Ok(Some(changed)) = change(payload, base) else { return Ok(Vec::new()) };
    repainted_inverse(changed, base, &payload.layer_id, target(payload))
}
//#endregion 🔖️Inverse

//#region 🔖️Kind
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for RetouchStroke where Op: protocol::Mutation<RasterSnapshot, Diff = RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::retouch_stroke::RetouchStroke> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "apply", entity: "stroke", kind: "retouch-stroke", record: "AppliedStroke" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = name(self);
        let layer = &self.layer_id;
        semio_ui_locale::LocalizedLabel::native(&format!("{en} on layer {layer}"), &format!("{de} auf Ebene {layer}"))
    }

    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for RetouchStroke where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = RasterDiff> + From<crate::add_layer_asset::mutation::AddLayerAsset> + From<crate::retouch_stroke::RetouchStroke> + From<crate::change_layer_mask::ChangeLayerMask> + From<crate::change_layer_pixels::ChangeLayerPixels> + From<crate::paint_stroke::PaintStroke> + From<crate::remove_layer_asset::mutation::RemoveLayerAsset> + From<crate::write_pixel_region::WritePixelRegion> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse(self, base)
    }
}
//#endregion 🔖️Kind
