//! ✍️ Applies the parsers one projection run settled for a leaf to the files of its module tree: appends them to the leaf or to the parser folder of their component, restates them in the file that defines them, moves fresh ones out of the leaf, supplies the imports every file needs (a parser is imported from the file that holds it, never through the leaf) and drops the imports a move left unused.
//! @see ../🟦️.ts
//! @see ../✍️leaf-writer/🟦️.ts

use crate::declared_types::{existing_helper, imports_parser, parser_range};
use crate::documents::{exists, paths, portable, SourceStore};
use crate::guard_helpers::{helpers_block, refresh_helpers, with_closed_helper, PARSER_REGION, PARSER_REGION_END};
use crate::json_text::{code_point_order, escape_regexp, json_string, regex, trim, trim_end, Failure, Ordered};
use crate::parser_files::{append_parsers, identifiers_of, import_statements, owns_parser, parser_file_text, prune_imports, specifier_between, symbol_table, without_module_lines, Binding, ParserFiles, ParserHomes};
use crate::parser_render::parser_key_parts;
use std::collections::{HashMap, HashSet};

const HELPER_NAMES: [&str; 11] = ["Refusal", "Object", "Closed", "ExactObject", "Array", "String", "Boolean", "Number", "Integer", "Member", "Constant"];

const IMPORT_LINE: &str = r#"^import\s+(type\s+)?\{([^}]*)\}\s*from\s*"([^"\n]+)";?[ \t]*\n?"#;

fn retarget_parsers(file: &str, source: &str, moved: &HashMap<String, (String, String)>) -> String {
    let mut additions: Ordered<Vec<String>> = Ordered::new();
    let item_pattern = regex(r"^(?:type\s+)?(parse[A-Z][A-Za-z0-9]*)(?:\s+as\s+[\w$]+)?$", "u");
    let next = regex(IMPORT_LINE, "gmu").replace_all(source, &mut |found| {
        let whole = found.text(source);
        let kind = found.group(source, 1);
        let list = found.group(source, 2).unwrap_or("");
        let spec = found.group(source, 3).unwrap_or("");
        if !spec.starts_with('.') { return whole.to_owned(); }
        let mut kept: Vec<String> = Vec::new();
        for item in list.split(',').map(trim).filter(|value| !value.is_empty()) {
            let target = item_pattern.find_at(item, 0).and_then(|matched| matched.group(item, 1).map(str::to_owned)).and_then(|name| moved.get(&name));
            let Some(target) = target else { kept.push(item.to_owned()); continue };
            if paths::resolve(&paths::dirname(file), spec) != target.0 { kept.push(item.to_owned()); continue; }
            if file == target.1 { continue; }
            let key = format!("{}\u{0}{}", kind.unwrap_or(""), specifier_between(file, &target.1));
            match additions.get_mut(&key) { Some(names) => names.push(item.to_owned()), None => additions.insert(&key, vec![item.to_owned()]) }
        }
        let count = list.split(',').filter(|value| !trim(value).is_empty()).count();
        if kept.len() == count { whole.to_owned() } else if kept.is_empty() { String::new() } else { format!("import {}{{ {} }} from \"{spec}\";\n", kind.unwrap_or(""), kept.join(", ")) }
    });
    let lines = additions.iter().map(|(key, names)| { let (kind, spec) = key.split_once('\u{0}').unwrap_or(("", key)); format!("import {kind}{{ {} }} from \"{spec}\";", names.join(", ")) }).collect::<Vec<_>>().join("\n");
    with_imports(&next, &lines)
}

fn binding_item(name: &str, binding: &str) -> String { if binding == format!("parse{name}") { binding.to_owned() } else { format!("parse{name} as {binding}") } }

