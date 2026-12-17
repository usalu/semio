//! 🗺️ Registered-tool observations across the authored repository source languages.

use super::{ecma, ensure_open, go, manifest, python, registry::RegistryRules, rust, shell, Cancelled, Finding, LedgerEntry, Report, Runtime, Spawn};

pub(super) const SELF: &[&str] = &[
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn/**",
    "🧰️framework/🔨️modules/🏃️process/🧰️tools/**",
    "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/**",
];

/// 📋️ Registered observations in repository listing and authored callee order.
#[derive(Debug, Default, serde::Serialize)]
pub struct RepositoryScan<'a> {
    pub sites: Vec<Spawn<'a>>,
    pub calls: Vec<ecma::InterfaceCall<'a>>,
    pub scanned: usize,
}

impl<'a> RepositoryScan<'a> {
    /// ⚖️ Applies the read-only ledger and caller policy to the source observations.
    pub fn consult<'report>(&'report self, ledger: &[LedgerEntry<'_>], registry_problems: Vec<Finding<'report>>, registry: &RegistryRules<'_>, cancelled: &dyn Fn() -> bool) -> Result<Report<'report>, Cancelled> {
        ensure_open(cancelled)?;
        let sites = self.sites.iter().map(Spawn::site).collect::<Vec<_>>();
        let calls = self.calls.iter().map(ecma::InterfaceCall::call).collect::<Vec<_>>();
        super::consult(self.scanned, &sites, &calls, ledger, registry_problems, registry, cancelled)
    }
}

/// 🔎️ Observes only eligible, readable repository paths through a supplied source reader.
pub fn repository<'a>(paths: impl IntoIterator<Item = &'a str>, mut read: impl FnMut(&str) -> Option<String>, registry: &RegistryRules<'a>, runtime: Runtime<'_>, cancelled: &dyn Fn() -> bool) -> Result<RepositoryScan<'a>, Cancelled> {
    ensure_open(cancelled)?;
    let mut result = RepositoryScan::default();
    for path in paths {
        ensure_open(cancelled)?;
        if registry.ignored(path) {
            continue;
        }
        let language = ["ts", "rust", "go", "python", "shell"].into_iter().find(|language| registry.scan_path(path, language));
        let language = language.or_else(|| registry.declared_path(path).then_some("declared"));
        let Some(language) = language else { continue };
        let text = read(path);
        ensure_open(cancelled)?;
        let Some(text) = text else { continue };
        if text.encode_utf16().take(4_000_001).count() > 4_000_000 {
            continue;
        }
        result.scanned += 1;
        let sites = match language {
            "ts" => {
                let found = ecma::scan(path, &text, registry, runtime, cancelled)?;
                result.calls.extend(found.calls);
                found.sites
            }
            "rust" => rust::scan(path, &text, registry, runtime, cancelled)?,
            "go" => go::scan(path, &text, registry, runtime, cancelled)?,
            "python" => python::scan(path, &text, registry, runtime, cancelled)?,
            "shell" => shell::scan(path, &text, registry, runtime, cancelled)?,
            _ => manifest::scan(path, &text, registry, runtime, cancelled)?,
        };
        result.sites.extend(sites);
    }
    Ok(result)
}
