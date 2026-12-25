//! 🔁️ Edit-mode tool — Parametric energy simulation: the runs of the parametric queue, on their own lane so that a run
//! started by hand is never one of them and every other window, which reads the energy simulation alone, never shows a
//! variant. The job is the energy simulation's; a document or settings change does not restart a run in progress.

use crate::session::energy_simulation_run_definition;
use semio_framework_tool_run::{ToolRunRebasePolicy, ToolRunReconfigurePolicy};
use semio_plugin::ToolDefinition;
use semio_ui_locale::LocalizedLabel;

pub const TOOL_ID: &str = "energyParametricRun";

/// 🧱️ Stitched into the editor manifest beside the energy simulation tool.
pub fn definition() -> ToolDefinition {
    let mut run = energy_simulation_run_definition();
    (run.rebase, run.reconfigure) = (ToolRunRebasePolicy::Freeze, ToolRunReconfigurePolicy::Resume);
    ToolDefinition { run: Some(run), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Parametric simulation", "Parametersimulation"), "activity")) }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
