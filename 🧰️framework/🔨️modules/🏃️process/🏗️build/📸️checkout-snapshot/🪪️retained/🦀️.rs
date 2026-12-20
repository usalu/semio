//! 🪪️ Retains one physical checkout ledger under the shared generation lock.

use semio_framework_filesystem_workspace::{EntryFacts, Error, ErrorKind, Workspace};
use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_process_lease_transaction::{Lease, LeaseTransactionError};
use serde::Deserialize;
use serde_json::Value;
use std::{io, path::{Path, PathBuf}, sync::LazyLock, time::{Duration, Instant}};

#[path = "../🏠️short-base/🦀️.rs"]
mod short_base;

pub use short_base::override_name;

mod closed;
pub use closed::ClosedCheckout;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("checkout snapshot protocol"));

fn protocol() -> &'static Value { &SCHEMA["definitions"]["Protocol"]["const"] }
fn reuse() -> &'static Value { &SCHEMA["definitions"]["ReusePolicy"]["const"] }
fn text<'a>(policy: &'a Value, key: &str) -> &'a str { policy[key].as_str().expect("checkout snapshot name") }
fn number(policy: &Value, key: &str) -> u64 { policy[key].as_u64().expect("checkout snapshot limit") }

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Exact retained checkout ledger required")
}

fn source_error(error: Error) -> io::Error {
    if error.kind == ErrorKind::Cancelled { io::ErrorKind::Interrupted.into() } else { io::Error::other(error) }
}

fn checkpoint(cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn identity(workspace: &Workspace) -> io::Result<(u64, u64)> {
    workspace.root_identity().map_err(source_error)
}

fn generation(digest: &str) -> io::Result<&str> {
    if digest.len() != 64 || !digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(invalid());
    }
    digest.get(..number(protocol(), "idCharacters") as usize).ok_or_else(invalid)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u64,
    origin: PathBuf,
    digest: String,
    files: u64,
    links: u64,
    #[serde(rename = "bytes")]
    _bytes: u64,
    #[serde(rename = "selection")]
    _selection: Option<Value>,
}

fn receipt_matches(receipt: &Receipt, origin: &Path, digest: &str) -> bool {
    receipt.version == number(protocol(), "version")
        && receipt.origin == origin
        && receipt.digest == digest
        && receipt.files.checked_add(receipt.links).is_some_and(|total| total <= number(protocol(), "maximumFiles"))
}

fn acquire_shared(directory: &Path, id: &str, cancelled: &dyn Fn() -> bool) -> io::Result<Lease> {
    let deadline = Instant::now() + Duration::from_millis(number(reuse(), "lockWaitMilliseconds"));
    let resource = format!("checkout-snapshot:{id}");
    loop {
        checkpoint(cancelled)?;
        match Lease::try_acquire(directory, &resource, false, cancelled) {
            Ok(held) => return Ok(held),
            Err(LeaseTransactionError::Busy) => {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
                std::thread::sleep(left.min(Duration::from_millis(25)));
            }
            Err(LeaseTransactionError::Cancelled) => return Err(io::ErrorKind::Interrupted.into()),
            Err(error) => return Err(io::Error::other(format!("Retained checkout lease: {error:?}"))),
        }
    }
}

/// 🔒️ Holds a verified receipt and its matching row ledger against generation retirement.
pub struct HeldCheckoutLedger {
    lease: Lease,
    base: PathBuf,
    base_anchor: Workspace,
    locks_anchor: Workspace,
    root: PathBuf,
    root_anchor: Workspace,
    digest: String,
    receipt: EntryFacts,
    rows: EntryFacts,
}

/// 📌 Physical identities of the exact files observed in a retained checkout.
pub struct HeldCheckoutInputs { root: PathBuf, digest: String, facts: Vec<(String, EntryFacts, String)> }

impl HeldCheckoutInputs {
    /// 🔎️ Projects the bytes already verified for a named compiler input.
    pub fn file_digest(&self, path: &str) -> Option<&str> {
        self.facts.iter().find(|(name, _, _)| name == path).map(|(_, _, digest)| digest.as_str())
    }
}

