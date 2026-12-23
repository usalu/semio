//! ➡️ Trinity Rewriting app — RHS window: the rule graph after rewriting, edited by gestures.

use crate::editor::rewriting::canvases::{self, RuleCanvas};
use crate::editor::rewriting::rule_views::RuleSide;

/// 🖼️ The right canvas of the rule.
pub fn render(context: &RuleCanvas<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    canvases::rule_canvas(RuleSide::Right, context)
}
