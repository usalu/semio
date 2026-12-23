//! ⬅️ Trinity Rewriting app — Before window: the editable working graph with every match marked and the selected one focused.

use crate::editor::rewriting::canvases::{self, PreviewCanvas};

/// 🖼️ The working graph and its matches.
pub fn render(context: &PreviewCanvas<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    canvases::before_canvas(context)
}
