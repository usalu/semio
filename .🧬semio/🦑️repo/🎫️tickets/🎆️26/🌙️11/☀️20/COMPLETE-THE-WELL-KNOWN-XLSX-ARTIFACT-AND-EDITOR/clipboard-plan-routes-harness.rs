//! 🧪️ Isolated paid XLSX mutation route indexing harness.
#[path = "clipboard-plan-routes-candidate.rs"]
mod routes;
use routes::*;
#[path = "clipboard-plan-batch-candidate.rs"]
mod batches;
use batches::*;
#[cfg(test)]
#[path = "clipboard-plan-routes-law.rs"]
mod law;
