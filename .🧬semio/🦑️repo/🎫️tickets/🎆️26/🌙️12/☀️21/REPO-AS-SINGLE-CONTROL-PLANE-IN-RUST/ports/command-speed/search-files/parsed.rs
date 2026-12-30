//! 📑️ The sections and definitions of every source file, kept in a tree index of their own, so a later run parses only what moved. Which folders and names count is the [`Considered`] listing's. See [`super`].

use super::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

const PARSED_STORE: [&str; 5] = [".🧬semio", "🦑️repo", "⚡️cache", "codebase-index", "parsed"];

/// 📄️ What one source file declares: its sections with their definitions, and the definitions outside every section.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ParsedFile {
    pub digest: u64,
    pub sections: Vec<semio_framework_repo_model::Section>,
    pub definitions: Vec<semio_framework_repo_model::Definition>,
}

fn digest(content: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

impl ParsedFile {
    /// 🔎️ Parses one file; content that is no UTF-8 declares nothing.
    pub fn of(path: &str, content: &[u8]) -> Self {
        let digest = digest(content);
        let Ok(content) = std::str::from_utf8(content) else { return Self { digest, ..Self::default() } };
        let sections = semio_framework_repo_languages::parse_sections(content, path);
        let definitions = semio_framework_repo_languages::parse_definitions(content, path);
        let hydrated = semio_framework_repo_languages::hydrate_sections_with_definitions(&sections, &definitions);
        let outside = definitions.into_iter().filter(|definition| !sections.iter().any(|section| definition.start_line >= section.start_line && definition.end_line <= section.end_line)).collect();
        Self { digest, sections: hydrated, definitions: outside }
    }
}

/// 🧾️ Every parsed file by its path, with how many of them this run had to parse.
#[derive(Debug, Default)]
pub struct ParsedSources {
    pub files: HashMap<String, ParsedFile>,
    pub parsed: usize,
}

/// 🧲️ The listing of the walk, with every listed file read and parsed.
struct Parsing<'a> {
    names: Considered<'a>,
    parsed: AtomicUsize,
}

impl Source for Parsing<'_> {
    type Item = ParsedFile;

    fn fingerprint(&self) -> String {
        let build = std::env::current_exe().and_then(std::fs::metadata).ok().map(|metadata| (metadata.len(), metadata.modified().ok()));
        let mut hasher = DefaultHasher::new();
        build.hash(&mut hasher);
        format!("parsed-1-{}-{:x}", self.names.fingerprint(), hasher.finish())
    }

    fn walks(&self, folder: &str) -> bool { self.names.walks(folder) }

    fn lists(&self, name: &str) -> bool { self.names.lists(name) }

    fn reads(&self, name: &str) -> bool { self.names.lists(name) }

    fn items(&self, path: &str, content: &[u8]) -> Vec<ParsedFile> {
        self.parsed.fetch_add(1, Ordering::Relaxed);
        vec![ParsedFile::of(path, content)]
    }

    fn reread(&self, path: &str, content: &[u8], known: &[ParsedFile]) -> Vec<ParsedFile> {
        match known.first().filter(|known| known.digest == digest(content)) {
            Some(known) => vec![known.clone()],
            None => self.items(path, content),
        }
    }

    fn ignores_in(&self, folder: &str) -> bool { self.names.ignores_in(folder) }
}

impl Codebase {
    /// 🌊️ The parsed sources of the checkout. `found` hears each file as soon as the index has it, from its worker threads; `observe` hears every visited folder and stops the run on `false`.
    pub fn parsed_sources(&self, observe: &(dyn Fn(&str) -> bool + Sync), found: &(dyn Fn(&str, &ParsedFile) + Sync)) -> Result<ParsedSources, IndexError> {
        let extensions = SOURCE_EXTENSIONS.iter().map(|value| (*value).to_owned()).collect();
        let source = Parsing { names: Considered { codebase: self, rules: Codebase::inventory_rules(), extensions }, parsed: AtomicUsize::new(0) };
        let store = PARSED_STORE.iter().fold(self.root_dir.clone(), |path, part| path.join(part));
        let each = |path: &str, items: &[ParsedFile]| if let Some(file) = items.first() { found(path, file) };
        let listing = Index::new(&self.root_dir, &source, store).with_observer(observe).with_found(&each).list().map_err(|_| IndexError::Cancelled)?;
        if listing.folders.get("").is_none_or(|root| root.unread) { return Err(IndexError::Unreadable(self.root_dir.display().to_string())); }
        let files = listing.folders.into_iter().flat_map(|(folder, held)| held.files.into_iter().filter_map(move |mut file| {
            let path = if folder.is_empty() { file.name } else { format!("{folder}/{}", file.name) };
            file.items.pop().map(|parsed| (path, parsed))
        })).collect();
        Ok(ParsedSources { files, parsed: source.parsed.into_inner() })
    }
}

#[cfg(test)]
#[path = "../../../../🧪️tests/📑️parsed-sources/🦀️.rs"]
mod tests;