/// 🔗️ The import statements of the parsers that sibling documents declare, one per file that holds them (a framework leaf by its package specifier).
pub fn import_lines(target: &str, wanted: &Ordered<Ordered<String>>, specifiers: &HashMap<String, String>, homes: &ParserHomes<'_>, current: &str) -> String {
    let mut by_file: Ordered<Ordered<String>> = Ordered::new();
    let existing = regex(r#"^import\s*\{([^}]*)\}\s*from\s*["']([^"'\n]+)["'];?"#, "gmu").find_iter(current);
    for (owner, names) in wanted.iter() {
        for (name, binding) in names.iter() {
            let file = homes.home(owner, name);
            let spec = specifiers.get(&file).cloned().unwrap_or_else(|| specifier_between(target, &file));
            let item = binding_item(name, binding);
            if existing.iter().any(|found| found.group(current, 2) == Some(spec.as_str()) && found.group(current, 1).unwrap_or("").split(',').any(|part| trim(part) == item)) { continue; }
            if !by_file.contains(&file) { by_file.insert(&file, Ordered::new()); }
            if let Some(group) = by_file.get_mut(&file) { group.insert(name, binding.clone()); }
        }
    }
    let mut files: Vec<&String> = by_file.keys().collect();
    files.sort_by(|a, b| code_point_order(a, b));
    files.iter().map(|file| {
        let mut rows: Vec<(&String, &String)> = by_file.get(file).map(|group| group.iter().collect()).unwrap_or_default();
        rows.sort_by(|a, b| code_point_order(a.0, b.0));
        let spec = specifiers.get(*file).cloned().unwrap_or_else(|| specifier_between(target, file));
        format!("import {{ {} }} from {};", rows.iter().map(|(name, binding)| binding_item(name, binding)).collect::<Vec<_>>().join(", "), json_string(&spec, false))
    }).collect::<Vec<_>>().join("\n")
}

fn bind_foreign_imports(target: &str, source: &str, wanted: &Ordered<Ordered<String>>, specifiers: &HashMap<String, String>, homes: &ParserHomes<'_>) -> String {
    let mut bindings: HashMap<String, HashMap<String, String>> = HashMap::new();
    for (owner, names) in wanted.iter() {
        for (name, binding) in names.iter() {
            let home = homes.home(owner, name);
            let spec = specifiers.get(&home).cloned().unwrap_or_else(|| specifier_between(target, &home));
            bindings.entry(spec).or_default().insert(name.clone(), binding.clone());
        }
    }
    let name_pattern = regex(r"^\s*parse([A-Z][A-Za-z0-9]*)\s*$", "u");
    regex(r#"^import\s*\{([^}]*)\}\s*from\s*(["'])([^"'\n]+)\2;?"#, "gmu").replace_all(source, &mut |found| {
        let whole = found.text(source);
        let spec = found.group(source, 3).unwrap_or("");
        let Some(names) = bindings.get(spec) else { return whole.to_owned() };
        let items: Vec<String> = found.group(source, 1).unwrap_or("").split(',').map(|item| {
            let name = name_pattern.find_at(item, 0).and_then(|matched| matched.group(item, 1).map(str::to_owned));
            match name.and_then(|name| names.get(&name).map(|binding| binding_item(&name, binding))) { Some(text) => text, None => trim(item).to_owned() }
        }).collect();
        format!("import {{ {} }} from {};", items.join(", "), json_string(spec, false))
    })
}

/// 📥️ `source` with `lines` after its leading doc comment (or in front of it when it has none).
pub fn with_imports(source: &str, lines: &str) -> String {
    if lines.is_empty() { return source.to_owned(); }
    if source.starts_with("/**") {
        if let Some(end) = source.find("*/") {
            let cut = source[end..].find('\n').map_or(0, |offset| end + offset + 1);
            return format!("{}{lines}\n{}", &source[..cut], &source[cut..]);
        }
    }
    format!("{lines}\n{source}")
}

fn drop_duplicate_type(source: String, name: &str) -> String {
    let escaped = escape_regexp(name);
    let declarations = regex(&format!(r"^\s*(?:export\s+)?(?:interface|type)\s+{escaped}\b"), "gm").find_iter(&source).len();
    if declarations <= 1 { return source; }
    match regex(&format!(r"^export type {escaped}\b[^\n]*;\n\n?"), "m").find_at(&source, 0) { Some(duplicate) => format!("{}{}", &source[..duplicate.start], &source[duplicate.end..]), None => source }
}

