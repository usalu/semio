//! 🚦️ Refuses, before any part of it is published, an edit that a shared drawing cannot carry; twin of `🟦️.ts`. The limits are those of `🧮️edit-limits`.

use crate::edit_limits::{self, EDIT_OPERATIONS, OPERATION_HEADER_BYTES};
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use store::os_store::one_item::{ARTIFACT_STORE_EDIT_MAXIMUM_BYTES, ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES};

/// 🤝️ Whether this drawing is shared. **Adapter:** a command cannot tell today, so nothing is refused; the framework has to say it here.
pub fn shared_drawing() -> bool {
    false
}

/// ⚖️ Whether these operations fit one edit, measured with the encoder that publishes them.
pub fn edit_fits(mutations: &[DrawingMutation]) -> Result<bool, Fault> {
    let mut lengths = Vec::with_capacity(mutations.len());
    for mutation in mutations {
        lengths.push(protocol::OpBinary::encode_op(mutation).map_err(|error| Fault::from(error.to_string()))?.len());
    }
    Ok(edit_limits::fits(lengths))
}

/// 🚦️ The refusal of one edit a shared drawing cannot take; a local drawing takes every edit.
pub fn admit_edit(mutations: &[DrawingMutation]) -> Result<(), Fault> {
    if shared_drawing() && !edit_fits(mutations)? {
        return Err(Fault::from("drawing.edit.too-large"));
    }
    Ok(())
}

/// 🔢️ How many layers fit one edit when each layer takes operations of these encoded lengths.
pub fn layers_that_fit(per_layer: &[usize]) -> usize {
    if per_layer.is_empty() || per_layer.iter().any(|length| *length > ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES) {
        return 0;
    }
    let bytes = per_layer.iter().fold(0_usize, |total, length| total.saturating_add(length + OPERATION_HEADER_BYTES));
    (ARTIFACT_STORE_EDIT_MAXIMUM_BYTES / bytes).min(EDIT_OPERATIONS / per_layer.len())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