fn collect_required_row(line: &[u8], expected: &mut std::collections::BTreeMap<&str, Option<(String, bool)>>) -> io::Result<()> {
    let line = std::str::from_utf8(line).map_err(|_| invalid())?;
    let mut fields = line.split('\t');
    let kind = fields.next();
    let path = fields.next().ok_or_else(invalid)?;
    let Some(value) = expected.get_mut(path) else { return Ok(()); };
    let digest = fields.next().ok_or_else(invalid)?;
    let executable = match fields.next() { Some("x") => true, Some("-") => false, _ => return Err(invalid()) };
    if kind != Some("f") || fields.next().is_some() || value.is_some() { return Err(invalid()); }
    generation(digest)?;
    *value = Some((digest.to_owned(), executable));
    Ok(())
}

impl HeldCheckoutLedger {
    /// 📌️ Holds the expected generation in the caller's verified managed checkout store.
    pub fn acquire(origin: &Path, expected_digest: &str, home: Option<&Path>, configured_volume: Option<&Path>,
        cancelled: &dyn Fn() -> bool, rows_progress: &mut dyn FnMut(u64)) -> io::Result<Self> {
        checkpoint(cancelled)?;
        let base = short_base::checkout_snapshot_base(origin, home, configured_volume).ok_or_else(invalid)?;
        Self::acquire_in(&base, origin, expected_digest, cancelled, rows_progress)
    }

    fn acquire_in(base: &Path, origin: &Path, expected_digest: &str, cancelled: &dyn Fn() -> bool,
        rows_progress: &mut dyn FnMut(u64)) -> io::Result<Self> {
        checkpoint(cancelled)?;
        let id = generation(expected_digest)?;
        if !origin.is_absolute() || !base.is_absolute() || base.file_name().and_then(|name| name.to_str()) != Some(text(protocol(), "directory")) {
            return Err(invalid());
        }
        let base_workspace = Workspace::new(base).map_err(source_error)?;
        let locks = text(reuse(), "lockDirectory");
        let locks_anchor = base_workspace.anchored_directory(locks, cancelled).map_err(source_error)?;
        let lease = acquire_shared(&base.join(locks), id, cancelled)?;
        let workspace = base_workspace.anchored_directory(id, cancelled).map_err(source_error)?;
        let receipt_name = text(protocol(), "receiptName");
        let mut raw = Vec::new();
        let receipt = workspace.observe_file_bytes(receipt_name, number(reuse(), "maximumReceiptBytes"), cancelled,
            &mut |chunk| raw.extend_from_slice(chunk)).map_err(source_error)?;
        let parsed: Receipt = serde_json::from_slice(&raw).map_err(|_| invalid())?;
        if !receipt_matches(&parsed, origin, expected_digest) { return Err(invalid()); }

        let mut hash = Sha256::new();
        let mut bytes = 0;
        let rows = workspace.observe_file_bytes(text(protocol(), "rowsName"), number(reuse(), "maximumRowsBytes"), cancelled,
            &mut |chunk| {
                hash.update(chunk);
                bytes += chunk.len() as u64;
                rows_progress(bytes);
            }).map_err(source_error)?;
        if hex_lower(&hash.finalize()) != expected_digest { return Err(invalid()); }

        let held = Self { lease, base: base.to_owned(), base_anchor: base_workspace, locks_anchor,
            root: base.join(id), root_anchor: workspace, digest: expected_digest.to_owned(), receipt, rows };
        held.recheck(cancelled)?;
        Ok(held)
    }

    /// 📍️ Names the checked generation while its shared lease remains held.
    pub fn root(&self) -> &Path { &self.root }

    /// 🧾️ Returns the digest of the physically observed retained ledger.
    pub fn digest(&self) -> &str { &self.digest }

