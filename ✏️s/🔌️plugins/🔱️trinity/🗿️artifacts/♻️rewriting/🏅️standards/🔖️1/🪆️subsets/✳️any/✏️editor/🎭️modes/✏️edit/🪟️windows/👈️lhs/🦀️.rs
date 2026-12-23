//! 👈️ Trinity Rewriting app — LHS window: the rule graph before rewriting, edited by gestures.

use crate::editor::rewriting::canvases::{self, RuleCanvas};
use crate::editor::rewriting::rule_views::RuleSide;

/// 🖼️ The left canvas of the rule.
pub fn render(context: &RuleCanvas<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    canvases::rule_canvas(RuleSide::Left, context)
}
