//! 📋 Conditional waiter publication, admission and grant retirement under one ledger lock.
use super::*;
use serde_json::Value;

/// 🪤 What one grant id holds in the ledger: nothing, a grant of the current format, or a row this format must isolate (see [`LedgerTransaction::read_grant_isolated`]).
pub(super) enum GrantRead { Absent, Current(Value, std::time::SystemTime), Foreign }

pub(super) fn parse_record(bytes: &[u8]) -> io::Result<Value> {
    if bytes.len() > LAYOUT.limit { return Err(io::ErrorKind::InvalidInput.into()); }
    serde_json::from_slice(bytes).map_err(|_| invalid())
}

fn valid_id(value: &Value) -> io::Result<&str> {
    value.as_str().filter(|id| (8..=32).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))).ok_or_else(invalid)
}

pub(super) fn process(row: &Value) -> io::Result<(u64, Option<u64>)> {
    let pid = row["pid"].as_u64().filter(|pid| *pid > 0).ok_or_else(invalid)?;
    let start = Some(row["startMs"].as_u64().filter(|ms| *ms > 0).ok_or_else(invalid)?);
    Ok((pid, start))
}

pub(super) fn grant_id(row: &Value) -> io::Result<&str> {
    row["revision"].as_u64().ok_or_else(invalid)?;
    roster_grant_id(row)
}

fn roster_grant_id(row: &Value) -> io::Result<&str> {
    if !record_schema::validates(row, &HOST_SCHEMA["definitions"]["Grant"], &HOST_SCHEMA) { return Err(invalid()); }
    process(row)?;
    row["admittedAtMs"].as_u64().ok_or_else(invalid)?;
    row["bootAtMs"].as_u64().ok_or_else(invalid)?;
    valid_id(&row["id"])
}

pub(super) fn same_grant(left: &Value, right: &Value) -> bool {
    ["id", "pid", "startMs", "bootAtMs", "admittedAtMs"].iter().all(|key| left.get(key) == right.get(key))
}

pub(super) fn waiter_name(row: &Value) -> io::Result<String> {
    if !record_schema::validates(row, &HOST_SCHEMA["definitions"]["Waiter"], &HOST_SCHEMA) { return Err(invalid()); }
    process(row)?;
    let arrival = row["arrivedAtMs"].as_u64().ok_or_else(invalid)?;
    let id = valid_id(&row["request"]["id"])?;
    Ok(format!("{arrival:015}-{id}.json"))
}

pub(super) fn matches_waiter(grant: &Value, waiter: &Value) -> io::Result<bool> {
    Ok(process(grant)? == process(waiter)? && grant["operation"] == waiter["request"]["operation"]
        && grant["admittedAtMs"].as_u64() >= waiter["arrivedAtMs"].as_u64())
}

/// 🪪 The process identity a grant was admitted for: who holds it and when that process started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantIdentity { pub pid: u64, pub start_ms: u64, pub boot_at_ms: u64, pub admitted_at_ms: u64 }

impl GrantIdentity {
    /// 🪪 Reads the process identity out of one admitted grant row.
    pub fn from_grant(row: &Value) -> io::Result<Self> {
        let field = |key: &str| row[key].as_u64().ok_or_else(invalid);
        Ok(Self { pid: field("pid")?, start_ms: field("startMs")?, boot_at_ms: field("bootAtMs")?, admitted_at_ms: field("admittedAtMs")? })
    }
}

/// 🚏 One phase a run entered and the millisecond it did so, as appended by `mark_phase`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseMark { pub phase: String, pub at_ms: u64 }

const MAXIMUM_SAFE: u64 = (1 << 53) - 1;

fn sidecar(id: &str, suffix: &str) -> String {
    format!("{id}{}", HOST_SCHEMA["definitions"]["Protocol"]["const"][suffix].as_str().expect("grant sidecar suffix"))
}

