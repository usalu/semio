//! 🧾️ The text forms a results window keeps for parametric runs: the axes as they are being typed, and the queue as
//! the journal of its events, which alone rebuilds it.

use crate::model::EntityId;
use crate::report::{cost_basis::CostBasis, Comparable, COMPARED};
use crate::session::run_queue::{QueueEnd, QueueEvent, RunFailure, RunQueue};
use crate::session::variation::{parse_values, Axis, Parameter, Setting, SpecFault, SpecReason, MAXIMUM_AXES, MAXIMUM_RUNS};

/// 📏️ The most bytes the axes text may occupy.
pub const AXES_BYTES: usize = 512;
/// 📏️ The most bytes the journal may occupy.
pub const JOURNAL_BYTES: usize = 8_192;

//#region 🎛️Drafts
/// ✏️ One axis as typed; without a parameter the slot is unused.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub parameter: Option<Parameter>,
    pub target: Option<EntityId>,
    pub values: String,
}

pub fn drafts(text: &str) -> [Draft; MAXIMUM_AXES] {
    let mut slots: [Draft; MAXIMUM_AXES] = Default::default();
    for (slot, entry) in slots.iter_mut().zip(text.split('|')) {
        let mut fields = entry.splitn(3, '~');
        slot.parameter = fields.next().and_then(Parameter::from_id);
        slot.target = fields.next().and_then(|field| field.parse().ok()).map(EntityId);
        slot.values = fields.next().unwrap_or_default().to_string();
    }
    slots
}

pub fn drafts_text(slots: &[Draft]) -> String {
    slots.iter().map(|slot| format!("{}~{}~{}", slot.parameter.map_or("", Parameter::id), slot.target.map_or_else(String::new, |target| target.0.to_string()), slot.values.replace(['|', '~'], " "))).collect::<Vec<_>>().join("|")
}

/// 🎚️ The axes of the used slots; a fault names the slot whose values are not all numbers.
pub fn axes(slots: &[Draft]) -> Result<Vec<Axis>, SpecFault> {
    slots
        .iter()
        .enumerate()
        .filter_map(|(index, slot)| slot.parameter.map(|parameter| (index, parameter, slot)))
        .map(|(index, parameter, slot)| Ok(Axis { parameter, target: slot.target, values: parse_values(&slot.values).ok_or(SpecFault { axis: Some(index), reason: SpecReason::NotANumber })? }))
        .collect()
}
//#endregion 🎛️Drafts

/// 🚫️ The journal cannot accept the complete transaction within its bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalFull;

//#region 🧾️Journal
fn hex(revision: [u8; 32]) -> String {
    revision.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Option<[u8; 32]> {
    let mut revision = [0; 32];
    (text.len() == 64 && text.is_ascii()).then_some(())?;
    for (index, byte) in revision.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * index..2 * index + 2], 16).ok()?;
    }
    Some(revision)
}

fn number_text(value: f64) -> String {
    if value.is_finite() && value != 0.0 && !(1e-6..1e16).contains(&value.abs()) {
        format!("{value:e}")
    } else {
        value.to_string()
    }
}

