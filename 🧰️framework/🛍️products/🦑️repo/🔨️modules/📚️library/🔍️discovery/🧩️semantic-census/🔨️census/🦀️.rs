//! 🔨️ The timestamp-free semantic census: members of every declared collection, the resolved consumer graph between them and exact
//! syntax-duplicate evidence. Port of `buildSemanticCensus`; progress is reported per walked file batch and every walk is cancellable.
//! @see ../🟦️.ts

use crate::paths::{basename, compare, dirname, entries, extname, is_file, join, length, real, relative, resolve};
use crate::scanners as text;
use crate::taxonomy::Model;
use semio_framework_io_ordered_json::Json;
use std::collections::{HashMap, HashSet};

const SKIP_DIRECTORIES: [&str; 11] = ["node_modules", "target", "dist", ".git", ".nx", ".cache", ".r", "vendor", "pkg", "storybook-static", "temp"];
const NON_PRODUCTION: [&str; 10] = ["🧪️tests", "tests", "test", "__tests__", "📚️examples", "🧪️examples", "examples", "fixtures", "🧫️fixtures", "🤖️generated"];
const OWNER_COLLECTIONS: [&str; 6] = ["🔌️plugins", "🛍️products", "🎛️apps", "🗿️artifacts", "🏅️standards", "🪆️subsets"];

/// 🛑️ Why the census ended early.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop { Cancelled, Failed(String) }

/// 📦️ The marked package facts the census reads.
#[derive(Clone, Debug)]
pub struct Package { pub package_rel: String, pub owner_rel: String, pub role: String, pub target: Option<String> }

/// ⚠️ One finding of the package scan.
#[derive(Clone, Debug)]
pub struct PackageProblem { pub kind: String, pub path: String, pub message: String }

/// ⚠️ One structured semantic finding.
#[derive(Clone, Debug)]
pub struct Problem { pub code: String, pub path: String, pub component: Option<String>, pub message: String }

/// 🔗️ One resolved source dependency between components.
#[derive(Clone, Debug)]
pub struct Edge { pub from: String, pub to: String, pub source: String, pub target: String, pub mechanism: &'static str, pub production: bool }

/// 🧬️ Exact-syntax duplicate evidence across components.
#[derive(Clone, Debug)]
pub struct Cluster { pub id: String, pub hash: String, pub components: Vec<String>, pub paths: Vec<String> }

/// 📊️ One maximally specific component.
#[derive(Clone, Debug)]
pub struct Record {
    pub id: String, pub current_path: String, pub collection_path: String, pub kind: String, pub responsibility: String, pub owner_ancestry: Vec<String>,
    pub language_mirrors: Vec<String>, pub packages: Vec<String>, pub provenance: &'static str, pub public_symbols: Vec<String>, pub schema_contracts: Vec<String>,
    pub static_imports: Vec<String>, pub runtime_mounts: Vec<String>, pub registrations: Vec<String>, pub reverse_dependencies: Vec<String>,
    pub production_consumers: Vec<String>, pub excluded_consumers: Vec<String>, pub current_owner: String, pub lowest_common_owner: Option<String>,
    pub disposition: &'static str, pub duplicate_clusters: Vec<String>, pub instructions: Vec<String>, pub generator_inputs: Vec<String>,
    pub tests: Vec<String>, pub runtime_surfaces: Vec<String>,
}

/// 🧰️ The complete census.
#[derive(Debug, Default)]
pub struct Census { pub records: Vec<Record>, pub edges: Vec<Edge>, pub problems: Vec<Problem>, pub duplicates: Vec<Cluster> }

struct Source { abs: String, rel: String, content: String, production: bool }

#[derive(Clone)]
struct Member {
    id: String, directory: String, kind: Option<String>, responsibility: Option<String>, generator: Option<String>,
    inference: Option<(usize, String)>, mutation: Option<(String, String)>, io: Option<(String, Option<String>)>, consumers: Vec<String>,
}

struct Draft {
    id: String, current_path: String, collection_path: String, kind: String, responsibility: String, member: Option<usize>,
    sources: Vec<usize>, current_owner: String, ancestry: Vec<String>,
}

struct TsPath { root: String, pattern: String, targets: Vec<String> }

#[derive(Default)]
struct Resolvers { roots: HashMap<String, String>, exports: HashMap<String, Vec<(String, String)>>, go: HashMap<String, String>, python: Vec<String>, ts: Vec<TsPath> }

fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut list: Vec<String> = values.into_iter().collect::<HashSet<_>>().into_iter().collect();
    list.sort_by(|left, right| compare(left, right));
    list
}

fn strip_emoji(segment: &str) -> String { segment.chars().filter(char::is_ascii).collect() }

fn json_text(value: &str) -> String { Json::str(value).compact() }

fn production_path(path: &str) -> bool { !path.split('/').any(|segment| NON_PRODUCTION.contains(&segment) || segment.starts_with('.')) }

fn provenance(path: &str) -> &'static str {
    let has = |names: &[&str]| path.split('/').any(|segment| names.contains(&segment));
    if has(&["node_modules", "vendor"]) { "vendor" } else if has(&["🤖️generated", "generated", "dist", "target"]) { "generated" }
    else if has(&["🧪️tests", "tests", "test", "__tests__"]) { "test" } else if has(&["📚️examples", "🧪️examples", "examples"]) { "example" } else { "authored" }
}

fn owner_ancestry(path: &str) -> Vec<String> {
    let segments: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let mut owners = Vec::new();
    if segments.first() == Some(&"🧰️framework") || segments.first() == Some(&"✏️s") { owners.push(segments[0].to_owned()); }
    for index in 0..segments.len().saturating_sub(1) { if OWNER_COLLECTIONS.contains(&segments[index]) { owners.push(segments[..index + 2].join("/")); } }
    let mut owners = unique(owners);
    owners.sort_by(|left, right| left.split('/').count().cmp(&right.split('/').count()).then_with(|| compare(left, right)));
    owners
}

