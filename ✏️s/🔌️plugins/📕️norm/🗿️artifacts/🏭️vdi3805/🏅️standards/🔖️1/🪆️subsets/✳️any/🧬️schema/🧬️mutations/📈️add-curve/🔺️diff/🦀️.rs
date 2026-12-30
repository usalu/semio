//! 🔺️ `add-curve` — sparse diff construction.

use crate::add_curve::AddCurve;
use semio_s_artifact_norm_vdi3805_model::{map_id_refusal, Vdi3805Snapshot};
use semio_s_artifact_norm_vdi3805_diff::{Vdi3805Diff, Vdi3805CurvesRows, Vdi3805CurvesEntry};

//#region 🔖️Diff
/// 🔺️ A duplicate id is `mutation.duplicate-id` — an id-keyed entity that already exists cannot be
/// "created" again; an id that no value path can write is `mutation.invariant`.

pub fn diff(payload: &AddCurve, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    if let Some(reason) = map_id_refusal(&payload.curve.id) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("{} / {}", reason.en, reason.de), [payload.curve.id.clone()]);
    }
    if base.curves.contains_key(&payload.curve.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A curve with id \"{}\" already exists.", payload.curve.id), [payload.curve.id.clone()]);
    }
    protocol::MutationOutcome::new(Vdi3805Diff { curves: Some(Vdi3805CurvesRows { added: vec![Vdi3805CurvesEntry { key: payload.curve.id.clone(), value: payload.curve.clone() }], ..Default::default() }), ..Default::default() })
}
