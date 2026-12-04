//! 📊️ Bounded physical observations of declared typecheck generator inputs and outputs.

use serde_json::Value;
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

/// 📜️ The shared channel types and bounds for generated filesystem observations.
pub const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("generated source observations"));

#[path = "🕸️wasm/🦀️.rs"]
pub mod wasm;

fn policy() -> &'static Value { &CONTRACT["definitions"]["Policy"]["const"] }

/// 🛤️ One selected generator's workspace-relative input and output roster.
pub struct Candidate<'a> {
    pub target: &'a str,
    pub roots: Vec<&'a str>,
    pub patterns: Vec<&'a str>,
    pub sources: Vec<&'a str>,
    pub asked: f64,
}

/// 🕰️ The observed newest source for an owner with older outputs.
pub struct Stale<'a> { pub target: &'a str, pub newest_input: f64 }

/// 🧾️ A physical output count and newest modification time.
#[derive(Debug, Default, PartialEq)]
pub struct Stamp { pub count: usize, pub newest: f64 }

fn linked(facts: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        facts.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    facts.file_type().is_symlink()
}

fn parts(path: &str) -> io::Result<Vec<&str>> {
    let path_units = policy()["maximumPathUnits"].as_u64().unwrap() as usize;
    if path.encode_utf16().count() > path_units || path.contains(['\\', ':', '\0'])
        || path.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Err(io::Error::other("Portable generated input path required"));
    }
    Ok(path.split('/').collect())
}

fn modified(facts: &Metadata) -> io::Result<f64> {
    let elapsed = facts.modified()?.duration_since(UNIX_EPOCH);
    let milliseconds = |duration: std::time::Duration| duration.as_secs() as f64 * 1000. + f64::from(duration.subsec_nanos()) / 1e6;
    Ok(elapsed.map_or_else(|error| -milliseconds(error.duration()), milliseconds))
}

fn segment(pattern: &str, name: &str) -> bool {
    let Some((head, tail)) = pattern.split_once('*') else { return name == pattern };
    let Some(name) = name.strip_prefix(head) else { return false };
    let (middle, end) = tail.rsplit_once('*').unwrap_or(("", tail));
    let Some(mut name) = name.strip_suffix(end) else { return false };
    for part in middle.split('*') {
        let Some(at) = name.find(part) else { return false };
        name = &name[at + part.len()..];
    }
    true
}

struct Scan<'a> {
    root: PathBuf,
    remaining: u64,
    cancelled: &'a dyn Fn() -> bool,
}

impl<'a> Scan<'a> {
    fn new(root: &Path, cancelled: &'a dyn Fn() -> bool) -> io::Result<Self> {
        let facts = fs::symlink_metadata(root)?;
        if !facts.is_dir() || linked(&facts) { return Err(io::Error::other("Physical generated input root required")); }
        Ok(Self { root: root.canonicalize()?, remaining: policy()["maximumEntries"].as_u64().unwrap(), cancelled })
    }

    fn checkpoint(&mut self) -> io::Result<()> {
        if (self.cancelled)() { return Err(io::ErrorKind::Interrupted.into()); }
        self.remaining = self.remaining.checked_sub(1).ok_or_else(|| io::Error::other("Generated input observation exceeds entry limit"))?;
        Ok(())
    }

    fn bounded(&self, path: &Path) -> bool {
        path.strip_prefix(&self.root).ok().and_then(Path::to_str)
            .is_some_and(|value| value.encode_utf16().count() <= policy()["maximumPathUnits"].as_u64().unwrap() as usize)
    }

    fn visit(&mut self, path: &Path) -> io::Result<()> {
        self.checkpoint()?;
        if !self.bounded(path) { return Err(io::Error::other("Generated input exceeds path limit")); }
        Ok(())
    }

