"""🌊️ Streamed `repo search` and cached parsing for `repo query`: new files and exact hunks on top of apply-index.py, each applied once, nothing written when one does not fit or the tree index still lacks what they call. --check also works before apply-index.py, which it then stages in memory. Usage: python3 apply-search.py [--check]"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
CODEBASE = MODULES + "🗂️codebase/"
INVENTORY = CODEBASE + "🚶️walk/📋️inventory/🦀️.rs"
INDEXED = CODEBASE + "🚶️walk/📋️inventory/📇️indexed/🦀️.rs"
CLI = MODULES + "⌨️cli/🧭️repo-cli/"
SOURCE = CLI + "🗂️tree-source-and-search/🦀️.rs"
QUERIES = CLI + "🚦️verbs/🔎️query-verbs/🦀️.rs"
SEARCH = MODULES + "🌳️tree/🧹️sort-filter-search/🦀️.rs"
TREE_INDEX = MODULES + "📇️tree-index/🦀️.rs"
NEEDED = ("fn ignores_in", "pub link: bool", "fn reread")
NEW = (
    (CODEBASE + "🚶️walk/📋️inventory/📇️indexed/📑️parsed/🦀️.rs", "parsed.rs"),
    (CODEBASE + "🧪️tests/📑️parsed-sources/🦀️.rs", "parsed-tests.rs"),
    (CODEBASE + "🧪️tests/📑️parsed-sources/🔣️.json", "parsed-tests.json"),
    (CLI + "🗂️tree-source-and-search/🧪️tests/🌊️search-stream/🦀️.rs", "stream.rs"),
    (CLI + "🗂️tree-source-and-search/🧪️tests/🌊️search-stream/🔣️.json", "stream.json"),
)
HUNKS = []


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


hunk(INDEXED, """pub use semio_framework_repo_tree_index::Mode;
""", """pub use semio_framework_repo_tree_index::Mode;

#[path = "📑️parsed/🦀️.rs"]
mod parsed;
pub use parsed::{ParsedFile, ParsedSources};
""")
hunk(INVENTORY, """pub use indexed::{IndexError, Listed, Mode};
""", """pub use indexed::{IndexError, Listed, Mode};
pub use indexed::{ParsedFile, ParsedSources};
""")
hunk(CODEBASE + "🚶️walk/🦀️.rs", """pub use inventory::{IndexError, Listed, Mode};
""", """pub use inventory::{IndexError, Listed, Mode};
pub use inventory::{ParsedFile, ParsedSources};
""")
hunk(CODEBASE + "🦀️.rs", """pub use walk::{IndexError, Listed, Mode};
""", """pub use walk::{IndexError, Listed, Mode};
pub use walk::{ParsedFile, ParsedSources};
""")

hunk(CLI + "🗂️tree-source-and-search/📦️packages/🦀️rust/Cargo.toml", """[dev-dependencies]
""", """[dev-dependencies]
semio-framework-repo-graphql-fs = { path = "../../../../../🔗️graphql/🗄️fs-context/📦️packages/🦀️rust" }
""")
hunk("Cargo.lock", '''name = "semio-framework-repo-cli-tree-source-and-search"
version = "0.1.0"
dependencies = [
 "semio-framework-repo-cli-command-framework",
 "semio-framework-repo-cli-event-stream",
 "semio-framework-repo-codebase",
 "semio-framework-repo-events",
 "semio-framework-repo-graphql",
''', '''name = "semio-framework-repo-cli-tree-source-and-search"
version = "0.1.0"
dependencies = [
 "semio-framework-repo-cli-command-framework",
 "semio-framework-repo-cli-event-stream",
 "semio-framework-repo-codebase",
 "semio-framework-repo-events",
 "semio-framework-repo-graphql",
 "semio-framework-repo-graphql-fs",
''')

hunk(SEARCH, """/// 🎯️ Records the document ids of every matching non-category node.
""", """/// 🌊️ Every non-category node the query matches by its own search document, depth first.
pub fn search_tree_hits<'a>(root: &'a TreeNode, query: &str) -> Vec<&'a TreeNode> {
    fn visit<'a>(node: &'a TreeNode, terms: &[SearchTerm<'_>], hits: &mut Vec<&'a TreeNode>) {
        if node.kind != TreeNodeKind::Category {
            let document = build_search_document_text(node).to_lowercase();
            if terms.iter().all(|term| term.matches(&document)) { hits.push(node); }
        }
        for child in children_of(node) { visit(child, terms, hits); }
    }
    let normalized = query.to_lowercase();
    let terms: Vec<_> = normalized.split_whitespace().map(SearchTerm::new).collect();
    let mut hits = Vec::new();
    if !terms.is_empty() { visit(root, &terms, &mut hits); }
    hits
}

