//! 🔺️ `apply-paint-stroke` — sparse diff construction: the stroke's dabs stamped onto the base layer and written as
//! pixel runs of one `stroke` paint edit, the edit `edit-paint-layer` writes too. Fatal `invariant` for a payload no
//! stroke can satisfy (non-positive radius, hardness or opacity outside `[0, 1]`, no dab, a dab off the texture) or a
//! layer buffer that is not a square RGBA texture; Warning `no-op` when the object or layer is absent; Warning
//! `no-op` when the stroke changes no pixel (an eraser over a clear layer).

use super::ApplyPaintStroke;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_paint_stroke;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ApplyPaintStroke, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    if let Some(reason) = payload.invariant_violation() {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, [payload.object_id.clone()]);
    }
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    let Some(layer_index) = object.layer_position(payload.layer_index, payload.layer_id.as_deref()) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Paint layer {} does not exist on object \"{}\".", payload.layer_index, payload.object_id));
    };
    let runs=match payload.runs(base){Ok(Some(runs))=>runs,Ok(None)=>return protocol::MutationOutcome::empty(),Err(error)=>return protocol::MutationOutcome::fatal("lowpoly.paint.invalid-texture",error.to_string(),[payload.object_id.clone()])};
    if runs.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The stroke changes no pixel of layer {} of object \"{}\".", payload.layer_index, payload.object_id));
    }
    protocol::MutationOutcome::new(diff_paint_stroke(payload.object_id.clone(), layer_index, runs))
}
//#endregion 🔖️Diff
