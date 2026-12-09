//! 🧬️ Finds the schema modules under a scope, their normative documents and exports, and reads and writes the leaf sources the projection edits.
//! @see ../🟦️.ts
//! @see ../🗂️documents/🟦️.ts

use crate::json_text::{as_dict, code_point_order, is_dict, is_export_name, is_js_space, parse_json, regex, Dict, Value};
use crate::parser_files::PARSER_DIRECTORY;
use crate::parser_render::Owner;
use semio_framework_ecma_syntax::program::{string_value, tokens, Kind};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;

/// 🍃️ The leaf file name of one projected format.
pub fn leaf_name(format: &str) -> &'static str {
    match format { "🦀️rust" => "🦀️.rs", "🟦️typescript" => "🟦️.ts", "🔗️graphql" => "🔗️.graphql", "🔣️jsonschema" => "🔣️.json", "🛰️protobuf" => "🛰️.proto", _ => "" }
}

/// 🔃️ The projected formats, in leaf order.
pub const FORMATS: [&str; 5] = ["🦀️rust", "🟦️typescript", "🔗️graphql", "🔣️jsonschema", "🛰️protobuf"];

const FACET_DIRS: [&str; 6] = ["🔺️diff", "📸️snapshot", "💡️inferences", "🧬️mutations", "📝️text", "💾️binary"];
const SCHEMA_DIR: &str = "🧬️schema";
const NON_FACET_DIRS: [&str; 4] = ["🧪️tests", "📦️packages", "🧾️descriptor", "🧬️mutations"];
const SKIPPED_DIRS: [&str; 6] = ["node_modules", ".venv", ".git", "target", "🎯️target", "⚡️cache"];
const FRAMEWORK_SCOPE: &str = "🧰️framework";

/// 🗺️ The scopes whose schema documents are addressable by `$id`: every plugin and app contract, every hub composition, and the framework.
pub const INDEXED_SCOPES: [&str; 3] = ["✏️s", "🌎️hub", "🧰️framework"];

/// 🧭️ Lexical path arithmetic over forward-slash paths, the way the `node:path` functions the TypeScript uses compute it.
pub mod paths {
    fn split(path: &str) -> (String, Vec<&str>) {
        let (prefix, rest) = if let Some(rest) = path.strip_prefix('/') { ("/".to_owned(), rest) }
            else if path.len() >= 2 && path.as_bytes()[1] == b':' && path.as_bytes()[0].is_ascii_alphabetic() { (format!("{}/", &path[..2]), path[2..].trim_start_matches('/')) }
            else { (String::new(), path) };
        (prefix, rest.split('/').collect())
    }

    /// 🧹️ `path.normalize`: drops `.` segments and resolves `..`.
    pub fn normalize(path: &str) -> String {
        let (prefix, parts) = split(path);
        let mut kept: Vec<&str> = Vec::new();
        for part in parts {
            match part {
                "" | "." => {}
                ".." => { if kept.last().is_some_and(|last| *last != "..") { kept.pop(); } else if prefix.is_empty() { kept.push(".."); } }
                other => kept.push(other),
            }
        }
        let body = kept.join("/");
        if prefix.is_empty() && body.is_empty() { ".".to_owned() } else { format!("{prefix}{body}") }
    }

    /// ➕️ `path.join`.
    pub fn join(parts: &[&str]) -> String { normalize(&parts.iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join("/")) }

    /// 📂️ `path.dirname`.
    pub fn dirname(path: &str) -> String {
        let trimmed = path.trim_end_matches('/');
        match trimmed.rfind('/') { Some(0) => "/".to_owned(), Some(at) => trimmed[..at].to_owned(), None => ".".to_owned() }
    }

    /// 🏁️ True for an absolute path.
    pub fn is_absolute(path: &str) -> bool { path.starts_with('/') || (path.len() >= 3 && path.as_bytes()[1] == b':' && path.as_bytes()[2] == b'/') }

    /// 🎯️ `path.resolve(base, relative)` for an absolute `base`.
    pub fn resolve(base: &str, relative: &str) -> String { if is_absolute(relative) { normalize(relative) } else { normalize(&format!("{base}/{relative}")) } }

    /// 🔀️ `path.relative(from, to)` for two absolute paths.
    pub fn relative(from: &str, to: &str) -> String {
        let (from, to) = (normalize(from), normalize(to));
        let (a, b): (Vec<&str>, Vec<&str>) = (from.split('/').filter(|p| !p.is_empty()).collect(), to.split('/').filter(|p| !p.is_empty()).collect());
        let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let mut out: Vec<&str> = vec![".."; a.len() - common];
        out.extend(&b[common..]);
        out.join("/")
    }

