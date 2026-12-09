//! 📍️ Where the projected parsers of a schema leaf live: in the leaf itself, or in the `🚪️parsers` folder next to the file that declares the type of the export, so a leaf split into component files keeps one parser file per component. The leaf re-exports nothing: whoever needs a parser imports it from the file that holds it, and a parser stays in the leaf wherever a folder would close an import cycle with the leaf's guard helpers.
//! @see ../🟦️.ts
//! @see ../📍️parser-files/🟦️.ts

use crate::documents::{paths, SourceStore};
use crate::declared_types::parser_range;
use crate::guard_helpers::{PARSER_REGION, PARSER_REGION_END};
use crate::json_text::{code_point_order, escape_regexp, regex, trim};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// 🚪️ The folder, next to a file that declares types, that holds the parsers projected for them.
pub const PARSER_DIRECTORY: &str = "🚪️parsers";

const TYPESCRIPT_LEAF: &str = "🟦️.ts";

/// 🔎️ True when the file itself exports `parse<name>` (a re-export from elsewhere does not count).
pub fn owns_parser(source: &str, name: &str) -> bool { regex(&format!(r"^export\s+(?:(?:async\s+)?function|const|let)\s+parse{}\b", escape_regexp(name)), "m").is_match(source) }

/// 🔢️ True when the file itself declares the type `name` (a re-export from elsewhere does not count).
pub fn declares_here(source: &str, name: &str) -> bool { regex(&format!(r"^\s*(?:export\s+)?(?:declare\s+)?(?:interface|type|const|class)\s+{}\b", escape_regexp(name)), "m").is_match(source) }

/// 🔤️ The parsers a file exports, in file order.
pub fn owned_parser_names(source: &str) -> Vec<String> {
    let found = regex(r"^export\s+(?:(?:async\s+)?function|const|let)\s+parse([A-Z][A-Za-z0-9]*)\b", "gmu");
    found.find_iter(source).iter().map(|matched| matched.group(source, 1).unwrap_or("").to_owned()).collect()
}

/// 🧭️ The file path a specifier names from `from`, always with a leading `./` or `../`.
pub fn specifier_between(from: &str, to: &str) -> String {
    let path = paths::relative(&paths::dirname(from), to);
    if path.starts_with('.') { path } else { format!("./{path}") }
}

/// 📌️ Which parsers of a leaf stay in it whatever their component says.
#[derive(Clone)]
pub enum Pin { None, All, Names(Rc<HashSet<String>>) }

impl Pin {
    fn holds(&self, name: &str) -> bool { match self { Pin::None => false, Pin::All => true, Pin::Names(names) => names.contains(name) } }
}

/// 🗃️ The files of one leaf that may hold its parsers, and where each parser belongs: the file that already defines it, else the parser folder of the file that declares its type, else the leaf (always the leaf for a pinned parser).
pub struct ParserFiles<'a> { sources: &'a SourceStore, /** 🍃️ The leaf. */ pub leaf: String, pinned: Pin }

impl<'a> ParserFiles<'a> {
    /// 🆕️ The files of one leaf.
    pub fn new(sources: &'a SourceStore, leaf: &str, pinned: Pin) -> ParserFiles<'a> { ParserFiles { sources, leaf: leaf.to_owned(), pinned } }

    /// 📚️ The files of the leaf's own document.
    pub fn files(&self) -> Rc<Vec<String>> { self.sources.owned(&self.leaf) }

    /// 🏠️ The file that defines the parser, if any.
    pub fn defining_file(&self, name: &str) -> Option<String> { self.files().iter().find(|file| owns_parser(&self.sources.read(file), name)).cloned() }

    /// 🔢️ The file that declares the type.
    pub fn type_file(&self, name: &str) -> String { self.files().iter().find(|file| declares_here(&self.sources.read(file), name)).cloned().unwrap_or_else(|| self.leaf.clone()) }

    /// 📍️ Where a new parser of this name goes.
    pub fn placement_of(&self, name: &str) -> String {
        let file = self.type_file(name);
        if file == self.leaf || self.pinned.holds(name) { self.leaf.clone() } else { paths::join(&[&paths::dirname(&file), PARSER_DIRECTORY, TYPESCRIPT_LEAF]) }
    }

    /// 🏡️ The file a parser lives in; a parser the leaf holds but a run is `moving` out of it belongs where a new one would go.
    pub fn home_of(&self, name: &str, moving: &HashSet<String>) -> String {
        let defined = self.defining_file(name);
        if self.pinned.holds(name) { return self.leaf.clone(); }
        match defined { Some(file) if file != self.leaf || !moving.contains(name) => file, _ => self.placement_of(name) }
    }
}

/// ▶️ The file a parser lives in, for any leaf of a run: importers name this file, never the leaf. A shared leaf keeps every parser itself.
pub struct ParserHomes<'a> { sources: &'a SourceStore, pins: HashMap<String, Rc<HashSet<String>>>, shared: HashSet<String>, moving: HashMap<String, HashSet<String>> }

