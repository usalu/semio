//! 🧾 Verifies locked Cargo metadata against held checkout paths and workspace membership.

use semio_framework_checkout_snapshot_lease::ClosedCheckout;
use serde::Deserialize;
use std::{collections::BTreeSet, fs, io, path::{Component, Path, PathBuf}};

#[derive(Deserialize)]
pub(in super::super::super) struct Metadata {
    workspace_root: PathBuf,
    workspace_members: BTreeSet<String>,
    packages: Vec<Package>,
    resolve: Resolve,
}

#[derive(Deserialize)]
struct Resolve { nodes: Vec<Node> }

#[derive(Deserialize)]
struct Node { id: String }

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    source: Option<String>,
    manifest_path: PathBuf,
    targets: Vec<CargoTarget>,
}

#[derive(Deserialize)]
pub(in super::super::super) struct CargoTarget {
    pub(in super::super::super) name: String,
    pub(in super::super::super) kind: Vec<String>,
    pub(in super::super::super) test: bool,
    src_path: PathBuf,
}

impl Metadata {
    /// 📍 Checks the reported workspace against the canonical workspace supplied by the source owner.
    pub(in super::super::super) fn matches_workspace(&self, canonical: &Path) -> io::Result<bool> {
        Ok(fs::canonicalize(&self.workspace_root)? == canonical
            && (self.workspace_root.as_path() == canonical || cfg!(windows) && super::super::canonical(&self.workspace_root) == self.workspace_root))
    }

    /// 🎯 Checks held local inputs and passes only unique resolved workspace members to the caller's target predicate.
    pub(in super::super::super) fn admit_members(
        &self,
        names: &[&str],
        physical: impl Fn(&Path) -> bool,
        accepts: impl Fn(&[CargoTarget]) -> bool,
        cancelled: &dyn Fn() -> bool,
        refuse: fn() -> io::Error,
    ) -> io::Result<()> {
        let resolved: BTreeSet<_> = self.resolve.nodes.iter().map(|node| node.id.as_str()).collect();
        let package_ids: BTreeSet<_> = self.packages.iter().map(|package| package.id.as_str()).collect();
        if resolved.is_empty() || package_ids.len() != self.packages.len() || !resolved.is_subset(&package_ids) {
            return Err(refuse());
        }
        let local = || self.packages.iter().filter(|package| package.source.is_none());
        for package in local() {
            if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
            if !physical(&package.manifest_path) || package.targets.iter().any(|target| !physical(&target.src_path)) {
                return Err(refuse());
            }
        }
        for name in names {
            if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
            let mut selected = local().filter(|package| {
                package.name == *name && self.workspace_members.contains(&package.id) && resolved.contains(package.id.as_str())
            });
            let package = selected.next().filter(|_| selected.next().is_none()).ok_or_else(refuse)?;
            if !accepts(&package.targets) { return Err(refuse()); }
        }
        Ok(())
    }
}

/// 🔒 Checks that a Cargo metadata path resolves directly to a file in the held checkout.
pub(in super::super::super) fn held_file(proof: &ClosedCheckout<'_>, root: &Path, path: &Path) -> bool {
    let lexical_root = super::super::canonical(root);
    let Ok(tail) = path.strip_prefix(root).or_else(|_| path.strip_prefix(&lexical_root)) else { return false; };
    let mut relative = PathBuf::new();
    for component in tail.components() {
        match component {
            Component::Normal(word) => relative.push(word),
            Component::CurDir => {}
            Component::ParentDir if relative.pop() => {}
            _ => return false,
        }
    }
    let expected = root.join(relative);
    fs::canonicalize(path).is_ok_and(|at| {
        at == expected && at.strip_prefix(root).ok().and_then(Path::to_str)
            .is_some_and(|path| proof.file_digest(&path.replace('\\', "/")).is_some())
    })
}
