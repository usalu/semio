//! 🧬 Holds content identity for a closed, bounded, file-only retained checkout.

use super::{EntryFacts, HeldCheckoutInputs, HeldCheckoutLedger, Value, checkpoint, invalid, number, reuse, protocol, source_error, text};
use std::collections::{BTreeMap, BTreeSet};
use std::{io, path::Path};

type Children<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn file_paths<'a>(bytes: &'a [u8], maximum: usize, cancelled: &dyn Fn() -> bool) -> io::Result<BTreeSet<&'a str>> {
    let source = std::str::from_utf8(bytes).map_err(|_| invalid())?;
    let mut files = BTreeSet::new();
    for row in source.split_terminator('\n') {
        checkpoint(cancelled)?;
        let mut fields = row.split('\t');
        let (Some("f"), Some(path), Some(digest), Some("x" | "-"), None) =
            (fields.next(), fields.next(), fields.next(), fields.next(), fields.next())
        else { return Err(invalid()); };
        super::generation(digest)?;
        semio_framework_filesystem_workspace::validate_relative(path).map_err(source_error)?;
        if files.len() == maximum || !files.insert(path) { return Err(invalid()); }
    }
    if files.is_empty() { return Err(invalid()); }
    Ok(files)
}

fn expected_children<'a>(
    files: &BTreeSet<&'a str>,
    receipt: &'a str,
    rows: &'a str,
    maximum: usize,
) -> io::Result<Children<'a>> {
    let mut directories = BTreeMap::<_, BTreeSet<_>>::new();
    for path in files.iter().copied() {
        let mut current = path;
        loop {
            let (parent, name) = current.rsplit_once('/').unwrap_or(("", current));
            if files.contains(parent) || parent.is_empty() && (name == receipt || name == rows) {
                return Err(invalid());
            }
            directories.entry(parent).or_default().insert(name);
            if directories.len() > maximum { return Err(invalid()); }
            if parent.is_empty() { break; }
            current = parent;
        }
    }
    directories.get_mut("").ok_or_else(invalid)?.extend([receipt, rows]);
    Ok(directories)
}

/// 🧬 A fully observed retained generation still covered by its physical checkout lease.
pub struct ClosedCheckout<'a> {
    ledger: &'a HeldCheckoutLedger,
    inputs: HeldCheckoutInputs,
    directories: Vec<(String, EntryFacts)>,
}

impl ClosedCheckout<'_> {
    /// 📍 Names the physically held source tree.
    pub fn root(&self) -> &Path { self.ledger.root() }

    /// 🧾 Identifies the verified retained checkout bytes and path roster.
    pub fn digest(&self) -> &str { self.ledger.digest() }

    /// 📌 Projects the verified digest of a physical file in the closed checkout.
    pub fn file_digest(&self, path: &str) -> Option<&str> { self.inputs.file_digest(path) }

    /// ♻️ Renews the lease and checks every observed source file and containing directory.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
        self.ledger.recheck_files(&self.inputs, cancelled)?;
        for (path, seen) in &self.directories {
            if directory_facts(self.ledger, path, cancelled)? != *seen { return Err(invalid()); }
        }
        checkpoint(cancelled)
    }
}

fn directory_facts(ledger: &HeldCheckoutLedger, path: &str, cancelled: &dyn Fn() -> bool) -> io::Result<EntryFacts> {
    let facts = if path.is_empty() {
        ledger.root_anchor.root_entry_facts(cancelled).map_err(source_error)?
    } else {
        ledger.root_anchor.entry_facts(path, cancelled).map_err(source_error)?.ok_or_else(invalid)?
    };
    if !facts.directory { return Err(invalid()); }
    Ok(facts)
}

impl HeldCheckoutLedger {
    /// 🔏 Verifies the complete file-only retained tree before issuing a shareable checkout identity.
    pub fn verify_closed(
        &self,
        cancelled: &dyn Fn() -> bool,
        progress: &mut dyn FnMut(usize, usize),
    ) -> io::Result<ClosedCheckout<'_>> {
        self.recheck(cancelled)?;
        let schema: Value = serde_json::from_str(include_str!("../🧬️schema/extent.json")).map_err(|_| invalid())?;
        let limits = &schema["definitions"]["Policy"]["const"];
        let maximum = number(limits, "maximumMembers") as usize;
        let row_maximum = number(limits, "maximumLineUnits");
        let names_maximum = (maximum as u64).checked_mul(row_maximum).ok_or_else(invalid)?;
        let metadata_maximum = names_maximum.min(number(reuse(), "maximumRowsBytes"));
        let receipt = text(protocol(), "receiptName");
        let rows = text(protocol(), "rowsName");
        let mut bytes = Vec::new();
        let seen = self.root_anchor.observe_file_bytes(rows, metadata_maximum, cancelled, &mut |chunk| bytes.extend_from_slice(chunk))
            .map_err(source_error)?;
        if seen != self.rows { return Err(invalid()); }
        let files = file_paths(&bytes, maximum, cancelled)?;
        let children = expected_children(&files, receipt, rows, maximum)?;
        let mut directories = Vec::with_capacity(children.len());
        progress(0, children.len());
        for (path, expected) in &children {
            let before = directory_facts(self, path, cancelled)?;
            let found = self.root_anchor.physical_names(path, cancelled).map_err(source_error)?;
            if found.iter().map(String::as_str).collect::<BTreeSet<_>>() != *expected
                || directory_facts(self, path, cancelled)? != before {
                return Err(invalid());
            }
            directories.push(((*path).to_owned(), before));
            progress(directories.len(), children.len());
        }
        let paths: Vec<_> = files.into_iter().collect();
        let inputs = self.require_files(&paths, number(limits, "maximumFileBytes"), cancelled)?;
        if inputs.facts.iter().any(|(_, facts, _)| facts.link_count() != 1
            || cfg!(unix) && facts.native_mode() & 0o222 != 0) {
            return Err(invalid());
        }
        let scope = ClosedCheckout { ledger: self, inputs, directories };
        scope.recheck(cancelled)?;
        Ok(scope)
    }
}

#[cfg(test)]
#[path = "🧪️tests/closed.rs"]
mod tests;