impl<'a> ParserHomes<'a> {
    /// 🆕️ The homes of one run.
    pub fn new(sources: &'a SourceStore, pins: HashMap<String, Rc<HashSet<String>>>, shared: HashSet<String>, moving: HashMap<String, HashSet<String>>) -> ParserHomes<'a> { ParserHomes { sources, pins, shared, moving } }

    /// 📚️ The files of one leaf under the pins of the run.
    pub fn files(&self, leaf: &str) -> ParserFiles<'a> {
        let pin = if self.shared.contains(leaf) { Pin::All } else { self.pins.get(leaf).map_or(Pin::None, |names| Pin::Names(names.clone())) };
        ParserFiles::new(self.sources, leaf, pin)
    }

    /// 🏡️ The file one parser of one leaf lives in.
    pub fn home(&self, leaf: &str, name: &str) -> String { self.files(leaf).home_of(name, self.moving.get(leaf).unwrap_or(&HashSet::new())) }
}

fn call_names(text: &str) -> Vec<String> {
    let calls = regex(r"\bparse([A-Z][A-Za-z0-9]*)\(", "gu");
    calls.find_iter(text).iter().map(|matched| matched.group(text, 1).unwrap_or("").to_owned()).collect()
}

/// 📌️ The parsers of one leaf that must stay in the leaf because a parser folder would close an import cycle: folders import the leaf's guard helpers, so the leaf may not import a folder.
pub fn pinned_parsers(sources: &SourceStore, leaf: &str, names: &[String], local: &HashMap<String, HashSet<String>>, moving: &HashSet<String>) -> Rc<HashSet<String>> {
    let files = ParserFiles::new(sources, leaf, Pin::None);
    let text = sources.read(leaf);
    let region = text.find(PARSER_REGION);
    let called = identifiers_of(&without_module_lines(&text[..region.unwrap_or(text.len())]), false);
    let known: HashSet<&str> = names.iter().map(String::as_str).collect();
    let callees = |name: &str| -> Vec<String> {
        if let Some(rendered) = local.get(name) { return rendered.iter().filter(|callee| known.contains(callee.as_str())).cloned().collect(); }
        let Some(file) = files.defining_file(name) else { return Vec::new() };
        let source = sources.read(&file);
        match parser_range(&source, name) { None => Vec::new(), Some((start, end)) => call_names(&source[start..end]).into_iter().filter(|callee| callee != name && known.contains(callee.as_str())).collect() }
    };
    let mut pinned: HashSet<String> = names.iter().filter(|name| files.type_file(name) == leaf || called.contains(&format!("parse{name}"))).cloned().collect();
    let home = |name: &str| files.home_of(name, moving);
    let mut changed = true;
    while changed {
        changed = false;
        for name in pinned.clone() { for callee in callees(&name) { if pinned.insert(callee) { changed = true; } } }
        let mut edges: HashMap<String, HashSet<String>> = HashMap::new();
        for name in names {
            if pinned.contains(name) { continue; }
            for callee in callees(name) { if !pinned.contains(&callee) && home(&callee) != home(name) { edges.entry(home(name)).or_default().insert(home(&callee)); } }
        }
        let closes = |from: &str| -> bool {
            let mut seen: HashSet<String> = HashSet::new();
            let mut stack: Vec<String> = edges.get(from).map(|set| set.iter().cloned().collect()).unwrap_or_default();
            while let Some(at) = stack.pop() {
                if at == from { return true; }
                if seen.insert(at.clone()) { if let Some(next) = edges.get(&at) { stack.extend(next.iter().cloned()); } }
            }
            false
        };
        for name in names { if !pinned.contains(name) && closes(&home(name)) { pinned.insert(name.clone()); changed = true; } }
    }
    Rc::new(pinned)
}

