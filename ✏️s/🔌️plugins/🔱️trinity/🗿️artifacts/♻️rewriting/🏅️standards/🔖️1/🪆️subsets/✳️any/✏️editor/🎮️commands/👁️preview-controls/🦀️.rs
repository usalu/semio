//! 👁️ The verbs that move through a preview or make its result the working graph. They change no rule; only applying edits
//! the document.

use crate::editor::rewriting::commands::rule_edits::refused;
use crate::editor::rewriting::apply::graph_leaves;
use crate::editor::rewriting::expression_editor::{Draft, ExpressionTarget};
use crate::editor::rewriting::rule_gestures;
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::preview::owner::RewritingInstanceOwner;
use crate::editor::rewriting::preview::run::refresh_request;
use crate::editor::rewriting::preview::PreviewStore;
use crate::editor::rewriting::TrinityRewritingCommand as Command;
use crate::standards::v1::subsets::any::content::{read, working_child_emit};
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_plugin::app::ChildContentView;
use semio_plugin::{Effect, Emit, Fault, NoConfigMutation, ViewModel};
use semio_s_artifact_stdio_semio_graph::schema::mutations::SemioGraphMutation;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use semio_s_trinity_port_graph_rewriting::{Outcome, Step};
use semio_ui_locale::Locale;

/// 🏁️ Whether the shown result may be applied: it must be current, and an unfinished one confirmed.
pub fn may_apply(preview: &PreviewStore, confirmed: bool) -> Result<(), Message> {
    let Some(shown) = preview.shown().filter(|_| !preview.outdated()) else { return Err(Message::ApplyNotReady) };
    if preview.displayed_steps().is_empty() {
        return Err(if matches!(shown.outcome, Some(Outcome::Converged | Outcome::Completed)) { Message::ApplyChangesNothing } else { Message::ApplyNotReady });
    }
    match shown.outcome {
        Some(Outcome::Converged | Outcome::Completed) => Ok(()),
        Some(_) if confirmed => Ok(()),
        Some(_) => Err(Message::ApplyNeedsConfirmation),
        None => Err(Message::ApplyNotReady),
    }
}

/// 🖱️ Whether the apply button answers a click: with a result to apply, and while one is on its way, which the apply then waits for.
pub fn apply_answers(preview: &PreviewStore) -> bool {
    preview.owes_work() || may_apply(preview, false).is_ok()
}

/// 🧭️ One preview verb on the instance's preview state.
pub fn navigate(preview: &mut PreviewStore, command: &Command) {
    match command {
        Command::SelectMatch { to } => {
            let count = preview.shown().map_or(0, |shown| shown.matches.len());
            preview.selected = match (to.as_str(), preview.selected) {
                _ if count == 0 => None,
                ("next", selected) => Some(selected.map_or(0, |index| (index + 1) % count)),
                ("previous", selected) => Some(selected.map_or(count - 1, |index| (index + count - 1) % count)),
                ("all", _) => None,
                (index, _) => index.parse::<usize>().ok().filter(|index| (1..=count).contains(index)).map(|index| index - 1),
            };
            preview.step = None;
        }
        Command::ScrubStep { to } => {
            let count = preview.shown().map_or(0, |shown| shown.steps.len());
            let current = preview.step.map_or(count, |step| step.min(count));
            preview.step = match to.as_str() {
                "next" => Some((current + 1).min(count)).filter(|step| *step < count),
                "previous" => Some(current.saturating_sub(1)),
                "latest" => None,
                step => step.parse::<usize>().ok().filter(|step| *step < count),
            };
        }
        Command::SetParameter { name, value, .. } => {
            let kind = preview.parameter_kind(name);
            if let Some(value) = kind.and_then(|kind| crate::editor::rewriting::commands::rule_edits::parameter_value(kind, value)) {
                preview.overrides.insert(name.clone(), value);
            }
        }
        Command::EditExpression { var, property, group } => {
            preview.draft = Draft::of(match group {
                Some(group) => ExpressionTarget::GroupCondition { group: group.clone() },
                None if var.is_empty() => ExpressionTarget::Condition,
                None => ExpressionTarget::Assignment { var: var.clone(), property: property.clone() },
            });
        }
        Command::TextEdit { text } => preview.draft.type_text(text.clone()),
        Command::TextSelect { start, end } => preview.draft.cursor = (*start, *end),
        Command::RevertExpression => preview.draft = Draft::of(preview.draft.target.clone()),
        Command::CancelPreview => preview.cancel(),
        Command::RestartPreview => preview.restart(),
        _ => {}
    }
}

/// 💾️ Writes the draft into the rule as one edit.
pub fn commit_expression(preview: &mut PreviewStore, state: &RewritingSnapshot) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let fresh = Draft::of(preview.draft.target.clone());
    let draft = std::mem::replace(&mut preview.draft, fresh);
    let Some(text) = draft.text else { return Ok(Emit::default()) };
    let work = match &draft.target {
        ExpressionTarget::Condition => rule_gestures::set_condition(&state.rule, &text),
        ExpressionTarget::Assignment { var, property } => rule_gestures::assign(&state.rule, var, property, &text).map_err(refused)?,
        ExpressionTarget::GroupCondition { group } => rule_gestures::set_group_condition(&state.rule, group, &text).map_err(refused)?,
    };
    Ok(Emit::mutations(work))
}

