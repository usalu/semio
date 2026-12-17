//! 🧪️ Isolated original routing, guarded batch and native command composition.
#[path = "clipboard-plan-routes-candidate.rs"]
mod routes;
#[path = "clipboard-plan-batch-candidate.rs"]
mod batches;
#[path = "clipboard-command-chunks-candidate.rs"]
mod chunks;
#[path = "clipboard-command-batch-join.rs"]
mod join;
use routes::*;
use batches::*;
use chunks::*;
#[cfg(test)]
#[path = "clipboard-command-batch-law.rs"]
mod batch_law;
#[cfg(test)]
#[path = "clipboard-plan-routes-law.rs"]
mod routing_law;
