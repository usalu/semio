//! 🗃️ Flow operator catalogue support: the extension manifest schema, the process-wide operator registry with its catalogue projections, and the channel-eval bridge.

use semio_framework_artifact_flow_flow::artifact;

pub use semio_os_flow_artifact_nodes as artifact_nodes;

#[path = "../📔️registry/🦀️.rs"]
pub mod registry;
pub use registry::*;

#[path = "../🗂️catalogue/🦀️.rs"]
pub mod catalogue;
pub use catalogue::*;

#[path = "../🌉️bridge/🦀️.rs"]
pub mod bridge;

#[path = "."]
pub mod extensions {
    #[path = "../🧩️extensions/🧬️schema/🦀️.rs"]
    pub mod schema;
}

#[path = "📨️on-demand/🦀️.rs"]
pub mod on_demand;

#[path = "✍️authoring/🦀️.rs"]
pub mod authoring;
