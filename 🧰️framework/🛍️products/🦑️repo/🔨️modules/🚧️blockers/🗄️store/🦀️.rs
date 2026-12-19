//! 🗄️ The blocker commands and queries over one append-only event log per origin.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/🗄️store/🦀️.rs

use super::fingerprint::fingerprint;
use super::model::*;
use super::origin::valid_origin;
use super::projection::{canonical, closes_cycle, fold, rank, similar, Folded, Record};
use super::replay::Warning;
use semio_framework_repo_events::{Input, Interrupt, Payload, Progress, Store, StoreError, StoreEvent, BLOCKER_CONFIRM, BLOCKER_REPORT, BLOCKER_RESOLVE, BLOCKER_TRIAGE};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

const ATTEMPTS: usize = 5;
const SIMILAR_LIMIT: usize = 5;

/// 🕰️ The current UTC time in milliseconds.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn clean(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}

fn required(value: &str, field: &'static str) -> Result<String, BlockerError> {
    Some(value.trim()).filter(|text| !text.is_empty()).map(str::to_owned).ok_or(BlockerError::Required(field))
}

fn check(interrupt: &dyn Interrupt) -> Result<(), BlockerError> {
    if interrupt.cancelled() { Err(BlockerError::Cancelled) } else { Ok(()) }
}

/// 🚧️ The blocker log of one machine inside one checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockers {
    root: PathBuf,
    origin: String,
}

impl Blockers {
    /// 🆕️ Opens the blockers of `root` for appending to the stream of `origin`; the origin must match `^[a-z][a-z0-9-]{0,63}$`.
    pub fn open(root: &Path, origin: &str) -> Result<Self, BlockerError> {
        if !valid_origin(origin) {
            return Err(BlockerError::Origin(origin.to_owned()));
        }
        Ok(Self { root: root.to_path_buf(), origin: origin.to_owned() })
    }

    /// 🏷️ The origin this handle appends as.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// 📁️ The folder holding one `<origin>.jsonl` per machine.
    pub fn directory(&self) -> PathBuf {
        self.root.join(".🧬semio").join("🦑️repo").join("🚧️blockers")
    }

    fn store(&self, origin: &str) -> Store {
        Store::new(self.directory().join(format!("{origin}.jsonl")))
    }

    fn replay(&self, origin: &str, interrupt: &dyn Interrupt) -> Result<Vec<StoreEvent>, BlockerError> {
        let store = self.store(origin);
        match store.replay(interrupt) {
            Err(StoreError::Io(_)) if !store.path.exists() => Ok(Vec::new()),
            Err(StoreError::Corrupt(detail)) => Err(StoreError::Corrupt(format!("{origin} {detail}")).into()),
            other => Ok(other?),
        }
    }

    fn origins(&self) -> Result<Vec<String>, BlockerError> {
        let entries = match fs::read_dir(self.directory()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(StoreError::from(error).into()),
        };
        let mut origins = Vec::new();
        for entry in entries {
            let path = entry.map_err(StoreError::from)?.path();
            if let Some(origin) = path.file_name().and_then(|name| name.to_str()).and_then(|name| name.strip_suffix(".jsonl")).filter(|origin| valid_origin(origin)) {
                origins.push(origin.to_owned());
            }
        }
        origins.sort();
        Ok(origins)
    }

    /// 🧾️ Every committed event of every origin stream, origin by origin in sequence order.
    pub fn events(&self, interrupt: &dyn Interrupt) -> Result<Vec<Record>, BlockerError> {
        let origins = self.origins()?;
        let total = origins.len();
        let mut records = Vec::new();
        for (index, origin) in origins.into_iter().enumerate() {
            check(interrupt)?;
            interrupt.report(Progress { current: index + 1, total, step: format!("replay {origin}") });
            for event in self.replay(&origin, interrupt)? {
                let data = serde_json::from_str(event.data.text()).map_err(|error| StoreError::Corrupt(format!("{origin} at sequence {}: {error}", event.sequence)))?;
                records.push(Record { origin: origin.clone(), sequence: event.sequence, kind: event.kind, data });
            }
        }
        Ok(records)
    }

    fn folded(&self, now: u64, interrupt: &dyn Interrupt) -> Result<Folded, BlockerError> {
        let Folded { rows, warnings } = fold(self.events(interrupt)?, now);
        Ok(Folded { rows: rank(rows), warnings })
    }

    fn rows(&self, now: u64, interrupt: &dyn Interrupt) -> Result<Vec<Blocker>, BlockerError> {
        Ok(self.folded(now, interrupt)?.rows)
    }