fn owner_level(path: &str) -> Option<&'static str> {
    let segments: Vec<&str> = path.split('/').collect();
    match segments.len().checked_sub(2).map(|index| segments[index]) {
        Some("🪆️subsets") => Some("subset"), Some("🏅️standards") => Some("standard"), Some("🗿️artifacts") => Some("artifact"), Some("🎛️apps") => Some("app"),
        Some("🔌️plugins") => Some("plugin"), Some("🛍️products") => Some("product"),
        _ => match path { "✏️s" => Some("s"), "🧰️framework" => Some("framework"), _ => None },
    }
}

fn lowest_common_owner(records: &[&Draft]) -> Option<String> {
    let first = records.first()?;
    let mut common: Vec<&String> = first.ancestry.iter().filter(|owner| records.iter().all(|record| record.ancestry.contains(owner))).collect();
    common.sort_by(|left, right| right.split('/').count().cmp(&left.split('/').count()).then_with(|| compare(left, right)));
    common.first().map(|owner| (*owner).clone())
}

fn assembly_only(content: &str, extension: &str) -> bool {
    let lines: Vec<&str> = text::lines(content).into_iter().map(text::trim).filter(|line| !line.is_empty() && !is_comment_line(line)).collect();
    match extension {
        ".rs" => lines.iter().all(|line| rust_assembly(line)),
        ".ts" | ".tsx" | ".js" | ".jsx" => lines.iter().all(|line| script_assembly(line)),
        ".py" => lines.iter().all(|line| python_assembly(line)),
        _ => lines.is_empty(),
    }
}

fn is_comment_line(line: &str) -> bool { line.starts_with("//") || line.starts_with("/*") || line.starts_with('*') || line.starts_with("#region") || line.starts_with("#endregion") }

fn only(line: &str, set: &[char]) -> bool { !line.is_empty() && line.chars().all(|c| set.contains(&c)) }

fn followed_by_space(line: &str, prefix: &str) -> bool { line.strip_prefix(prefix).is_some_and(|rest| rest.chars().next().is_some_and(text::is_space)) }

fn rust_assembly(line: &str) -> bool {
    if line.starts_with("#[path") && line["#[path".len()..].trim_start_matches(text::is_space).starts_with('=') { return true; }
    let module = line.strip_prefix("pub").filter(|rest| rest.starts_with(text::is_space)).map_or(line, |rest| rest.trim_start_matches(text::is_space));
    if let Some(rest) = module.strip_prefix("mod").filter(|rest| rest.starts_with(text::is_space)) {
        let rest = rest.trim_start_matches(text::is_space);
        let name = rest.bytes().take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_').count();
        if name > 0 && rest[name..].trim_start_matches(text::is_space).starts_with([';', '{']) { return true; }
    }
    if followed_by_space(line, "pub") && line["pub".len()..].trim_start_matches(text::is_space).strip_prefix("use").is_some_and(|rest| rest.starts_with(text::is_space)) { return true; }
    let macro_name = line.bytes().take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':')).count();
    (macro_name > 0 && line[macro_name..].starts_with("!(")) || only(line, &[')', '}', ';', ',']) || line.is_empty()
}

fn script_assembly(line: &str) -> bool {
    followed_by_space(line, "import") || line.strip_prefix("export").is_some_and(|rest| rest.starts_with(text::is_space) && rest.trim_start_matches(text::is_space).starts_with(['{', '*']))
        || only(line, &['}', ']', ';', ','])
}

fn python_assembly(line: &str) -> bool {
    followed_by_space(line, "from") || followed_by_space(line, "import") || line.strip_prefix("__all__").is_some_and(|rest| rest.trim_start_matches(text::is_space).starts_with('=')) || only(line, &['[', ']', ','])
}

fn json_file(path: &str) -> Option<Json> { Json::parse(&text::relaxed_json(&read(path)?)) }

fn read(path: &str) -> Option<String> { std::fs::read(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned()) }

fn flatten_exports(value: Option<&Json>, prefix: &str, result: &mut Vec<(String, String)>) {
    match value {
        Some(Json::Str(path)) => { result.retain(|row| row.0 != prefix); result.push((prefix.to_owned(), path.clone())); }
        Some(Json::Obj(rows)) => for (key, child) in rows {
            if key.starts_with('.') { flatten_exports(Some(child), key, result); }
            else if (Model::export_conditions().contains(&key.as_str())) && !result.iter().any(|row| row.0 == prefix) { flatten_exports(Some(child), prefix, result); }
        },
        _ => {}
    }
}

fn resolver_index(files: &[String], model: &Model) -> Resolvers {
    let mut index = Resolvers::default();
    for file in files {
        let name = basename(file);
        if model.node_manifest.as_deref() == Some(&name) {
            let manifest = json_file(file);
            let Some(package) = manifest.as_ref().and_then(|json| json.get("name")).and_then(Json::as_str) else { continue };
            index.roots.insert(package.to_owned(), dirname(file));
            let declared = ["exports", "module", "main"].iter().find_map(|key| manifest.as_ref().and_then(|json| json.get(key)).filter(|value| !value.is_null()));
            let fallback = model.ts_entry.as_ref().map(|entry| Json::Str(format!("./{entry}")));
            let mut flat = Vec::new();
            flatten_exports(declared.or(fallback.as_ref()), ".", &mut flat);
            index.exports.insert(package.to_owned(), flat);
        } else if model.go_manifest.as_deref() == Some(&name) {
            if let Some(module) = read(file).and_then(|content| text::go_module(&content)) { index.go.insert(module, dirname(file)); }
        } else if model.python_manifest.as_deref() == Some(&name) {
            index.python.push(dirname(file));
        } else if model.ts_config.as_deref() == Some(&name) {
            let config = json_file(file);
            let compiler = config.as_ref().and_then(|json| json.get("compilerOptions"));
            let base = resolve(&dirname(file), compiler.and_then(|options| options.get("baseUrl")).and_then(Json::as_str).unwrap_or("."));
            if let Some(Json::Obj(paths)) = compiler.and_then(|options| options.get("paths")) {
                for (pattern, targets) in paths {
                    if let Json::Arr(targets) = targets { index.ts.push(TsPath { root: base.clone(), pattern: pattern.clone(), targets: targets.iter().filter_map(|target| target.as_str().map(str::to_owned)).collect() }); }
                }
            }
        }
    }
    index.python = unique(index.python);
    index.ts.sort_by(|left, right| length(&right.root).cmp(&length(&left.root)).then_with(|| compare(&left.pattern, &right.pattern)));
    index
}

