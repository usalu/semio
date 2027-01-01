//! 🧾️ The text forms a results window keeps for parametric runs: the axes as they are being typed, and the queue as
//! the journal of its events, which alone rebuilds it.

use crate::model::EntityId;
use crate::report::{Comparable, COMPARED};
use crate::session::run_queue::{QueueEnd, QueueEvent, RunFailure, RunQueue};
use crate::session::variation::{parse_values, Axis, Parameter, Setting, SpecFault, SpecReason, MAXIMUM_AXES};

/// 📏️ The most bytes the axes text may occupy.
pub const AXES_BYTES: usize = 512;
/// 📏️ The most bytes the journal may occupy.
pub const JOURNAL_BYTES: usize = 8_192;

/// 📏️ The complete journal would exceed its window's byte budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalFull;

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
        .filter_map(|slot| slot.parameter.map(|parameter| (parameter, slot)))
        .enumerate()
        .map(|(index, (parameter, slot))| Ok(Axis { parameter, target: slot.target, values: parse_values(&slot.values).ok_or(SpecFault { axis: Some(index), reason: SpecReason::NotANumber })? }))
        .collect()
}
//#endregion 🎛️Drafts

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

fn plan_text(plan: &[Vec<Setting>]) -> String {
    plan.iter().map(|run| run.iter().map(|setting| format!("{}:{}:{}", setting.parameter.id(), setting.target.map_or_else(String::new, |target| target.0.to_string()), setting.value)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")
}

fn plan_of(text: &str) -> Option<Vec<Vec<Setting>>> {
    text.split(';')
        .map(|run| {
            run.split(',')
                .filter(|setting| !setting.is_empty())
                .map(|setting| {
                    let mut fields = setting.split(':');
                    let parameter = Parameter::from_id(fields.next()?)?;
                    let target = fields.next()?.parse().ok().map(EntityId);
                    Some(Setting { parameter, target, value: fields.next()?.parse().ok()? })
                })
                .collect()
        })
        .collect()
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
        QueueEvent::Completed { index, outcome } => format!("c~{index}~{}", outcome.values.map(|value| value.to_string()).join(",")),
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
        "a" => QueueEvent::Advanced { index, completed: next()?.parse().ok()?, total: next()?.parse().ok() },
        "c" => {
            let values = next()?.split(',').map(str::parse::<f64>).collect::<Result<Vec<_>, _>>().ok()?;
            QueueEvent::Completed { index, outcome: Comparable { values: <[f64; COMPARED]>::try_from(values).ok()?, basis: None } }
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
    if journal.len() > JOURNAL_BYTES {
        return Err(JournalFull);
    }
    let mut queue = RunQueue::default();
    journal.split('|').filter_map(event).for_each(|event| queue.apply(event));
    Ok(queue)
}

/// ✍️ The journal with `events` appended. A new or discarded queue starts a new journal; an older progress or attempt record of
/// the same entry is dropped, the latest one carries all of it.
pub fn append(journal: &str, events: &[QueueEvent<Comparable>]) -> Result<String, JournalFull> {
    if journal.len() > JOURNAL_BYTES {
        return Err(JournalFull);
    }
    let mut records: Vec<String> = journal.split('|').filter(|record| !record.is_empty()).map(str::to_string).collect();
    for event in events {
        match event {
            QueueEvent::Queued { .. } | QueueEvent::Discarded { .. } => records.clear(),
            QueueEvent::Advanced { index, .. } => records.retain(|record| !record.starts_with(&format!("a~{index}~"))),
            QueueEvent::Dispatched { index, .. } => records.retain(|record| !record.starts_with(&format!("d~{index}~"))),
            _ => {}
        }
        records.push(record(event));
    }
    let bytes = records.iter().map(String::len).sum::<usize>() + records.len().saturating_sub(1);
    if bytes > JOURNAL_BYTES {
        return Err(JournalFull);
    }
    Ok(records.join("|"))
}
//#endregion 🧾️Journal

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
