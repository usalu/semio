//! 🗺️ Surface roots: the existing viewer and editor directories of a plugin, found through the artifact, standard and subset axes
//! without following links.
//! @see 🗺️surface/🟦️.ts

use crate::source_access::{source_directory, Directory};
use crate::taxonomy::Taxonomy;
use crate::Stop;
use std::path::Path;

fn directories(root: &Path, rel: &str) -> Result<Vec<String>, Stop> {
    match source_directory(root, rel) {
        Directory::Present(entries) => Ok(entries.into_iter().filter(|entry| entry.is_directory && !entry.is_symlink).map(|entry| entry.name).collect()),
        Directory::Missing => Ok(Vec::new()),
        other => Err(Stop::Failed(format!("Surface source directory {rel} is {}.", other.state()))),
    }
}

/// 🪆️ Every existing `<owner>/🗿️artifacts/*/🏅️standards/*/🪆️subsets/*` directory.
pub fn subset_roots(root: &Path, owner_root: &str, taxonomy: &Taxonomy) -> Result<Vec<String>, Stop> {
    let mut roots = Vec::new();
    let artifacts = format!("{owner_root}/{}", taxonomy.text("artifactsDirName"));
    for artifact in directories(root, &artifacts)? {
        let standards = format!("{artifacts}/{artifact}/{}", taxonomy.text("standardsDirName"));
        for standard in directories(root, &standards)? {
            let subsets = format!("{standards}/{standard}/{}", taxonomy.text("subsetsDirName"));
            roots.extend(directories(root, &subsets)?.into_iter().map(|subset| format!("{subsets}/{subset}")));
        }
    }
    Ok(roots)
}

/// 🧭️ Every existing `<owner>/🗿️artifacts/*/🏅️standards/*/🪆️subsets/*/{👁️viewer,✏️editor}` directory.
pub fn surface_roots(root: &Path, owner_root: &str, taxonomy: &Taxonomy) -> Result<Vec<String>, Stop> {
    let mut roots = Vec::new();
    for subset in subset_roots(root, owner_root, taxonomy)? {
        roots.extend(subset_surface_roots(root, &subset, taxonomy)?);
    }
    Ok(roots)
}

/// 🪟️ Existing editor and viewer directories for one subset.
pub fn subset_surface_roots(root: &Path, subset: &str, taxonomy: &Taxonomy) -> Result<Vec<String>, Stop> {
    let mut roots = Vec::new();
    for role in taxonomy.list("surfaceRoles") {
        let surface = format!("{subset}/{}", taxonomy.table_text("surfaceDirNames", role).unwrap_or_default());
        match source_directory(root, &surface) {
            Directory::Present(_) => roots.push(surface),
            Directory::Missing => {}
            other => return Err(Stop::Failed(format!("Surface source directory {surface} is {}.", other.state()))),
        }
    }
    Ok(roots)
}