const HEADER: &str = "/** 🚪️ The typed `parse<Export>` entry points projected from the schema for the types declared next to this folder.\n * @see ../🟦️.ts\n */\n";

/// 📄️ A new parser file: its header and the parsers inside the parser region.
pub fn parser_file_text(parsers: &str) -> String { format!("{HEADER}\n{PARSER_REGION}\n{parsers}\n{PARSER_REGION_END}\n") }

/// ➕️ `parsers` appended to the parser region of a parser file (inside it, before its end marker).
pub fn append_parsers(source: &str, parsers: &str) -> String {
    let end = source.rfind(PARSER_REGION_END);
    let Some(region) = source.find(PARSER_REGION) else { return format!("{}\n\n{PARSER_REGION}\n{parsers}\n{PARSER_REGION_END}\n", crate::json_text::trim_end(source)) };
    match end { Some(end) if end >= region => format!("{}\n\n{parsers}\n{}", crate::json_text::trim_end(&source[..end]), &source[end..]), _ => format!("{}\n\n{parsers}\n", crate::json_text::trim_end(source)) }
}

/// 🔗️ Where a name comes from: the file (or bare specifier) that exports it, and whether it is a type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding { pub from: String, pub is_type: bool }

fn exported_pattern() -> Rc<semio_framework_repo_js_regex::Regex> { regex(r"^export\s+(?:declare\s+)?(?:abstract\s+)?(interface|type|const|let|var|class|enum|(?:async\s+)?function)\s+([A-Za-z_$][\w$]*)", "gmu") }
fn declared_pattern() -> Rc<semio_framework_repo_js_regex::Regex> { regex(r"^(?:export\s+)?(?:declare\s+)?(?:abstract\s+)?(?:interface|type|const|let|var|class|enum|(?:async\s+)?function)\s+([A-Za-z_$][\w$]*)", "gmu") }
fn imports_pattern() -> Rc<semio_framework_repo_js_regex::Regex> { regex(r#"^import\s+(type\s+)?\{([^}]*)\}\s*from\s*"([^"\n]+)";?[ \t]*\n?"#, "gmu") }

/// 📤️ The names a file exports by declaration, each marked as a type or a value.
pub fn exported_names(source: &str) -> Vec<(String, bool)> {
    let mut found: Vec<(String, bool)> = Vec::new();
    for matched in exported_pattern().find_iter(source) {
        let name = matched.group(source, 2).unwrap_or("").to_owned();
        let kind = matched.group(source, 1).unwrap_or("");
        let is_type = kind == "interface" || kind == "type";
        match found.iter_mut().find(|(known, _)| *known == name) { Some(slot) => slot.1 = is_type, None => found.push((name, is_type)) }
    }
    found
}

/// 📥️ The names a file imports under their own name, with the specifier and whether the import is type-only.
pub fn imported_names(source: &str) -> HashMap<String, (String, bool)> {
    let mut found = HashMap::new();
    for matched in imports_pattern().find_iter(source) {
        for item in matched.group(source, 2).unwrap_or("").split(',').map(trim).filter(|part| !part.is_empty()) {
            let inline = item.starts_with("type ");
            let name = regex(r"^type\s+", "u").replace_first(item, &mut |_| String::new());
            if !regex(r"\sas\s", "u").is_match(&name) { found.insert(name, (matched.group(source, 3).unwrap_or("").to_owned(), matched.group(source, 1).is_some() || inline)); }
        }
    }
    found
}

/// 🎚️ Every name a file declares or imports at its top level.
pub fn bound_names(source: &str) -> HashSet<String> {
    let mut names: HashSet<String> = declared_pattern().find_iter(source).iter().map(|matched| matched.group(source, 1).unwrap_or("").to_owned()).collect();
    names.extend(imported_names(source).into_keys());
    names
}

/// 🔣️ The table of the names the files of one module tree export (a declaration wins over an import of the same name).
pub fn symbol_table(sources: &SourceStore, files: &[String]) -> HashMap<String, Binding> {
    let mut table: HashMap<String, Binding> = HashMap::new();
    for file in files { for (name, is_type) in exported_names(&sources.read(file)) { table.entry(name).or_insert_with(|| Binding { from: file.clone(), is_type }); } }
    for file in files {
        for (name, (spec, is_type)) in imported_names(&sources.read(file)) {
            let from = if spec.starts_with('.') { paths::resolve(&paths::dirname(file), &spec) } else { spec };
            table.entry(name).or_insert(Binding { from, is_type });
        }
    }
    table
}

/// ✂️ The identifiers a text mentions; with `literals` false the contents of string and template literals are left out.
pub fn identifiers_of(text: &str, literals: bool) -> HashSet<String> {
    let stripped;
    let text = if literals { text } else {
        stripped = regex(r#""(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`"#, "gu").replace_all(text, &mut |_| "\"\"".to_owned());
        &stripped
    };
    let mut found = HashSet::new();
    let mut start: Option<usize> = None;
    for (at, c) in text.char_indices() {
        let word = c.is_ascii_alphanumeric() || c == '_' || c == '$';
        match start {
            None if c.is_ascii_alphabetic() || c == '_' || c == '$' => start = Some(at),
            Some(begin) if !word => { found.insert(text[begin..at].to_owned()); start = None; }
            _ => {}
        }
    }
    if let Some(begin) = start { found.insert(text[begin..].to_owned()); }
    found
}

/// 🧾️ A source without its import statements and its re-export statements.
pub fn without_module_lines(source: &str) -> String {
    let imports = imports_pattern().replace_all(source, &mut |_| String::new());
    regex(r#"^export\s+(?:type\s+)?\{[^}]*\}\s*from\s*"[^"\n]+";?[ \t]*\n?"#, "gmu").replace_all(&imports, &mut |_| String::new())
}

/// 🧩️ The import statements `file` needs for the table names that `names` mention and the file neither declares nor imports; `skip` names are provided elsewhere.
pub fn import_statements(file: &str, source: &str, names: &[String], table: &HashMap<String, Binding>, skip: &HashSet<String>) -> Vec<String> {
    let bound = bound_names(source);
    let mut groups: Vec<(String, std::collections::BTreeSet<String>)> = Vec::new();
    for name in names {
        let Some(binding) = table.get(name) else { continue };
        if bound.contains(name) || skip.contains(name) || binding.from == file { continue; }
        let target = if paths::is_absolute(&binding.from) { specifier_between(file, &binding.from) } else { binding.from.clone() };
        let key = format!("{target}\u{0}{}", if binding.is_type { "type " } else { "" });
        match groups.iter_mut().find(|(known, _)| *known == key) { Some(group) => { group.1.insert(name.clone()); } None => groups.push((key, std::iter::once(name.clone()).collect())) }
    }
    groups.sort_by(|a, b| code_point_order(&a.0, &b.0));
    groups.iter().map(|(key, set)| {
        let (spec, kind) = key.split_once('\u{0}').unwrap_or((key, ""));
        format!("import {kind}{{ {} }} from {};", set.iter().cloned().collect::<Vec<_>>().join(", "), crate::json_text::json_string(spec, false))
    }).collect()
}

/// 🧹️ `source` without the imported `candidates` that nothing in the file mentions any more.
pub fn prune_imports(source: &str, candidates: &HashSet<String>) -> String {
    let used = identifiers_of(&without_module_lines(source), true);
    let pattern = imports_pattern();
    let strip = regex(r"^type\s+", "u");
    let alias = regex(r"\s+as\s+", "u");
    let mut output = String::new();
    let mut last = 0;
    for matched in pattern.find_iter(source) {
        output.push_str(&source[last..matched.start]);
        last = matched.end;
        let whole = matched.text(source);
        let list = matched.group(source, 2).unwrap_or("");
        let items: Vec<&str> = list.split(',').map(trim).filter(|part| !part.is_empty()).collect();
        let kept: Vec<&str> = items.iter().copied().filter(|item| {
            let cleaned = strip.replace_first(item, &mut |_| String::new());
            let local = alias.split(&cleaned).last().map(|part| trim(&part).to_owned()).unwrap_or_default();
            !candidates.contains(&local) || used.contains(&local)
        }).collect();
        if kept.len() == items.len() { output.push_str(whole); }
        else if !kept.is_empty() { output.push_str(&format!("import {}{{ {} }} from \"{}\";\n", matched.group(source, 1).unwrap_or(""), kept.join(", "), matched.group(source, 3).unwrap_or(""))); }
    }
    output.push_str(&source[last..]);
    output
}
