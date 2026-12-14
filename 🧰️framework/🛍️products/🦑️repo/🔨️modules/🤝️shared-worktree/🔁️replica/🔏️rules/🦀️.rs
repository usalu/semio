//! 🔏️ What the replica shares: the root `.gitignore` guarded by the sealed cache directory and by the pack gate (a pack the fleet does not hold stays on its machine), and the pacing rules of a daemon turn. The replica engine asks them while it walks the shared tree.
//! @see ../🧷️packgate/🦀️.rs

use semio_framework_replica_boundary::ignore::{Ignore, IgnoreRules};
use semio_framework_replica_journal::event::{Entry, Operation};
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

    /// 🗑️ The pack files of every authorised stem that the register still holds as puts, whether or not the replica listed them as missing: a replaced pack leaves the fleet with all its files, not only those a walk happened to notice.
    pub fn retired_pack_files(&self) -> Vec<String> {
        self.authorisation.retire.iter().filter(|stem| stem.as_str() != "multi-pack-index").flat_map(|stem| ["pack", "idx", "rev", "mtimes", "bitmap", "keep", "promisor"].iter().map(move |extension| format!("{PACK_DIRECTORY}{stem}.{extension}"))).filter(|path| self.manifest.get(path).is_some_and(|entry| matches!(entry.operation, semio_framework_replica_journal::event::Operation::Put { .. }))).collect()
    }
}

impl IgnoreRules for Rules<'_> {
    fn digest(&self) -> &str { self.ignore.digest() }
    fn ignores(&self, path: &str, directory: bool) -> bool { sealed(path) || self.ignore.ignores(path, directory) }
    fn child(&self, path: &str, directory: bool) -> bool { sealed(path) || self.ignore.child(path, directory) }
    fn local(&self, path: &str) -> bool {
        self.ignore.local(path) || pack_local(path, &|pack| self.manifest.get(pack).is_some_and(|entry| matches!(entry.operation, Operation::Put { .. })), &|| self.fleet_has_packs(), &self.authorisation)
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

/// ⏱️ The inbound slice of a turn that starts with `queued` entries waiting (the TypeScript `inboundSliceV1`, schema `Publish`): `slice` normally, `backlog_slice` while at least `backlog_entries` wait.
pub fn inbound_slice(queued: u64, slice: u64, backlog_entries: u64, backlog_slice: u64) -> u64 { if queued >= backlog_entries { slice.max(backlog_slice) } else { slice } }

/// 🌊️ How long one follow turn keeps draining a backlog in rounds (`Drain.budgetMilliseconds` of the replica schema).
pub const FOLLOW_DRAIN_BUDGET_MILLISECONDS: u64 = 120_000;

/// 🌊️ Whether the follow turn runs another round: only while the last round made progress, events are unread or paths are queued, no local work waits and the drain budget is not spent (the TypeScript `followDrainDueV1`).
pub fn follow_drain_due(elapsed_milliseconds: u64, saturated: bool, more_events: bool, progressed: bool, local_pending: bool) -> bool {
    progressed && !local_pending && elapsed_milliseconds < FOLLOW_DRAIN_BUDGET_MILLISECONDS && (saturated || more_events)
}

/// 🔏️ Builds rules from the parts of a replica, so a caller that holds a mutable borrow of other fields can still ask.
pub fn rules_of<'a>(ignore: &'a Ignore, manifest: &'a HashMap<String, Entry>, worktree: &Path) -> Rules<'a> { Rules { ignore, manifest, authorisation: read_authorisation(worktree), packs: Cell::new(None) } }
