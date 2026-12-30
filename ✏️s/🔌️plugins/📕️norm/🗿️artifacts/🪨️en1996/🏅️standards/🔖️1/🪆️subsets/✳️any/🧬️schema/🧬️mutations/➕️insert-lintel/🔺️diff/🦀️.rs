//! ➕️ `insert-lintel` diff: inserts the lintel row; an id the list holds is a `mutation.duplicate-id`.

use crate::insert_lintel::InsertLintel;
use semio_s_artifact_norm_en1996_diff::{En1996Diff, En1996LintelDelta, En1996WallDelta, En1996WallPatch};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

pub fn diff(payload: &InsertLintel, base: &En1996Snapshot) -> protocol::MutationOutcome<En1996Diff> {
    if let Some(reason) = semio_s_artifact_norm_en1996_model::input_bounds::BoundedRow::refusal(&payload.lintel) {
        return protocol::MutationOutcome::fatal("mutation.invariant", reason, Vec::<String>::new());
    }
    let Some(r0) = base.walls.iter().find(|row| row.id == payload.wall_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("wall {} does not exist.", payload.wall_id), [payload.wall_id.clone()]);
    };
    if r0.lintels.iter().any(|existing| existing.id == payload.lintel.id) {
        let key = payload.lintel.id.clone();
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("lintel {key} already exists."), [key]);
    }
    if payload.index > r0.lintels.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Insert index {} is past the end ({} rows).", payload.index, r0.lintels.len()), Vec::<String>::new());
    }
    protocol::MutationOutcome::new(En1996Diff { walls: En1996WallDelta::modification(&payload.wall_id, En1996WallPatch { lintels: En1996LintelDelta::insertion(payload.index, payload.lintel.clone()), ..Default::default() }), ..Default::default() })
}
