//! 📶️ Utilisation: bindings, tones and clause badges derived from a [`norm::CheckReport`].

use crate::*;
use crate::station_fields::station_values;
use norm::{CheckReport, CheckResult};

pub fn status(s: norm::CheckStatus) -> CheckStatus {
    match s {
        norm::CheckStatus::Pass => CheckStatus::Pass,
        norm::CheckStatus::Warning | norm::CheckStatus::UnverifiedBasis => CheckStatus::Warning,
        norm::CheckStatus::Fail => CheckStatus::Fail,
        norm::CheckStatus::NotApplicable | norm::CheckStatus::Info => CheckStatus::NotApplicable,
    }
}

/// 📶️ The governing applicable check with a finite utilisation among those accepted by `keep`, by [`norm::governing_check`].
pub fn worst_where(report: &CheckReport, keep: impl Fn(&CheckResult) -> bool) -> Option<&CheckResult> {
    norm::governing_check(report.checks.iter().filter(|c| c.status != norm::CheckStatus::NotApplicable && c.utilization.is_finite() && keep(c)))
}

pub fn binding_of_check(c: &CheckResult) -> UtilisationBinding {
    UtilisationBinding { check_id: c.id.clone(), ratio: c.rated_utilisation().map(|ratio| ratio.max(0.0)), status: status(c.status), per_station: Some(station_values(c)).filter(|v| !v.is_empty()), stale: false }
}

/// 🌡️ `base` re-aimed at one sample of its own check: `ratio` replaces the governing ratio, so a part of the entity is toned by its own value (failure beyond the limit, warning from 0.9). A part is a pass only when its check is one: under a check that warns, rests on an unverified basis or fails, a part within its limit is a warning. An infinite ratio fails, an unknown one is a warning at best; neither is shown as a number, nor is any ratio of a check that compared nothing.
pub fn binding_at_ratio(base: &UtilisationBinding, ratio: f64) -> UtilisationBinding {
    let status = match base.status {
        CheckStatus::NotApplicable => CheckStatus::NotApplicable,
        status if base.ratio.is_none() => status,
        _ if ratio > 1.0 && !norm::within_limit(ratio) => CheckStatus::Fail,
        CheckStatus::Pass if ratio < 0.9 => CheckStatus::Pass,
        _ => CheckStatus::Warning,
    };
    let shown = base.ratio.is_some() && ratio.is_finite();
    UtilisationBinding { check_id: base.check_id.clone(), ratio: shown.then_some(ratio.max(0.0)), status, per_station: None, stale: base.stale }
}

/// 📶️ The governing binding among the checks accepted by `keep`: status of the governing check, ratio by [`norm::reported_utilisation`].
pub fn binding_where(report: &CheckReport, keep: impl Fn(&CheckResult) -> bool) -> Option<UtilisationBinding> {
    let governing = worst_where(report, &keep)?;
    let ratio = norm::reported_utilisation(report.checks.iter().filter(|c| keep(c))).map(|ratio| ratio.max(0.0));
    Some(UtilisationBinding { ratio, ..binding_of_check(governing) })
}

/// 📶️ The governing binding of any of the document rows `ids`.
pub fn binding_of_subjects(report: &CheckReport, ids: &[&str]) -> Option<UtilisationBinding> {
    binding_where(report, |c| ids.contains(&c.subject.entity_id.as_str()))
}

/// 📶️ The governing check of `subject` whose id starts with any of `prefixes` (every check when empty).
pub fn worst_of_subject<'a>(report: &'a CheckReport, subject: &str, prefixes: &[&str]) -> Option<&'a CheckResult> {
    worst_where(report, |c| c.subject.entity_id == subject && (prefixes.is_empty() || prefixes.iter().any(|p| c.id.starts_with(p))))
}

pub fn binding_of_subject(report: &CheckReport, subject: &str, prefixes: &[&str]) -> Option<UtilisationBinding> {
    worst_of_subject(report, subject, prefixes).map(binding_of_check)
}

/// 📜️ The check with exactly this id.
pub fn check_with<'a>(report: &'a CheckReport, id: &str) -> Option<&'a CheckResult> {
    report.checks.iter().find(|c| c.id == id)
}

/// 📜️ The clause of a check as scene clause badge.
pub fn clause_of(report: &CheckReport, check_id: &str) -> Option<ClauseId> {
    check_with(report, check_id).map(|c| ClauseId { family: c.clause.family.clone(), part: c.clause.part.clone(), section: c.clause.section.clone() })
}

pub fn tone_of(binding: &Option<UtilisationBinding>) -> Tone {
    match binding.as_ref().map(|b| b.status) {
        Some(CheckStatus::Fail) => Tone::Error,
        Some(CheckStatus::Warning) => Tone::Warning,
        Some(CheckStatus::Pass) => Tone::Info,
        _ => Tone::Neutral,
    }
}

/// 📶️ The worst ratio of `checks` as text by `text`; a dash when none of them compared anything.
pub fn compared_text<'a>(checks: impl IntoIterator<Item = &'a CheckResult>, worst: f64, text: impl Fn(f64) -> String) -> String {
    if checks.into_iter().any(|check| check.rated_utilisation().is_some()) { text(worst) } else { "—".to_owned() }
}

/// 🗣️ The bilingual ratio of `check` as a marker label names it: `utilisation 0.83`, or `no utilisation` when nothing was compared.
pub fn ratio_words(check: &CheckResult) -> (String, String) {
    check.rated_utilisation().map_or_else(|| ("no utilisation".to_owned(), "keine Ausnutzung".to_owned()), |ratio| (format!("utilisation {}", norm::ratio_text(ratio)), format!("Ausnutzung {}", norm::german_number(norm::ratio_text(ratio)))))
}

/// 📋️ The table column that tells a compared 0 from a missing comparison, one flag per row; `None` when every row was compared.
pub fn compared_column(compared: impl IntoIterator<Item = bool>) -> Option<DataColumn> {
    let values: Vec<f64> = compared.into_iter().map(|compared| f64::from(u8::from(compared))).collect();
    values.contains(&0.0).then(|| crate::diagram_parts::column("Compared (1 yes, 0 no)", "Verglichen (1 ja, 0 nein)", "1", values))
}

/// 📈️ `diagrams` of `report` where no marker shows a ratio its check does not have: a marker bound to a check that compared nothing, or to none of the report, keeps its place, tone and label and loses its utilisation.
pub fn with_rated_markers(mut diagrams: Vec<Diagram2d>, report: &CheckReport) -> Vec<Diagram2d> {
    let rated: std::collections::HashSet<&str> = report.checks.iter().filter(|check| check.rated_utilisation().is_some()).map(|check| check.id.as_str()).collect();
    for marker in diagrams.iter_mut().flat_map(|diagram| &mut diagram.markers) {
        if marker.bound_check.as_deref().is_some_and(|id| !rated.contains(id)) {
            marker.utilisation = None;
        }
    }
    diagrams
}

/// 📶️ The worst utilisation of a report as a scene description names it: `84 %`, or a dash when nothing was compared.
pub fn worst_percent(report: &CheckReport) -> String {
    compared_text(&report.checks, report.summary.worst_utilization, norm::percent_text)
}

/// 🗣️ The bilingual suffix `, utilisation 0.83` an accessible detail appends to a bound entity.
pub fn utilisation_words(binding: &Option<UtilisationBinding>) -> (String, String) {
    binding.as_ref().and_then(|b| b.ratio).map_or_else(Default::default, |ratio| (format!(", utilisation {}", norm::ratio_text(ratio)), format!(", Ausnutzung {}", norm::german_number(norm::ratio_text(ratio)))))
}
