//! 🔏️ What the replica shares: the root `.gitignore` guarded by the sealed cache directory and by the pack gate (a pack the fleet does not hold stays on its machine), and the walk of the shared tree including the allow-listed part of `.git`.
//! @see ../../🧷️packgate/🦀️.rs

use super::{Operation, Replica};
use semio_framework_replica_boundary::{ignore::{Ignore, IgnoreRules}, scan::scan_shared};
use semio_framework_replica_journal::event::Entry;
use semio_framework_replica_packgate::{pack_local, read_authorisation, retire_allowed, Authorisation, PACK_DIRECTORY};
use std::{cell::Cell, collections::HashMap, path::Path};

/// 🔏️ The ignore rules of one replica at one moment.
pub struct Rules<'a> { ignore: &'a Ignore, manifest: &'a HashMap<String, Entry>, authorisation: Authorisation, packs: Cell<Option<bool>> }

fn sealed(path: &str) -> bool { path == ".cache/f" || path.starts_with(".cache/f/") }

impl Rules<'_> {
    fn fleet_has_packs(&self) -> bool {
        if let Some(known) = self.packs.get() { return known; }
        let has = self.manifest.iter().any(|(path, entry)| matches!(entry.operation, Operation::Put { .. }) && path.starts_with(PACK_DIRECTORY) && path.ends_with(".pack"));
        self.packs.set(Some(has));
        has
    }

    /// 🗑️ Whether the deletion of a path may be published.
    pub fn may_retire(&self, path: &str) -> bool { retire_allowed(path, &self.authorisation) }
}

impl IgnoreRules for Rules<'_> {
    fn digest(&self) -> &str { self.ignore.digest() }
    fn ignores(&self, path: &str, directory: bool) -> bool { sealed(path) || self.ignore.ignores(path, directory) }
    fn child(&self, path: &str, directory: bool) -> bool { sealed(path) || self.ignore.child(path, directory) }
    fn local(&self, path: &str) -> bool {
        self.ignore.local(path) || pack_local(path, &|pack| self.manifest.get(pack).is_some_and(|entry| matches!(entry.operation, Operation::Put { .. })), &|| self.fleet_has_packs(), &self.authorisation)
    }
}

impl Replica {
    /// 🔏️ The rules of this replica for its current manifest and pack authorisation.
    pub fn rules(&self) -> Rules<'_> { rules_of(&self.ignore, &self.manifest, &self.settings.worktree) }

    /// 🚶️ Every path a publish walk has to look at: the shared files and links of the worktree (the allow-listed part of `.git` included) and every path this replica holds.
    pub fn walk_paths(&self, cancelled: &dyn Fn() -> bool) -> Vec<String> {
        let rules = self.rules();
        let mut paths: Vec<String> = scan_shared(&self.settings.worktree, &rules, cancelled, None, None).map(|scan| scan.entries.into_iter().map(|entry| entry.path).collect()).unwrap_or_default();
        paths.extend(self.files.iter().filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).map(|(path, _)| path.clone()));
        paths.sort();
        paths.dedup();
        paths
    }

    /// 🚶️ One time slice of a publish walk: scans for `budget` and returns every path the walk has to look at once the tree is done (the shared files and links plus every path this replica holds), `None` while it is not.
    pub fn walk_step(&self, walker: &mut semio_framework_replica_boundary::scan::Walker, cancelled: &dyn Fn() -> bool, budget: std::time::Duration) -> Option<Vec<String>> {
        let rules = self.rules();
        let done = walker.step(&self.settings.worktree, &rules, cancelled, budget).unwrap_or(true);
        if !done { return None; }
        let mut paths: Vec<String> = std::mem::take(walker).finish().entries.into_iter().map(|entry| entry.path).collect();
        paths.extend(self.files.iter().filter(|(_, known)| !matches!(known.entry.operation, Operation::Delete)).map(|(path, _)| path.clone()));
        paths.sort();
        paths.dedup();
        Some(paths)
    }
}

/// 🕐️ How many daemon turns a due full walk yields to edits the watcher already reported (the TypeScript `fullDeferralsMaximumV1`).
pub const FULL_DEFERRALS_MAXIMUM: u32 = 3;

/// 🕐️ Decides one daemon turn: a due full walk runs unless reported edits wait and it yielded fewer than `FULL_DEFERRALS_MAXIMUM` turns; returns whether it runs and the new count of yielded turns (the TypeScript `walkYieldV1`).
pub fn walk_yield(due: bool, touched: usize, deferrals: u32) -> (bool, u32) {
    if !due { return (false, deferrals); }
    if touched > 0 && deferrals < FULL_DEFERRALS_MAXIMUM { return (false, deferrals + 1); }
    (true, 0)
}

/// 🌊️ How long one follow turn keeps draining a backlog in rounds (`Drain.budgetMilliseconds` of the replica schema).
pub const FOLLOW_DRAIN_BUDGET_MILLISECONDS: u64 = 45_000;

/// 🌊️ Whether the follow turn runs another round: only while the last round made progress, events are unread or paths are queued, no local work waits and the drain budget is not spent (the TypeScript `followDrainDueV1`).
pub fn follow_drain_due(elapsed_milliseconds: u64, saturated: bool, more_events: bool, progressed: bool, local_pending: bool) -> bool {
    progressed && !local_pending && elapsed_milliseconds < FOLLOW_DRAIN_BUDGET_MILLISECONDS && (saturated || more_events)
}

/// 🔏️ Builds rules from the parts of a replica, so a caller that holds a mutable borrow of other fields can still ask.
pub fn rules_of<'a>(ignore: &'a Ignore, manifest: &'a HashMap<String, Entry>, worktree: &Path) -> Rules<'a> { Rules { ignore, manifest, authorisation: read_authorisation(worktree), packs: Cell::new(None) } }
