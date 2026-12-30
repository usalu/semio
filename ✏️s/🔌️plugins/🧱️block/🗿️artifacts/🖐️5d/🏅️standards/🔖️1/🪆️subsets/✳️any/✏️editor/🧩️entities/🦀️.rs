//! 🧩️ Editor publication for the shared typed entity plans.

pub use semio_s_artifact_block_5d_schema::entities::*;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
#[cfg(test)]
use semio_s_artifact_block_5d_model::{Block5dGripKind, Block5dGripTemplate, Block5dSnapshot};
#[cfg(test)]
use semio_s_plugin_block::BlockCamera3d;

/// 📤️ One emit of the created entities that also selects them.
pub fn created_emit(created: Created) -> semio_plugin::Emit<Block5dMutation, crate::config::Block5dConfigMutation> {
    let (granularity, ids) = if !created.grips.is_empty() {
        (crate::BLOCK5D_GRANULARITY_GRIP, created.grips)
    } else if !created.kinds.is_empty() {
        (crate::BLOCK5D_GRANULARITY_GRIP_KIND, created.kinds)
    } else {
        (crate::BLOCK5D_GRANULARITY_REPRESENTATION, created.representations)
    };
    let interaction_writes = if ids.is_empty() { Vec::new() } else { vec![semio_plugin::InteractionWrite::replace(crate::BLOCK5D_INTERACTION_GRIP, granularity, ids)] };
    semio_plugin::Emit { artifact_mutations: created.mutations, interaction_writes, ..Default::default() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