/// 📏️ The most changes of the working graph one apply makes; a longer edit exhausts the store's reads while it is published.
pub const APPLY_LEAVES: usize = 600;

/// ✂️ The leading steps whose leaves fit into one edit, and those leaves.
pub fn fitting_steps(graph: &SemioGraphSnapshot, steps: &[std::sync::Arc<Step>]) -> (usize, Vec<SemioGraphMutation>) {
    let whole = graph_leaves(graph, steps);
    if whole.len() <= APPLY_LEAVES {
        return (steps.len(), whole);
    }
    let (mut fits, mut too_many) = (0, steps.len());
    while too_many - fits > 1 {
        let middle = fits + (too_many - fits) / 2;
        if graph_leaves(graph, &steps[..middle]).len() <= APPLY_LEAVES { fits = middle } else { too_many = middle }
    }
    (fits, graph_leaves(graph, &steps[..fits]))
}

/// ⏱️ Whether the shown result may be applied to the document as it is now. It may have moved on since the last poll, so the
/// preview is compared with it here once more and sent on its way when it is behind.
pub fn ready(owner: &mut RewritingInstanceOwner, state: &RewritingSnapshot, graph: &SemioGraphSnapshot, confirmed: bool) -> Result<(), Message> {
    if refresh_request(owner, state, graph) {
        owner.wake();
    }
    may_apply(&owner.preview, confirmed)
}

/// ✅️ The shown result's effects as one edit of the working graph; the selected match only when one is selected, which the
/// preview already ran as the one match. A result too long for one edit is applied up to the last step that fits.
pub fn apply(owner: &mut RewritingInstanceOwner, state: &RewritingSnapshot, children: &ChildContentView, view: Option<&ViewModel>, confirmed: bool) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let graph = read(state, children)?;
    ready(owner, state, &graph, confirmed).map_err(refused)?;
    let preview = &owner.preview;
    let steps = preview.displayed_steps();
    let (count, leaves) = fitting_steps(&graph, steps);
    if count == 0 {
        return Err(refused(Message::ApplyTooLarge));
    }
    if leaves.is_empty() {
        return Err(refused(Message::ApplyChangesNothing));
    }
    let mut emit = working_child_emit(state, leaves);
    if count < steps.len() {
        let locales = view.map_or_else(|| vec![Locale::En, Locale::De], |view| vec![view.locale]);
        let told = [count.to_string(), steps.len().to_string()];
        emit.effects.push(Effect::Notify { message: locales.into_iter().map(|locale| Message::AppliedPart.fill(locale, &[&told[0], &told[1]])).collect::<Vec<_>>().join(" ") });
    }
    Ok(emit)
}

/// ⛽️ Engine units `graph:out` may spend before it reports that the rule did not finish.
pub const EXPORT_FUEL: u32 = 2_000_000;

/// 📤️ The working graph after the rule, computed within a fixed fuel; a run that does not converge is refused with its reason.
pub fn bounded_result(state: &RewritingSnapshot, graph: &semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot) -> Result<semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot, String> {
    let mut session = crate::editor::rewriting::preview::PreviewSession::new(crate::editor::rewriting::preview::PreviewRequest { rule: state.rule.clone(), layout: state.rule_layout.clone(), bindings: state.parameter_bindings.clone(), selected: None, graph: std::sync::Arc::new(graph.clone()), digest: 0 });
    session.advance(EXPORT_FUEL);
    let result = session.result();
    if let Some(diagnostic) = result.diagnostics.first() {
        return Err(crate::editor::rewriting::outcome::diagnostic_words(diagnostic, semio_ui_locale::Locale::En));
    }
    if !matches!(result.outcome, Some(Outcome::Converged | Outcome::Completed)) {
        let limits = state.rule.strategy.limits.clone();
        return Err(result.outcome.as_ref().map_or_else(|| Message::ApplyNotReady.text(semio_ui_locale::Locale::En).to_owned(), |outcome| crate::editor::rewriting::outcome::outcome_words(result, outcome, (limits.steps, limits.elements, limits.matches), semio_ui_locale::Locale::En)));
    }
    let mut next = graph.clone();
    for leaf in crate::editor::rewriting::apply::graph_leaves(graph, &result.steps) {
        if !crate::standards::v1::subsets::any::content::admit(&mut next, &leaf) {
            return Err(Message::ApplyNotReady.text(semio_ui_locale::Locale::En).to_owned());
        }
    }
    let mut snapshot = state.working_graph.clone();
    snapshot.root_node_id = snapshot.root_node_id.filter(|root| next.nodes.iter().any(|node| &node.id.value == root));
    snapshot.content = semio_s_artifact_trinity_jack_semio_content::jack_content_child_with_snapshot(next);
    Ok(snapshot)
}
