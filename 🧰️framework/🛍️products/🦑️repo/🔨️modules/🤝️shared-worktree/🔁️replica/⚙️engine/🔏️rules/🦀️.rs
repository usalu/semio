//! 🔏️ What the replica shares: the rules live in `../../🔏️rules/🦀️.rs` (reexported here as `rules`); the replica asks them and walks the shared tree including the allow-listed part of `.git`.
//! @see ../../🔏️rules/🦀️.rs

use super::{Operation, Replica};
use semio_framework_replica_boundary::scan::scan_shared;

pub use semio_framework_replica_rules::*;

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
