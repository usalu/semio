//! 🏛️ The engine step of the authority republish: answers the requests of the healer (`reassert-authority`) with a proper put of the own content written on the stale content, which every receiver applies (a base that is the head of a receiver is causal proof).
//! @see ../../🏛️authority/🦀️.rs
use semio_framework_replica_boundary::hash::hash_file;
use crate::publish::mark_sets;
use semio_framework_replica_engine::{never, Replica};
use semio_framework_replica_engine_authority::{File, Outcome, Request, excluded, verdict};
use semio_framework_replica_engine_base::{Error, Known, absolute, wall};
use semio_framework_replica_journal::{hlc, append::append_events_marked, blob::{StoreOptions, store_blob}, event::{Entry, Event, Kind, Operation}};
use std::fs;
use crate::publish::PublishSteps;

pub trait Reassert {
    /// 🏛️ Answers the requests of the healer (`reassert-authority`): for every request whose file is still exactly the content this authority keeps (`verdict`) it appends a proper put of that content written on the stale content, which every receiver applies, and moves the register to the new event; the file is never written. Requests that could not be answered now (the replica may not publish) come back in `retry`.
    fn reassert_authority(&mut self, requests: &[Request]) -> Result<Outcome, Error>;
}

impl Reassert for Replica {
    fn reassert_authority(&mut self, requests: &[Request]) -> Result<Outcome, Error> {
        let mut outcome = Outcome::default();
        if requests.is_empty() { return Ok(outcome); }
        if self.publish_blocked() || self.publish_ground() != "ok" || self.rebaseline_active() { outcome.retry = requests.to_vec(); return Ok(outcome); }
        let (mut events, mut updates): (Vec<Event>, Vec<(String, Known)>) = (Vec::new(), Vec::new());
        for request in requests {
            let target = absolute(&self.settings.worktree, &request.path);
            let (head, known) = (self.manifest.get(&request.path).cloned(), self.files.get(&request.path).cloned());
            let probe = if excluded(&request.path) { Probe::Other } else {
                match fs::symlink_metadata(&target) {
                    Ok(meta) if meta.is_file() => match hash_file(&target) { Ok(found) if found.stable => Probe::Sha(found.sha256, found.bytes), Ok(_) => { outcome.retry.push(request.clone()); continue; } Err(_) => Probe::Absent },
                    Ok(_) => Probe::Other,
                    Err(_) => Probe::Absent,
                }
            };
            let file = match &probe { Probe::Sha(sha, _) => File::Sha(sha), Probe::Absent => File::Absent, Probe::Other => File::Other };
            let head_sha = head.as_ref().and_then(|entry| match &entry.operation { Operation::Put { sha256, .. } if !request.path.starts_with(".git/") => Some(sha256.as_str()), _ => None });
            let decided = verdict(&request.path, &request.sha256, &request.base, file, head_sha);
            let (Some(head), Some(known), Probe::Sha(_, bytes), "republish") = (head, known, probe, decided) else { *outcome.skipped.entry(if decided == "republish" { "unregistered" } else { decided }).or_default() += 1; continue; };
            let Operation::Put { executable, .. } = head.operation else { continue };
            let stored = self.settings.mutate("blob", || Ok(store_blob(&self.settings.store, &self.settings.origin, &target, StoreOptions { known: Some((request.sha256.clone(), bytes)), ..StoreOptions::plain(&never) })?))?;
            if !stored.stable { outcome.retry.push(request.clone()); continue; }
            if let Ok(clock) = hlc::merge(self.clock, &request.hlc, wall(&self.settings)) { self.clock = clock; }
            let at = self.mint()?;
            events.push(Event { hlc: at.clone(), path: request.path.clone(), operation: Operation::Put { sha256: request.sha256.clone(), bytes, executable }, base: Some(request.base.clone()), kind: Some(Kind::File { executable: None }) });
            updates.push((request.path.clone(), Known { entry: Entry { hlc: at, operation: Operation::Put { sha256: request.sha256.clone(), bytes, executable } }, mtime_ms: known.mtime_ms, seen_ms: known.seen_ms, unverified: false }));
        }
        if events.is_empty() { return Ok(outcome); }
        self.ensure_home()?;
        let marks = if self.group_sets && self.fleet_reads_sets() { mark_sets(&events) } else { Vec::new() };
        self.settings.mutate("append", || Ok(append_events_marked(&self.settings.store, &self.settings.origin, &events, &marks, &mut |_| {}, &never).map(|_| ())?))?;
        outcome.republished = events.len() as u64;
        for event in &events {
            if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = self.manifest.get(&event.path) { self.lineage.supersede(&event.path, head); }
            self.manifest.insert(event.path.clone(), event.entry());
            if let Some(base) = &event.base { self.bases.insert(event.path.clone(), base.clone()); }
        }
        for (path, known) in updates { self.files.insert(path, known); }
        Ok(outcome)
    }
}

enum Probe { Sha(String, u64), Absent, Other }