fn candidate_bases(from: &Source, specifier: &str, resolvers: &Resolvers, model: &Model) -> Vec<String> {
    let mut normalized = specifier.split(['?', '#']).next().unwrap_or_default().to_owned();
    if from.rel.ends_with(".py") && normalized.starts_with('.') { normalized = format!(".{}", normalized.trim_start_matches('.')).replace('.', "/"); }
    let mut bases = Vec::new();
    if normalized.starts_with('.') || normalized.starts_with('/') { bases.push(resolve(&dirname(&from.abs), &normalized)); return bases; }
    let mut roots: Vec<(&String, &String)> = resolvers.roots.iter().collect();
    roots.sort_by(|left, right| length(right.0).cmp(&length(left.0)).then_with(|| compare(left.0, right.0)));
    for (name, root) in roots {
        if normalized != *name && !normalized.starts_with(&format!("{name}/")) { continue; }
        let subpath = if normalized == *name { ".".to_owned() } else { format!("./{}", &normalized[name.len() + 1..]) };
        let declared = resolvers.exports.get(name).and_then(|rows| rows.iter().find(|row| row.0 == subpath)).map(|row| row.1.clone());
        let target = declared.unwrap_or_else(|| match (&model.ts_entry, subpath == ".") { (Some(entry), true) => format!("./{entry}"), _ => subpath.clone() });
        bases.push(resolve(root, &target));
    }
    let mut modules: Vec<(&String, &String)> = resolvers.go.iter().collect();
    modules.sort_by(|left, right| length(right.0).cmp(&length(left.0)).then_with(|| compare(left.0, right.0)));
    for (name, root) in modules {
        if normalized == *name || normalized.starts_with(&format!("{name}/")) { bases.push(resolve(root, normalized[name.len()..].trim_start_matches('/'))); }
    }
    for mapping in &resolvers.ts {
        if !from.abs.starts_with(&format!("{}/", mapping.root)) && !from.abs.starts_with(&format!("{}/", dirname(&mapping.root))) { continue; }
        let captured = match mapping.pattern.find('*') {
            None => (normalized == mapping.pattern).then(String::new),
            Some(star) => {
                let (prefix, suffix) = (&mapping.pattern[..star], &mapping.pattern[star + 1..]);
                (normalized.starts_with(prefix) && normalized.ends_with(suffix)).then(|| normalized.get(star..normalized.len().saturating_sub(suffix.len())).unwrap_or_default().to_owned())
            }
        };
        let Some(captured) = captured else { continue };
        for target in &mapping.targets { bases.push(resolve(&mapping.root, &target.replacen('*', &captured, 1))); }
    }
    if from.rel.ends_with(".py") {
        for root in resolvers.python.iter().filter(|root| from.abs.starts_with(&format!("{root}/"))) { bases.push(resolve(root, &normalized.replace('.', "/"))); }
    }
    bases
}

fn resolve_candidate(from: &Source, specifier: &str, index: &HashSet<String>, resolvers: &Resolvers, model: &Model) -> Option<String> {
    let bases = candidate_bases(from, specifier, resolvers, model);
    let mut candidates = bases.clone();
    for base in &bases {
        candidates.extend(model.extensions.iter().map(|extension| format!("{base}{extension}")));
        candidates.extend(model.component_filenames.iter().map(|name| join(base, name)));
        candidates.extend(model.configurable_filenames.iter().map(|name| join(base, name)));
    }
    candidates.into_iter().filter(|candidate| is_file(candidate)).find_map(|candidate| real(&candidate).filter(|resolved| index.contains(resolved)))
}

fn rust_path_attributes(source: &str, content: &str) -> Vec<(String, String)> {
    let mut resolved = Vec::new();
    let mut scopes: Vec<(String, i64)> = vec![(dirname(source), 0)];
    let (mut depth, mut pending): (i64, Option<String>) = (0, None);
    for line in text::lines(content) {
        if let Some(path) = text::path_attribute_in(line) { pending = Some(path); }
        let base = scopes.last().map(|scope| scope.0.clone()).unwrap_or_default();
        if let Some((name, terminator)) = text::module_declaration(line) {
            if terminator == ';' {
                let specifier = pending.clone().unwrap_or_else(|| format!("{name}.rs"));
                resolved.push((specifier.clone(), resolve(&base, &specifier)));
            } else {
                scopes.push((resolve(&base, pending.as_deref().unwrap_or(&name)), depth + 1));
            }
            pending = None;
        }
        depth += line.matches('{').count() as i64 - line.matches('}').count() as i64;
        while scopes.len() > 1 && scopes.last().is_some_and(|scope| scope.1 > depth) { scopes.pop(); }
    }
    resolved.sort_by(|left, right| compare(&left.1, &right.1));
    resolved
}

fn namespace_directory(base: &str, segment: &str) -> Option<String> {
    let mut current = base.to_owned();
    loop {
        if let Some((name, _, _)) = entries(&current).into_iter().find(|(name, dir, _)| *dir && strip_emoji(name).replace('-', "_") == segment) { return Some(join(&current, &name)); }
        if segment != "modules" { return None; }
        let parent = dirname(&current);
        if parent == current { return None; }
        current = parent;
    }
}

