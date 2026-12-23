//! ↩️ Inverse for `ConnectSynapse` — the `disconnect-synapse` of the id it created, or nothing when BASE refused the wire.

use crate::disconnect_synapse;

use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;

pub fn inverse<Op: From<crate::disconnect_synapse::DisconnectSynapse>>(payload: &super::ConnectSynapse, base: &Generation2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    match crate::connect_synapse::diff::refusal(&payload.synapse, base) {
        Some(_) => Vec::new(),
        None => vec![disconnect_synapse(payload.synapse.id.clone())],
    }

    })())
}
