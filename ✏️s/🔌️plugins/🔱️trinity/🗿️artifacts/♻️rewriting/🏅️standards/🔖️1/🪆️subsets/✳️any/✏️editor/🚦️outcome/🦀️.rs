//! 🚦️ Every preview state in words, each with what the user can do about it.

use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::preview::{PreviewResult, PreviewStore};
use semio_plugin::Locale;
use semio_s_trinity_port_graph_rewriting::{Diagnostic, DiagnosticCode, Explanation, MissReason, Outcome};

/// 🩺️ One diagnostic as a sentence about its element.
pub fn diagnostic_words(diagnostic: &Diagnostic, locale: Locale) -> String {
    if let (DiagnosticCode::UnboundParameter, Some(name)) = (diagnostic.code, &diagnostic.element) {
        return Message::DiagnosticParameter.fill(locale, &[name]);
    }
    let message = match diagnostic.code {
        DiagnosticCode::DuplicateId | DiagnosticCode::DuplicateVariable | DiagnosticCode::DuplicatePort => Message::DiagnosticDuplicate,
        DiagnosticCode::UnknownElement | DiagnosticCode::UnknownNode | DiagnosticCode::UnknownPort => Message::DiagnosticUnknown,
        DiagnosticCode::NonFiniteNumber => Message::DiagnosticNumber,
        DiagnosticCode::UnboundVariable | DiagnosticCode::UnboundParameter => Message::DiagnosticUnbound,
        DiagnosticCode::AssignmentToDeleted => Message::DiagnosticDeleted,
        DiagnosticCode::ReadOnlyProperty => Message::DiagnosticReadOnly,
        DiagnosticCode::KindMissing => Message::DiagnosticKindMissing,
        DiagnosticCode::UnconstrainedEnsure => Message::DiagnosticEnsure,
        DiagnosticCode::InvalidExpression => Message::DiagnosticExpression,
        DiagnosticCode::InvalidFieldValue => Message::DiagnosticFieldValue,
        DiagnosticCode::UnknownProperty => Message::DiagnosticUnknownProperty,
        DiagnosticCode::SelectedMatchInvalid => Message::DiagnosticSelected,
    };
    message.fill(locale, &[diagnostic.element.as_deref().unwrap_or_else(|| Message::Condition.text(locale))])
}

/// ❔️ Why the rule has no match, naming the pattern variable that could not be bound.
pub fn miss_words(explanation: &Explanation, locale: Locale) -> String {
    let (message, subject) = match &explanation.reason {
        MissReason::NoCandidate => (Message::MissNoCandidate, None),
        MissReason::KindMissing => (Message::MissKind, None),
        MissReason::PortMissing => (Message::MissPort, None),
        MissReason::NotConnected => (Message::MissConnection, None),
        MissReason::NotInjective => (Message::MissInjective, None),
        MissReason::ConditionFalse => (Message::MissCondition, None),
        MissReason::Forbidden { group } => (Message::MissForbidden, Some(group.as_str())),
        MissReason::Dangling => (Message::MissDangling, None),
        MissReason::Inadmissible => (Message::MissInadmissible, None),
    };
    message.fill(locale, &[subject.or(explanation.element.as_deref()).unwrap_or("?")])
}

/// 🏁️ The outcome of a finished run.
pub fn outcome_words(result: &PreviewResult, outcome: &Outcome, limits: (u32, u32, u32), locale: Locale) -> String {
    let steps = result.steps.len().to_string();
    let once = result.steps.len() == 1;
    match outcome {
        Outcome::Converged if once => Message::ConvergedOnce.text(locale).to_owned(),
        Outcome::Completed if once => Message::CompletedOnce.text(locale).to_owned(),
        Outcome::Converged => Message::Converged.fill(locale, &[&steps]),
        Outcome::Completed => Message::Completed.fill(locale, &[&steps]),
        Outcome::StepLimit => Message::StepLimit.fill(locale, &[&limits.0.to_string()]),
        Outcome::SizeLimit => Message::SizeLimit.fill(locale, &[&limits.1.to_string()]),
        Outcome::MatchLimit => Message::MatchLimit.fill(locale, &[&limits.2.to_string()]),
        Outcome::Cycle { start, period } => Message::Cycle.fill(locale, &[&start.to_string(), &period.to_string()]),
        Outcome::Cancelled => Message::Cancelled.text(locale).to_owned(),
        Outcome::Refused(diagnostic) => Message::Refused.fill(locale, &[&diagnostic_words(diagnostic, locale)]),
    }
}

/// 🗣️ The line above the result.
pub fn status_words(preview: &PreviewStore, locale: Locale) -> String {
    if preview.read_failed() {
        return Message::GraphReadFailed.text(locale).to_owned();
    }
    let limits = preview.limits();
    let words = preview.shown().map(|shown| {
        if let Some(diagnostic) = shown.diagnostics.first() {
            return Message::Invalid.fill(locale, &[&diagnostic_words(diagnostic, locale)]);
        }
        match &shown.outcome {
            Some(outcome) => outcome_words(shown, outcome, limits, locale),
            None if shown.matches_complete => Message::Running.fill(locale, &[&shown.steps.len().to_string()]),
            None => Message::Searching.text(locale).to_owned(),
        }
    });
    let why = preview.shown().and_then(|shown| shown.explanation.as_ref()).map(|explanation| miss_words(explanation, locale));
    let warnings = preview.shown().into_iter().flat_map(|shown| &shown.warnings).map(|warning| diagnostic_words(warning, locale));
    let words = words.map(|words| why.into_iter().chain(warnings).fold(words, |words, next| format!("{words} {next}")));
    match words {
        Some(words) if preview.outdated() => format!("{} {words}", Message::Outdated.text(locale)),
        Some(words) => words,
        None => Message::Searching.text(locale).to_owned(),
    }
}

/// 🔢️ The match count, and the position of the selected one.
pub fn match_words(preview: &PreviewStore, locale: Locale) -> String {
    if preview.read_failed() {
        return Message::GraphReadFailed.text(locale).to_owned();
    }
    let Some(shown) = preview.shown() else { return Message::Searching.text(locale).to_owned() };
    let count = shown.matches.len();
    match preview.selected.filter(|index| *index < count) {
        _ if count == 0 && !shown.settled() => Message::Searching.text(locale).to_owned(),
        _ if count == 0 => shown.explanation.as_ref().map_or_else(|| Message::NoMatch.text(locale).to_owned(), |explanation| miss_words(explanation, locale)),
        Some(index) => Message::MatchCount.fill(locale, &[&(index + 1).to_string(), &count.to_string()]),
        None if count == 1 => Message::OneMatch.text(locale).to_owned(),
        None => Message::AllMatches.fill(locale, &[&count.to_string()]),
    }
}
