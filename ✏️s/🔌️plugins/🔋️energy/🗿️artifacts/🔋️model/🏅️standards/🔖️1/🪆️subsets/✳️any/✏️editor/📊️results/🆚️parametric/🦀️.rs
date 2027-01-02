//! 🆚️ Parametric runs in the existing run comparison: the baseline and the finished variants as the arguments of
//! [`comparison_table`], a status table naming every run of the queue and a table ranking them by one figure.

#[path = "🚂️driver/🦀️.rs"]
pub mod driver;
#[path = "🧾️journal/🦀️.rs"]
pub mod journal;

use crate::report::{compared_dimension, comparison_table, number, say, Comparable, Measure, Table, COMPARED, COST_COMPARISON_INDEX};
use crate::session::run_queue::{QueueEnd, RunFailure, RunQueue, RunStatus};
use semio_ui_locale::Locale;

/// 🆚️ `(baseline, finished variants)` once the baseline has finished; `labels` name the runs in queue order.
pub fn comparison(queue: &RunQueue<Comparable>, labels: &[String]) -> Option<(Comparable, Vec<(String, Comparable)>)> {
    let Some(RunStatus::Done(baseline)) = queue.runs().first() else { return None };
    if queue.stale(0) { return None; }
    let variants = queue.runs().iter().zip(labels).enumerate().skip(1).filter_map(|(index, (run, label))| match run {
        RunStatus::Done(figures) if !queue.stale(index) => Some((label.clone(), *figures)),
        _ => None,
    });
    Some((*baseline, variants.collect()))
}

fn status(run: &RunStatus<Comparable>, locale: Locale) -> String {
    match run {
        RunStatus::Waiting => say(locale, "waiting", "wartet").to_string(),
        RunStatus::Requested => say(locale, "starting", "startet").to_string(),
        RunStatus::Running { completed, total: Some(total), .. } if *total > 0 => format!("{} {} %", say(locale, "running", "läuft"), number(100.0 * *completed as f64 / *total as f64, 0, locale)),
        RunStatus::Running { .. } => say(locale, "running", "läuft").to_string(),
        RunStatus::Done(_) => say(locale, "done", "fertig").to_string(),
        RunStatus::Failed(RunFailure::Faulted) => say(locale, "failed", "fehlgeschlagen").to_string(),
        RunStatus::Failed(RunFailure::Unreadable) => say(locale, "results unreadable", "Ergebnisse nicht lesbar").to_string(),
        RunStatus::Failed(RunFailure::Unstarted) => say(locale, "could not be started", "nicht startbar").to_string(),
        RunStatus::Cancelled => say(locale, "cancelled", "abgebrochen").to_string(),
    }
}

fn earlier(queue: &RunQueue<Comparable>, index: usize, text: String, locale: Locale) -> String {
    if queue.stale(index) {
        format!("{text} ({})", say(locale, "earlier model", "früheres Modell"))
    } else {
        text
    }
}

/// 📶️ One line on the queue as a whole.
pub fn headline(queue: &RunQueue<Comparable>, locale: Locale) -> String {
    let (settled, all, share) = queue.progress();
    let state = match queue.end() {
        None => say(locale, "Parametric runs", "Parameterläufe"),
        Some(QueueEnd::Finished) => say(locale, "Parametric runs finished", "Parameterläufe abgeschlossen"),
        Some(QueueEnd::Cancelled) => say(locale, "Parametric runs cancelled", "Parameterläufe abgebrochen"),
        Some(QueueEnd::Superseded) => say(locale, "Stopped because the model changed", "Beendet, weil das Modell geändert wurde"),
        Some(QueueEnd::BaselineFailed) => say(locale, "Stopped because the baseline run failed", "Beendet, weil der Ausgangslauf fehlgeschlagen ist"),
    };
    format!("{state}: {settled}/{all}, {} %", number(100.0 * share, 0, locale))
}

/// 📋️ Every run with its status.
pub fn status_table(queue: &RunQueue<Comparable>, labels: &[String], locale: Locale) -> Table {
    Table {
        title: headline(queue, locale),
        columns: vec![say(locale, "Run", "Lauf").to_string(), say(locale, "Status", "Status").to_string()],
        rows: queue.runs().iter().zip(labels).enumerate().map(|(index, (run, label))| vec![label.clone(), earlier(queue, index, status(run, locale), locale)]).collect(),
    }
}