    /// 🔖️ `path.extname`.
    pub fn extname(path: &str) -> &str {
        let name = path.rsplit('/').next().unwrap_or("");
        match name.rfind('.') { Some(0) | None => "", Some(at) => &name[at..] }
    }
}

/// 🧭️ A repository-relative path with forward slashes.
pub fn portable(root: &str, path: &str) -> String { paths::relative(root, path) }

/// 📄️ The text of a file with invalid UTF-8 replaced, or `None` when it cannot be read.
pub fn read_text(path: &str) -> Option<String> { std::fs::read(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned()) }

/// 🔎️ True when the path exists.
pub fn exists(path: &str) -> bool { Path::new(path).exists() }

fn is_dir(path: &str) -> bool { Path::new(path).is_dir() }

fn is_file(path: &str) -> bool { Path::new(path).is_file() }

/// 🔗️ The relative import specifiers (`./x`, `../x`) of an ECMAScript source that follow `from` or `import`, in order.
pub fn relative_imports(source: &str) -> Vec<String> {
    let Some(all) = tokens(source, &|| false) else { return Vec::new() };
    let mut found = Vec::new();
    for (index, token) in all.iter().enumerate() {
        if token.kind != Kind::String || index == 0 { continue; }
        let previous = all[index - 1].text.as_str();
        if previous != "from" && previous != "import" { continue; }
        if let Some(value) = string_value(&token.text) { if value.starts_with("./") || value.starts_with("../") { found.push(value); } }
    }
    found
}

/// 🌳️ The file and every file reachable through its relative imports below the declaring directory, parent first, each once; `None` when the root cannot be read.
pub fn module_tree(start: &str) -> Option<Vec<String>> {
    let mut files: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    fn visit(file: &str, files: &mut Vec<String>, seen: &mut HashSet<String>) -> Option<()> {
        if !seen.insert(file.to_owned()) { return Some(()); }
        let text = read_text(file)?;
        files.push(file.to_owned());
        let directory = paths::dirname(file);
        for specifier in relative_imports(&text) {
            let base = paths::resolve(&directory, &specifier);
            let segments: Vec<String> = paths::relative(&directory, &base).split(['/', '\\']).map(str::to_owned).collect();
            if segments.iter().any(|segment| segment == "🧪️tests") || segments.first().is_some_and(|first| first == "..") { continue; }
            let target = if matches!(paths::extname(&base), ".ts" | ".tsx") { Some(base.clone()) }
                else if is_dir(&base) { ["🟦️.tsx", "🟦️.ts"].iter().map(|name| paths::join(&[&base, name])).find(|candidate| exists(candidate)) } else { None };
            if let Some(target) = target { if exists(&target) && is_file(&target) { visit(&target, files, seen)?; } }
        }
        Some(())
    }
    visit(&paths::resolve("/", start), &mut files, &mut seen)?;
    Some(files)
}

/// 📚️ The leaf sources of one run: each file is read once, and a file written with CRLF line ends keeps them. `read` and `write` address the leaf file itself; `tree` lists the leaf followed by the child modules it imports and the parser folder next to each of them, and `declarations` is their text.
#[derive(Default)]
pub struct SourceStore {
    texts: RefCell<HashMap<String, Rc<str>>>,
    crlf: RefCell<HashSet<String>>,
    trees: RefCell<HashMap<String, Rc<str>>>,
    listings: RefCell<HashMap<String, Rc<Vec<String>>>>,
    holdings: RefCell<HashMap<String, Rc<Vec<String>>>>,
}

impl SourceStore {
    /// 🆕️ An empty store.
    pub fn new() -> SourceStore { SourceStore::default() }

    /// 📖️ The text of a file, with line ends normalised; an unreadable file reads as empty.
    pub fn read(&self, path: &str) -> Rc<str> {
        if let Some(found) = self.texts.borrow().get(path) { return found.clone(); }
        let mut text = read_text(path).unwrap_or_default();
        if text.contains('\r') {
            self.crlf.borrow_mut().insert(path.to_owned());
            text = text.replace("\r\n", "\n").replace('\r', "\n");
        }
        let shared: Rc<str> = Rc::from(text);
        self.texts.borrow_mut().insert(path.to_owned(), shared.clone());
        shared
    }

