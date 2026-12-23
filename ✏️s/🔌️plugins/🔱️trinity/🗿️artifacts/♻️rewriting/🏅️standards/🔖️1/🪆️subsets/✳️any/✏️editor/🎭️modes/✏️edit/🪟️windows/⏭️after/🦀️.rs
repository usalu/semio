//! ⏭️ Trinity Rewriting app — After window: the result while it is computed, step by step, with its outcome in words.

use crate::editor::rewriting::canvases::{self, PreviewCanvas};

/// 🖼️ The rewritten graph at the scrubbed step.
pub fn render(context: &PreviewCanvas<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    canvases::after_canvas(context)
}