/// 🔃️ The figure the ranking follows and its direction, from the window's `3` or `3:desc` text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sort {
    pub figure: usize,
    pub descending: bool,
}

impl Sort {
    pub fn parse(text: &str) -> Self {
        let (figure, direction) = text.split_once(':').unwrap_or((text, ""));
        Self { figure: figure.parse().ok().filter(|figure| *figure < COMPARED && *figure != COST_COMPARISON_INDEX).unwrap_or(0), descending: direction == "desc" }
    }

    pub fn text(self) -> String {
        format!("{}{}", self.figure, if self.descending { ":desc" } else { "" })
    }
}

/// 🏷️ The names of the compared figures, as the comparison table words them.
pub fn figure_names(measure: Measure) -> Vec<String> {
    comparison_table(Comparable { values: [0.0; COMPARED], basis: None }, &[], measure).rows.into_iter().map(|mut row| row.swap_remove(0)).collect()
}

/// 🥇️ The finished entries in ranking order; a figure that is not available ranks last either way, ties keep queue
/// order.
pub fn ranking(queue: &RunQueue<Comparable>, sort: Sort) -> Vec<(usize, Comparable)> {
    let mut finished: Vec<(usize, Comparable)> = queue
        .runs()
        .iter()
        .enumerate()
        .filter_map(|(index, run)| match run {
            RunStatus::Done(figures) => Some((index, *figures)),
            _ => None,
        })
        .collect();
    if sort.figure == COST_COMPARISON_INDEX { return finished; }
    finished.sort_by(|(_, a), (_, b)| {
        let (a, b) = (a.values[sort.figure], b.values[sort.figure]);
        a.is_nan().cmp(&b.is_nan()).then_with(|| {
            let order = a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal);
            if sort.descending {
                order.reverse()
            } else {
                order
            }
        })
    });
    finished
}

/// 📊️ Every finished run with every figure, the sorted one first after the name.
pub fn ranked_table(queue: &RunQueue<Comparable>, labels: &[String], sort: Sort, measure: Measure) -> Table {
    let locale = measure.locale;
    let names = figure_names(measure);
    let order: Vec<usize> = std::iter::once(sort.figure).chain((0..COMPARED).filter(|figure| *figure != sort.figure)).collect();
    Table {
        title: if sort.figure == COST_COMPARISON_INDEX { say(locale, "Parametric results (cost ranking unavailable)", "Parameterergebnisse (Kostenrangfolge nicht verfügbar)") } else { say(locale, "Parametric results", "Parameterergebnisse") }.to_string(),
        columns: std::iter::once(say(locale, "Run", "Lauf").to_string()).chain(order.iter().map(|figure| names[*figure].clone())).collect(),
        rows: ranking(queue, sort)
            .into_iter()
            .map(|(index, figures)| std::iter::once(earlier(queue, index, labels.get(index).cloned().unwrap_or_default(), locale)).chain(order.iter().map(|figure| measure.number(compared_dimension(*figure), figures.values[*figure], 1))).collect())
            .collect(),
    }
}

/// 🆚️ The existing run comparison of the baseline with the `limit` best ranked variants.
pub fn best_table(queue: &RunQueue<Comparable>, labels: &[String], sort: Sort, limit: usize, measure: Measure) -> Option<Table> {
    let locale = measure.locale;
    if sort.figure == COST_COMPARISON_INDEX { return None; }
    let Some(RunStatus::Done(baseline)) = queue.runs().first() else { return None };
    if queue.stale(0) { return None; }
    let best: Vec<(String, Comparable)> = ranking(queue, sort).into_iter().filter(|(index, _)| *index > 0 && !queue.stale(*index)).take(limit).map(|(index, figures)| (labels.get(index).cloned().unwrap_or_default(), figures)).collect();
    if best.is_empty() {
        return None;
    }
    let mut table = comparison_table(*baseline, &best, measure);
    table.columns[1] = labels.first().cloned().unwrap_or_default();
    for (at, (name, _)) in best.iter().enumerate() {
        table.columns[3 + 2 * at] = format!("{} {name}", say(locale, "Baseline minus", "Ausgang minus"));
    }
    Some(table)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