fn relative_use_targets(source: &Source, component_root: &str, leaves: &HashMap<String, String>) -> Vec<(String, String)> {
    let mut resolved: Vec<(String, String)> = Vec::new();
    for specifier in text::relative_uses(&source.content) {
        let segments: Vec<&str> = specifier.split("::").map(str::trim).filter(|part| !part.is_empty()).collect();
        let (mut index, mut base) = (0, component_root.to_owned());
        if segments.first() == Some(&"self") { index += 1; } else {
            while segments.get(index) == Some(&"super") { base = dirname(&base); index += 1; }
            if index == 0 { continue; }
        }
        let tail = segments[index..].join("::");
        let brace = tail.find('{');
        let path = brace.map_or(tail.as_str(), |at| &tail[..at]).trim_end_matches("::").to_owned();
        for segment in path.split("::").map(str::trim).filter(|part| !part.is_empty()) {
            let Some(child) = namespace_directory(&base, segment) else { break };
            base = child;
            if let Some(target) = leaves.get(&base) { resolved.push((specifier.clone(), target.clone())); break; }
        }
        if let Some(at) = brace {
            let mut candidates = Vec::new();
            let mut chars = tail[at..].char_indices().peekable();
            while let Some((start, c)) = chars.next() {
                if c.is_ascii_lowercase() {
                    let mut end = start + 1;
                    while let Some((next, n)) = chars.peek().copied() { if n.is_ascii_alphanumeric() || n == '_' { end = next + 1; chars.next(); } else { break; } }
                    candidates.push(tail[at..][start..end].to_owned());
                }
            }
            for candidate in candidates {
                let Some((name, _, _)) = entries(&base).into_iter().find(|(name, dir, _)| *dir && strip_emoji(name).replace('-', "_") == candidate) else { continue };
                if let Some(target) = leaves.get(&join(&base, &name)) { resolved.push((specifier.clone(), target.clone())); }
            }
        }
    }
    let mut seen = HashSet::new();
    resolved.retain(|row| seen.insert(format!("{}\0{}", row.0, row.1)));
    resolved.sort_by(|left, right| compare(&format!("{}\0{}", left.0, left.1), &format!("{}\0{}", right.0, right.1)));
    resolved
}

fn terminal_consumers(id: &str, edges: &[Edge], kinds: &HashMap<&str, &str>) -> Vec<String> {
    let mut incoming: HashMap<&str, Vec<&Edge>> = HashMap::new();
    for edge in edges { incoming.entry(edge.to.as_str()).or_default().push(edge); }
    let (mut terminals, mut visited) = (Vec::new(), HashSet::from([id.to_owned()]));
    fn visit(target: &str, incoming: &HashMap<&str, Vec<&Edge>>, kinds: &HashMap<&str, &str>, visited: &mut HashSet<String>, terminals: &mut Vec<String>) {
        for edge in incoming.get(target).into_iter().flatten() {
            if !edge.production || visited.contains(&edge.from) { continue; }
            visited.insert(edge.from.clone());
            if kinds.get(edge.from.as_str()) == Some(&"module") { visit(&edge.from, incoming, kinds, visited, terminals); } else { terminals.push(edge.from.clone()); }
        }
    }
    visit(id, &incoming, kinds, &mut visited, &mut terminals);
    unique(terminals)
}

fn disposition(kind: &str, consumers: usize, owner: &str, lowest: Option<&str>) -> &'static str {
    if kind != "module" { "retain" } else if consumers == 0 { "delete" } else if consumers == 1 { "inline" } else if lowest == Some(owner) { "retain" } else { "relocate" }
}

fn read_member(row: &Json) -> Member {
    let string = |value: Option<&Json>| value.and_then(Json::as_str).map(str::to_owned);
    Member {
        id: string(row.get("id")).unwrap_or_default(), directory: string(row.get("directory")).unwrap_or_default(), kind: string(row.get("kind")),
        responsibility: string(row.get("responsibility")), generator: string(row.get("generator")),
        inference: row.get("inference").filter(|value| !value.is_null()).map(|value| (value.get("inputs").map_or(0, |inputs| inputs.as_array().len()), string(value.get("target")).unwrap_or_default())),
        mutation: row.get("mutation").filter(|value| !value.is_null()).map(|value| (string(value.get("command")).unwrap_or_default(), string(value.get("event")).unwrap_or_default())),
        io: row.get("io").filter(|value| !value.is_null()).map(|value| (string(value.get("format")).unwrap_or_default(), string(value.get("direction")))),
        consumers: row.get("module").and_then(|module| module.get("productionConsumers")).map(|list| list.as_array().iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default(),
    }
}

fn member_problems(member: &Member, kind: &str, direction: &Option<String>, collection_path: &str, model: &Model) -> Vec<Problem> {
    let path = format!("{collection_path}/{}", member.directory);
    let mut problems = Vec::new();
    let mut add = |code: &str, message: String| problems.push(Problem { code: code.to_owned(), path: path.clone(), component: Some(member.id.clone()), message });
    let blank = |value: &str| text::trim(value).is_empty();
    if member.directory.is_empty() || member.directory.contains('*') || member.id.contains('*') { add("member-wildcard", "Member directory and id must be exact, non-wildcard values.".to_owned()); }
    if blank(&member.id) { add("member-id-empty", "Member id must be non-empty.".to_owned()); }
    if member.responsibility.as_deref().is_none_or(blank) { add("member-responsibility-empty", "Member responsibility must be specific and non-empty.".to_owned()); }
    if member.kind.as_deref() != Some(kind) {
        add("member-kind-mismatch", format!("Member kind {} does not match collection kind {}.", member.kind.as_deref().map_or("undefined".to_owned(), json_text), json_text(kind)));
    }
    if member.kind.as_deref() == Some("inference") && member.inference.as_ref().is_none_or(|(inputs, target)| *inputs == 0 || blank(target)) { add("inference-contract-missing", "Inference must declare non-empty inputs and one derived target.".to_owned()); }
    if member.kind.as_deref() == Some("mutation") && member.mutation.as_ref().is_none_or(|(command, event)| blank(command) || blank(event)) { add("mutation-contract-missing", "Mutation must declare its command and emitted event.".to_owned()); }
    if member.kind.as_deref() == Some("io") && member.io.as_ref().is_none_or(|(format, found)| blank(format) || found.as_deref().is_none_or(str::is_empty) || found != direction) {
        add("io-contract-missing", format!("I/O member must declare a format and direction {}.", direction.as_deref().map_or("undefined".to_owned(), json_text)));
    }
    if member.kind.as_deref() == Some("module") {
        let consumers = unique(member.consumers.clone());
        if consumers.len() < model.consumer_minimum { add("module-consumer-minimum", format!("Module declares {} independent production consumers; at least {} are required.", consumers.len(), model.consumer_minimum)); }
    }
    let stem = strip_emoji(&member.directory).to_lowercase();
    if model.banned_stems.contains(&stem) { add("member-generic-stem", format!("Specific member uses banned generic stem {}.", json_text(&stem))); }
    problems
}

fn is_excluded(model: &Model, root: &str, candidate: &str) -> bool {
    let rel = relative(root, candidate);
    model.excluded(rel.trim_start_matches("./"))
}

struct Walk<'a> { model: &'a Model, root: &'a str, cancelled: &'a dyn Fn() -> bool, progress: &'a dyn Fn(usize), visited: HashSet<String>, files: Vec<String>, count: usize }

impl Walk<'_> {
    fn walk(&mut self, dir: &str) -> Result<(), Stop> {
        if (self.cancelled)() { return Err(Stop::Cancelled); }
        if is_excluded(self.model, self.root, dir) { return Ok(()); }
        let Some(resolved) = real(dir) else { return Ok(()) };
        if !self.visited.insert(resolved.clone()) { return Ok(()); }
        let mut rows = entries(&resolved);
        rows.sort_by(|left, right| compare(&left.0, &right.0));
        for (name, directory, file) in rows {
            let path = format!("{resolved}/{name}");
            if is_excluded(self.model, self.root, &path) { continue; }
            if directory {
                if !name.starts_with('.') && !SKIP_DIRECTORIES.contains(&name.as_str()) && !is_cargo_target(&name) { self.walk(&path)?; }
            } else if file {
                self.files.push(path);
                self.count += 1;
                if self.count % 2000 == 0 { (self.progress)(self.count); }
            }
        }
        Ok(())
    }
}