fn plan_text(plan: &[Vec<Setting>]) -> String {
    plan.iter().map(|run| run.iter().map(|setting| format!("{}:{}:{}", setting.parameter.id(), setting.target.map_or_else(String::new, |target| target.0.to_string()), number_text(setting.value))).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")
}

fn plan_of(text: &str) -> Option<Vec<Vec<Setting>>> {
    let plan = text.split(';').take(MAXIMUM_RUNS + 1).map(|run| {
        if run.is_empty() { return Some(Vec::new()); }
        let settings = run.split(',').take(MAXIMUM_AXES + 1).map(|setting| {
            let mut fields = setting.split(':');
            let parameter = Parameter::from_id(fields.next()?)?;
            let target = match fields.next()? {
                "" => None,
                field => Some(EntityId(field.parse().ok()?)),
            };
            let value = fields.next()?.parse().ok()?;
            (fields.next().is_none() && parameter.admits(value)).then_some(Setting { parameter, target, value })
        }).collect::<Option<Vec<_>>>()?;
        (settings.len() <= MAXIMUM_AXES).then_some(settings)
    }).collect::<Option<Vec<_>>>()?;
    (plan.len() <= MAXIMUM_RUNS).then_some(plan)
}

fn record(event: &QueueEvent<Comparable>) -> String {
    match event {
        QueueEvent::Queued { plan, base_revision, queue } => format!("q~{}~{queue}~{}", hex(*base_revision), plan_text(plan)),
        QueueEvent::Continued { base_revision } => format!("n~{}", hex(*base_revision)),
        QueueEvent::Discarded { queue } => format!("x~{queue}"),
        QueueEvent::Requested { index } => format!("r~{index}"),
        QueueEvent::Dispatched { index, attempt } => format!("d~{index}~{attempt}"),
        QueueEvent::Resumed { index } => format!("u~{index}"),
        QueueEvent::Cancelled { index } => format!("k~{index}"),
        QueueEvent::Bound { index, run } => format!("b~{index}~{run}"),
        QueueEvent::Advanced { index, completed, total } => format!("a~{index}~{completed}~{}", total.map_or_else(|| "-".to_string(), |total| total.to_string())),
        QueueEvent::Completed { index, outcome } => format!(
            "c~{index}~{}~{}",
            outcome.values.map(number_text).join(","),
            outcome.basis.map_or_else(String::new, |basis| basis.to_journal_text()),
        ),
        QueueEvent::Failed { index, reason } => format!(
            "f~{index}~{}",
            match reason {
                RunFailure::Faulted => "faulted",
                RunFailure::Unreadable => "unreadable",
                RunFailure::Unstarted => "unstarted",
            }
        ),
        QueueEvent::Ended { end } => format!("e~{}", end.code()),
    }
}

fn event(record: &str) -> Option<QueueEvent<Comparable>> {
    let mut fields = record.split('~');
    let kind = fields.next()?;
    let first = fields.next()?;
    let mut next = || fields.next();
    if kind == "q" {
        let (base_revision, queue) = (unhex(first)?, next()?.parse().ok()?);
        return Some(QueueEvent::Queued { plan: plan_of(next()?)?, base_revision, queue });
    }
    if kind == "n" {
        return unhex(first).map(|base_revision| QueueEvent::Continued { base_revision });
    }
    if kind == "x" {
        return first.parse().ok().map(|queue| QueueEvent::Discarded { queue });
    }
    if kind == "e" {
        return QueueEnd::ALL.into_iter().find(|end| end.code() == first).map(|end| QueueEvent::Ended { end });
    }
    let index = first.parse().ok()?;
    Some(match kind {
        "r" => QueueEvent::Requested { index },
        "d" => QueueEvent::Dispatched { index, attempt: next()?.parse().ok()? },
        "u" => QueueEvent::Resumed { index },
        "k" => QueueEvent::Cancelled { index },
        "b" => QueueEvent::Bound { index, run: next()?.parse().ok()? },
        "a" => QueueEvent::Advanced {
            index,
            completed: next()?.parse().ok()?,
            total: match next()? { "-" => None, count => Some(count.parse().ok()?) },
        },
        "c" => {
            let values = next()?.split(',').take(COMPARED + 1).map(str::parse::<f64>).collect::<Result<Vec<_>, _>>().ok()?;
            if values.iter().any(|value| value.is_infinite()) { return None; }
            let basis = match next()? {
                "" => None,
                field => Some(CostBasis::from_journal_text(field)?),
            };
            QueueEvent::Completed { index, outcome: Comparable { values: <[f64; COMPARED]>::try_from(values).ok()?, basis } }
        }
        "f" => QueueEvent::Failed {
            index,
            reason: match next()? {
                "faulted" => RunFailure::Faulted,
                "unreadable" => RunFailure::Unreadable,
                "unstarted" => RunFailure::Unstarted,
                _ => return None,
            },
        },
        _ => return None,
    })
}

/// 📖️ The queue the journal's events fold to; a malformed record is skipped.
pub fn read(journal: &str) -> Result<RunQueue<Comparable>, JournalFull> {
    if journal.len() > JOURNAL_BYTES { return Err(JournalFull); }
    let mut queue = RunQueue::default();
    for (position, decoded) in journal.split('|').enumerate().filter_map(|(position, text)| event(text).map(|event| (position, event))) {
        if position == 0 || !matches!(decoded, QueueEvent::Queued { .. } | QueueEvent::Discarded { .. }) { queue.apply(decoded); }
    }
    Ok(queue)
}

/// 🚫️ An authoritative journal cannot restore the complete queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalReadRefusal { Capacity, Malformed, Sequence }

/// 🔐️ Folds only a complete canonical journal before the tool factory may issue a variant ticket.
pub fn read_checked(journal: &str) -> Result<RunQueue<Comparable>, JournalReadRefusal> {
    if journal.len() > JOURNAL_BYTES { return Err(JournalReadRefusal::Capacity); }
    if journal.is_empty() { return Ok(RunQueue::default()); }
    let events = journal.split('|').enumerate().map(|(position, text)| {
        let decoded = event(text).filter(|decoded| record(decoded) == text).ok_or(JournalReadRefusal::Malformed)?;
        let header = matches!(decoded, QueueEvent::Queued { .. } | QueueEvent::Discarded { .. });
        if header != (position == 0) { return Err(JournalReadRefusal::Sequence); }
        Ok(decoded)
    });
    fold_checked(RunQueue::default(), events)
}

pub(super) fn fold_checked(
    mut queue: RunQueue<Comparable>,
    events: impl IntoIterator<Item = Result<QueueEvent<Comparable>, JournalReadRefusal>>,
) -> Result<RunQueue<Comparable>, JournalReadRefusal> {
    let mut baseline_pending = false;
    for event in events {
        let decoded = event?;
        let admissible = if baseline_pending {
            matches!(decoded, QueueEvent::Requested { index: 0 })
        } else {
            queue.can_replay(&decoded)
        };
        if !admissible { return Err(JournalReadRefusal::Sequence); }
        baseline_pending = matches!(decoded, QueueEvent::Continued { .. });
        queue.apply(decoded);
    }
    if baseline_pending || (queue.active() && queue.ticket().is_none()) { return Err(JournalReadRefusal::Sequence); }
    Ok(queue)
}

/// ✍️ The journal with `events` appended. A new or discarded queue starts a new journal; an older progress or attempt record of
/// the same entry is dropped, the latest one carries all of it.
pub fn append(journal: &str, events: &[QueueEvent<Comparable>]) -> Result<String, JournalFull> {
    if journal.len() > JOURNAL_BYTES || events.len() > MAXIMUM_RUNS * 2 + 4 { return Err(JournalFull); }
    let mut records: Vec<String> = journal.split('|').filter(|record| !record.is_empty()).map(str::to_string).collect();
    for event in events {
        if let QueueEvent::Queued { plan, .. } = event { if plan.len() > MAXIMUM_RUNS || plan.iter().any(|run| run.len() > MAXIMUM_AXES) { return Err(JournalFull); } }
        match event {
            QueueEvent::Queued { .. } | QueueEvent::Discarded { .. } => records.clear(),
            QueueEvent::Advanced { index, .. } => records.retain(|record| !record.starts_with(&format!("a~{index}~"))),
            QueueEvent::Dispatched { index, .. } => records.retain(|record| !record.starts_with(&format!("d~{index}~"))),
            _ => {}
        }
        records.push(record(event));
        let bytes = records.iter().try_fold(records.len().saturating_sub(1), |sum, item| sum.checked_add(item.len())).ok_or(JournalFull)?;
        if bytes > JOURNAL_BYTES { return Err(JournalFull); }
    }
    Ok(records.join("|"))
}
//#endregion 🧾️Journal

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