    /// 🌲️ The leaf followed by the child modules it imports and the parser folder file next to each.
    pub fn tree(&self, path: &str) -> Rc<Vec<String>> {
        if let Some(found) = self.listings.borrow().get(path) { return found.clone(); }
        let mut files = vec![path.to_owned()];
        if path.ends_with(leaf_name("🟦️typescript")) {
            files = module_tree(path).unwrap_or_else(|| vec![path.to_owned()]);
            let extra: Vec<String> = files.iter().map(|file| paths::join(&[&paths::dirname(file), PARSER_DIRECTORY, leaf_name("🟦️typescript")])).filter(|file| !files.contains(file) && exists(file)).collect();
            files.extend(extra);
        }
        let shared = Rc::new(files);
        self.listings.borrow_mut().insert(path.to_owned(), shared.clone());
        shared
    }

    /// 🌳️ The files of a leaf's module tree that belong to its own document: the tree without the leaves of other schema documents and everything only they import.
    pub fn owned(&self, path: &str) -> Rc<Vec<String>> {
        if let Some(found) = self.holdings.borrow().get(path) { return found.clone(); }
        let files = self.tree(path);
        let foreign: Vec<&String> = files.iter().skip(1).filter(|file| exists(&paths::join(&[&paths::dirname(file), leaf_name("🔣️jsonschema")]))).collect();
        let dropped: HashSet<String> = foreign.iter().flat_map(|file| self.tree(file).iter().cloned().collect::<Vec<_>>()).collect();
        let own: Vec<String> = if foreign.is_empty() { files.to_vec() } else { files.iter().enumerate().filter(|(at, file)| *at == 0 || !dropped.contains(*file)).map(|(_, file)| file.clone()).collect() };
        let shared = Rc::new(own);
        self.holdings.borrow_mut().insert(path.to_owned(), shared.clone());
        shared
    }

    /// 🗃️ The text of the files of a leaf's own document: where its parsers are defined, imported and called.
    pub fn parsers(&self, path: &str) -> String { self.owned(path).iter().map(|file| self.read(file).to_string()).collect::<Vec<_>>().join("\n") }

    /// 📜️ The text of every file of a leaf's module tree.
    pub fn declarations(&self, path: &str) -> Rc<str> {
        if let Some(found) = self.trees.borrow().get(path) { return found.clone(); }
        let tree: Rc<str> = Rc::from(self.tree(path).iter().map(|file| self.read(file).to_string()).collect::<Vec<_>>().join("\n"));
        self.trees.borrow_mut().insert(path.to_owned(), tree.clone());
        tree
    }

    /// ✍️ Writes a file with the line ends it was read with; creates its folder.
    pub fn write(&self, path: &str, text: &str) -> std::io::Result<()> {
        self.read(path);
        let body = if self.crlf.borrow().contains(path) { text.replace('\n', "\r\n") } else { text.to_owned() };
        if let Some(parent) = Path::new(path).parent() { std::fs::create_dir_all(parent)?; }
        std::fs::write(path, body)

    }
}

/// 🗄️ The parsed schema documents of one root, each read once.
pub struct Documents { root: String, cache: RefCell<HashMap<String, Option<Rc<Dict>>>> }

impl Documents {
    /// 🆕️ A document cache of one repository root.
    pub fn new(root: &str) -> Documents { Documents { root: root.to_owned(), cache: RefCell::new(HashMap::new()) } }

    /// 📥️ A parsed schema document (integers beyond 2^53 stay exact), or `None` when the file is missing, malformed or not an object.
    pub fn read(&self, path: &str) -> Option<Rc<Dict>> {
        if let Some(found) = self.cache.borrow().get(path) { return found.clone(); }
        let parsed = read_text(&paths::join(&[&self.root, path])).and_then(|text| parse_json(&text)).and_then(|value| if let Value::Obj(dict) = value { Some(Rc::new(dict)) } else { None });
        self.cache.borrow_mut().insert(path.to_owned(), parsed.clone());
        parsed
    }
}

/// 🔎️ The tracked and untracked-but-not-ignored files under `scopes`, or `None` when `root` is no git work tree.
pub trait FileLister {
    /// 📋️ Lists the files below the scopes.
    fn list(&self, root: &str, scopes: &[&str]) -> Option<Vec<String>>;
}

/// 🐙️ Lists the files through git.
pub struct GitLister;