fn is_cargo_target(name: &str) -> bool {
    name.strip_prefix("target").is_some_and(|rest| rest.split('-').enumerate().all(|(index, part)| if index == 0 { part.is_empty() } else { !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()) }))
}

fn active_roots(model: &Model, root: &str) -> Vec<String> {
    let active: Vec<String> = model.area_order().into_iter().filter(|path| !is_excluded(model, root, &join(root, path))).filter(|path| std::path::Path::new(&join(root, path)).exists()).collect();
    active.iter().enumerate().filter(|(index, path)| !active[..*index].iter().any(|candidate| *path == candidate || path.starts_with(&format!("{candidate}/")))).map(|(_, path)| path.clone()).collect()
}

fn instructions(root: &str, component: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current = join(root, component);
    while current.starts_with(root) {
        let candidate = join(&current, "AGENTS.md");
        if std::path::Path::new(&candidate).exists() { found.push(relative(root, &candidate)); }
        if current == root { break; }
        current = dirname(&current);
    }
    found.reverse();
    found
}

fn semantic_edge_key(edge: &Edge) -> String { format!("{}\0{}\0{}\0{}\0{}", edge.from, edge.to, edge.source, edge.target, edge.mechanism) }

/// 🔨️ Builds the census of the repository at `root` (a real path).
pub fn build(root: &str, model: &Model, packages: &[Package], package_problems: &[PackageProblem], cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str, usize)) -> Result<Census, Stop> {
    let mut problems: Vec<Problem> = package_problems.iter().map(|problem| Problem { code: problem.kind.clone(), path: problem.path.clone(), component: None, message: problem.message.clone() }).collect();
    let extensions: HashSet<&str> = model.extensions.iter().map(String::as_str).collect();
    let mut all_files = Vec::new();
    for active in active_roots(model, root) {
        let mut walk = Walk { model, root, cancelled, progress: &|count| progress("walk", count), visited: HashSet::new(), files: Vec::new(), count: all_files.len() };
        walk.walk(&join(root, &active))?;
        let mut files = walk.files;
        files.sort_by(|left, right| compare(left, right));
        all_files.extend(files);
    }
    let mut sources: Vec<Source> = Vec::new();
    for (index, file) in all_files.iter().enumerate() {
        if (cancelled)() { return Err(Stop::Cancelled); }
        if index % 2000 == 0 { progress("read", index); }
        if !extensions.contains(extname(file).as_str()) { continue; }
        let rel = relative(root, file);
        sources.push(Source { abs: real(file).unwrap_or_else(|| file.clone()), production: production_path(&rel), content: read(file).unwrap_or_default(), rel });
    }
    sources.sort_by(|left, right| compare(&left.rel, &right.rel));
    let mut seen_directories = HashSet::new();
    let mut collections = HashSet::new();
    for file in &all_files {
        let mut current = dirname(file);
        while current.starts_with(root) && current != root && seen_directories.insert(current.clone()) {
            if model.collection(&current).is_some() { collections.insert(real(&current).unwrap_or_else(|| current.clone())); }
            current = dirname(&current);
        }
    }
    let collection_dirs = unique(collections);
    let (mut drafts, mut members): (Vec<Draft>, Vec<Member>) = (Vec::new(), Vec::new());
    let mut by_abs: Vec<usize> = (0..sources.len()).collect();
    by_abs.sort_by(|left, right| sources[*left].abs.as_bytes().cmp(sources[*right].abs.as_bytes()));
    let under = |prefix: &str| -> Vec<usize> {
        let start = by_abs.partition_point(|index| sources[*index].abs.as_bytes() < prefix.as_bytes());
        let mut found: Vec<usize> = by_abs[start..].iter().take_while(|index| sources[**index].abs.starts_with(prefix)).copied().collect();
        found.sort_unstable();
        found
    };
    let leaf_names: HashSet<&str> = model.component_filenames.iter().map(String::as_str).collect();
    for (position, collection_abs) in collection_dirs.iter().enumerate() {
        if (cancelled)() { return Err(Stop::Cancelled); }
        if position % 500 == 0 { progress("collections", position); }
        let collection_path = relative(root, collection_abs);
        let collection_directory = basename(collection_abs);
        let Some(spec) = model.collection(collection_abs) else { continue };
        let manifest_name = model.manifest_for(&collection_path);
        let manifest_path = join(collection_abs, &manifest_name);
        let declared: Vec<Member> = if !std::path::Path::new(&manifest_path).exists() {
            problems.push(Problem { code: "collection-manifest-missing".to_owned(), path: collection_path.clone(), component: None, message: format!("Collection is missing canonical {manifest_name}.") });
            Vec::new()
        } else {
            match read(&manifest_path).map(|content| Json::parse(&content).ok_or(())) {
                Some(Ok(parsed)) => match parsed.get(&model.extension_key).filter(|extension| extension.get("kind").and_then(Json::as_str) == Some("collection") && matches!(extension.get("members"), Some(Json::Arr(_)))) {
                    Some(extension) => extension.get("members").map(|list| list.as_array().iter().map(read_member).collect()).unwrap_or_default(),
                    None => {
                        problems.push(Problem { code: "collection-manifest-shape".to_owned(), path: format!("{collection_directory}/{manifest_name}"), component: None, message: format!("{} must be {{ kind: \"collection\", members: [...] }}.", model.extension_key) });
                        Vec::new()
                    }
                },
                _ => {
                    problems.push(Problem { code: "collection-manifest-invalid".to_owned(), path: collection_path.clone(), component: None, message: format!("{manifest_name} is not valid JSON: {}", json_failure(&manifest_path)) });
                    Vec::new()
                }
            }
        };
        let actual: Vec<String> = { let mut names: Vec<String> = entries(collection_abs).into_iter().filter(|(name, dir, _)| *dir && !name.starts_with('.') && !SKIP_DIRECTORIES.contains(&name.as_str()) && !is_cargo_target(name) && *name != model.packages_dir && name != "🤖️generated").map(|row| row.0).collect(); names.sort_by(|left, right| compare(left, right)); names };
        let declared_dirs: Vec<&String> = declared.iter().map(|member| &member.directory).collect();
        if actual.is_empty() { problems.push(Problem { code: "collection-empty".to_owned(), path: collection_path.clone(), component: None, message: "Semantic collection has no specific members.".to_owned() }); }
        for duplicate in unique(declared_dirs.iter().enumerate().filter(|(index, directory)| declared_dirs.iter().position(|other| other == *directory) != Some(*index)).map(|(_, directory)| (*directory).clone())) {
            problems.push(Problem { code: "member-directory-duplicate".to_owned(), path: collection_path.clone(), component: None, message: format!("Manifest declares directory {} more than once.", json_text(&duplicate)) });
        }
        let ids: Vec<&String> = declared.iter().map(|member| &member.id).collect();
        for duplicate in unique(ids.iter().enumerate().filter(|(index, id)| ids.iter().position(|other| other == *id) != Some(*index)).map(|(_, id)| (*id).clone())) {
            problems.push(Problem { code: "member-id-duplicate".to_owned(), path: collection_path.clone(), component: None, message: format!("Manifest declares semantic id {} more than once.", json_text(&duplicate)) });
        }
        for directory in actual.iter().filter(|directory| !declared_dirs.contains(directory)) {
            problems.push(Problem { code: "manifest-child-missing".to_owned(), path: format!("{collection_path}/{directory}"), component: None, message: format!("Direct child is not declared in {manifest_name}.") });
        }
        for directory in declared_dirs.iter().filter(|directory| !actual.contains(directory)) {
            problems.push(Problem { code: "manifest-child-extra".to_owned(), path: format!("{collection_path}/{directory}"), component: None, message: "Manifest member has no exact child directory.".to_owned() });
        }
        for member in &declared { problems.extend(member_problems(member, &spec.kind, &spec.direction, &collection_path, model)); }
        for index in under(&format!("{collection_abs}/")).into_iter().filter(|index| dirname(&sources[*index].abs) == *collection_abs) {
            let source = &sources[index];
            if !assembly_only(&source.content, &extname(&source.abs)) {
                problems.push(Problem { code: "collection-authored-behavior".to_owned(), path: source.rel.clone(), component: None, message: "Collection language leaf contains authored behavior; list roots may contain generated/mechanical assembly only.".to_owned() });
            }
        }
        for directory in &actual {
            let current_path = format!("{collection_path}/{directory}");
            let member_index = declared.iter().position(|candidate| candidate.directory == *directory);
            let member = member_index.map(|index| &declared[index]);
            let member_abs = join(collection_abs, directory);
            let nested: Vec<&String> = collection_dirs.iter().filter(|candidate| *candidate != collection_abs && candidate.starts_with(&format!("{member_abs}/"))).collect();
            let member_sources: Vec<usize> = under(&format!("{member_abs}/")).into_iter().filter(|index| !nested.iter().any(|nest| sources[*index].abs == **nest || sources[*index].abs.starts_with(&format!("{nest}/")))).collect();
            if !member_sources.iter().any(|index| dirname(&sources[*index].abs) == member_abs && leaf_names.contains(basename(&sources[*index].abs).as_str())) {
                problems.push(Problem { code: "member-component-leaf-missing".to_owned(), path: current_path.clone(), component: member.map(|member| member.id.clone()), message: "Specific member has no immediate canonical component language leaf.".to_owned() });
            }
            if member_sources.iter().any(|index| provenance(&sources[*index].rel) == "generated") && member.is_none_or(|member| member.generator.as_deref().is_none_or(str::is_empty)) {
                problems.push(Problem { code: "generated-provenance-missing".to_owned(), path: current_path.clone(), component: member.map(|member| member.id.clone()), message: "Generated source requires exact generator provenance in the semantic member manifest.".to_owned() });
            }
            let id = member.map(|member| member.id.clone()).filter(|id| !id.is_empty()).unwrap_or_else(|| current_path.clone());
            let responsibility = member.and_then(|member| member.responsibility.clone()).unwrap_or_else(|| strip_emoji(directory));
            let stored = member_index.map(|index| { members.push(declared[index].clone()); members.len() - 1 });
            drafts.push(Draft {
                id, collection_path: collection_path.clone(), kind: member.and_then(|member| member.kind.clone()).unwrap_or_else(|| spec.kind.clone()), responsibility,
                member: stored, sources: member_sources, current_owner: relative(root, &dirname(collection_abs)), ancestry: owner_ancestry(&current_path), current_path,
            });
        }
    }
    progress("graph", drafts.len());
    let mut roots: Vec<(String, usize)> = Vec::new();
    for (index, draft) in drafts.iter().enumerate() { roots.push((real(&join(root, &draft.current_path)).unwrap_or_else(|| join(root, &draft.current_path)), index)); }
    roots.sort_by(|left, right| length(&right.0).cmp(&length(&left.0)).then_with(|| compare(&left.0, &right.0)));
    let mut root_owner: HashMap<&str, usize> = HashMap::new();
    for (path, index) in &roots { root_owner.entry(path.as_str()).or_insert(*index); }
    let mut source_to_component: HashMap<&str, usize> = HashMap::new();
    let mut source_root: HashMap<&str, &str> = HashMap::new();
    let mut leaves: HashMap<String, String> = HashMap::new();
    for source in &sources {
        let mut current = source.abs.as_str();
        let mut owner = root_owner.get(current).map(|index| (current, *index));
        while owner.is_none() && current.contains('/') {
            current = &current[..current.rfind('/').unwrap_or(0)];
            owner = root_owner.get(current).map(|index| (current, *index));
            if current.is_empty() { break; }
        }
        match owner {
            Some((path, index)) => {
                source_to_component.insert(source.abs.as_str(), index);
                source_root.insert(source.abs.as_str(), path);
                if dirname(&source.abs) == path && leaf_names.contains(basename(&source.abs).as_str()) && source.rel.ends_with(".rs") { leaves.insert(path.to_owned(), source.abs.clone()); }
            }
            None if leaf_names.contains(basename(&source.abs).as_str()) && !source.rel.contains(&format!("/{}/", model.packages_dir)) => {
                problems.push(Problem { code: "unclassified-component-leaf".to_owned(), path: source.rel.clone(), component: None, message: "Authored component leaf is not owned by a recognized <collection>/<specific> member.".to_owned() });
            }
            None => {}
        }
    }
    let index_set: HashSet<String> = sources.iter().map(|source| source.abs.clone()).collect();
    let resolvers = resolver_index(&all_files, model);
    let mut edges: Vec<Edge> = Vec::new();
    for (position, source) in sources.iter().enumerate() {
        if (cancelled)() { return Err(Stop::Cancelled); }
        if position % 2000 == 0 { progress("edges", position); }
        let Some(&from) = source_to_component.get(source.abs.as_str()) else { continue };
        let from_id = &drafts[from].id;
        let production = source.production && !packages.iter().any(|package| source.rel.starts_with(&format!("{}/", package.package_rel))) && !assembly_only(&source.content, &extname(&source.abs));
        let mut push = |to: usize, target: String, mechanism: &'static str| { if to != from { edges.push(Edge { from: from_id.clone(), to: drafts[to].id.clone(), source: source.rel.clone(), target, mechanism, production }); } };
        if source.rel.ends_with(".rs") {
            for (_, target) in rust_path_attributes(&source.abs, &source.content) {
                let target = if std::path::Path::new(&target).exists() { match real(&target) { Some(resolved) => resolved, None => continue } } else { target };
                if let Some(&to) = source_to_component.get(target.as_str()) { push(to, relative(root, &target), "path-attribute"); }
            }
        }
        for specifier in unique(text::import_specifiers(&source.rel, &source.content)) {
            let Some(target) = resolve_candidate(source, &specifier, &index_set, &resolvers, model) else { continue };
            let Some(&to) = source_to_component.get(target.as_str()) else { continue };
            let relative_target = relative(root, &target);
            push(to, relative_target.clone(), if source.rel.ends_with(".csproj") { "project-reference" } else { "static-import" });
            if text::calls_register_or_mount(&source.content) && to != from { push(to, relative_target, "runtime-registration"); }
        }
        if let Some(component_root) = source_root.get(source.abs.as_str()) {
            for (_, target) in relative_use_targets(source, component_root, &leaves) {
                if let Some(&to) = source_to_component.get(target.as_str()) { push(to, relative(root, &target), "static-import"); }
            }
        }
    }
    let mut seen = HashSet::new();
    edges.retain(|edge| seen.insert(semantic_edge_key(edge)));
    edges.sort_by(|left, right| compare(&format!("{}\0{}\0{}", left.from, left.to, left.source), &format!("{}\0{}\0{}", right.from, right.to, right.source)));
    let mut by_hash: Vec<(String, Vec<usize>)> = Vec::new();
    let mut hash_index: HashMap<String, usize> = HashMap::new();
    for (index, source) in sources.iter().enumerate() {
        let normalized = text::normalize_duplicate(&source.content);
        if length(&normalized) < 80 || !source_to_component.contains_key(source.abs.as_str()) { continue; }
        let hash = semio_framework_hash::sha256_hex(normalized.as_bytes());
        match hash_index.get(&hash) { Some(at) => by_hash[*at].1.push(index), None => { hash_index.insert(hash.clone(), by_hash.len()); by_hash.push((hash, vec![index])); } }
    }
    let mut duplicates: Vec<Cluster> = by_hash.into_iter().map(|(hash, found)| (hash, unique(found.iter().map(|index| drafts[source_to_component[sources[*index].abs.as_str()]].id.clone())), unique(found.iter().map(|index| sources[*index].rel.clone()))))
        .filter(|(_, components, _)| components.len() > 1).map(|(hash, components, paths)| Cluster { id: format!("duplicate-{}", &hash[..16]), hash, components, paths }).collect();
    duplicates.sort_by(|left, right| compare(&left.id, &right.id));
    let kinds: HashMap<&str, &str> = drafts.iter().map(|draft| (draft.id.as_str(), draft.kind.as_str())).collect();
    let by_id: HashMap<&str, &Draft> = drafts.iter().map(|draft| (draft.id.as_str(), draft)).collect();
    let mut records: Vec<Record> = Vec::new();
    for draft in &drafts {
        let incoming: Vec<&Edge> = edges.iter().filter(|edge| edge.to == draft.id).collect();
        let production_consumers = if draft.kind == "module" { terminal_consumers(&draft.id, &edges, &kinds) } else { unique(incoming.iter().filter(|edge| edge.production).map(|edge| edge.from.clone())) };
        let excluded_consumers = unique(incoming.iter().filter(|edge| !edge.production).map(|edge| edge.from.clone()));
        let consumer_drafts: Vec<&Draft> = production_consumers.iter().filter_map(|id| by_id.get(id.as_str()).copied()).collect();
        let lowest = lowest_common_owner(&consumer_drafts);
        let member = draft.member.map(|index| &members[index]);
        let declared = unique(member.map(|member| member.consumers.clone()).unwrap_or_default());
        if draft.kind == "module" {
            let level = owner_level(&draft.current_owner);
            if level.is_none_or(|level| !model.owner_levels.iter().any(|allowed| allowed == level)) {
                problems.push(Problem { code: "module-owner-level".to_owned(), path: draft.current_path.clone(), component: Some(draft.id.clone()), message: format!("Module owner {} is not an allowed semantic owner level.", json_text(&draft.current_owner)) });
            }
            if declared.join("\0") != production_consumers.join("\0") {
                let join_or_none = |list: &[String]| if list.is_empty() { "none".to_owned() } else { list.join(", ") };
                problems.push(Problem { code: "module-consumer-graph-mismatch".to_owned(), path: draft.current_path.clone(), component: Some(draft.id.clone()), message: format!("Declared production consumers ({}) do not match resolved graph ({}).", join_or_none(&declared), join_or_none(&production_consumers)) });
            }
            if production_consumers.len() < model.consumer_minimum {
                problems.push(Problem { code: "module-production-consumer-minimum".to_owned(), path: draft.current_path.clone(), component: Some(draft.id.clone()), message: format!("Resolved reverse closure reaches {} independent production components; {} are required.", production_consumers.len(), model.consumer_minimum) });
            }
            if production_consumers.len() >= model.consumer_minimum && lowest.as_deref() != Some(draft.current_owner.as_str()) {
                let shown = lowest.as_deref().map_or("null".to_owned(), json_text);
                problems.push(Problem { code: "module-lowest-common-owner".to_owned(), path: draft.current_path.clone(), component: Some(draft.id.clone()), message: format!("Module is owned by {} but consumers compute {}.", json_text(&draft.current_owner), shown) });
            }
        }
        let own_sources: Vec<&Source> = draft.sources.iter().map(|index| &sources[*index]).collect();
        let language_mirrors = unique(own_sources.iter().filter_map(|source| model.language_of(&source.abs).map(str::to_owned)));
        let owner_packages = packages.iter().filter(|package| draft.current_path == package.owner_rel || draft.current_path.starts_with(&format!("{}/", package.owner_rel)) || package.owner_rel.starts_with(&format!("{}/", draft.current_path)))
            .map(|package| format!("{}:{}{}", package.role, package.owner_rel, package.target.as_ref().filter(|target| !target.is_empty()).map_or(String::new(), |target| format!("#{target}"))));
        let runtime_mounts = unique(own_sources.iter().flat_map(|source| text::evidence(&source.rel, &source.content, text::mentions_mount)));
        let registrations = unique(own_sources.iter().flat_map(|source| text::evidence(&source.rel, &source.content, text::mentions_registration)));
        let surfaces = unique(runtime_mounts.iter().chain(&registrations).cloned());
        records.push(Record {
            id: draft.id.clone(), current_path: draft.current_path.clone(), collection_path: draft.collection_path.clone(), kind: draft.kind.clone(), responsibility: draft.responsibility.clone(),
            owner_ancestry: draft.ancestry.clone(), language_mirrors, packages: unique(owner_packages), provenance: provenance(&draft.current_path),
            public_symbols: unique(own_sources.iter().flat_map(|source| text::public_symbols(&source.rel, &source.content))),
            schema_contracts: unique(own_sources.iter().filter(|source| [".json", ".proto", ".graphql"].contains(&extname(&source.abs).as_str()) || source.rel.ends_with(".semio")).map(|source| source.rel.clone())),
            static_imports: unique(own_sources.iter().flat_map(|source| text::import_specifiers(&source.rel, &source.content).into_iter().chain(if source.rel.ends_with(".rs") { text::relative_uses(&source.content) } else { Vec::new() }))),
            runtime_mounts, registrations, reverse_dependencies: unique(incoming.iter().map(|edge| edge.source.clone())), disposition: disposition(&draft.kind, production_consumers.len(), &draft.current_owner, lowest.as_deref()),
            production_consumers, excluded_consumers, current_owner: draft.current_owner.clone(), lowest_common_owner: lowest,
            duplicate_clusters: duplicates.iter().filter(|cluster| cluster.components.contains(&draft.id)).map(|cluster| cluster.id.clone()).collect(),
            instructions: instructions(root, &draft.current_path), generator_inputs: member.and_then(|member| member.generator.clone()).filter(|generator| !generator.is_empty()).into_iter().collect(),
            tests: unique(own_sources.iter().filter(|source| provenance(&source.rel) == "test").map(|source| source.rel.clone())), runtime_surfaces: surfaces,
        });
    }
    records.sort_by(|left, right| compare(&left.id, &right.id));
    problems.sort_by(|left, right| compare(&format!("{}\0{}\0{}", left.path, left.code, left.message), &format!("{}\0{}\0{}", right.path, right.code, right.message)));
    Ok(Census { records, edges, problems, duplicates })
}

fn json_failure(path: &str) -> String {
    let content = read(path).unwrap_or_default();
    if content.trim().is_empty() { "Unexpected end of JSON input".to_owned() } else { "Unexpected token in JSON".to_owned() }
}