    fn append<T: Serialize>(&self, kind: &str, interrupt: &dyn Interrupt, build: impl Fn(u64) -> T) -> Result<StoreEvent, BlockerError> {
        fs::create_dir_all(self.directory()).map_err(|error| StoreError::Io(error.to_string()))?;
        let store = self.store(&self.origin);
        let mut last = None;
        for _ in 0..ATTEMPTS {
            check(interrupt)?;
            let sequence = self.replay(&self.origin, interrupt)?.last().map_or(1, |event| event.sequence + 1);
            let input = Input { id: format!("{kind}:{}-{sequence}", self.origin), kind: kind.to_owned(), data: Payload::of(&build(sequence))? };
            match store.append(&[input], interrupt) {
                Ok(mut created) => return created.pop().ok_or_else(|| StoreError::Invalid("append returned no event".into()).into()),
                Err(StoreError::Duplicate(detail)) => last = Some(StoreError::Duplicate(detail)),
                Err(error) => return Err(error.into()),
            }
        }
        Err(last.unwrap_or_else(|| StoreError::Invalid("no append attempt".into())).into())
    }

    fn stamp(&self, at: u64, agent: &str, client: Option<String>, llm: Option<String>) -> Stamp {
        Stamp { at, origin: self.origin.clone(), agent: agent.trim().to_owned(), client: clean(client), llm: clean(llm) }
    }

    fn find(rows: &[Blocker], id: &str) -> Result<Blocker, BlockerError> {
        rows.iter().find(|row| row.id == id).cloned().ok_or_else(|| BlockerError::NotFound(id.to_owned()))
    }

    fn appended_confirm(&self, target: &str, request: &ConfirmRequest, at: u64, interrupt: &dyn Interrupt) -> Result<(), BlockerError> {
        let stamp = self.stamp(at, &request.agent, request.client.clone(), request.llm.clone());
        self.append(BLOCKER_CONFIRM, interrupt, |_| ConfirmPayload { stamp: stamp.clone(), blocker: target.to_owned(), note: clean(request.note.clone()), ticket: clean(request.ticket.clone()) })?;
        Ok(())
    }

    /// 📣️ Reports a blocker; when an unresolved blocker has the same fingerprint, or a duplicate of one has, it appends a confirmation to the canonical blocker instead.
    pub fn report(&self, request: ReportRequest, interrupt: &dyn Interrupt) -> Result<ReportOutcome, BlockerError> {
        let summary = required(&request.summary, "summary")?;
        let agent = required(&request.agent, "agent")?;
        let suggestion = Suggestion { summary: required(&request.suggestion.summary, "suggestion.summary")?, kind: request.suggestion.kind, scope: request.suggestion.scope };
        let at = request.at.unwrap_or_else(now_ms);
        let area = clean(request.area.clone());
        let print = fingerprint(request.category.as_str(), area.as_deref().unwrap_or(""), &summary);
        let before = self.rows(at, interrupt)?;
        let lookup = |id: &str| before.iter().find(|row| row.id == id);
        let matched = before.iter().filter(|row| row.fingerprint == print && row.status != Status::Resolved).map(|row| canonical(&lookup, row)).find(|row| row.status != Status::Resolved);
        if let Some(existing) = matched {
            let confirm = ConfirmRequest { agent, client: request.client, llm: request.llm, at: Some(at), blocker: existing.id.clone(), note: clean(request.detail), ticket: clean(request.ticket) };
            self.appended_confirm(&existing.id, &confirm, at, interrupt)?;
            let blocker = Self::find(&self.rows(at, interrupt)?, &existing.id)?;
            return Ok(ReportOutcome { similar: similar(&before, &summary, Some(&existing.id), SIMILAR_LIMIT), blocker, confirmed_existing: true });
        }
        let stamp = self.stamp(at, &agent, request.client.clone(), request.llm.clone());
        let created = self.append(BLOCKER_REPORT, interrupt, |sequence| ReportPayload {
            stamp: stamp.clone(), blocker: format!("{}-{sequence}", self.origin), summary: summary.clone(), detail: clean(request.detail.clone()), category: request.category, severity: request.severity, area: area.clone(), suggestion: suggestion.clone(),
            evidence: request.evidence.iter().map(|item| item.trim().to_owned()).filter(|item| !item.is_empty()).collect(), ticket: clean(request.ticket.clone()), goal: clean(request.goal.clone()), fingerprint: print.clone(),
        })?;
        let blocker = Self::find(&self.rows(at, interrupt)?, &format!("{}-{}", self.origin, created.sequence))?;
        Ok(ReportOutcome { similar: similar(&before, &summary, None, SIMILAR_LIMIT), blocker, confirmed_existing: false })
    }

