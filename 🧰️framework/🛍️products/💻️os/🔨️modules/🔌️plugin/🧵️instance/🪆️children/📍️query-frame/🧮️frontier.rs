//! 🧮️ Child read frontier validation for retained typed operations.

/// 🛑️ A dependent operation may not commit against a changed uncommitted child frontier.
pub fn child_frontier_stale(reads: bool, committed: bool, captured: Option<u64>, live: u64) -> bool {
    reads && !committed && captured != Some(live)
}

#[cfg(test)]
#[path = "child-frontier.rs"]
mod tests;