    /// 🧾 Verifies a bounded selection of exact regular-file rows with their anchored physical bytes.
    pub fn require_files(&self, paths: &[&str], maximum_bytes: u64, cancelled: &dyn Fn() -> bool) -> io::Result<HeldCheckoutInputs> {
        self.recheck(cancelled)?;
        let policy: Value = serde_json::from_str(include_str!("../🧬️schema/extent.json")).map_err(|_| invalid())?;
        let limits = &policy["definitions"]["Policy"]["const"];
        if paths.is_empty() || paths.len() > number(limits, "maximumMembers") as usize || maximum_bytes == 0 || maximum_bytes > number(limits, "maximumFileBytes") {
            return Err(invalid());
        }
        let mut expected = std::collections::BTreeMap::new();
        for path in paths {
            if path.encode_utf16().count() > number(limits, "maximumPathUnits") as usize
                || path.contains(['\\', '\0', '\t', '\r', '\n'])
                || path.split('/').any(|part| matches!(part, "" | "." | ".."))
                || expected.insert(*path, None).is_some() {
                return Err(invalid());
            }
        }
        let mut pending = Vec::new();
        let mut failed = false;
        let mut hash = Sha256::new();
        let maximum_line = number(limits, "maximumLineUnits") as usize * 4;
        let rows = self.root_anchor.observe_file_bytes(text(protocol(), "rowsName"), number(reuse(), "maximumRowsBytes"), cancelled, &mut |chunk| {
            hash.update(chunk);
            if failed { return; }
            for bytes in chunk.split_inclusive(|byte| *byte == b'\n') {
                if pending.len() + bytes.len() > maximum_line { failed = true; break; }
                pending.extend_from_slice(bytes);
                if bytes.last() == Some(&b'\n') {
                    pending.pop();
                    if collect_required_row(&pending, &mut expected).is_err() { failed = true; break; }
                    pending.clear();
                }
            }
        }).map_err(source_error)?;
        if failed || !pending.is_empty() && collect_required_row(&pending, &mut expected).is_err() || rows != self.rows || hex_lower(&hash.finalize()) != self.digest {
            return Err(invalid());
        }

        let root = self.root.canonicalize()?;
        let mut remaining = number(limits, "maximumBytes");
        let mut facts = Vec::with_capacity(expected.len());
        for (path, expected) in expected {
            checkpoint(cancelled)?;
            let (digest, executable) = expected.ok_or_else(invalid)?;
            let absolute = root.join(path);
            if absolute.canonicalize()? != absolute { return Err(invalid()); }
            let mut observed = Sha256::new();
            let stamp = self.root_anchor.observe_file_bytes(path, maximum_bytes.min(remaining), cancelled, &mut |chunk| {
                remaining -= chunk.len() as u64;
                observed.update(chunk);
            }).map_err(source_error)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if (std::fs::symlink_metadata(&absolute)?.permissions().mode() & 0o111 != 0) != executable { return Err(invalid()); }
            }
            #[cfg(not(unix))]
            let _ = executable;
            if hex_lower(&observed.finalize()) != digest { return Err(invalid()); }
            facts.push((path.to_owned(), stamp, digest));
        }
        let inputs = HeldCheckoutInputs { root: self.root.clone(), digest: self.digest.clone(), facts };
        self.recheck_files(&inputs, cancelled)?;
        Ok(inputs)
    }

    /// ♻️ Checks the original ledger and the physical input stamps across an admitted compiler boundary.
    pub fn recheck_files(&self, inputs: &HeldCheckoutInputs, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        self.recheck(cancelled)?;
        if inputs.root != self.root || inputs.digest != self.digest { return Err(invalid()); }
        for (path, stamp, _) in &inputs.facts {
            let current = self.root_anchor.entry_facts(path, cancelled).map_err(source_error)?;
            if current.as_ref() != Some(stamp) { return Err(invalid()); }
        }
        checkpoint(cancelled)
    }

    /// ♻️ Checks that the lease and the originally verified names and stamps are still current.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        checkpoint(cancelled)?;
        self.lease.renew().map_err(|error| io::Error::other(format!("Retained checkout lease: {error:?}")))?;
        let base = Workspace::new(&self.base).map_err(source_error)?;
        let locks = base.anchored_directory(text(reuse(), "lockDirectory"), cancelled).map_err(source_error)?;
        let root = base.anchored_directory(generation(&self.digest)?, cancelled).map_err(source_error)?;
        if identity(&base)? != identity(&self.base_anchor)?
            || identity(&locks)? != identity(&self.locks_anchor)?
            || identity(&root)? != identity(&self.root_anchor)? {
            return Err(invalid());
        }
        let receipt = root.entry_facts(text(protocol(), "receiptName"), cancelled).map_err(source_error)?;
        let rows = root.entry_facts(text(protocol(), "rowsName"), cancelled).map_err(source_error)?;
        if receipt.as_ref() != Some(&self.receipt) || rows.as_ref() != Some(&self.rows) { return Err(invalid()); }
        checkpoint(cancelled)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
