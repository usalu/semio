//! 📂 Reads a complete, consistent admission roster under its ledger transaction.

use super::*;
use std::collections::{BTreeMap, HashSet};

/// 📑 The current grants and waiting requests in deterministic file order.
pub struct Roster {
    pub grants: Vec<Value>,
    pub waiters: Vec<Value>,
}

fn check_cancelled(cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

impl LedgerTransaction {
    fn visit_rows(&self, group: &str, cancelled: &dyn Fn() -> bool,
                  mut visit: impl FnMut(&str) -> io::Result<()>) -> io::Result<()> {
        self.lock.verify()?;
        let directory = self.root.join(group);
        require_directory(&directory)?;
        for entry in fs::read_dir(directory)? {
            check_cancelled(cancelled)?;
            let name = entry?.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.ends_with(".json") { visit(name)?; }
        }
        check_cancelled(cancelled)
    }

    pub(super) fn visit_grants(
        &self, cancelled: &dyn Fn() -> bool, mut visit: impl FnMut(&str, Value) -> io::Result<()>,
    ) -> io::Result<()> {
        self.visit_rows(&LAYOUT.grants, cancelled, |name| {
            let id = name.strip_suffix(".json").ok_or_else(invalid)?;
            match self.read_grant_isolated(id)? {
                rows::GrantRead::Current(row, _) => visit(id, row),
                rows::GrantRead::Absent => Err(io::ErrorKind::WouldBlock.into()),
                rows::GrantRead::Foreign => match self.foreign_grant(id)? {
                    Some(stand_in) => visit(id, stand_in),
                    None => Ok(()),
                },
            }
        })
    }

    /// 🪤 Counts a row of another format, or of no format marker, as the reservation its living owner holds, as the TypeScript and status readers do; an ownerless or ended row holds nothing.
    fn foreign_grant(&self, id: &str) -> io::Result<Option<Value>> {
        let protocol = &HOST_SCHEMA["definitions"]["Protocol"]["const"];
        let whole = |value: &Value| value.as_u64().filter(|value| *value < 1 << 53);
        if !(8..=32).contains(&id.len()) || !id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')) { return Ok(None); }
        let (row, modified) = match self.read_stamped_row(&LAYOUT.grants, &format!("{id}.json"), LAYOUT.limit) {
            Ok(Some(found)) => found,
            Ok(None) => return Ok(None),
            Err(error) if matches!(error.kind(), io::ErrorKind::InvalidData | io::ErrorKind::InvalidInput) => (Value::Null, fs::metadata(self.root.join(&LAYOUT.grants).join(format!("{id}.json")))?.modified()?),
            Err(error) => return Err(error),
        };
        let Some(pid) = whole(&row["pid"]).filter(|pid| *pid > 0) else { return Ok(None); };
        if semio_framework_process_identity::process_is_absent(pid) { return Ok(None); }
        let current = protocol["grantFormat"].as_u64().expect("grant format");
        let format = self.read_row(&LAYOUT.grants, &format!("{id}{}", LAYOUT.format_suffix)).ok().flatten()
            .and_then(|marker| whole(&marker["format"])).filter(|format| *format > 0);
        let relation = match format { None => "unversioned", Some(format) if format < current => "older", Some(format) if format > current => "newer", Some(_) => "invalid" };
        let declared = whole(&row["reservedMegabytes"]).filter(|megabytes| *megabytes > 0);
        let operation = row["operation"].as_str().filter(|text| record_schema::validates(&Value::from(*text), &HOST_SCHEMA["definitions"]["Grant"]["properties"]["operation"], &HOST_SCHEMA)).unwrap_or("foreign");
        let maximum_jobs = protocol["maximumJobs"].as_u64().expect("maximum jobs");
        let modified_ms = modified.duration_since(std::time::UNIX_EPOCH).map_or(0, |age| age.as_millis() as u64);
        let mut stand_in = serde_json::json!({"id": id, "operation": operation,
            "jobs": whole(&row["jobs"]).filter(|jobs| (1..=maximum_jobs).contains(jobs)).unwrap_or(1),
            "cpu": whole(&row["cpu"]).filter(|cpu| *cpu >= 1).unwrap_or(1),
            "reservedMegabytes": declared.unwrap_or_else(|| protocol["foreignGrantFallbackMegabytes"].as_u64().expect("foreign fallback")),
            "admittedAtMs": whole(&row["admittedAtMs"]).unwrap_or(modified_ms), "observedMegabytes": null,
            "pid": pid, "bootAtMs": whole(&row["bootAtMs"]).unwrap_or_default(),
            "foreign": {"format": format, "relation": relation, "declared": declared.is_some()}});
        if let Some(start) = whole(&row["startMs"]).filter(|start| *start > 0) { stand_in["startMs"] = start.into(); }
        Ok(Some(stand_in))
    }

    /// 📊 Reads both directories with one writer lock and accounts for interrupted admissions. A waiter row that is unreadable, does not validate as a `Waiter` of its own name or carries no request id (a peer on another format) is isolated like a foreign grant: it is skipped, never refused as a whole.
    pub fn roster(&self, cancelled: &dyn Fn() -> bool) -> io::Result<Roster> {
        check_cancelled(cancelled)?;
        let mut grants = BTreeMap::new();
        self.visit_grants(cancelled, |id, grant| {
            grants.insert(id.to_owned(), grant);
            Ok(())
        })?;
        let mut waiters = BTreeMap::new();
        let mut ids = HashSet::new();
        self.visit_rows(&LAYOUT.queue, cancelled, |name| {
            let waiter = match self.read_row(&LAYOUT.queue, name) {
                Ok(row) => row.ok_or(io::ErrorKind::WouldBlock)?,
                Err(error) if matches!(error.kind(), io::ErrorKind::InvalidData | io::ErrorKind::InvalidInput) => return Ok(()),
                Err(error) => return Err(error),
            };
            let Ok(own) = rows::waiter_name(&waiter) else { return Ok(()); };
            if own != name { return Err(invalid()); }
            let request = &waiter["request"];
            let Some(id) = request["id"].as_str() else { return Ok(()); };
            if !ids.insert((id.to_owned(), waiter["upgrade"] == true)) { return Err(invalid()); }
            let owned = grants.get(id).filter(|grant| grant.get("foreign").is_none());
            if waiter["upgrade"] == true {
                if let Some(grant) = owned {
                    if rows::process(grant)? != rows::process(&waiter)? { return Err(invalid()); }
                    waiters.insert(name.to_owned(), waiter);
                }
            } else if let Some(grant) = owned {
                if !rows::matches_waiter(grant, &waiter)? { return Err(invalid()); }
            } else {
                waiters.insert(name.to_owned(), waiter);
            }
            Ok(())
        })?;
        self.lock.verify()?;
        Ok(Roster { grants: grants.into_values().collect(), waiters: waiters.into_values().collect() })
    }
}