    fn stat(&mut self, path: &Path) -> io::Result<Option<Metadata>> {
        self.visit(path)?;
        match fs::symlink_metadata(path) {
            Ok(facts) if !linked(&facts) => Ok(Some(facts)),
            Ok(_) => Ok(None),
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn explicit(&mut self, name: &str) -> io::Result<Option<(PathBuf, Metadata)>> {
        let mut path = self.root.clone();
        let mut facts = fs::symlink_metadata(&path)?;
        for part in parts(name)? {
            if !facts.is_dir() { return Ok(None); }
            path.push(part);
            let Some(current) = self.stat(&path)? else { return Ok(None) };
            facts = current;
        }
        Ok(Some((path, facts)))
    }

    fn output(&mut self, path: &Path, facts: Metadata, stamp: &mut Stamp, oldest: &mut f64) -> io::Result<()> {
        if facts.is_dir() {
            for entry in fs::read_dir(path)? {
                let path = entry?.path();
                if let Some(facts) = self.stat(&path)? { self.output(&path, facts, stamp, oldest)?; }
            }
        } else if facts.is_file() {
            let time = modified(&facts)?;
            stamp.count += 1;
            stamp.newest = stamp.newest.max(time);
            *oldest = oldest.min(time);
        }
        Ok(())
    }

    fn outputs(&mut self, roots: &[&str]) -> io::Result<(Stamp, f64)> {
        let mut stamp = Stamp::default();
        let mut oldest = f64::INFINITY;
        for root in roots {
            if let Some((path, facts)) = self.explicit(root)? { self.output(&path, facts, &mut stamp, &mut oldest)?; }
        }
        Ok((stamp, oldest))
    }

    fn pattern(&mut self, path: &Path, facts: &Metadata, pattern: &[&str], newest: &mut f64) -> io::Result<()> {
        let Some((&head, tail)) = pattern.split_first() else {
            *newest = newest.max(modified(facts)?);
            return Ok(());
        };
        if !facts.is_dir() { return Ok(()); }
        if tail.is_empty() || head.contains('*') { *newest = newest.max(modified(facts)?); }
        if !head.contains('*') {
            let child = path.join(head);
            if let Some(child_facts) = self.stat(&child)? { self.pattern(&child, &child_facts, tail, newest)?; }
            return Ok(());
        }
        if head == "**" { self.pattern(path, facts, tail, newest)?; }
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let child = entry.path();
            self.visit(&child)?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if head == "**" {
                let skipped = policy()["recursiveInputExclusions"].as_array().unwrap().iter().any(|entry| entry == name);
                if skipped || !entry.file_type()?.is_dir() { continue; }
            } else if !segment(head, name) { continue; }
            if let Some(child_facts) = self.stat(&child)? {
                self.pattern(&child, &child_facts, if head == "**" { pattern } else { tail }, newest)?;
            }
        }
        Ok(())
    }
}

/// 🔎️ Observes timestamp changes without reading generated file bodies.
pub fn output_stamp(root: &Path, roots: &[&str], cancelled: &dyn Fn() -> bool) -> io::Result<Stamp> {
    Scan::new(root, cancelled)?.outputs(roots).map(|(stamp, _)| stamp)
}

/// ⏳️ Finds stale generated outputs using authorized patterns and exact Cargo source paths.
pub fn stale<'a>(root: &Path, candidates: &[Candidate<'a>], cancelled: &dyn Fn() -> bool) -> io::Result<Vec<Stale<'a>>> {
    if candidates.is_empty() { return Ok(Vec::new()); }
    let mut scan = Scan::new(root, cancelled)?;
    let base = scan.root.clone();
    let facts = fs::symlink_metadata(&base)?;
    let mut stale = Vec::new();
    for row in candidates {
        let (output, oldest) = scan.outputs(&row.roots)?;
        if output.count == 0 { continue; }
        let mut newest: f64 = 0.;
        for pattern in &row.patterns { scan.pattern(&base, &facts, &parts(pattern)?, &mut newest)?; }
        for source in &row.sources {
            if let Some((_, facts)) = scan.explicit(source)? { newest = newest.max(modified(&facts)?); }
        }
        if newest > oldest && newest > row.asked { stale.push(Stale { target: row.target, newest_input: newest }); }
    }
    stale.sort_by(|left, right| left.target.encode_utf16().cmp(right.target.encode_utf16()));
    Ok(stale)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
