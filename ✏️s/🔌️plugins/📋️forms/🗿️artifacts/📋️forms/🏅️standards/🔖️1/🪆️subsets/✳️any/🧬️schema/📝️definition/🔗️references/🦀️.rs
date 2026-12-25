//! 🔗️ What the formulas, inserted answers and rules of one page or question name, and which of those names will not work: a deleted or
//! unknown question, one that only comes later, or one that can be hidden. References are by id, so reordering keeps them and deleting
//! leaves them in place (an undo restores them). The TypeScript twin `🟦️.ts` runs the same fixtures.

use crate::playbook::{playbook_expr_references, PlaybookExpr};
use crate::schema::response::report::piping::placeholders;
use crate::{FormQuestion, FormStep};

/// 🎯️ Whose references are checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceTarget<'a> {
    Step(&'a str),
    Question(&'a str),
}

/// 🚩️ One name that will not work: `source` is `formula`, `text` or `condition`; `code` is `missing`, `later` or `hidden`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct ReferenceIssue {
    pub source: String,
    pub name: String,
    pub code: String,
}

/// 🫥️ Whether the answer to `question` of `step` can be missing for a reader standing under `page` and `own` rules.
fn can_hide(step: &FormStep, question: &FormQuestion, page: Option<&PlaybookExpr>, own: Option<&PlaybookExpr>) -> bool {
    let guards = |condition: Option<&PlaybookExpr>| condition.is_some_and(|condition| Some(condition) != page && Some(condition) != own);
    guards(step.condition.as_ref()) || guards(question.condition.as_ref())
}

/// 🔎️ The issues of one target, formula names first, then inserted names, then rule names; each name once per source.
pub fn reference_issues(steps: &[FormStep], target: ReferenceTarget<'_>) -> Vec<ReferenceIssue> {
    let mut earlier = std::collections::HashSet::new();
    let mut found: Option<(&FormStep, Option<&FormQuestion>)> = None;
    'walk: for step in steps {
        if target == ReferenceTarget::Step(&step.id) {
            found = Some((step, None));
            break;
        }
        for question in &step.blocks {
            if target == ReferenceTarget::Question(&question.id) {
                found = Some((step, Some(question)));
                break 'walk;
            }
            earlier.insert(question.id.as_str());
        }
    }
    let Some((step, question)) = found else { return Vec::new() };
    let mut formula = Vec::new();
    let mut condition = Vec::new();
    let texts = match question {
        Some(question) => {
            if let Some(expression) = &question.expression { playbook_expr_references(expression, &mut formula); }
            if let Some(expression) = &question.condition { playbook_expr_references(expression, &mut condition); }
            [Some(question.label.as_str()), question.description.as_deref(), question.text.as_deref()]
        }
        None => {
            if let Some(expression) = &step.condition { playbook_expr_references(expression, &mut condition); }
            [Some(step.title.as_str()), step.description.as_deref(), None]
        }
    };
    let inserted: Vec<&str> = texts.into_iter().flatten().flat_map(placeholders).filter(|name| !name.is_empty()).collect();
    let page = step.condition.as_ref().filter(|_| question.is_some());
    let own = question.and_then(|question| question.condition.as_ref());
    let mut issues = Vec::new();
    for (source, names) in [("formula", formula), ("text", inserted), ("condition", condition)] {
        let mut seen = std::collections::HashSet::new();
        for name in names {
            if !seen.insert(name) { continue; }
            let code = match steps.iter().find_map(|step| step.blocks.iter().find(|block| block.id == name).map(|block| (step, block))) {
                None => "missing",
                Some(_) if !earlier.contains(name) => "later",
                Some((step, block)) if can_hide(step, block, page, own) => "hidden",
                Some(_) => continue,
            };
            issues.push(ReferenceIssue { source: source.into(), name: name.into(), code: code.into() });
        }
    }
    issues
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
