use crate::change_connection_load_direction::ChangeConnectionLoadDirection;
use semio_s_artifact_norm_en1995_diff::En1995Diff;
use semio_s_artifact_norm_en1995_model::En1995Snapshot;
use semio_s_artifact_norm_en1995_diff::{En1995ConnectionDelta, En1995ConnectionPatch};
pub fn diff(payload: &ChangeConnectionLoadDirection, base: &En1995Snapshot) -> protocol::MutationOutcome<En1995Diff> {
    let Some(idx) = base.connections.iter().position(|item| item.id == payload.connection_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Unknown connection id.", vec![payload.connection_id.clone()]);
    };
    let connection = &base.connections[idx];
    protocol::MutationOutcome::new(En1995Diff { connections: En1995ConnectionDelta::modification(&connection.id, En1995ConnectionPatch { load_direction: Some(payload.new_value), ..Default::default() }), ..Default::default() })
}