    /// 🔁️ Records another occurrence of an unresolved blocker; confirming a duplicate confirms the canonical blocker it ends in, and returns that one.
    pub fn confirm(&self, request: ConfirmRequest, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError> {
        required(&request.agent, "agent")?;
        let at = request.at.unwrap_or_else(now_ms);
        let rows = self.rows(at, interrupt)?;
        let current = Self::find(&rows, &request.blocker)?;
        let target = canonical(&|id: &str| rows.iter().find(|row| row.id == id), &current).clone();
        if target.status == Status::Resolved {
            return Err(BlockerError::AlreadyResolved(target.id));
        }
        self.appended_confirm(&target.id, &request, at, interrupt)?;
        Self::find(&self.rows(at, interrupt)?, &target.id)
    }

    /// ⚖️ Decides about an unresolved blocker; `accepted` needs a priority and `duplicate` needs an existing other blocker.
    pub fn triage(&self, request: TriageRequest, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError> {
        required(&request.agent, "agent")?;
        let at = request.at.unwrap_or_else(now_ms);
        let rows = self.rows(at, interrupt)?;
        let current = Self::find(&rows, &request.blocker)?;
        if current.status == Status::Resolved {
            return Err(BlockerError::AlreadyResolved(current.id));
        }
        let duplicate_of = clean(request.duplicate_of.clone());
        let lookup = |id: &str| rows.iter().find(|row| row.id == id);
        match (request.decision, &duplicate_of) {
            (Decision::Duplicate, None) => return Err(BlockerError::Required("duplicateOf")),
            (Decision::Duplicate, Some(other)) if lookup(other).is_none() || closes_cycle(&lookup, &current.id, other) => return Err(BlockerError::InvalidDuplicate(other.clone())),
            (Decision::Duplicate, Some(_)) | (_, None) => {}
            (_, Some(other)) => return Err(BlockerError::InvalidDuplicate(other.clone())),
        }
        if request.decision == Decision::Accepted && request.priority.is_none() {
            return Err(BlockerError::Required("priority"));
        }
        let stamp = self.stamp(at, &request.agent, request.client.clone(), request.llm.clone());
        self.append(BLOCKER_TRIAGE, interrupt, |_| TriagePayload {
            stamp: stamp.clone(), blocker: request.blocker.clone(), decision: request.decision, priority: request.priority, duplicate_of: duplicate_of.clone(), ticket: clean(request.ticket.clone()), note: clean(request.note.clone()),
        })?;
        Self::find(&self.rows(at, interrupt)?, &request.blocker)
    }

    /// ✅️ Marks an unresolved blocker as fixed.
    pub fn resolve(&self, request: ResolveRequest, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError> {
        required(&request.agent, "agent")?;
        let resolution = required(&request.resolution, "resolution")?;
        let at = request.at.unwrap_or_else(now_ms);
        let current = Self::find(&self.rows(at, interrupt)?, &request.blocker)?;
        if current.status == Status::Resolved {
            return Err(BlockerError::AlreadyResolved(current.id));
        }
        let stamp = self.stamp(at, &request.agent, request.client.clone(), request.llm.clone());
        self.append(BLOCKER_RESOLVE, interrupt, |_| ResolvePayload { stamp: stamp.clone(), blocker: request.blocker.clone(), resolution: resolution.clone(), ticket: clean(request.ticket.clone()) })?;
        Self::find(&self.rows(at, interrupt)?, &request.blocker)
    }

    /// 🪝️ Appends a raw event of any kind and payload to the stream of this origin without validating it, as a worker without the `repo` binary appends by hand; the replay judges it later. Returns its sequence.
    pub fn append_raw(&self, kind: &str, data: &serde_json::Value, interrupt: &dyn Interrupt) -> Result<u64, BlockerError> {
        self.append(kind, interrupt, |_| data.clone()).map(|event| event.sequence)
    }

    /// 📚️ The ranked blockers of every origin at `now_ms`, filtered by the query, with the warnings of every line the replay did not apply.
    pub fn list(&self, query: &ListQuery, now_ms: u64, interrupt: &dyn Interrupt) -> Result<Listing, BlockerError> {
        let Folded { rows, warnings } = self.folded(now_ms, interrupt)?;
        let kept = rows.into_iter().filter(|row| {
            query.status.as_ref().is_none_or(|statuses| statuses.contains(&row.status))
                && query.category.is_none_or(|category| row.category == category)
                && query.origin.as_ref().is_none_or(|origin| row.origins.contains(origin))
        });
        Ok(Listing { blockers: kept.take(query.limit.unwrap_or(usize::MAX)).collect(), warnings })
    }

    /// 🚨️ The warnings of every line of every origin stream that the replay did not apply.
    pub fn warnings(&self, interrupt: &dyn Interrupt) -> Result<Vec<Warning>, BlockerError> {
        Ok(self.folded(now_ms(), interrupt)?.warnings)
    }

    /// 🔎️ One blocker by id at `now_ms`.
    pub fn show(&self, id: &str, now_ms: u64, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError> {
        Self::find(&self.rows(now_ms, interrupt)?, id)
    }
}
