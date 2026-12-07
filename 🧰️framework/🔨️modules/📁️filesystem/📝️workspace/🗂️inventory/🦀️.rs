//! 📚️ Bounded physical path inventory for an explicitly named subtree.

use super::{error, tick, Error, ErrorKind, Progress, Stage, Workspace, MAXIMUM_DIRECTORY_ENTRIES};

/// 🌿️ A physical descendant observed within the requested inventory scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopedInventoryEntry {
    pub path: String,
    pub directory: bool,
}

/// 🪪️ A scoped resolver retains the original workspace and directory through an observation.
pub struct ScopedInventory {
    workspace: Workspace,
    anchor: Workspace,
    scope: String,
}

impl Workspace {
    /// 🧷️ Opens an explicitly named physical subtree with exact component spelling.
    pub fn open_inventory_scope(
        &self,
        scope: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<ScopedInventory, Error> {
        super::validate_relative(scope)?;
        let anchor = resolve_scope(self, scope, cancelled)?;
        Ok(ScopedInventory {
            workspace: self.clone(),
            anchor,
            scope: scope.into(),
        })
    }
}

impl ScopedInventory {
    /// 📂️ Observes one bounded subtree and refuses to publish a partial result.
    pub fn read_paths(
        &self,
        limit: usize,
        cancelled: &dyn Fn() -> bool,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Vec<ScopedInventoryEntry>, Error> {
        let limit = limit.min(MAXIMUM_DIRECTORY_ENTRIES);
        self.verify_named_scope(cancelled)?;
        let mut rows = Vec::new();
        tick(progress, Stage::Listing, 0, None);
        visit(&self.anchor, &self.scope, limit, cancelled, progress, &mut rows)?;
        self.verify_named_scope(cancelled)?;
        rows.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        tick(progress, Stage::Complete, rows.len() as u64, Some(rows.len() as u64));
        Ok(rows)
    }

    /// 🛡️ Confirms the public workspace and scope names still reach the held directories after a fence.
    pub fn verify_named_scope(&self, cancelled: &dyn Fn() -> bool) -> Result<(), Error> {
        if cancelled() {
            return Err(error(ErrorKind::Cancelled, &self.scope, "Inventory observation cancelled"));
        }
        let conflict = || error(ErrorKind::Conflict, &self.scope, "Inventory workspace or scope changed");
        let visible = Workspace::new(&self.workspace.root).map_err(|_| conflict())?;
        if visible.root != self.workspace.root || visible.root_identity()? != self.workspace.root_identity()? {
            return Err(conflict());
        }
        let named = resolve_scope(&visible, &self.scope, cancelled).map_err(|failure| {
            if failure.kind == ErrorKind::Cancelled { failure } else { conflict() }
        })?;
        if named.root_identity()? != self.anchor.root_identity()? {
            return Err(conflict());
        }
        Ok(())
    }
}

fn resolve_scope(workspace: &Workspace, scope: &str, cancelled: &dyn Fn() -> bool) -> Result<Workspace, Error> {
    let mut at = workspace.clone();
    for component in scope.split('/') {
        if !at.physical_names("", cancelled)?.iter().any(|name| name == component) {
            return Err(error(ErrorKind::Boundary, scope, "Exactly spelled physical inventory scope required"));
        }
        at = at.anchored_directory(component, cancelled)?;
    }
    Ok(at)
}

fn visit(
    directory: &Workspace,
    path: &str,
    limit: usize,
    cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(Progress),
    rows: &mut Vec<ScopedInventoryEntry>,
) -> Result<(), Error> {
    let before = directory.root_entry_facts(cancelled)?;
    let names = directory.physical_names("", cancelled)?;
    for name in names {
        if rows.len() == limit {
            return Err(error(ErrorKind::TooManyEntries, path, "Scoped inventory exceeds its bound"));
        }
        let child_path = format!("{path}/{name}");
        let stale = || error(ErrorKind::Conflict, &child_path, "Inventory member changed during observation");
        let facts = directory.entry_facts(&name, cancelled)?.ok_or_else(stale)?;
        if facts.physical_identity().0 != before.physical_identity().0 {
            return Err(error(ErrorKind::Boundary, &child_path, "Same-device inventory member required"));
        }
        rows.push(ScopedInventoryEntry { path: child_path.clone(), directory: facts.directory });
        tick(progress, Stage::Listing, rows.len() as u64, None);
        if facts.directory {
            let child = directory.anchored_directory(&name, cancelled)?;
            if child.root_identity()? != facts.physical_identity() {
                return Err(stale());
            }
            visit(&child, &child_path, limit, cancelled, progress, rows)?;
        }
    }
    if directory.root_entry_facts(cancelled)? != before {
        return Err(error(ErrorKind::Conflict, path, "Inventory directory changed during observation"));
    }
    Ok(())
}