impl FileLister for GitLister {
    fn list(&self, root: &str, scopes: &[&str]) -> Option<Vec<String>> {
        let output = Command::new("git").args(["-c", "core.fsmonitor=false", "-c", "core.quotepath=false", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--"]).args(scopes).current_dir(root).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        if !output.status.success() { return None; }
        Some(String::from_utf8_lossy(&output.stdout).split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect())
    }
}

fn walked_documents(root: &str, scope: &str) -> Vec<String> {
    let mut found = Vec::new();
    fn walk(root: &str, directory: &str, found: &mut Vec<String>) {
        let Ok(read) = std::fs::read_dir(directory) else { return };
        let mut entries: Vec<(String, bool)> = read.flatten().map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.file_type().is_ok_and(|kind| kind.is_dir()))).collect();
        entries.sort_by(|a, b| code_point_order(&a.0, &b.0));
        for (name, directory_flag) in entries {
            let path = paths::join(&[directory, &name]);
            if directory_flag { if !SKIPPED_DIRS.contains(&name.as_str()) { walk(root, &path, found); } }
            else if name == leaf_name("🔣️jsonschema") || name == "package.json" { found.push(portable(root, &path)); }
        }
    }
    walk(root, &paths::resolve(root, scope), &mut found);
    found
}

/// 📖️ The schema modules of a tree and their normative documents. A module is a `🧬️schema` folder with a normative document, outside mutation folders; its documents are its own and one per nested facet folder, plus the documents of any other folder that states an `$id` next to a TypeScript leaf.
pub struct SchemaCatalog {
    modules: BTreeMap<String, BTreeSet<String>>,
    extras: Vec<String>,
    promoted: HashSet<String>,
    /// 📦️ The package manifests of the framework scope, in listing order.
    pub manifests: Vec<String>,
    /// 🗄️ The documents read so far.
    pub store: Rc<Documents>,
}

impl SchemaCatalog {
    /// 🔨️ Scans the indexed scopes of `root`.
    pub fn new(root: &str, lister: &dyn FileLister) -> SchemaCatalog { SchemaCatalog::scoped(root, &INDEXED_SCOPES, lister) }

    /// 🔨️ Scans the given scopes of `root`.
    pub fn scoped(root: &str, scopes: &[&str], lister: &dyn FileLister) -> SchemaCatalog {
        let leaf = leaf_name("🔣️jsonschema");
        let suffix = format!("/{leaf}");
        let listed = lister.list(root, scopes);
        let files: Vec<String> = match listed { Some(files) if files.iter().any(|file| file.ends_with(&suffix)) => files, _ => scopes.iter().flat_map(|scope| walked_documents(root, scope)).collect() };
        let mut catalog = SchemaCatalog { modules: BTreeMap::new(), extras: Vec::new(), promoted: HashSet::new(), manifests: Vec::new(), store: Rc::new(Documents::new(root)) };
        for file in &files {
            if file.ends_with("/package.json") && file.starts_with(FRAMEWORK_SCOPE) { catalog.manifests.push(file.clone()); }
            if !file.ends_with(&suffix) { continue; }
            let directories: Vec<&str> = file.split('/').collect::<Vec<_>>()[..file.split('/').count() - 1].to_vec();
            let at = (0..directories.len()).rev().find(|position| directories[*position] == SCHEMA_DIR && directories[position + 1..].iter().all(|facet| FACET_DIRS.contains(facet)));
            let Some(at) = at else {
                let schema_at = directories.iter().rposition(|directory| *directory == SCHEMA_DIR);
                let eligible = match schema_at { Some(position) => !directories[position + 1..].iter().any(|directory| NON_FACET_DIRS.contains(directory)), None => directories.first() == Some(&FRAMEWORK_SCOPE) && !directories.iter().any(|directory| NON_FACET_DIRS.contains(directory)) };
                if eligible { catalog.extras.push(file.clone()); }
                continue;
            };
            let module = directories[..=at].join("/");
            if format!("{module}/").contains("/🧬️mutations/") { continue; }
            catalog.modules.entry(module).or_default().insert(file.clone());
        }
        let own: Vec<String> = catalog.modules.iter().filter(|(module, documents)| !documents.contains(&format!("{module}/{leaf}"))).map(|(module, _)| module.clone()).collect();
        for module in own { catalog.modules.remove(&module); }
        for file in catalog.extras.clone() {
            let directories: Vec<&str> = file.split('/').collect::<Vec<_>>()[..file.split('/').count() - 1].to_vec();
            let schema_at = directories.iter().rposition(|directory| *directory == SCHEMA_DIR).map_or(0, |position| position + 1);
            let module = directories[..schema_at].join("/");
            if !catalog.modules.contains_key(&module) || !exists(&paths::join(&[root, &directories.join("/"), leaf_name("🟦️typescript")])) { continue; }
            if !catalog.store.read(&file).is_some_and(|document| matches!(document.get("$id"), Some(Value::Str(_)))) { continue; }
            if let Some(documents) = catalog.modules.get_mut(&module) { documents.insert(file.clone()); }
            catalog.promoted.insert(file);
        }
        catalog
    }

