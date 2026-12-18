//! 📈️ The projection: every origin stream folded into blocker rows, scored and ranked.
//!
//! @see ../README.md

use super::fingerprint::{jaccard, tokens};
use super::model::{Blocker, Status, SuggestionScope};
use super::replay::{gate, Event, Problem, Warning};
use semio_framework_repo_events::BLOCKER_REPORT;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::BTreeMap;

const HALF_LIFE_MS: f64 = 72.0 * 3_600_000.0;
const FLEET_FACTOR: f64 = 1.5;
const SIMILARITY: f64 = 0.5;

/// 🧾️ One committed event of one origin stream.
#[derive(Debug, Clone)]
pub struct Record {
    pub origin: String,
    pub sequence: u64,
    pub kind: String,
    pub data: Value,
}

/// 🧱️ The rows a fold produced and the warnings of the lines it did not apply.
#[derive(Debug, Clone, Default)]
pub struct Folded {
    pub rows: Vec<Blocker>,
    pub warnings: Vec<Warning>,
}

fn push(list: &mut Vec<String>, value: &str) {
    if !list.iter().any(|existing| existing == value) {
        list.push(value.to_owned());
    }
}

/// 🎯️ The score of a row at a moment: severity x occurrences x origins x scope x decay.
pub fn score(row: &Blocker, now: u64) -> f64 {
    let scope = if row.suggestion.scope == SuggestionScope::Fleet { FLEET_FACTOR } else { 1.0 };
    let age = now.saturating_sub(row.last_at) as f64;
    let value = row.severity.weight() * (1 + row.confirmations) as f64 * row.origins.len().max(1) as f64 * scope * 0.5f64.powf(age / HALF_LIFE_MS);
    (value * 1e6).round() / 1e6
}

/// 🔗️ The row a duplicate chain ends in: follows `duplicateOf` while a row is a duplicate and its target exists, stops before it would revisit a row.
pub fn canonical<'a>(find: &impl Fn(&str) -> Option<&'a Blocker>, row: &'a Blocker) -> &'a Blocker {
    let mut seen = vec![row.id.as_str()];
    let mut current = row;
    while current.status == Status::Duplicate {
        let Some(next) = current.duplicate_of.as_deref().and_then(find).filter(|next| !seen.contains(&next.id.as_str())) else { break };
        seen.push(&next.id);
        current = next;
    }
    current
}

/// 🔄️ Whether making `current` a duplicate of `target` closes a cycle: the chain from `target` reaches `current` (or `target` is `current`).
pub fn closes_cycle<'a>(find: &impl Fn(&str) -> Option<&'a Blocker>, current: &str, target: &str) -> bool {
    let mut seen = vec![target.to_owned()];
    let mut id = target.to_owned();
    loop {
        if id == current {
            return true;
        }
        let Some(next) = find(&id).filter(|row| row.status == Status::Duplicate).and_then(|row| row.duplicate_of.clone()) else { return false };
        if seen.contains(&next) {
            return false;
        }
        seen.push(next.clone());
        id = next;
    }
}

fn sorted(events: &mut [(String, u64, Event)]) {
    events.sort_by(|(left_origin, left_sequence, left), (right_origin, right_sequence, right)| {
        (!matches!(left, Event::Report(_))).cmp(&!matches!(right, Event::Report(_))).then_with(|| left.stamp().at.cmp(&right.stamp().at)).then_with(|| left_origin.cmp(right_origin)).then_with(|| left_sequence.cmp(right_sequence))
    });
}

/// 🧺️ Adds the own history of every duplicate (1 + its confirmations, reporters, origins, last seen) to the row its duplicate chain ends in; the duplicate keeps its own counts. Every share comes from the own counts before the roll-up, so a chain counts each row once.
fn roll_up(rows: &mut BTreeMap<String, Blocker>) {
    let shares: Vec<(String, u64, Vec<String>, Vec<String>, u64)> = {
        let find = |id: &str| rows.get(id);
        rows.values()
            .filter(|row| row.status == Status::Duplicate)
            .filter_map(|row| {
                let target = canonical(&find, row);
                (target.id != row.id && target.status != Status::Duplicate).then(|| (target.id.clone(), 1 + row.confirmations, row.reporters.clone(), row.origins.clone(), row.last_at))
            })
            .collect()
    };
    for (target, occurrences, reporters, origins, last_at) in shares {
        if let Some(row) = rows.get_mut(&target) {
            row.confirmations += occurrences;
            reporters.iter().for_each(|value| push(&mut row.reporters, value));
            origins.iter().for_each(|value| push(&mut row.origins, value));
            row.last_at = row.last_at.max(last_at);
        }
    }
}

