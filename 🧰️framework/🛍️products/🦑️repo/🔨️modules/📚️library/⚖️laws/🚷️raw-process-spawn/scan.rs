//! 🗺️ Ordered repository scan for the independent raw-process law.

use super::{ecma, ensure_open, go, python, rust, words, Allowlist, Cancelled, Registry, Observation, Verdict};
use serde::Serialize;

/// 📋️ Raw source observations in listing order and the number of eligible files read.
#[derive(Default, Serialize)]
pub struct RepositoryScan<'a> {
    pub sites: Vec<Observation<'a>>,
    pub scanned: usize,
}

impl RepositoryScan<'_> {
    /// ⚖️ Applies the independent verdict to the raw source observations.
    pub fn judge<'a>(&'a self, registry: &Registry<'_>, allowlist: &Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Verdict<'a>, Cancelled> {
        ensure_open(cancelled)?;
        let sites = self.sites.iter().map(Observation::site).collect::<Vec<_>>();
        super::judge(&sites, registry, allowlist, cancelled)
    }
}

/// 🔎️ Reads eligible source through the supplied repository file reader and routes by the authored registry.
pub fn repository<'a>(paths: impl IntoIterator<Item = &'a str>, mut read: impl FnMut(&str) -> Option<String>, registry: &'a Registry<'_>, allowlist: &'a Allowlist, cancelled: &dyn Fn() -> bool) -> Result<RepositoryScan<'a>, Cancelled> {
    ensure_open(cancelled)?;
    let mut result = RepositoryScan::default();
    for path in paths {
        ensure_open(cancelled)?;
        let name = path.split('/').next_back().unwrap_or_default();
        if name.starts_with('.') || path.split('/').any(|part| words(&registry.scan["ignoredSegments"]).any(|ignored| part == ignored)) {
            continue;
        }
        let Some((_, ext)) = name.rsplit_once('.') else { continue };
        let language = ["ts", "rust", "go", "python"].into_iter().find(|language|
            words(&registry.scan["extensions"][language]).any(|suffix| suffix.strip_prefix('.') == Some(ext)));
        let Some(language) = language else { continue };
        let text = read(path);
        ensure_open(cancelled)?;
        let Some(text) = text else { continue };
        if text.encode_utf16().take(4_000_001).count() > 4_000_000 {
            continue;
        }
        result.scanned += 1;
        let sites = match language {
            "ts" => ecma::scan(path, &text, registry, allowlist, cancelled)?,
            "rust" => rust::scan(path, &text, registry, allowlist, cancelled)?,
            "go" => go::scan(path, &text, registry, allowlist, cancelled)?,
            _ => python::scan(path, &text, registry, allowlist, cancelled)?,
        };
        result.sites.extend(sites);
    }
    Ok(result)
}
