//! 🪚️ Prunes the test-spawn ledger against a custodial source consultation.

use super::{Checkout, LEDGER_PATH, Runtime, law::{command, evidence::Evidence, mutation, registry::RegistryRules, scan, summarize}};
use semio_framework_filesystem_workspace::{ErrorKind, Workspace};
use semio_framework_hash::sha256_hex;
use std::{io, sync::{atomic::{AtomicBool, Ordering}, mpsc}, thread, time::Duration};

/// 📎️ Binds the proposed prune to the exact authored predecessor and runtime policy.
pub struct Pruning<'a> {
    pub(super) ledger: &'a str,
    pub(super) executable: usize,
    pub(super) commands: Vec<String>,
}

/// 📊️ Reports the change already committed to the test ledger.
pub struct Pruned {
    pub prior_rows: usize,
    pub current_rows: usize,
}

fn refusal(error: mutation::Error) -> io::Error {
    match error {
        mutation::Error::Workspace(error) if error.kind == ErrorKind::Cancelled => io::ErrorKind::Interrupted.into(),
        mutation::Error::Workspace(error) => io::Error::other(error),
        mutation::Error::DigestMismatch { observed } => io::Error::other(format!("test-spawn ledger changed during consultation (SHA-256 {observed})")),
        mutation::Error::InvalidLedger | mutation::Error::InvalidSummary => io::ErrorKind::InvalidData.into(),
    }
}

impl Pruning<'_> {
    /// 💾️ Scans the authorized checkout and compares its retained ledger before publication.
    pub fn commit(&self, direct: &[u8], accept_new: bool, checkout: &Checkout<'_>,
        cancelled: &(dyn Fn() -> bool + Sync), progress: &dyn Fn(),
    ) -> io::Result<Pruned> {
        let paths = command::paths(direct);
        let commands: Vec<_> = self.commands.iter().map(String::as_str).collect();
        let authority = RegistryRules::from_document(semio_framework_tool_registry::authored());
        let runtime = Runtime { executable: commands[self.executable], commands: &commands };
        let observed = scan::repository(paths.iter().map(String::as_str), |path| checkout.source(path), &authority, runtime, cancelled)
            .map_err(|_| io::ErrorKind::Interrupted)?;
        if !checkout.complete() {
            return Err(io::Error::other("checkout source custody could not be established"));
        }
        let sites = observed.sites.iter().map(|spawn| spawn.site()).collect::<Vec<_>>();
        let summary = summarize(&sites, &authority, cancelled).map_err(|_| io::ErrorKind::Interrupted)?;
        let workspace = Workspace::new(checkout.root()).map_err(io::Error::other)?;
        let expected = sha256_hex(self.ledger.as_bytes());
        let cancel = AtomicBool::new(cancelled());
        let result = thread::scope(|scope| {
            let (finished, watch) = mpsc::channel::<()>();
            let signal = &cancel;
            thread::Builder::new().name("repo-prune-interrupt".into()).spawn_scoped(scope, move || {
                while !cancelled() {
                    if !matches!(watch.recv_timeout(Duration::from_millis(25)), Err(mpsc::RecvTimeoutError::Timeout)) {
                        return;
                    }
                }
                signal.store(true, Ordering::Release);
            })?;
            let update = mutation::Update { path: LEDGER_PATH, expected_sha256: &expected, summary: &summary, accept_new };
            let committed = mutation::commit(&workspace, update, &cancel, &mut |_| {
                if cancelled() { cancel.store(true, Ordering::Release); }
                progress();
            });
            drop(finished);
            committed.map_err(refusal)
        })?;
        Ok(Pruned { prior_rows: result.before_rows, current_rows: result.after_rows })
    }
}