/// 🎯️ Records the document ids of every matching non-category node.
""")

hunk(SOURCE, """use semio_framework_repo_codebase::Codebase;
""", """use semio_framework_repo_codebase::{Codebase, IndexError, ParsedFile};
""")
hunk(SOURCE, """use std::collections::BTreeMap;
""", """use std::collections::{BTreeMap, HashMap, HashSet};
""")
hunk(SOURCE, """    pub checkpoints: Vec<semio_framework_repo_tree::CheckpointRecord>,
}
""", """    pub checkpoints: Vec<semio_framework_repo_tree::CheckpointRecord>,
    pub structures: HashMap<String, ParsedFile>,
}
""")
hunk(SOURCE, """    pub fn load(context: &dyn RepoContext, include_sections: bool, scope: &str, filter: Option<&TreeFilter>) -> FsTreeSource {
        let _source""", """    pub fn load(context: &dyn RepoContext, include_sections: bool, scope: &str, filter: Option<&TreeFilter>) -> FsTreeSource {
        FsTreeSource::load_observed(context, include_sections, scope, filter, &|| false, None).unwrap_or_default()
    }

    /// 🌊️ [`Self::load`] that hands `seen` each part of the records as soon as it is read, then each parsed file, and stops when `cancelled` says so.
    pub fn load_observed(context: &dyn RepoContext, include_sections: bool, scope: &str, filter: Option<&TreeFilter>, cancelled: &(dyn Fn() -> bool + Sync), mut seen: Option<&mut dyn FnMut(&FsTreeSource)>) -> Result<FsTreeSource, IndexError> {
        let _source""")
hunk(SOURCE, """        if paths || visible(Technology) || visible(Bundle) {
            let _technologies = semio_framework_repo_profile::enter("tree.technologies", None);
            source.load_technologies(context, &scope);
        }
        if paths {
            let _paths = semio_framework_repo_profile::enter("tree.paths", None);
            source.load_paths(context, &scope, [File, Section, Definition].into_iter().any(visible));
        }
        if !scope.is_empty() {
            return source;
        }
        if visible(Goal) || visible(Ticket) {
            (source.goals, source.tickets) = goal_tree_records(context);
        }
        if visible(Draft) {
            for draft in context.drafts().unwrap_or_default() {
                source.drafts.push(""", """        let mut read = |source: &mut FsTreeSource, phase: &str, fill: &dyn Fn(&mut FsTreeSource)| {
            if cancelled() { return Err(IndexError::Cancelled); }
            let mut part = FsTreeSource { root: source.root.clone(), ..FsTreeSource::default() };
            {
                let _phase = semio_framework_repo_profile::enter(phase, None);
                fill(&mut part);
            }
            if cancelled() { return Err(IndexError::Cancelled); }
            if let Some(seen) = seen.as_mut() { seen(&part); }
            source.absorb(part);
            Ok(())
        };
        if paths {
            read(&mut source, "tree.paths", &|part| part.load_paths(context, &scope, [File, Section, Definition].into_iter().any(visible)))?;
        }
        if scope.is_empty() && (visible(Goal) || visible(Ticket)) {
            read(&mut source, "tree.goals", &|part| (part.goals, part.tickets) = goal_tree_records(context))?;
        }
        if scope.is_empty() && visible(Draft) {
            read(&mut source, "tree.drafts", &|part| for draft in context.drafts().unwrap_or_default() {
                part.drafts.push(""")
hunk(SOURCE, """            }
        }
        if visible(Policy) {
            for policy in context.policies() {
                source.policies.push(""", """            })?;
        }
        if scope.is_empty() && visible(Policy) {
            read(&mut source, "tree.policies", &|part| for policy in context.policies() {
                part.policies.push(""")
hunk(SOURCE, """            }
        }
        if visible(Contributor) {
            for contributor in context.contributors().unwrap_or_default() {
                source.contributors.push(""", """            })?;
        }
        if scope.is_empty() && visible(Contributor) {
            read(&mut source, "tree.contributors", &|part| for contributor in context.contributors().unwrap_or_default() {
                part.contributors.push(""")
hunk(SOURCE, """            }
        }
        if visible(Checkpoint) {
            for checkpoint in context.checkpoints(Some(100)).unwrap_or_default() {
                source.checkpoints.push(""", """            })?;
        }
        if scope.is_empty() && visible(Checkpoint) {
            read(&mut source, "tree.checkpoints", &|part| for checkpoint in context.checkpoints(Some(100)).unwrap_or_default() {
                part.checkpoints.push(""")
hunk(SOURCE, """            }
        }
        source
    }
""", """            })?;
        }
        if paths || visible(Technology) || visible(Bundle) {
            read(&mut source, "tree.technologies", &|part| part.load_technologies(context, &scope))?;
        }
        if include_sections && scope.is_empty() && !source.files.is_empty() {
            let _structures = semio_framework_repo_profile::enter("tree.structures", None);
            source.load_structures(cancelled, seen)?;
        }
        Ok(source)
    }

    /// 🧺️ Appends the records of one part.
    fn absorb(&mut self, part: FsTreeSource) {
        self.technologies.extend(part.technologies);
        self.folders.extend(part.folders);
        self.files.extend(part.files);
        self.goals.extend(part.goals);
        self.tickets.extend(part.tickets);
        self.drafts.extend(part.drafts);
        self.policies.extend(part.policies);
        self.contributors.extend(part.contributors);
        self.checkpoints.extend(part.checkpoints);
    }

    /// 📑️ Takes the sections of every loaded file from the parsed source cache, handing out each file as it arrives.
    fn load_structures(&mut self, cancelled: &(dyn Fn() -> bool + Sync), seen: Option<&mut dyn FnMut(&FsTreeSource)>) -> Result<(), IndexError> {
        let codebase = Codebase::new(&self.root);
        let observe = |_: &str| !cancelled();
        let parsed = match seen {
            None => codebase.parsed_sources(&observe, &|_, _| {}),
            Some(seen) => {
                let files: HashMap<&str, &semio_framework_repo_tree::FileRecord> = self.files.iter().map(|file| (file.path.as_str(), file)).collect();
                let root = &self.root;
                let mut sent = HashSet::new();
                let mut hand = |path: &str, parsed: &ParsedFile| if let Some(file) = files.get(path) {
                    if sent.insert(path.to_string()) {
                        seen(&FsTreeSource { root: root.clone(), include_sections: true, files: vec![(*file).clone()], structures: HashMap::from([(path.to_string(), parsed.clone())]), ..FsTreeSource::default() });
                    }
                };
                let parsed = std::thread::scope(|scope| {
                    let (send, receive) = std::sync::mpsc::channel();
                    let (codebase, observe) = (&codebase, &observe);
                    let run = scope.spawn(move || codebase.parsed_sources(observe, &move |path, parsed| { let _ = send.send((path.to_string(), parsed.clone())); }));
                    for (path, parsed) in receive { hand(&path, &parsed); }
                    run.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
                });
                if let Ok(parsed) = &parsed {
                    for (path, file) in &parsed.files { hand(path, file); }
                }
                parsed
            }
        };
        match parsed {
            Ok(parsed) => self.structures = parsed.files,
            Err(IndexError::Cancelled) => return Err(IndexError::Cancelled),
            Err(_) => {}
        }
        Ok(())
    }
""")
hunk(SOURCE, """        let Ok(content) = std::fs::read_to_string(std::path::Path::new(&self.root).join(&file.path)) else { return Default::default() };
        let sections = semio_framework_repo_languages::parse_sections(&content, &file.path);
        let definitions = semio_framework_repo_languages::parse_definitions(&content, &file.path);
        let hydrated = semio_framework_repo_languages::hydrate_sections_with_definitions(&sections, &definitions);
        semio_framework_repo_tree::FileStructure {
            sections: hydrated.iter().map(|section| section_record(section, file, &mut Vec::new())).collect(),
            definitions: definitions.iter().filter(|definition| !sections.iter().any(|section| definition.start_line >= section.start_line && definition.end_line <= section.end_line))
                .map(|definition| definition_record(definition, file, &[])).collect(),
        }
""", """        let parsed = match self.structures.get(&file.path) {
            Some(parsed) => std::borrow::Cow::Borrowed(parsed),
            None => {
                let Ok(content) = std::fs::read(std::path::Path::new(&self.root).join(&file.path)) else { return Default::default() };
                std::borrow::Cow::Owned(ParsedFile::of(&file.path, &content))
            }
        };
        semio_framework_repo_tree::FileStructure {
            sections: parsed.sections.iter().map(|section| section_record(section, file, &mut Vec::new())).collect(),
            definitions: parsed.definitions.iter().map(|definition| definition_record(definition, file, &[])).collect(),
        }
""")
hunk(SOURCE, """pub fn projected_tree(context: &dyn RepoContext, filter: &TreeFilter, scope: &str) -> TreeNode {
    let include_sections = needs_file_structure(filter);
    let source = FsTreeSource::load(context, include_sections, scope, Some(filter));
    let mut node = {
        let _assemble = semio_framework_repo_profile::enter("tree.assemble", None);
        semio_framework_repo_tree::build_monorepo_tree(&source, semio_framework_repo_tree::TreeBuildOptions { include_sections })
    };
    drop(source);
    if !filter.query.is_empty() {
""", """pub fn projected_tree(context: &dyn RepoContext, filter: &TreeFilter, scope: &str) -> TreeNode {
    projected_tree_observed(context, filter, scope, &|| false, None).unwrap_or_else(|_| semio_framework_repo_tree::tree_node(TreeNodeKind::Category, "", ".", ""))
}

/// 🛑️ [`projected_tree`] that hands `seen` the records as they are read and stops when `cancelled` says so.
pub fn projected_tree_observed(context: &dyn RepoContext, filter: &TreeFilter, scope: &str, cancelled: &(dyn Fn() -> bool + Sync), seen: Option<&mut dyn FnMut(&FsTreeSource)>) -> Result<TreeNode, IndexError> {
    let source = FsTreeSource::load_observed(context, needs_file_structure(filter), scope, Some(filter), cancelled, seen)?;
    let node = assembled(&source);
    drop(source);
    if cancelled() { return Err(IndexError::Cancelled); }
    Ok(shaped(node, filter))
}

/// 🏗️ The monorepo tree of the loaded records.
fn assembled(source: &FsTreeSource) -> TreeNode {
    let _assemble = semio_framework_repo_profile::enter("tree.assemble", None);
    semio_framework_repo_tree::build_monorepo_tree(source, semio_framework_repo_tree::TreeBuildOptions { include_sections: source.include_sections })
}

/// ✂️ Searches and filters an assembled tree.
fn shaped(mut node: TreeNode, filter: &TreeFilter) -> TreeNode {
    if !filter.query.is_empty() {
""")
hunk(SOURCE, """/// 🌲️ A forest under the anonymous category root""", """const HIT_LINES: usize = 40;

/// 🗣️ One count in English, German or, for any other language, both.
fn counted(language: &str, count: usize, english: &str, german: &str) -> String {
    let (english, german) = (format!("{count} {english}"), format!("{count} {german}"));
    match language { "en" => english, "de" => german, _ => format!("{english} / {german}") }
}

/// 🔢️ The hit count line of a streamed search.
pub fn hit_status(language: &str, hits: usize) -> String {
    counted(language, hits, "hits", "Treffer")
}

/// 🌊️ Prints each node a query matches once, while the records are still being read; the tree written afterwards stays the answer.
pub struct HitStream<'a> {
    filter: TreeFilter,
    language: &'a str,
    out: &'a mut dyn std::io::Write,
    seen: HashSet<String>,
}

impl<'a> HitStream<'a> {
    /// 🌱️ A stream of the hits of `filter` written to `out`.
    pub fn new(filter: TreeFilter, language: &'a str, out: &'a mut dyn std::io::Write) -> Self {
        Self { filter, language, out, seen: HashSet::new() }
    }

    /// 📥️ Prints what a part of the records adds, the first hits by name and the rest by count.
    pub fn take(&mut self, part: &FsTreeSource) {
        let tree = shaped(assembled(part), &self.filter);
        for node in semio_framework_repo_tree::search_tree_hits(&tree, &self.filter.query) {
            if !self.filter.is_kind_visible(node.kind) || !self.seen.insert(if node.id.is_empty() { node.label.clone() } else { node.id.clone() }) { continue; }
            if self.seen.len() <= HIT_LINES {
                let path = node.data.as_ref().and_then(|data| data.get("path")).and_then(Json::as_str).unwrap_or_default();
                let _ = writeln!(self.out, "\\r\\x1b[K{} {}  {path}", node.kind.as_str(), node.label);
            }
        }
        if self.seen.len() > HIT_LINES { let _ = write!(self.out, "\\r\\x1b[K{}", hit_status(self.language, self.seen.len())); }
    }

    /// 🏁️ Closes the stream with the final count.
    pub fn finish(self) {
        if !self.seen.is_empty() { let _ = writeln!(self.out, "\\r\\x1b[K{}", hit_status(self.language, self.seen.len())); }
    }
}

/// 📈️ The count of parsed files, shown once reading takes longer than half a second.
pub struct ReadProgress<'a> {
    language: &'a str,
    out: &'a mut dyn std::io::Write,
    files: usize,
    next: std::time::Instant,
    shown: bool,
}

impl<'a> ReadProgress<'a> {
    /// 🌱️ A progress line written to `out`.
    pub fn new(language: &'a str, out: &'a mut dyn std::io::Write) -> Self {
        Self { language, out, files: 0, next: std::time::Instant::now() + std::time::Duration::from_millis(500), shown: false }
    }

    /// 📥️ Counts one parsed file.
    pub fn take(&mut self, part: &FsTreeSource) {
        if !part.include_sections { return; }
        self.files += 1;
        let now = std::time::Instant::now();
        if now < self.next { return; }
        (self.next, self.shown) = (now + std::time::Duration::from_millis(200), true);
        let _ = write!(self.out, "\\r\\x1b[K{}", counted(self.language, self.files, "files read", "Dateien gelesen"));
    }

    /// 🧹️ Removes the line.
    pub fn finish(self) {
        if self.shown { let _ = write!(self.out, "\\r\\x1b[K"); }
    }
}

/// 🌲️ A forest under the anonymous category root""")
hunk(SOURCE, """#[path = "🧪️tests/🦀️.rs"]
mod tests;
""", """#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🌊️search-stream/🦀️.rs"]
mod search_stream_tests;
""")

hunk(QUERIES, """use semio_framework_repo_cli_tree_source_and_search::{flatten_tree, goal_tree_records, projected_tree, searched_tree, tree_filter, write_tree_forest, write_tree_node, FsTreeSource};""", """use semio_framework_repo_cli_tree_source_and_search::{flatten_tree, goal_tree_records, projected_tree, projected_tree_observed, searched_tree, tree_filter, write_tree_forest, write_tree_node, FsTreeSource, HitStream, ReadProgress};""")
hunk(QUERIES, """fn uncancelled(invocation: &Invocation<'_>) -> Result<(), CliError> {
    if invocation.control().is_some_and(|control| (control.cancelled)()) { return Err(CliError::Exit(Outcome::Cancelled.exit())); }
    Ok(())
}

pub fn search(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let (node, _) = searched_tree(invocation, 0);
    uncancelled(invocation)?;
    write_tree_node(invocation, &node)
}""", """/// 🔎️ Writes the matching tree; a terminal hears the hits on the error stream while the records are read.
pub fn search(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let mut filter = tree_filter(invocation);
    if !invocation.args().is_empty() { filter.query = invocation.arg(0); }
    let context = invocation.context();
    let control = invocation.control();
    let cancelled = || control.as_ref().is_some_and(|control| (control.cancelled)());
    let language = control.as_ref().map_or("", |control| control.language);
    let mut hits = (invocation.is_tty && !filter.query.is_empty()).then(|| HitStream::new(filter.clone(), language, &mut *invocation.err));
    let node = {
        let mut seen = hits.as_mut().map(|hits| move |part: &FsTreeSource| hits.take(part));
        projected_tree_observed(&context, &filter, "", &cancelled, seen.as_mut().map(|seen| seen as &mut dyn FnMut(&FsTreeSource)))
    };
    if let Some(hits) = hits { hits.finish(); }
    let node = node.map_err(|_| CliError::Exit(Outcome::Cancelled.exit()))?;
    write_tree_node(invocation, &node)
}""")
hunk(QUERIES, """    let source = FsTreeSource::load(&context, true, "", None);
    let node = semio_framework_repo_tree::build_monorepo_tree(&source, semio_framework_repo_tree::TreeBuildOptions { include_sections: true, ..Default::default() });
    uncancelled(invocation)?;
""", """    let control = invocation.control();
    let cancelled = || control.as_ref().is_some_and(|control| (control.cancelled)());
    let language = control.as_ref().map_or("", |control| control.language);
    let mut progress = invocation.is_tty.then(|| ReadProgress::new(language, &mut *invocation.err));
    let source = {
        let mut seen = progress.as_mut().map(|progress| move |part: &FsTreeSource| progress.take(part));
        FsTreeSource::load_observed(&context, true, "", None, &cancelled, seen.as_mut().map(|seen| seen as &mut dyn FnMut(&FsTreeSource)))
    };
    if let Some(progress) = progress { progress.finish(); }
    let source = source.map_err(|_| CliError::Exit(Outcome::Cancelled.exit()))?;
    let node = semio_framework_repo_tree::build_monorepo_tree(&source, semio_framework_repo_tree::TreeBuildOptions { include_sections: true, ..Default::default() });
    if cancelled() { return Err(CliError::Exit(Outcome::Cancelled.exit())); }
""")


def read(path):
    with open(path, encoding="utf-8", newline="") as handle:
        return handle.read()


def apply(texts, hunks, problems, label):
    for path, old, new, count in hunks:
        if path not in texts:
            texts[path] = read(os.path.join(ROOT, path))
        if new in texts[path]:
            continue
        if texts[path].count(old) != count:
            problems.append(f"{label}{path}: expected {count} of {old[:80]!r}, found {texts[path].count(old)}")
            continue
        texts[path] = texts[path].replace(old, new)


def main():
    check = "--check" in sys.argv[1:]
    texts, problems, staged = {}, [], {}
    pending = not os.path.exists(os.path.join(ROOT, INDEXED))
    if pending:
        index = {"__file__": os.path.join(HERE, "apply-index.py")}
        exec(compile(read(index["__file__"]).rstrip().removesuffix("main()"), index["__file__"], "exec"), index)
        apply(texts, index["HUNKS"], problems, "apply-index.py: ")
        for path, name in index["NEW"]:
            texts[path] = read(os.path.join(HERE, "index-files", name))
        staged = dict(texts)
    apply(texts, HUNKS, problems, "")
    for path, name in NEW:
        texts[path] = read(os.path.join(HERE, "search-files", name))
        target = os.path.join(ROOT, path)
        if os.path.exists(target) and read(target) != texts[path]:
            problems.append(f"{path}: exists with other content")
        if len(target) > 256:
            problems.append(f"{path}: {len(target)} characters, over 256")
    tree_index = read(os.path.join(ROOT, TREE_INDEX))
    missing = [needed for needed in NEEDED if needed not in tree_index]
    for problem in problems:
        print(problem)
    print(f"hunks and new files: {'do not fit' if problems else 'fit'}")
    if pending:
        print("apply-index.py: not applied yet, staged in memory")
    if missing:
        print(f"{TREE_INDEX}: waiting for the owner's patch, missing {', '.join(missing)}")
    if check:
        for path, text in texts.items():
            target = os.path.join(ROOT, path)
            if (not os.path.exists(target) or read(target) != text) and staged.get(path) != text:
                print("would change " + path)
    if problems or missing or (pending and not check):
        sys.exit(1)
    if check:
        return
    for path, text in texts.items():
        target = os.path.join(ROOT, path)
        if os.path.exists(target) and read(target) == text:
            continue
        print("changed " + path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "w", encoding="utf-8", newline="") as handle:
            handle.write(text)


main()