/// 🧬️ Folds the events of every origin into unranked rows scored at `now`. Every line passes the replay gate; a failing line is skipped and warned about. Reports apply first, so a reaction from a machine whose clock runs behind still finds its row, then by time, origin and sequence.
pub fn fold(records: Vec<Record>, now: u64) -> Folded {
    let mut warnings = Vec::new();
    let mut events = Vec::new();
    let warn = |record: &Record, problem: Problem| Warning { origin: record.origin.clone(), sequence: record.sequence, kind: record.kind.clone(), problem };
    for record in &records {
        match gate(&record.origin, record.sequence, &record.kind, &record.data) {
            Ok(event) => events.push((record.origin.clone(), record.sequence, event)),
            Err(problem) => warnings.push(warn(record, problem)),
        }
    }
    sorted(&mut events);
    let mut rows: BTreeMap<String, Blocker> = BTreeMap::new();
    for (origin, sequence, event) in events {
        let mut skipped = |problem: Problem| warnings.push(Warning { origin: origin.clone(), sequence, kind: kind_of(&event).to_owned(), problem });
        match event.clone() {
            Event::Report(data) => {
                let id = format!("{origin}-{sequence}");
                rows.entry(id.clone()).or_insert_with(|| Blocker {
                    id, status: Status::Open, summary: data.summary, detail: data.detail, category: data.category, severity: data.severity, area: data.area, suggestion: data.suggestion, evidence: data.evidence, ticket: data.ticket, goal: data.goal,
                    fingerprint: data.fingerprint, reporters: vec![data.stamp.agent], origins: vec![data.stamp.origin], confirmations: 0, first_at: data.stamp.at, last_at: data.stamp.at, decision: None, priority: None, duplicate_of: None, triage_ticket: None, resolution: None, score: 0.0,
                });
            }
            Event::Confirm(data) => match rows.get_mut(&data.blocker) {
                None => skipped(Problem::UnknownBlocker(data.blocker)),
                Some(row) if row.status == Status::Resolved => {}
                Some(row) => {
                    row.confirmations += 1;
                    push(&mut row.reporters, &data.stamp.agent);
                    push(&mut row.origins, &data.stamp.origin);
                    row.last_at = row.last_at.max(data.stamp.at);
                }
            },
            Event::Triage(data) => {
                let refusal = match rows.get(&data.blocker) {
                    None => Some(Problem::UnknownBlocker(data.blocker.clone())),
                    Some(row) if row.status == Status::Resolved => continue,
                    Some(_) => data.duplicate_of.as_deref().and_then(|target| match rows.get(target) {
                        None => Some(Problem::UnknownBlocker(target.to_owned())),
                        Some(_) if closes_cycle(&|id| rows.get(id), &data.blocker, target) => Some(Problem::DuplicateCycle(target.to_owned())),
                        Some(_) => None,
                    }),
                };
                match (refusal, rows.get_mut(&data.blocker)) {
                    (Some(problem), _) => skipped(problem),
                    (None, Some(row)) => {
                        row.status = data.decision.into();
                        row.decision = Some(data.decision);
                        row.priority = data.priority;
                        row.duplicate_of = data.duplicate_of;
                        row.triage_ticket = data.ticket;
                    }
                    (None, None) => {}
                }
            }
            Event::Resolve(data) => match rows.get_mut(&data.blocker) {
                None => skipped(Problem::UnknownBlocker(data.blocker)),
                Some(row) if row.status == Status::Resolved => {}
                Some(row) => {
                    row.status = Status::Resolved;
                    row.resolution = Some(data.resolution);
                }
            },
        }
    }
    roll_up(&mut rows);
    let mut folded: Vec<Blocker> = rows.into_values().collect();
    folded.iter_mut().for_each(|row| row.score = score(row, now));
    warnings.sort_by(|left, right| left.origin.cmp(&right.origin).then_with(|| left.sequence.cmp(&right.sequence)));
    Folded { rows: folded, warnings }
}

fn kind_of(event: &Event) -> &'static str {
    use semio_framework_repo_events::{BLOCKER_CONFIRM, BLOCKER_RESOLVE, BLOCKER_TRIAGE};
    match event {
        Event::Report(_) => BLOCKER_REPORT,
        Event::Confirm(_) => BLOCKER_CONFIRM,
        Event::Triage(_) => BLOCKER_TRIAGE,
        Event::Resolve(_) => BLOCKER_RESOLVE,
    }
}

fn order(row: &Blocker, other: &Blocker) -> Ordering {
    let priority = |row: &Blocker| row.priority.map_or(usize::MAX, |priority| priority as usize);
    (row.status as usize)
        .cmp(&(other.status as usize))
        .then_with(|| priority(row).cmp(&priority(other)))
        .then_with(|| other.score.total_cmp(&row.score))
        .then_with(|| row.id.cmp(&other.id))
}

/// 🏅️ Ranks rows: status order, then priority (untriaged last), then score descending, then id.
pub fn rank(mut rows: Vec<Blocker>) -> Vec<Blocker> {
    rows.sort_by(order);
    rows
}

/// ⏳️ Whether a blocker still takes confirmations: neither resolved nor a duplicate.
pub fn unresolved(row: &Blocker) -> bool {
    !matches!(row.status, Status::Resolved | Status::Duplicate)
}

/// 👯️ The ranked unresolved rows whose summary shares at least half its tokens with `summary`, at most `limit`, `skip` excluded.
pub fn similar(rows: &[Blocker], summary: &str, skip: Option<&str>, limit: usize) -> Vec<Blocker> {
    let wanted = tokens(summary);
    let mut found: Vec<(f64, &Blocker)> = rows
        .iter()
        .filter(|row| unresolved(row) && Some(row.id.as_str()) != skip)
        .map(|row| (jaccard(&wanted, &tokens(&row.summary)), row))
        .filter(|(similarity, _)| *similarity >= SIMILARITY)
        .collect();
    found.sort_by(|(left, row), (right, other)| right.total_cmp(left).then_with(|| order(row, other)));
    found.into_iter().take(limit).map(|(_, row)| row.clone()).collect()
}