/// 🔤️ `source` with the projected parser `name` replaced by `text`, in the place it already has.
pub fn restate_parser(source: &str, name: &str, text: &str, path: &str) -> Result<String, Failure> {
    let Some((start, end)) = parser_range(source, name) else { return Err(Failure::new(format!("parse{name} is not a projected function in {path}"), format!("parse{name} ist keine projizierte Funktion in {path}"))) };
    Ok(drop_duplicate_type(format!("{}{text}{}", &source[..start], &source[end..]), name))
}

/// 📝️ The edits of one leaf: collected while the run settles, written by `finish`. A report run (`apply` false) only learns which files it would touch.
pub struct LeafWriter<'a> {
    sources: &'a SourceStore,
    root: &'a str,
    leaf: String,
    helper: String,
    apply: bool,
    specifiers: &'a HashMap<String, String>,
    homes: &'a ParserHomes<'a>,
    files: ParserFiles<'a>,
    working: HashMap<String, String>,
    parsers: Ordered<Vec<String>>,
    leaf_blocks: Vec<String>,
    foreign: Ordered<Ordered<Ordered<String>>>,
    placed: Ordered<String>,
    taken: Vec<String>,
    touched: Vec<String>,
    closed: bool,
}

impl<'a> LeafWriter<'a> {
    /// 🆕️ The writer of one leaf.
    pub fn new(sources: &'a SourceStore, root: &'a str, leaf: &str, helper: &str, apply: bool, specifiers: &'a HashMap<String, String>, homes: &'a ParserHomes<'a>) -> LeafWriter<'a> {
        LeafWriter { sources, root, leaf: leaf.to_owned(), helper: helper.to_owned(), apply, specifiers, homes, files: homes.files(leaf), working: HashMap::new(), parsers: Ordered::new(), leaf_blocks: Vec::new(), foreign: Ordered::new(), placed: Ordered::new(), taken: Vec::new(), touched: Vec::new(), closed: false }
    }

    fn text(&self, file: &str) -> String { self.working.get(file).cloned().unwrap_or_else(|| self.sources.read(file).to_string()) }

    fn touch(&mut self, file: &str) { if !self.touched.iter().any(|known| known == file) { self.touched.push(file.to_owned()); } }

    fn note(&mut self, home: &str, keys: &[(String, String)]) {
        for (key, binding) in keys {
            let (owner, callee) = parser_key_parts(key);
            let text = self.text(home);
            if owner == self.leaf || (*binding == format!("parse{callee}") && (owns_parser(&text, callee) || imports_parser(&text, callee))) { continue; }
            if !self.foreign.contains(home) { self.foreign.insert(home, Ordered::new()); }
            let Some(by_owner) = self.foreign.get_mut(home) else { continue };
            if !by_owner.contains(owner) { by_owner.insert(owner, Ordered::new()); }
            if let Some(names) = by_owner.get_mut(owner) { names.insert(callee, binding.clone()); }
        }
    }

    /// ➕️ Adds a type declaration block to the leaf.
    pub fn add_type(&mut self, block: &str) {
        let leaf = self.leaf.clone();
        self.touch(&leaf);
        self.leaf_blocks.push(block.to_owned());
    }

    /// 📍️ Adds a new parser to the place its component gives it.
    pub fn add(&mut self, name: &str, text: &str, foreign: &[(String, String)], closed: bool) {
        let home = self.files.placement_of(name);
        self.placed.insert(name, home.clone());
        self.touch(&home);
        self.closed = self.closed || closed;
        if home == self.leaf { self.leaf_blocks.push(text.to_owned()); } else {
            match self.parsers.get_mut(&home) { Some(list) => list.push(text.to_owned()), None => self.parsers.insert(&home, vec![text.to_owned()]) }
        }
        self.note(&home, foreign);
    }

    /// 📄️ Replaces a parser in the file that defines it (the leaf when only a re-export names it).
    pub fn restate(&mut self, name: &str, text: &str, foreign: &[(String, String)], closed: bool) -> Result<(), Failure> {
        let file = self.files.defining_file(name).unwrap_or_else(|| self.leaf.clone());
        self.placed.insert(name, file.clone());
        self.touch(&file);
        self.closed = self.closed || closed;
        if self.apply {
            let restated = restate_parser(&self.text(&file), name, text, &portable(self.root, &file))?;
            self.working.insert(file.clone(), restated);
        }
        self.note(&file, foreign);
        Ok(())
    }

    /// 🆕️ Moves the fresh parsers of the leaf that belong to a component folder into it, verbatim and in the order of the leaf.
    pub fn distribute(&mut self, names: &[String]) {
        for name in names {
            let home = self.files.placement_of(name);
            let source = self.text(&self.leaf.clone());
            let range = parser_range(&source, name);
            let Some((start, end)) = range else { continue };
            if home == self.leaf { continue; }
            self.placed.insert(name, home.clone());
            let leaf = self.leaf.clone();
            self.touch(&leaf);
            self.touch(&home);
            if !self.apply { continue; }
            let text = source[start..end].to_owned();
            let skip = if source.as_bytes().get(end) == Some(&b'\n') { end + 1 } else { end };
            self.working.insert(leaf, format!("{}{}", &source[..start], &source[skip..]));
            match self.parsers.get_mut(&home) { Some(list) => list.push(text.clone()), None => self.parsers.insert(&home, vec![text.clone()]) }
            self.taken.push(text);
        }
    }

    /// ⬆️ Moves existing callees into the leaf when a new leaf caller would otherwise import its own helper consumer.
    pub fn promote(&mut self, names: &[String]) -> Result<(), Failure> {
        let mut moved: HashMap<String, (String, String)> = HashMap::new();
        for name in names {
            let Some(from) = self.files.defining_file(name) else { continue };
            if from == self.leaf { continue; }
            let current = self.text(&from);
            let Some((start, end)) = parser_range(&current, name) else { return Err(Failure::new(format!("The current parser cannot be moved: {name}"), format!("Der aktuelle Parser kann nicht verschoben werden: {name}"))) };
            let text = current[start..end].to_owned();
            self.working.insert(from.clone(), format!("{}{}", &current[..start], &current[end..]));
            self.leaf_blocks.push(text);
            self.placed.insert(name, self.leaf.clone());
            let leaf = self.leaf.clone();
            self.touch(&from);
            self.touch(&leaf);
            moved.insert(format!("parse{name}"), (from, leaf));
        }
        if moved.is_empty() { return Ok(()); }
        let table: HashMap<String, Binding> = moved.iter().map(|(name, target)| (name.clone(), Binding { from: target.1.clone(), is_type: false })).collect();
        let mut moved_names: Vec<&String> = moved.keys().collect();
        moved_names.sort();
        for file in self.sources.tree(&self.leaf).iter() {
            let current = self.text(file);
            let mut next = retarget_parsers(file, &current, &moved);
            let referenced = identifiers_of(&without_module_lines(&next), false);
            let wanted: Vec<String> = moved_names.iter().filter(|name| referenced.contains(**name)).map(|name| (*name).clone()).collect();
            next = with_imports(&next, &import_statements(file, &next, &wanted, &table, &HashSet::new()).join("\n"));
            if next != current { self.working.insert(file.clone(), next); self.touch(file); }
        }
        Ok(())
    }

    fn helpers_missing(&self) -> Result<bool, Failure> {
        let text = self.text(&self.leaf);
        if !text.contains(PARSER_REGION) { return Ok(true); }
        Ok(self.closed && with_closed_helper(&text, &self.helper)? != text)
    }

    /// 🏁️ Writes every edited file (when applying) and returns the repository-relative paths that were or would be touched.
    pub fn finish(&mut self) -> Result<Vec<String>, Failure> {
        if !self.parsers.is_empty() && self.helpers_missing()? { let leaf = self.leaf.clone(); self.touch(&leaf); }
        if self.apply && !self.touched.is_empty() { self.write()?; }
        Ok(self.touched.iter().map(|file| portable(self.root, file)).collect())
    }

    fn lines(&self, table: &HashMap<String, Binding>, file: &str, current: &str, texts: &[String]) -> String {
        let empty: Ordered<Ordered<String>> = Ordered::new();
        let wanted = self.foreign.get(file).unwrap_or(&empty);
        let provided: HashSet<String> = wanted.iter().flat_map(|(_, names)| names.iter().map(|(_, binding)| binding.clone()).collect::<Vec<_>>()).collect();
        let mentioned: Vec<String> = identifiers_of(&texts.join("\n"), false).into_iter().collect();
        let own = import_statements(file, current, &mentioned, table, &provided);
        let foreign = import_lines(file, wanted, self.specifiers, self.homes, current);
        own.into_iter().chain(if foreign.is_empty() { None } else { Some(foreign) }).collect::<Vec<_>>().join("\n")
    }

    fn write(&mut self) -> Result<(), Failure> {
        let leaf = self.leaf.clone();
        let relative_leaf = portable(self.root, &leaf);
        let mut leaf_text = self.text(&leaf);
        if leaf_text.contains(PARSER_REGION) {
            if existing_helper(&leaf_text).as_deref() != Some(self.helper.as_str()) { return Err(Failure::new(format!("the guard prefix of {relative_leaf} is not {}", self.helper), format!("das Wächterpräfix von {relative_leaf} ist nicht {}", self.helper))); }
            let start = leaf_text.find(PARSER_REGION).unwrap_or(0);
            if !leaf_text[start..].contains(PARSER_REGION_END) { return Err(Failure::new(format!("the helper block of {relative_leaf} is unclosed"), format!("der Helferblock von {relative_leaf} ist nicht geschlossen"))); }
            leaf_text = refresh_helpers(&leaf_text, &self.helper)?;
        } else if !self.leaf_blocks.is_empty() || !self.parsers.is_empty() { self.leaf_blocks.insert(0, helpers_block(&self.helper)); }
        let mut table = symbol_table(self.sources, &self.files.files());
        for (name, home) in self.placed.iter() { table.insert(format!("parse{name}"), Binding { from: home.clone(), is_type: false }); }
        for suffix in HELPER_NAMES { table.insert(format!("{}{suffix}", self.helper), Binding { from: leaf.clone(), is_type: false }); }
        let block = trim_end(&self.leaf_blocks.join("\n")).to_owned();
        if !block.is_empty() { leaf_text = format!("{}\n\n{block}\n", trim_end(&leaf_text)); }
        let empty: Ordered<Ordered<String>> = Ordered::new();
        leaf_text = bind_foreign_imports(&leaf, &leaf_text, self.foreign.get(&leaf).unwrap_or(&empty), self.specifiers, self.homes);
        leaf_text = with_imports(&leaf_text, &self.lines(&table, &leaf, &leaf_text, &self.leaf_blocks));
        leaf_text = prune_imports(&leaf_text, &identifiers_of(&self.taken.join("\n"), true));
        let mut staged: Vec<(String, String)> = Vec::new();
        for (file, texts) in self.parsers.iter() {
            let current = self.sources.read(file);
            let joined = trim_end(&texts.join("\n")).to_owned();
            let base = if exists(file) && !current.is_empty() { append_parsers(&current, &joined) } else { parser_file_text(&joined) };
            let next = bind_foreign_imports(file, &base, self.foreign.get(file).unwrap_or(&empty), self.specifiers, self.homes);
            let imports = self.lines(&table, file, &next, texts);
            staged.push((file.clone(), with_imports(&next, &imports)));
        }
        let mut others: Vec<(String, String)> = Vec::new();
        for (file, wanted) in self.foreign.iter() {
            if *file == leaf || self.parsers.contains(file) { continue; }
            let current = bind_foreign_imports(file, &self.text(file), wanted, self.specifiers, self.homes);
            let imports = self.lines(&table, file, &current, std::slice::from_ref(&current));
            others.push((file.clone(), with_imports(&current, &imports)));
        }
        for (file, text) in staged.into_iter().chain(others) { self.working.insert(file, text); }
        self.working.insert(leaf, leaf_text);
        for file in self.touched.clone() {
            let Some(text) = self.working.get(&file) else { continue };
            self.sources.write(&file, text).map_err(|error| Failure::new(format!("cannot write {}: {error}", portable(self.root, &file)), format!("{} kann nicht geschrieben werden: {error}", portable(self.root, &file))))?;
        }
        Ok(())
    }
}
