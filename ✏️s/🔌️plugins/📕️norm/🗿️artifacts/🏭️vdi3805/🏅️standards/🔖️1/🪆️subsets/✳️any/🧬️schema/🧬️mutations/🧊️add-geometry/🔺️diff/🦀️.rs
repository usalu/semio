//! 🔺️ `add-geometry` — sparse diff construction.

use crate::add_geometry::AddGeometry;
use semio_s_artifact_norm_vdi3805_model::{map_id_refusal, Vdi3805Snapshot};
use semio_s_artifact_norm_vdi3805_diff::{Vdi3805Diff, Vdi3805GeometryRows, Vdi3805GeometryEntry};

//#region 🔖️Diff
/// 🔺️ A duplicate id is `mutation.duplicate-id` — an id-keyed entity that already exists cannot be
/// "created" again; an id that no value path can write is `mutation.invariant`.

pub fn diff(payload: &AddGeometry, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    if let Some(reason) = map_id_refusal(&payload.geometry.id) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("{} / {}", reason.en, reason.de), [payload.geometry.id.clone()]);
    }
    if base.geometry.contains_key(&payload.geometry.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A geometry with id \"{}\" already exists.", payload.geometry.id), [payload.geometry.id.clone()]);
    }
    protocol::MutationOutcome::new(Vdi3805Diff { geometry: Some(Vdi3805GeometryRows { added: vec![Vdi3805GeometryEntry { key: payload.geometry.id.clone(), value: payload.geometry.clone() }], ..Default::default() }), ..Default::default() })
}
