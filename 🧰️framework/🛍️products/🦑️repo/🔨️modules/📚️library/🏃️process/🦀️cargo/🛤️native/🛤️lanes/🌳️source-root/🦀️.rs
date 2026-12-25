//! 🌳️ The source tree of a Cargo launch. Cargo names a unit by its place inside its workspace and records sources outside the package folder by absolute path, so two trees of one layout in one build folder take each other's units as fresh: each tree outside the repository gets its own folder inside the lane.
//! @see ./🧪️tests/🧫️fixtures/roots.tsv
use std::path::{Component, Path, PathBuf};

fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} part => out.push(part) }
    }
    out
}

/// 🌳️ The tree outside `repository` that a launch of `cargo` from `current` compiles: the checkout that holds its manifest, else the manifest folder; `None` for a source inside the repository.
pub fn foreign_source(repository: &Path, current: &Path, cargo: &[String], is_checkout: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let words = cargo.split(|word| word == "--").next().unwrap_or_default();
    let manifest = words.iter().enumerate().filter_map(|(at, word)| if word == "--manifest-path" { words.get(at + 1).map(String::as_str) } else { word.strip_prefix("--manifest-path=") }).last();
    let folder = manifest.map_or_else(|| normal(current), |path| normal(&current.join(path)).parent().map(Path::to_path_buf).unwrap_or_default());
    if folder.starts_with(normal(repository)) { return None; }
    Some(folder.ancestors().find(|at| is_checkout(at)).unwrap_or(&folder).to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_source_tree_of_a_launch_is_the_one_the_shared_vectors_name() {
        for row in include_str!("🧪️tests/🧫️fixtures/roots.tsv").lines() {
            let cells: Vec<&str> = row.split('\t').collect();
            let cargo: Vec<String> = cells[2].split(' ').map(str::to_owned).collect();
            let checkouts: Vec<&str> = cells[3].split(',').collect();
            let found = foreign_source(Path::new(cells[0]), Path::new(cells[1]), &cargo, &|at| checkouts.iter().any(|checkout| Path::new(checkout) == at));
            assert_eq!(found.map_or_else(|| "-".to_owned(), |path| path.to_string_lossy().into_owned()), cells[4], "{row}");
        }
    }
}
