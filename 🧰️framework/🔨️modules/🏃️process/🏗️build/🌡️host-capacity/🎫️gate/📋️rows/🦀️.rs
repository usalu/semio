//! 📋 Conditional waiter publication, admission and grant retirement under one ledger lock.
use super::*;
use serde_json::Value;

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
        let workspace = semio_framework_filesystem_workspace::Workspace::new(&directory).map_err(io::Error::other)?;
        let mut bytes = Vec::new();
        let facts = workspace.observe_owned_file_bytes(name, maximum as u64, None, &|| false, &mut |chunk| bytes.extend_from_slice(chunk))
            .map_err(|error| {
                use semio_framework_filesystem_workspace::ErrorKind;
                if matches!(error.kind, ErrorKind::Busy | ErrorKind::Conflict) {
                    io::Error::new(io::ErrorKind::WouldBlock, error)
                } else { io::Error::other(error) }
            })?;
        self.lock.verify()?;
        facts.map(|facts| Ok((parse_record(&bytes)?, facts.modified.ok_or_else(invalid)?))).transpose()
    }

    pub(super) fn read_grant(&self, id: &str) -> io::Result<Option<Value>> {
        self.read_grant_stamped(id).map(|row| row.map(|(value, _)| value))
    }

    pub(super) fn read_grant_stamped(&self, id: &str) -> io::Result<Option<(Value, std::time::SystemTime)>> {
        valid_id(&Value::from(id))?;
        let grant = self.read_stamped_row(&LAYOUT.grants, &format!("{id}.json"), LAYOUT.limit)?;
        let marker = self.read_row(&LAYOUT.grants, &format!("{id}{}", LAYOUT.format_suffix))?;
        if let Some(marker) = marker {
            let protocol = &HOST_SCHEMA["definitions"]["Protocol"]["const"];
            if marker["format"] != protocol["grantFormat"] || !record_schema::validates(&marker, &HOST_SCHEMA["definitions"]["GrantFormat"], &HOST_SCHEMA) {
                return Err(invalid());
            }
        } else if let Some((row, modified)) = &grant {
            let current = self.read_stamped_row(&LAYOUT.grants, &format!("{id}.json"), LAYOUT.limit)?;
            return Err(if current.as_ref().is_some_and(|(value, stamp)| value == row && stamp == modified) {
                invalid()
            } else { io::ErrorKind::WouldBlock.into() });
        }
        if let Some((row, _)) = &grant {
            if roster_grant_id(row)? != id { return Err(invalid()); }
        }
        Ok(grant)
    }

    /// 🎫 Checks whether the record supports native, revision-fenced borrowing.
    pub fn versioned_grant(&self, id: &str) -> io::Result<bool> {
        Ok(self.read_grant(id)?.is_some_and(|grant| grant["revision"].as_u64().is_some()))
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
        let workspace = semio_framework_filesystem_workspace::Workspace::new(&directory).map_err(io::Error::other)?;
        let mut bytes = Vec::new();
        let facts = workspace.observe_owned_file_bytes(name, maximum as u64, None, &|| false, &mut |chunk| bytes.extend_from_slice(chunk))
            .map_err(io::Error::other)?;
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
            let result = if path.symlink_metadata()?.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
            if result.is_ok() { removed += 1; }
        }
        Ok(removed)
    }

    /// ⏳ Registers one immutable arrival without replacing a different waiter.
    pub fn enqueue(&mut self, bytes: &[u8]) -> io::Result<()> {
        let waiter = parse_record(bytes)?;
        let name = waiter_name(&waiter)?;
        if let Some(current) = self.read_row(&LAYOUT.queue, &name)? {
            return if current == waiter { Ok(()) } else { Err(io::ErrorKind::AlreadyExists.into()) };
        }
        let id = valid_id(&waiter["request"]["id"])?;
        if self.read_grant(id)?.is_some() { return Err(io::ErrorKind::AlreadyExists.into()); }
        let same_request = format!("{id}.json");
        for entry in fs::read_dir(self.root.join(&LAYOUT.queue))? {
            let filename = entry?.file_name();
            if filename.to_str().ok_or_else(invalid)?.split_once('-').is_some_and(|(_, suffix)| suffix == same_request) {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
        }
        self.replace(&self.root.join(&LAYOUT.queue), &name, bytes)
    }

    /// 🛑 Withdraws a waiting request only while its recorded process identity matches.
    pub fn withdraw(&mut self, bytes: &[u8]) -> io::Result<bool> {
        let waiter = parse_record(bytes)?;
        let name = waiter_name(&waiter)?;
        let Some(current) = self.read_row(&LAYOUT.queue, &name)? else { return Ok(false) };
        if waiter_name(&current)? != name || current != waiter { return Ok(false); }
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
            _ => Err(invalid()),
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
        let id = grant_id(&expected)?;
        let name = format!("{id}.json");
        let Some(current) = self.read_grant(id)? else { return Ok(false) };
        if current["revision"].as_u64().is_none() || !same_grant(&current, &expected) { return Ok(false); }
        let directory = self.root.join(&LAYOUT.grants);
        fs::remove_file(directory.join(name))?;
        remove_if_present(&directory.join(format!("{id}{}", LAYOUT.format_suffix)))?;
        remove_if_present(&directory.join(sidecar(id, "needSuffix")))?;
        remove_if_present(&directory.join(sidecar(id, "phasesSuffix")))?;
        Ok(true)
    }
}
