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
            let name = name.to_str().ok_or_else(invalid)?;
            if name.ends_with(".json") { visit(name)?; }
        }
        check_cancelled(cancelled)
    }

    pub(super) fn visit_grants(
        &self, cancelled: &dyn Fn() -> bool, mut visit: impl FnMut(&str, Value) -> io::Result<()>,
    ) -> io::Result<()> {
        self.visit_rows(&LAYOUT.grants, cancelled, |name| {
            let id = name.strip_suffix(".json").ok_or_else(invalid)?;
            visit(id, self.read_grant(id)?.ok_or(io::ErrorKind::WouldBlock)?)
        })
    }

    /// 📊 Reads both directories with one writer lock and accounts for interrupted admissions.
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
            let waiter = self.read_row(&LAYOUT.queue, name)?.ok_or(io::ErrorKind::WouldBlock)?;
            if rows::waiter_name(&waiter)? != name { return Err(invalid()); }
            let request = &waiter["request"];
            let id = request["id"].as_str().ok_or_else(invalid)?;
            if !ids.insert((id.to_owned(), waiter["upgrade"] == true)) { return Err(invalid()); }
            if waiter["upgrade"] == true {
                if let Some(grant) = grants.get(id) {
                    if rows::process(grant)? != rows::process(&waiter)? { return Err(invalid()); }
                    waiters.insert(name.to_owned(), waiter);
                }
            } else if let Some(grant) = grants.get(id) {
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
