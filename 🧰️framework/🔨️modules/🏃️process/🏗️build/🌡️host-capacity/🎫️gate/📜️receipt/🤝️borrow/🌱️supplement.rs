//! 🌱 Issues an exact compiler supplement through the same retained ledger as its parent.

use super::*;
use semio_framework_capacity_run_child::SupplementalAuthority;
use semio_framework_process_identity::{observe, process_tree_relation, ProcessTreeRelation};
use std::sync::Arc;

#[path = "🔌️worker.rs"]
mod worker;

fn supplement_matches(row: &Value, id: &str, pid: u32, megabytes: u64, label: &str) -> bool {
    row["id"] == id && row["pid"] == pid && row["operation"] == "cargo-growth"
        && row["label"] == label && row["reservedMegabytes"] == megabytes
        && row["priority"] == "batch" && row["jobs"] == 1 && row["cpu"] == 1
        && row["quiet"] != true && row.get("lentSinceMs").is_none() && row.get("holder").is_none()
        && row.get("handover").is_none()
}

fn retry<T>(wait: Duration, mut check: impl FnMut() -> io::Result<Option<T>>) -> io::Result<T> {
    let end = Instant::now() + wait;
    loop {
        if let Some(result) = check()? { return Ok(result); }
        let remaining = end.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    }
}

impl BorrowedAdmission {
    pub(super) fn supplemental_authority(&self, stale: Duration, revision: u64, poll: Duration) -> Option<SupplementalAuthority> {
        if self.admitted["retainReservation"] != true || !borrowable_parent(&self.admitted) { return None; }
        let issued_plan = resolve_plan(&self.admitted, None).ok()?.to_string();
        let executable = std::env::current_exe().ok()?;
        let owner = observe(u64::from(std::process::id()))?;
        let binding = self.clone();
        let held = self.clone();
        let wait = poll.min(Duration::from_millis(100));
        let spawn = Arc::new(move |id: &str, megabytes: u64| {
            let permit = worker::Launch {
                executable: &executable, worker: &LAYOUT.growth_worker,
                directory: &binding.anchor.root, parent: binding.id(), plan: &issued_plan,
                directory_env: protocol("directoryEnvironment").as_str().expect("capacity directory environment"),
                grant_env: protocol("grantEnvironment").as_str().expect("capacity grant environment"),
                plan_env: protocol("planEnvironment").as_str().expect("capacity plan environment"),
            };
            let mut command = permit.command(id, megabytes)?;
            retry(wait, || binding.check(stale, &observe_ancestor, revision, true))?;
            command.spawn()
        });
        let label = format!("unit-growth:{}", self.id());
        let attest = Arc::new(move |id: &str, pid: u32, megabytes: u64, proposed: &str| {
            if !worker::valid_id(id) || id == held.id() || proposed != label || megabytes == 0 { return false; }
            let Some(process) = observe(u64::from(pid)) else { return false; };
            if process_tree_relation(process, owner) != Some(ProcessTreeRelation::Inside) { return false; }
            let result = retry(wait, || held.check_with(stale, &observe_ancestor, revision, true, |transaction| {
                let Some((row, touched)) = transaction.read_grant_stamped(id)? else { return Ok(false); };
                let preempted = transaction.preemption(id)?.is_some_and(|marker| matches_marker(&marker, &row));
                let actual = HolderSample {
                    pid: process.pid, start_ms: process.start_ms, boot_at_ms: process.boot_at_ms,
                    now_ms: process.now_ms, footprint: FootprintSample::Unmeasured,
                };
                Ok(!preempted && supplement_matches(&row, id, pid, megabytes, &label) && current(&row, touched, actual, stale)?)
            }));
            result.is_ok_and(|(_, matches)| matches)
        });
        Some(SupplementalAuthority { spawn, attest })
    }
}

#[cfg(test)]
#[path = "🧪️tests/supplement.rs"]
mod tests;
