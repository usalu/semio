//! 🔲 `change-wind-face-loaded-area` diff: patches `loaded_area` of the addressed wind face row.

use crate::change_wind_face_loaded_area::ChangeWindFaceLoadedArea;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991WindFaceDelta, En1991WindFacePatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeWindFaceLoadedArea, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_loaded_area.is_finite() && payload.new_loaded_area >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be at least 0.", Vec::<String>::new());
    }
    let Some(r0) = base.wind_faces.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wind face {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.loaded_area == payload.new_loaded_area {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The wind face already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { wind_faces: En1991WindFaceDelta::modification(&payload.id, En1991WindFacePatch { loaded_area: Some(payload.new_loaded_area), ..Default::default() }), ..Default::default() })
}