fn known_phase(phase: &str) -> bool {
    HOST_SCHEMA["definitions"]["Phase"]["enum"].as_array().is_some_and(|phases| phases.iter().any(|known| known == phase))
}

/// 🧹 The files of the grants directory that belong to no grant any more: `<id>.<suffix>` whose `<id>.json` row is gone and that are at least `grace_ms` old; sorted. Shares its vector with the TypeScript ledger.
pub fn stray_names(names: &[String], age_of: &dyn Fn(&str) -> Option<u64>, grace_ms: u64) -> Vec<String> {
    let live: std::collections::HashSet<&str> = names.iter().filter_map(|name| name.strip_suffix(".json")).collect();
    let mut strays: Vec<String> = names.iter().filter(|name| {
        let Some((id, _)) = name.split_once('.') else { return false };
        !id.is_empty() && !name.ends_with(".json") && !name.ends_with(".tmp")
            && (8..=32).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            && !live.contains(id) && age_of(name).is_some_and(|age| age >= grace_ms)
    }).cloned().collect();
    strays.sort();
    strays
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

impl LedgerTransaction {
    pub(super) fn read_row(&self, group: &str, name: &str) -> io::Result<Option<Value>> {
        self.read_stamped_row(group, name, LAYOUT.limit).map(|row| row.map(|(value, _)| value))
    }

    pub(super) fn read_stamped_row(&self, group: &str, name: &str, maximum: usize) -> io::Result<Option<(Value, std::time::SystemTime)>> {
        self.lock.verify()?;
        let directory = self.root.join(group);
        require_directory(&directory)?;
        let (facts, bytes) = Self::observe_row(&directory, name, maximum)?;
        self.lock.verify()?;
        facts.map(|facts| Ok((parse_record(&bytes)?, facts.modified.ok_or_else(invalid)?))).transpose()
    }

    /// 🔏️ Observes one row from its anchored descriptor. A refusal is contention (`WouldBlock`, the caller waits and reads again) when the row was reclaimed, is being written, or its opened descriptor is an older file that a writer replaced (the unlink of the last link leaves it without a link) while the pathname names a regular file with at most one link (a file replaced again meanwhile is itself unlinked: zero links); a stable hard link, symlink, directory or foreign object stays a hard refusal.
    fn observe_row(directory: &Path, name: &str, maximum: usize) -> io::Result<(Option<semio_framework_filesystem_workspace::EntryFacts>, Vec<u8>)> {
        use semio_framework_filesystem_workspace::ErrorKind;
        let workspace = semio_framework_filesystem_workspace::Workspace::new(directory).map_err(io::Error::other)?;
        let mut bytes = Vec::new();
        let facts = workspace.observe_owned_file_bytes(name, maximum as u64, None, &|| false, &mut |chunk| bytes.extend_from_slice(chunk))
            .map_err(|error| {
                let reclaimed = directory.join(name).symlink_metadata().is_err_and(|failure| failure.kind() == io::ErrorKind::NotFound);
                let replaced = error.kind == ErrorKind::Boundary
                    && workspace.entry_facts(name, &|| false).is_ok_and(|now| now.is_some_and(|now| !now.directory && now.link_count() <= 1));
                if matches!(error.kind, ErrorKind::Busy | ErrorKind::Conflict) || reclaimed || replaced {
                    io::Error::new(io::ErrorKind::WouldBlock, error)
                } else { io::Error::other(error) }
            })?;
        Ok((facts, bytes))
    }

    pub(super) fn read_grant(&self, id: &str) -> io::Result<Option<Value>> {
        self.read_grant_stamped(id).map(|row| row.map(|(value, _)| value))
    }

    /// 🪤 Reads a grant of the current format; a foreign, unmarked, malformed or oversized row is isolated as absent for every holder-side operation (it cannot be revised, retired or borrowed by this format), never refused as a whole. The roster and every presence check see it through [`GrantRead::Foreign`].
    pub(super) fn read_grant_stamped(&self, id: &str) -> io::Result<Option<(Value, std::time::SystemTime)>> {
        Ok(match self.read_grant_isolated(id)? { GrantRead::Current(value, stamp) => Some((value, stamp)), GrantRead::Absent | GrantRead::Foreign => None })
    }

    /// 🪢 Whether a child may borrow this grant: only a grant of the current format qualifies; a foreign, unmarked, malformed or absent parent grant sends the child to an admission of its own. A ledger that is busy or unreadable keeps the inheritance, the borrow waits for it itself.
    pub fn parent_grant_held(root: &Path, id: &str) -> bool {
        match Self::try_acquire(root) {
            Ok(Some(transaction)) => !matches!(transaction.read_grant_isolated(id), Ok(GrantRead::Absent | GrantRead::Foreign)),
            _ => true,
        }
    }

    /// 🫥 Whether any row, of any format, stands under this grant id: an id is never reissued over a foreign holder.
    pub(super) fn grant_present(&self, id: &str) -> io::Result<bool> {
        Ok(!matches!(self.read_grant_isolated(id)?, GrantRead::Absent))
    }

    /// 🪤 The one reader of a grant row: `Foreign` for an id that is no ledger id, a row that does not parse or exceeds the bound, a marker of another format or that does not validate, a row without a marker whose file did not change on an immediate re-read, or a row that does not validate as a `Grant` of its own id. A row that changed between the two reads is a concurrent writer and retries as `WouldBlock`.
    pub(super) fn read_grant_isolated(&self, id: &str) -> io::Result<GrantRead> {
        if valid_id(&Value::from(id)).is_err() { return Ok(GrantRead::Foreign); }
        let name = format!("{id}.json");
        let marker_name = format!("{id}{}", LAYOUT.format_suffix);
        let isolated = |error: &io::Error| matches!(error.kind(), io::ErrorKind::InvalidData | io::ErrorKind::InvalidInput);
        let grant = match self.read_stamped_row(&LAYOUT.grants, &name, LAYOUT.limit) {
            Ok(found) => found,
            Err(error) if isolated(&error) => return Ok(GrantRead::Foreign),
            Err(error) => return Err(error),
        };
        let marker = match self.read_row(&LAYOUT.grants, &marker_name) {
            Ok(found) => found,
            Err(error) if isolated(&error) => return Ok(if grant.is_some() { GrantRead::Foreign } else { GrantRead::Absent }),
            Err(error) => return Err(error),
        };
        let Some((row, modified)) = grant else { return Ok(GrantRead::Absent) };
        match marker {
            Some(marker) => {
                let protocol = &HOST_SCHEMA["definitions"]["Protocol"]["const"];
                if marker["format"] != protocol["grantFormat"] || !record_schema::validates(&marker, &HOST_SCHEMA["definitions"]["GrantFormat"], &HOST_SCHEMA) { return Ok(GrantRead::Foreign); }
            }
            None => {
                return match self.read_stamped_row(&LAYOUT.grants, &name, LAYOUT.limit) {
                    Ok(Some((value, stamp))) if value == row && stamp == modified => Ok(GrantRead::Foreign),
                    Ok(_) => Err(io::ErrorKind::WouldBlock.into()),
                    Err(error) if isolated(&error) => Ok(GrantRead::Foreign),
                    Err(error) => Err(error),
                };
            }
        }
        Ok(if roster_grant_id(&row).is_ok_and(|own| own == id) { GrantRead::Current(row, modified) } else { GrantRead::Foreign })
    }

    /// 🎫 Checks whether the record supports native, revision-fenced borrowing.
    pub fn versioned_grant(&self, id: &str) -> io::Result<bool> {
        Ok(self.read_grant(id)?.is_some_and(|grant| grant["revision"].as_u64().is_some()))
    }

    /// 🪢 Reads the jobs and reserved memory of a live grant the directory-lock writer published without a revision: it can be carried by its holder's plan but never borrowed with a fence; `None` for a missing or versioned grant.
    pub fn unversioned_grant(&self, id: &str) -> io::Result<Option<(u64, u64)>> {
        Ok(self.read_grant(id)?.filter(|grant| grant["revision"].as_u64().is_none())
            .and_then(|grant| Some((grant["jobs"].as_u64()?, grant["reservedMegabytes"].as_u64()?))))
    }

    /// 🪪 Reads the process identity of the live grant, `None` when it is not admitted.
    pub fn grant_identity(&self, id: &str) -> io::Result<Option<GrantIdentity>> {
        let Some(row) = self.read_grant(id)? else { return Ok(None) };
        GrantIdentity::from_grant(&row).map(Some)
    }

    /// 📣 Raises the declared memory need of a live grant to the larger of the old and new value; `false` without a grant.
    pub fn declare_need(&mut self, id: &str, megabytes: u64) -> io::Result<bool> {
        if megabytes == 0 || megabytes > MAXIMUM_SAFE { return Err(invalid()); }
        if self.read_grant(id)?.is_none() { return Ok(false); }
        let largest = self.read_need(id)?.unwrap_or(0).max(megabytes);
        self.replace(&self.root.join(&LAYOUT.grants), &sidecar(id, "needSuffix"), largest.to_string().as_bytes())?;
        Ok(true)
    }

    /// 📣 Reads the declared memory need of a grant, `None` when nothing valid was declared.
    pub fn read_need(&self, id: &str) -> io::Result<Option<u64>> {
        valid_id(&Value::from(id))?;
        let Some(text) = self.read_text(&sidecar(id, "needSuffix"), LAYOUT.limit)? else { return Ok(None) };
        Ok(text.trim().parse::<u64>().ok().filter(|value| (1..=MAXIMUM_SAFE).contains(value)))
    }

    /// 🚏 Appends one phase mark of a live grant in order; `false` without a grant, an error for an unknown phase or a mark beyond the bound.
    pub fn mark_phase(&mut self, id: &str, phase: &str, at_ms: u64) -> io::Result<bool> {
        if !known_phase(phase) || at_ms > MAXIMUM_SAFE { return Err(invalid()); }
        if self.read_grant(id)?.is_none() { return Ok(false); }
        let name = sidecar(id, "phasesSuffix");
        let maximum = HOST_SCHEMA["definitions"]["Protocol"]["const"]["maximumPhaseMarkBytes"].as_u64().expect("phase mark bound") as usize;
        let mut text = self.read_text(&name, maximum)?.unwrap_or_default();
        text.push_str(&format!("{phase} {at_ms}\n"));
        if text.len() > maximum { return Err(invalid()); }
        self.replace(&self.root.join(&LAYOUT.grants), &name, text.as_bytes())?;
        Ok(true)
    }

    /// 🚏 Reads the phase marks of a grant in the order they were appended, skipping lines that are not a known phase and a millisecond.
    pub fn read_phase_marks(&self, id: &str) -> io::Result<Vec<PhaseMark>> {
        valid_id(&Value::from(id))?;
        let maximum = HOST_SCHEMA["definitions"]["Protocol"]["const"]["maximumPhaseMarkBytes"].as_u64().expect("phase mark bound") as usize;
        let text = self.read_text(&sidecar(id, "phasesSuffix"), maximum)?.unwrap_or_default();
        Ok(text.lines().filter_map(|line| {
            let (phase, at) = line.split_once(' ')?;
            known_phase(phase).then_some(())?;
            Some(PhaseMark { phase: phase.to_owned(), at_ms: at.parse().ok().filter(|at| *at <= MAXIMUM_SAFE)? })
        }).collect())
    }

    fn read_text(&self, name: &str, maximum: usize) -> io::Result<Option<String>> {
        self.lock.verify()?;
        let directory = self.root.join(&LAYOUT.grants);
        require_directory(&directory)?;
        let (facts, bytes) = Self::observe_row(&directory, name, maximum)?;
        self.lock.verify()?;
        facts.map(|_| String::from_utf8(bytes).map_err(|_| invalid())).transpose()
    }

    /// 🧹 Removes the stray files beside grants that are gone and returns how many were removed.
    pub fn sweep_strays(&mut self, grace_ms: u64) -> io::Result<usize> {
        self.lock.verify()?;
        let directory = self.root.join(&LAYOUT.grants);
        require_directory(&directory)?;
        let names: Vec<String> = fs::read_dir(&directory)?.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect();
        let age = |name: &str| fs::metadata(directory.join(name)).ok()?.modified().ok()?.elapsed().ok().map(|age| age.as_millis() as u64);
        let mut removed = 0;
        for name in stray_names(&names, &age, grace_ms) {
            let path = directory.join(&name);
            let Ok(metadata) = path.symlink_metadata() else { continue };
            let result = if metadata.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
            if result.is_ok() { removed += 1; }
        }
        Ok(removed)
    }

    /// ⏳ Registers one immutable arrival without replacing a different waiter.
    pub fn enqueue(&mut self, bytes: &[u8]) -> io::Result<()> {
        let waiter = parse_record(bytes)?;
        let name = waiter_name(&waiter)?;
        match self.read_row(&LAYOUT.queue, &name) {
            Ok(Some(current)) => return if current == waiter { Ok(()) } else { Err(io::ErrorKind::AlreadyExists.into()) },
            Ok(None) => {}
            Err(error) if matches!(error.kind(), io::ErrorKind::InvalidData | io::ErrorKind::InvalidInput) => return Err(io::ErrorKind::AlreadyExists.into()),
            Err(error) => return Err(error),
        }
        let id = valid_id(&waiter["request"]["id"])?;
        if self.grant_present(id)? { return Err(io::ErrorKind::AlreadyExists.into()); }
        let same_request = format!("{id}.json");
        for entry in fs::read_dir(self.root.join(&LAYOUT.queue))? {
            let filename = entry?.file_name();
            if filename.to_str().and_then(|name| name.split_once('-')).is_some_and(|(_, suffix)| suffix == same_request) {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
        }
        self.replace(&self.root.join(&LAYOUT.queue), &name, bytes)
    }

    /// ⏱️ Updates the reachability clock of the exact published arrival under the existing writer lock.
    pub fn set_waiter_unreachable_since(&mut self, expected: &[u8], since: Option<u64>) -> io::Result<Option<(Value, Vec<u8>)>> {
        let waiter = parse_record(expected)?;
        let name = waiter_name(&waiter)?;
        if self.read_row(&LAYOUT.queue, &name)?.as_ref() != Some(&waiter) { return Ok(None); }
        let mut next = waiter;
        if let Some(since) = since { next["unreachableSinceMs"] = since.into(); }
        else { next.as_object_mut().ok_or_else(invalid)?.remove("unreachableSinceMs"); }
        let bytes = serde_json::to_vec(&next).map_err(io::Error::other)?;
        if bytes.len() > LAYOUT.limit || waiter_name(&next)? != name { return Err(invalid()); }
        self.replace(&self.root.join(&LAYOUT.queue), &name, &bytes)?;
        Ok(Some((next, bytes)))
    }

    /// 💓 Refreshes the modification time of this process's own arrival row without the writer lock, so readers that reclaim silent waiters keep it while the lock is contended; `false` when the row is gone.
    pub fn keep_waiter(root: &Path, bytes: &[u8]) -> io::Result<bool> {
        let name = waiter_name(&parse_record(bytes)?)?;
        let path = root.join(&LAYOUT.queue).join(name);
        bounded(&path)?;
        match fs::OpenOptions::new().write(true).open(path) {
            Ok(file) => file.set_modified(std::time::SystemTime::now()).map(|()| true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// 🛑 Withdraws a waiting request only while its recorded process identity matches.
    pub fn withdraw(&mut self, bytes: &[u8]) -> io::Result<bool> {
        let waiter = parse_record(bytes)?;
        let name = waiter_name(&waiter)?;
        let current = match self.read_row(&LAYOUT.queue, &name) {
            Ok(Some(current)) => current,
            Ok(None) => return Ok(false),
            Err(error) if matches!(error.kind(), io::ErrorKind::InvalidData | io::ErrorKind::InvalidInput) => return Ok(false),
            Err(error) => return Err(error),
        };
        if current != waiter { return Ok(false); }
        fs::remove_file(self.root.join(&LAYOUT.queue).join(name))?;
        Ok(true)
    }

    /// 🎟️ Publishes an offer before removing its waiting row and recognizes a completed retry.
    pub fn admit(&mut self, waiter_bytes: &[u8], grant_bytes: &[u8]) -> io::Result<()> {
        self.admit_record(waiter_bytes, grant_bytes, false)
    }

    /// 🎟️ Admits like `admit`; a monitored grant may carry the process attachment mode its monitor samples.
    pub(super) fn admit_record(&mut self, waiter_bytes: &[u8], grant_bytes: &[u8], monitored: bool) -> io::Result<()> {
        let waiter = parse_record(waiter_bytes)?;
        let grant = parse_record(grant_bytes)?;
        let name = waiter_name(&waiter)?;
        let id = grant_id(&grant)?;
        if waiter["request"]["id"] != id || !matches_waiter(&grant, &waiter)? { return Err(invalid()); }
        match self.read_row(&LAYOUT.queue, &name)? {
            Some(current) if current == waiter => {
                self.write_grant_record(id, grant_bytes, monitored)?;
                fs::remove_file(self.root.join(&LAYOUT.queue).join(name))
            }
            None if self.read_grant(id)?.is_some_and(|current| current == grant) => Ok(()),
            _ => Err(io::ErrorKind::WouldBlock.into()),
        }
    }

    /// 🔄 Publishes an updated reservation if its admitted owner and observed base still match.
    pub fn revise_grant(&mut self, expected: &[u8], replacement: &[u8]) -> io::Result<bool> {
        let before = parse_record(expected)?;
        let after = parse_record(replacement)?;
        let id = grant_id(&before)?;
        grant_id(&after)?;
        if !same_grant(&before, &after) || before["revision"].as_u64().and_then(|n| n.checked_add(1)) != after["revision"].as_u64() { return Err(invalid()); }
        let name = format!("{id}.json");
        let Some(current) = self.read_grant(id)? else { return Ok(false) };
        if current == after { return Ok(true); }
        if current != before { return Ok(false); }
        self.replace(&self.root.join(&LAYOUT.grants), &name, replacement)?;
        Ok(true)
    }

    /// 🏁 Retires the exact admission while preserving a successor with the same request ID.
    pub fn retire(&mut self, bytes: &[u8]) -> io::Result<bool> {
        let expected = parse_record(bytes)?;
        let Ok(id) = grant_id(&expected) else { return Ok(false) };
        let name = format!("{id}.json");
        let Some(current) = self.read_grant(id)? else { return Ok(false) };
        if current["revision"].as_u64().is_none() || !same_grant(&current, &expected) { return Ok(false); }
        let directory = self.root.join(&LAYOUT.grants);
        if std::env::var_os("SEMIO_DEBUG_INVALID").is_some() { eprintln!("RETIRE pid={} id={id} {}", std::process::id(), std::backtrace::Backtrace::force_capture()); }
        fs::remove_file(directory.join(name))?;
        remove_if_present(&directory.join(format!("{id}{}", LAYOUT.format_suffix)))?;
        remove_if_present(&directory.join(sidecar(id, "needSuffix")))?;
        remove_if_present(&directory.join(sidecar(id, "phasesSuffix")))?;
        Ok(true)
    }
}
