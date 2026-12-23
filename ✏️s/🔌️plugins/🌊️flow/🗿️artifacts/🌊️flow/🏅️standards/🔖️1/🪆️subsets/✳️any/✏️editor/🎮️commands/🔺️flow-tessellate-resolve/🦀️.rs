//! 🔺️ Flow play app commands command — `flow-tessellate-resolve`.

use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

pub use semio_os_flow_preview::FlowTessellateResolve;

/// 🎟️ Preview geometry enters only through its registered retained work and original caller.
pub fn handle(_payload: &FlowTessellateResolve, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("flow-tessellate-resolve-requires-original-job"))
}
