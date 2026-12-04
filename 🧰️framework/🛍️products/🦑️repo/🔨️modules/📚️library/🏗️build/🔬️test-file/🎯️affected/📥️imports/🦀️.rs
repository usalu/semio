//! 🕸️ Traces changed modules back to the process tests that import them.
#[path = "📇️index/🦀️.rs"]
mod index;

use super::{BTreeMap, BTreeSet, Path, Workspace, CLASSIFIER, POLICY};
use semio_framework_ecma_syntax::{module_key, relative_import_keys};
use std::fs;

#[derive(Default)]
pub(super) struct Graph {
    edges: BTreeMap<String, Vec<String>>,
    tests: BTreeSet<String>,
    candidates: BTreeSet<String>,
}

impl Graph {
    pub(super) fn read(root: &Path, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Option<Self> {
        let rules = &POLICY["affected"];
        let mut graph = Self::default();
        let mut index = index::Index::open(root, cancelled);
        let mut pending = rules["scanRoots"].as_array()?.iter().map(|value| value.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
        for scan in &pending {
            let path = root.join(scan);
            match fs::canonicalize(&path) {
                Ok(actual) if !actual.starts_with(root) => return None,
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => return None,
                _ => {}
            }
        }
        let extensions = rules["sourceExtensions"].as_array()?;
        let classifier = CLASSIFIER.as_ref()?;
        while let Some(directory) = pending.pop() {
            if cancelled() { return None; }
            let entries = match fs::read_dir(root.join(&directory)) {
                Ok(entries) => entries,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return None,
            };
            for entry in entries {
                if cancelled() { return None; }
                let entry = entry.ok()?;
                let name = entry.file_name().into_string().ok()?;
                if rules["skipDirectories"].as_array()?.iter().any(|skip| skip.as_str() == Some(&name)) { continue; }
                let file = if directory == "." { name } else { format!("{directory}/{name}") };
                let kind = entry.file_type().ok()?;
                if kind.is_dir() { pending.push(file); continue; }
                let json = file.ends_with(".json");
                if !kind.is_file() || (!json && module_key(&file) == file) || !extensions.iter().any(|ext| ext.as_str().is_some_and(|suffix| file.ends_with(suffix))) { continue; }
                let (keys, class) = index.row(&file, &entry.metadata().ok()?, || {
                    if json { return Some((Vec::new(), 0)); }
                    let mut bytes = Vec::new();
                    if !workspace.observe_optional_bytes(&file, 16 * 1024 * 1024, cancelled, &mut |part| bytes.extend_from_slice(part)).ok()? { return None; }
                    let source = String::from_utf8_lossy(&bytes);
                    let keys = relative_import_keys(&file, &source, cancelled)?;
                    let test = file.split('/').any(|p| Some(p) == rules["testDirectory"].as_str())
                        && !file.split('/').any(|p| Some(p) == rules["fixtureDirectory"].as_str())
                        && POLICY["extensions"].as_array()?.iter().any(|ext| ext.as_str().is_some_and(|suffix| file.ends_with(suffix)));
                    let class = if !test { 0 } else if classifier.process.is_match_with_cancellation(&source, cancelled)? { 1 }
                        else if classifier.vitest.is_match_with_cancellation(&source, cancelled)? { 2 } else { 0 };
                    Some((keys, class))
                })?;
                for key in keys { graph.edges.entry(key).or_default().push(file.clone()); }
                match class { 1 => { graph.tests.insert(file); }, 2 => { graph.candidates.insert(file); }, _ => {} }
            }
        }
        if cancelled() { return None; }
        index.finish(cancelled);
        Some(graph)
    }

    pub(super) fn nearby(&self, file: &str, confirmed: &mut dyn FnMut(&str) -> Option<bool>, cancelled: &dyn Fn() -> bool) -> Option<(Vec<String>, usize)> {
        let rules = &POLICY["affected"];
        if self.tests.contains(file) || (self.candidates.contains(file) && confirmed(file)?) { return None; }
        let (modules, tests) = closure(&self.edges, file, rules["maximumDepth"].as_u64()? as usize,
            &mut |name| if self.candidates.contains(name) { confirmed(name) } else { Some(self.tests.contains(name)) }, cancelled)?;
        let mut selected: BTreeSet<_> = tests.into_iter().collect();
        let mut parent = file;
        while let Some((directory, _)) = parent.rsplit_once('/') {
            let beside = format!("{directory}/{}/{}", rules["testDirectory"].as_str()?, rules["entryName"].as_str()?);
            if self.tests.contains(&beside) { selected.insert(beside); break; }
            parent = directory;
        }
        Some((selected.into_iter().collect(), modules.len()))
    }
}

pub(super) fn closure(
    edges: &BTreeMap<String, Vec<String>>, file: &str, depth: usize,
    is_test: &mut dyn FnMut(&str) -> Option<bool>, cancelled: &dyn Fn() -> bool,
) -> Option<(Vec<String>, Vec<String>)> {
    let start = module_key(file);
    let mut seen = BTreeMap::from([(start, file)]);
    let mut frontier = vec![start];
    let mut modules = Vec::new();
    let mut tests = Vec::new();
    for _ in 0..depth {
        if cancelled() { return None; }
        let mut next = Vec::new();
        for key in frontier {
            for importer in edges.get(key).into_iter().flatten() {
                if cancelled() { return None; }
                let key = module_key(importer);
                if let Some(first) = seen.get(key) {
                    if key != start && *first != importer { return None; }
                    continue;
                }
                seen.insert(key, importer);
                if is_test(importer)? { tests.push(importer.clone()); }
                else { modules.push(importer.clone()); next.push(key); }
            }
        }
        if next.is_empty() { break; }
        frontier = next;
    }
    modules.sort_by(|a,b| a.encode_utf16().cmp(b.encode_utf16()));
    tests.sort_by(|a,b| a.encode_utf16().cmp(b.encode_utf16()));
    Some((modules, tests))
}