    /// 📂️ The schema documents in folders of a module that are no facet the projection knows and that no module claims: addressable by reference, never projected.
    pub fn extra_documents(&self) -> Vec<&String> { self.extras.iter().filter(|file| !self.promoted.contains(*file)).collect() }

    /// 📍️ Every module at or below `under`, in code-point order.
    pub fn modules(&self, under: &str) -> Vec<String> {
        let prefix = if under.ends_with('/') { under.to_owned() } else { format!("{under}/") };
        self.modules.keys().filter(|module| *module == under || module.starts_with(&prefix)).cloned().collect()
    }

    /// ⏮️ The normative documents of one module, its own first.
    pub fn documents(&self, module: &str) -> Vec<String> {
        let own = format!("{module}/{}", leaf_name("🔣️jsonschema"));
        let mut found = vec![own.clone()];
        if let Some(rest) = self.modules.get(module) { found.extend(rest.iter().filter(|path| **path != own).cloned()); }
        found
    }
}

/// 💠️ The facet folder (relative to its module) that a document path belongs to; empty for the module's own document.
pub fn facet_of(module: &str, path: &str) -> String {
    let rest = path.get(module.len() + 1..).unwrap_or("");
    match rest.rfind('/') { Some(cut) => rest[..cut].to_owned(), None => String::new() }
}

/// 📄️ The absolute path of the leaf a document projects into.
pub fn leaf_path(root: &str, module: &str, facet: &str, format: &str) -> String { paths::join(&[root, module, facet, leaf_name(format)]) }

/// 📤️ The exports a document states: its root object (named by `title`) and every `$defs` or `definitions` entry named like an export.
pub struct Exports<'a> { items: Vec<(&'a str, &'a Dict)> }

impl<'a> Exports<'a> {
    /// 🔎️ The definition of an export.
    pub fn get(&self, name: &str) -> Option<&'a Dict> { self.items.iter().find(|(key, _)| *key == name).map(|(_, definition)| *definition) }
    /// ❓️ True when the document states the export.
    pub fn has(&self, name: &str) -> bool { self.items.iter().any(|(key, _)| *key == name) }
    /// 📋️ The exports in stating order.
    pub fn items(&self) -> &[(&'a str, &'a Dict)] { &self.items }
    /// 🔢️ The number of exports.
    pub fn len(&self) -> usize { self.items.len() }
    /// 🪫️ True without exports.
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    /// 🏷️ The export names as a set.
    pub fn names(&self) -> HashSet<String> { self.items.iter().map(|(name, _)| (*name).to_owned()).collect() }
}

/// 📤️ The exports a document states.
pub fn exports_of(document: &Dict) -> Exports<'_> {
    let mut items: Vec<(&str, &Dict)> = Vec::new();
    let root_object = document.get("type").is_some_and(|kind| kind.is_str("object")) || (!document.has("type") && is_dict(document.get("properties")).is_some());
    if let Some(Value::Str(title)) = document.get("title") { if root_object && is_export_name(title) { items.push((title, document)); } }
    for container in ["$defs", "definitions"] {
        for (name, definition) in as_dict(document.get(container)).js_entries() {
            if is_export_name(name) && !items.iter().any(|(key, _)| key == name) { items.push((name, as_dict(Some(definition)))); }
        }
    }
    Exports { items }
}

fn url_path(identifier: &str) -> String {
    let without_fragment = identifier.split('#').next().unwrap_or("");
    let scheme_end = without_fragment.char_indices().find(|(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))).filter(|(at, c)| *c == ':' && *at > 0 && without_fragment.chars().next().is_some_and(|first| first.is_ascii_alphabetic()));
    let without_scheme = match scheme_end { Some((at, _)) => &without_fragment[at + 1..], None => without_fragment };
    let without_authority = match without_scheme.strip_prefix("//") { Some(rest) => { let end = rest.find(['/', '?']).unwrap_or(rest.len()); &rest[end..] } None => without_scheme };
    without_authority.split('?').next().unwrap_or("").to_owned()
}

/// 🏷️ `https://…/s/stdio/csv/rfc4180/any/diff.json` to `stdioCsvRfc4180AnyDiffGuard`: the document's own `$id` path names its guard helpers.
pub fn helper_prefix(document_id: Option<&Value>) -> String {
    let Some(Value::Str(identifier)) = document_id else { return "schemaGuard".to_owned() };
    let path = url_path(identifier);
    let path = path.strip_suffix(".json").unwrap_or(&path);
    let mut parts: Vec<String> = path.split('/').filter(|part| !part.is_empty()).map(|part| part.chars().filter(char::is_ascii_alphanumeric).collect()).collect();
    if parts.len() > 2 && (parts[0] == "s" || parts[0] == "app") { parts.remove(0); }
    if parts.len() > 1 && parts.last().is_some_and(|last| last == "schema") { parts.pop(); }
    if parts.is_empty() || parts[0].is_empty() { return "schemaGuard".to_owned(); }
    let first = &parts[0];
    let head = format!("{}{}", first[..1].to_lowercase(), &first[1..]);
    let rest: String = parts[1..].iter().map(|part| if part.is_empty() { String::new() } else { format!("{}{}", part[..1].to_uppercase(), &part[1..]) }).collect();
    format!("{head}{rest}Guard")
}

/// 📦️ The module specifier under which each leaf of the framework is imported across packages.
pub fn framework_specifiers(root: &str, manifests: &[String]) -> HashMap<String, String> {
    let mut found: HashMap<String, String> = HashMap::new();
    let reexport = regex(r#"\bfrom\s+"(\.[^"]+)""#, "u");
    for manifest_path in manifests {
        let Some(Value::Obj(manifest)) = read_text(&paths::join(&[root, manifest_path])).and_then(|text| parse_json(&text)) else { continue };
        let (Some(Value::Str(name)), Some(Value::Obj(exports))) = (manifest.get("name"), manifest.get("exports")) else { continue };
        let directory = paths::resolve(root, &paths::dirname(manifest_path));
        for (key, target) in exports.js_entries() {
            let Value::Str(target) = target else { continue };
            let specifier = if key == "." { name.clone() } else { format!("{name}/{}", key.strip_prefix("./").unwrap_or(key)) };
            let entry = paths::resolve(&directory, target);
            found.entry(entry.clone()).or_insert_with(|| specifier.clone());
            let Some(text) = read_text(&entry) else { continue };
            for matched in reexport.find_iter(&text) {
                let real = paths::resolve(&paths::dirname(&entry), matched.group(&text, 1).unwrap_or(""));
                found.entry(real).or_insert_with(|| specifier.clone());
            }
        }
    }
    found
}

/// 🔨️ Every schema document of the indexed scopes, by `$id` and by file, so a `$ref` into another document finds that document's TypeScript leaf.
pub fn build_owner_index(root: &str, catalog: &SchemaCatalog) -> HashMap<String, Rc<Owner>> {
    let mut index: HashMap<String, Rc<Owner>> = HashMap::new();
    let specifiers = framework_specifiers(root, &catalog.manifests);
    let mut add = |path: &str, leaf: String, shared: bool| {
        let Some(document) = catalog.store.read(path) else { return };
        let exports = exports_of(&document);
        let title = match document.get("title") { Some(Value::Str(title)) if exports.has(title) => Some(title.clone()), _ => None };
        let specifier = if shared { specifiers.get(&leaf).cloned() } else { None };
        let owner = Rc::new(Owner { ts: leaf, exports: exports.names(), root: title, shared, document: Some(document.clone()), specifier });
        if let Some(Value::Str(id)) = document.get("$id") { index.insert(id.clone(), owner.clone()); }
        index.insert(format!("file:{}", paths::resolve(root, path)), owner);
    };
    for module in INDEXED_SCOPES.iter().flat_map(|scope| catalog.modules(scope)) {
        for path in catalog.documents(&module) { add(&path, leaf_path(root, &module, &facet_of(&module, &path), "🟦️typescript"), module.starts_with(FRAMEWORK_SCOPE)); }
    }
    for path in catalog.extra_documents() {
        let directory = &path[..path.rfind('/').unwrap_or(0)];
        add(path, paths::join(&[root, directory, leaf_name("🟦️typescript")]), path.starts_with(FRAMEWORK_SCOPE));
    }
    index
}

/// 🔤️ True when `text` holds only JavaScript white space.
pub fn blank(text: &str) -> bool { text.chars().all(is_js_space) }
