//! 🎯️ The projection of the schema exports of a scope into the other formats, the audit that compares every parser with the projection of its schema, and the freshness gate over both.
//! @see ../🟦️.ts

use crate::declared_types::{declared_optional_fields, declares, declares_parser, defines_parser, existing_helper, imports_parser, parser_range};
use crate::documents::{build_owner_index, exists, exports_of, facet_of, helper_prefix, leaf_name, leaf_path, paths, portable, GitLister, SchemaCatalog, SourceStore, FORMATS};
use crate::guard_helpers::PARSER_REGION;
use crate::json_text::{code_point_order, escape_regexp, is_export_name, json_string, json_value, regex, trim_end, Dict, Failure, Num, Ordered, Value};
use crate::leaf_writer::LeafWriter;
use crate::parser_files::{imported_names, owned_parser_names, pinned_parsers, ParserFiles, ParserHomes, Pin};
use crate::parser_render::{find_owner, parser_key, parser_key_parts, pointed_document, render_parser, Context, Owner, OwnerIndex, ParserKey};
use crate::type_render::{render_graphql, render_proto, render_ts_type, Taken, TypeResolution, TypeScope};
use crate::unowned::{load_unowned, unowned_key, UnownedParser};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::{Rc, Weak};

const TS: &str = "🟦️typescript";
const JSON_SCHEMA: &str = "🔣️jsonschema";
const RUST: &str = "🦀️rust";
const GRAPHQL: &str = "🔗️graphql";
const PROTOBUF: &str = "🛰️protobuf";

/// ➡️ The formats projected when none is named.
pub const DEFAULT_FORMATS: [&str; 3] = [GRAPHQL, PROTOBUF, TS];

/// 🏠️ The default scope: every plugin and app contract.
pub const DEFAULT_SCOPE: &str = "✏️s";

/// ✅️ The scopes the freshness gate covers.
pub const CHECKED_SCOPES: [&str; 2] = ["✏️s", "🌎️hub"];

/// 🔎️ Why a projected parser no longer equals what the current schema and renderers produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DriftReason { SelfCall, UntypedMap, Open, Stale, Unrenderable, Duplicate }

impl DriftReason {
    /// 🏷️ The name the reports print.
    pub fn name(self) -> &'static str {
        match self { DriftReason::SelfCall => "self-call", DriftReason::UntypedMap => "untyped-map", DriftReason::Open => "open", DriftReason::Stale => "stale", DriftReason::Unrenderable => "unrenderable", DriftReason::Duplicate => "duplicate" }
    }
}

const RESTATE_REASONS: [DriftReason; 4] = [DriftReason::SelfCall, DriftReason::UntypedMap, DriftReason::Open, DriftReason::Stale];

/// 🛑️ Cancellation and progress of one run, between modules.
pub struct Probe<'a> { pub cancelled: &'a dyn Fn() -> bool, pub progress: &'a dyn Fn(&str) }

impl Probe<'_> {
    fn step(&self, module: &str) -> Result<(), Failure> {
        if (self.cancelled)() { return Err(Failure::cancelled()); }
        (self.progress)(module);
        Ok(())
    }
}

/// 🔤️ The words of a command line, read.
pub struct Arguments { pub command: String, pub under: String, pub formats: HashSet<String>, pub closing: bool, pub replace: HashSet<String>, pub restate: Vec<DriftReason>, pub distribute: Vec<String>, pub all: bool }

/// 🧭️ How one projection run is scoped and what it may write.
pub struct ProjectionOptions { pub root: String, pub apply: bool, pub under: String, pub formats: HashSet<String>, pub closing: bool, pub replace: HashSet<String>, pub restate: Vec<DriftReason>, pub distribute: Vec<String>, pub unowned: Option<Vec<UnownedParser>>, pub catalog: Option<Rc<SchemaCatalog>> }

impl ProjectionOptions {
    /// 🧭️ The options a command line states.
    pub fn from_arguments(root: &str, arguments: &Arguments) -> ProjectionOptions {
        ProjectionOptions { root: root.to_owned(), apply: arguments.command == "apply", under: arguments.under.clone(), formats: arguments.formats.clone(), closing: arguments.closing, replace: arguments.replace.clone(), restate: arguments.restate.clone(), distribute: arguments.distribute.clone(), unowned: None, catalog: None }
    }
}

/// 📊️ What one projection run did or would do.
pub struct ProjectionReport { pub mode: String, pub under: String, pub closing: bool, pub added: Vec<(String, usize)>, pub files_touched: usize, pub refused: Vec<String>, pub rust_absent: Vec<String>, pub touched: Vec<String> }

fn refusal(en: String, de: String) -> Failure { Failure::new(en, de) }

/// 🔤️ Reads `<report|apply|check> [--under <path>] [--formats a,b] [--closing] [--replace A,B] [--restate open,stale,… | all] [--distribute <leaf folder>,…] [--all]`; a mistyped flag is refused.
pub fn parse_projection_arguments(argv: &[String]) -> Result<Arguments, Failure> {
    let named = argv.first().is_some_and(|word| !word.starts_with("--"));
    let command = if named { argv[0].clone() } else { "report".to_owned() };
    if !["report", "apply", "check"].contains(&command.as_str()) {
        let shown = json_string(&command, false);
        return Err(refusal(format!("unknown command {shown} (expected report | apply | check)."), format!("unbekannter Befehl {shown} (erwartet report | apply | check).")));
    }
    let mut at = usize::from(named);
    while at < argv.len() {
        let token = argv[at].as_str();
        if ["--under", "--formats", "--replace", "--restate", "--distribute"].contains(&token) {
            if argv.get(at + 1).is_none_or(|found| found.starts_with("--")) { return Err(refusal(format!("{token} requires a value."), format!("{token} verlangt einen Wert."))); }
            at += 1;
        } else if !["--closing", "--all"].contains(&token) {
            let shown = json_string(token, false);
            return Err(refusal(format!("unknown argument {shown}."), format!("unbekanntes Argument {shown}.")));
        }
        at += 1;
    }
    let value = |flag: &str| argv.iter().position(|word| word == flag).and_then(|position| argv.get(position + 1)).cloned();
    let formats_text = value("--formats").unwrap_or_else(|| DEFAULT_FORMATS.join(","));
    let mut formats: HashSet<String> = HashSet::new();
    for format in formats_text.split(',') {
        if !DEFAULT_FORMATS.contains(&format) {
            let shown = json_string(format, false);
            let expected = DEFAULT_FORMATS.join(" | ");
            return Err(refusal(format!("unknown format {shown} (expected {expected})."), format!("unbekanntes Format {shown} (erwartet {expected}).")));
        }
        formats.insert(format.to_owned());
    }
    let restated: Vec<String> = value("--restate").unwrap_or_default().split(',').filter(|reason| !reason.is_empty()).map(str::to_owned).collect();
    let mut restate: Vec<DriftReason> = Vec::new();
    if restated.iter().any(|reason| reason == "all") { restate.extend(RESTATE_REASONS); } else {
        for reason in &restated {
            match RESTATE_REASONS.iter().find(|known| known.name() == reason) {
                Some(known) => if !restate.contains(known) { restate.push(*known) },
                None => {
                    let shown = json_string(reason, false);
                    let expected = RESTATE_REASONS.iter().map(|known| known.name()).collect::<Vec<_>>().join(" | ");
                    return Err(refusal(format!("unknown restate reason {shown} (expected {expected} | all)."), format!("unbekannter Restate-Grund {shown} (erwartet {expected} | all).")));
                }
            }
        }
    }
    Ok(Arguments {
        command, under: value("--under").unwrap_or_else(|| DEFAULT_SCOPE.to_owned()), formats, closing: argv.iter().any(|word| word == "--closing"),
        replace: value("--replace").map(|text| text.split(',').map(str::to_owned).collect()).unwrap_or_default(), restate,
        distribute: value("--distribute").unwrap_or_default().split(',').filter(|folder| !folder.is_empty()).map(str::to_owned).collect(), all: argv.iter().any(|word| word == "--all"),
    })
}

struct Entry { type_text: Option<String>, typed: bool, parser: Option<String>, local: HashSet<String>, foreign: Ordered<String> }

struct Plan { entries: Ordered<Entry>, exports: Vec<String>, export_set: Rc<HashSet<String>>, helper: String }

fn sorted(keys: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut found: Vec<String> = keys.into_iter().collect();
    found.sort_by(|left, right| code_point_order(left, right));
    found
}

fn add_one(counts: &mut Ordered<usize>, key: &str) {
    let next = counts.get(key).copied().unwrap_or(0) + 1;
    counts.insert(key, next);
}

fn settle(root: &str, plans: &Ordered<Plan>, closing: bool, sources: &SourceStore, refused: &mut Vec<String>, replaces: &dyn Fn(&str, &str) -> bool) -> HashSet<ParserKey> {
    let mut candidates: HashMap<ParserKey, &Entry> = HashMap::new();
    for (target, plan) in plans.iter() { for (name, entry) in plan.entries.iter() { if entry.parser.is_some() && entry.typed { candidates.insert(parser_key(target, name), entry); } } }
    let mut emit: HashSet<ParserKey> = candidates.keys().cloned().collect();
    if closing {
        let mut needed: HashSet<ParserKey> = HashSet::new();
        let mut stack: Vec<ParserKey> = Vec::new();
        let calls = regex(r"\bparse([A-Z][A-Za-z0-9]*)\(", "gu");
        for (target, plan) in plans.iter() {
            let source = sources.parsers(target);
            let mut called: HashSet<String> = calls.find_iter(&source).iter().map(|matched| matched.group(&source, 1).unwrap_or("").to_owned()).collect();
            for name in &plan.exports { if replaces(target, name) { called.insert(name.clone()); } }
            for name in sorted(called) {
                if plan.export_set.contains(&name) && ((!defines_parser(&source, &name) && !imports_parser(&source, &name)) || replaces(target, &name)) { stack.push(parser_key(target, &name)); }
            }
        }
        while let Some(key) = stack.pop() {
            if needed.contains(&key) { continue; }
            let (owner, name) = parser_key_parts(&key);
            let Some(entry) = candidates.get(&key) else {
                refused.push(format!("dangling parse{name} {} has no renderable parser", portable(root, owner)));
                continue;
            };
            needed.insert(key.clone());
            let text = sources.parsers(owner);
            for callee in sorted(entry.local.iter().cloned()) { if !defines_parser(&text, &callee) && !imports_parser(&text, &callee) { stack.push(parser_key(owner, &callee)); } }
            for foreign_key in sorted(entry.foreign.keys().cloned()) {
                let (foreign_owner, callee) = parser_key_parts(&foreign_key);
                if !defines_parser(&sources.parsers(foreign_owner), callee) { stack.push(foreign_key.clone()); }
            }
        }
        emit = needed;
    }
    let available = |emit: &HashSet<ParserKey>, owner: &str, name: &str| emit.contains(&parser_key(owner, name)) || defines_parser(&sources.parsers(owner), name) || imports_parser(&sources.parsers(owner), name);
    let mut changed = true;
    while changed {
        changed = false;
        for key in sorted(emit.iter().cloned()) {
            let Some(entry) = candidates.get(&key) else { continue };
            let (owner, name) = parser_key_parts(&key);
            let mut missing: Vec<String> = sorted(entry.local.iter().cloned()).into_iter().filter(|callee| !available(&emit, owner, callee)).map(|callee| format!("parse{callee}")).collect();
            for foreign_key in sorted(entry.foreign.keys().cloned()) {
                let (foreign_owner, callee) = parser_key_parts(&foreign_key);
                if !available(&emit, foreign_owner, callee) { missing.push(format!("parse{callee}")); }
            }
            if !missing.is_empty() {
                refused.push(format!("parser {name} {} needs {}", portable(root, owner), missing.join(", ")));
                emit.remove(&key);
                changed = true;
            }
        }
    }
    emit
}

fn leaf_specifier(from: &str, to: &str, owner: &Owner) -> Option<String> {
    if owner.shared { return owner.specifier.clone(); }
    let path = paths::relative(&paths::dirname(from), to).replace('\\', "/");
    Some(if path.starts_with('.') { path } else { format!("./{path}") })
}

struct DocScope { me: Weak<DocScope>, index: Rc<OwnerIndex>, document: Option<Rc<Dict>>, leaf: String, receiver: String, qualifier: Option<String> }

impl DocScope {
    fn new(index: Rc<OwnerIndex>, document: Option<Rc<Dict>>, leaf: &str, receiver: &str, qualifier: Option<&str>) -> Rc<DocScope> {
        Rc::new_cyclic(|me| DocScope { me: me.clone(), index, document, leaf: leaf.to_owned(), receiver: receiver.to_owned(), qualifier: qualifier.map(str::to_owned) })
    }

    fn named(&self, name: &str) -> String {
        match &self.qualifier { None => name.to_owned(), Some(qualifier) => format!("import({}).{name}", json_string(qualifier, false)) }
    }
}

impl TypeScope for DocScope {
    fn resolve(&self, reference: &str) -> Option<TypeResolution> {
        let hash = reference.find('#');
        let location = hash.map_or(reference, |at| &reference[..at]);
        let pointer = hash.map_or("", |at| &reference[at + 1..]);
        let document_id = self.document.as_ref().and_then(|document| document.get("$id")).and_then(Value::string);
        let foreign = !location.is_empty() && Some(location) != document_id;
        let owner = if foreign { find_owner(&self.index, location, &self.leaf) } else { None };
        let last: Option<String> = if pointer.is_empty() { owner.as_ref().and_then(|found| found.root.clone()) } else { pointer.rsplit('/').next().map(str::to_owned) };
        if foreign && owner.is_none() { return last.filter(|name| is_export_name(name) && !pointer.is_empty()).map(TypeResolution::Text); }
        let exported = last.as_deref().is_some_and(|name| is_export_name(name) && owner.as_ref().map_or_else(|| pointer.starts_with('/'), |found| found.exports.contains(name)));
        if let Some(owner) = owner {
            let specifier = leaf_specifier(&self.receiver, &owner.ts, &owner)?;
            if exported { return Some(TypeResolution::Text(format!("import({}).{}", json_string(&specifier, false), last.unwrap_or_default()))); }
            if !pointer.starts_with('/') { return None; }
            let target = owner.document.as_deref().and_then(|document| pointed_document(pointer, document))?;
            return Some(TypeResolution::Node { node: target.clone(), scope: DocScope::new(self.index.clone(), owner.document.clone(), &owner.ts, &self.receiver, Some(&specifier)) });
        }
        if exported { return Some(TypeResolution::Text(self.named(&last.unwrap_or_default()))); }
        if !pointer.starts_with('/') { return None; }
        let target = self.document.as_deref().and_then(|document| pointed_document(pointer, document))?;
        Some(TypeResolution::Node { node: target.clone(), scope: self.me.upgrade()? })
    }
}

fn render_in_format(format: &str, name: &str, definition: &Dict, taken: Taken<'_>, scope: &DocScope) -> Option<String> {
    if format == GRAPHQL { render_graphql(name, definition, taken) } else if format == PROTOBUF { render_proto(name, definition, taken) } else { render_ts_type(name, definition, Some(scope)) }
}

fn write_failure(root: &str, path: &str, error: std::io::Error) -> Failure {
    let shown = portable(root, path);
    Failure::new(format!("cannot write {shown}: {error}"), format!("{shown} kann nicht geschrieben werden: {error}"))
}

fn no_module(under: &str) -> Failure {
    let shown = json_string(under, false);
    Failure::new(format!("no schema module under {shown}."), format!("kein Schema-Modul unter {shown}."))
}

fn catalog_of(root: &str, given: &Option<Rc<SchemaCatalog>>) -> Rc<SchemaCatalog> { given.clone().unwrap_or_else(|| Rc::new(SchemaCatalog::new(root, &GitLister))) }

/// 📤️ Projects the exports of every schema module under `options.under`; `report` only plans, `apply` writes the leaves.
pub fn project_parsers(options: &ProjectionOptions, probe: &Probe<'_>) -> Result<ProjectionReport, Failure> {
    let root = options.root.as_str();
    let (under, formats, closing, replace) = (options.under.as_str(), &options.formats, options.closing, &options.replace);
    let catalog = catalog_of(root, &options.catalog);
    let mut restated: HashSet<ParserKey> = HashSet::new();
    if !options.restate.is_empty() {
        let registry = match &options.unowned { Some(rows) => rows.clone(), None => load_unowned()? };
        let unowned: HashSet<String> = registry.iter().map(|row| unowned_key(&row.path, &row.name)).collect();
        for row in audit_leaves(root, under, Some(&catalog), probe)?.drift {
            if row.reason != DriftReason::Unrenderable && row.reason != DriftReason::Duplicate && options.restate.contains(&row.reason) && !unowned.contains(&unowned_key(&row.path, &row.name)) { restated.insert(parser_key(&paths::join(&[root, &row.leaf]), &row.name)); }
        }
    }
    let replaces = |target: &str, name: &str| replace.contains(name) || restated.contains(&parser_key(target, name));
    let index: Rc<OwnerIndex> = Rc::new(build_owner_index(root, &catalog));
    let specifiers: HashMap<String, String> = index.values().filter_map(|owner| owner.specifier.clone().map(|specifier| (owner.ts.clone(), specifier))).collect();
    let sources = SourceStore::new();
    let mut promised: HashSet<ParserKey> = HashSet::new();
    let mut added: Ordered<usize> = Ordered::new();
    let mut refused: Vec<String> = Vec::new();
    let mut rust_absent: Vec<String> = Vec::new();
    let mut touched: BTreeSet<String> = BTreeSet::new();
    let mut plans: Ordered<Plan> = Ordered::new();
    let modules = catalog.modules(under);
    if modules.is_empty() { return Err(no_module(under)); }
    for scan_pass in 0..2 {
        let dry = scan_pass == 0;
        plans.clear();
        added.clear();
        refused.clear();
        rust_absent.clear();
        touched.clear();
        for module in &modules {
            probe.step(module)?;
            let provided: Vec<&str> = FORMATS.iter().copied().filter(|format| exists(&paths::join(&[root, module, leaf_name(format)]))).collect();
            let document_paths = catalog.documents(module);
            let siblings: Vec<String> = document_paths.iter().map(|other| leaf_path(root, module, &facet_of(module, other), TS)).collect();
            for path in &document_paths {
                let Some(document) = catalog.store.read(path) else { continue };
                let facet = facet_of(module, path);
                let exports = exports_of(&document);
                if exports.is_empty() { continue; }
                let ts_target = leaf_path(root, module, &facet, TS);
                let scope = DocScope::new(index.clone(), Some(document.clone()), &ts_target, &ts_target, None);
                let document_id: Option<String> = document.get("$id").and_then(Value::string).map(str::to_owned);
                for format in provided.iter().copied() {
                    if format == JSON_SCHEMA { continue; }
                    let target = leaf_path(root, module, &facet, format);
                    if !exists(&target) { continue; }
                    let relative_target = portable(root, &target);
                    let source = sources.parsers(&target);
                    let mut appended: Vec<String> = Vec::new();
                    let helper = existing_helper(&source).unwrap_or_else(|| helper_prefix(document.get("$id")));
                    if format == TS && plans.get(&target).is_none() {
                        let names: Vec<String> = exports.items().iter().map(|(name, _)| (*name).to_owned()).collect();
                        plans.insert(&target, Plan { entries: Ordered::new(), export_set: Rc::new(names.iter().cloned().collect()), exports: names, helper: helper.clone() });
                    }
                    let export_set = plans.get(&target).filter(|_| format == TS).map(|plan| plan.export_set.clone());
                    for (name, definition) in exports.items().iter().copied() {
                        if let Some(Value::Arr(restricted)) = definition.get("x-semio-formats") { if !restricted.iter().any(|item| item.is_str(format)) { continue; } }
                        let mut present = declares(format, &sources.declarations(&target), name);
                        let mut type_text: Option<String> = None;
                        if !present && formats.contains(format) && !(closing && format == TS) {
                            let rendered = {
                                let taken = |other: &str| exports.has(other) || declares(format, &sources.declarations(&target), other) || declares(format, &appended.join("\n"), other);
                                let binding = if format == TS { imported_names(&sources.read(&target)).get(name).cloned() } else { None };
                                let origin = binding.as_ref().filter(|(spec, is_type)| *is_type && spec.starts_with('.')).map(|(spec, _)| paths::relative(root, &paths::resolve(&paths::dirname(&target), spec)));
                                match (origin, binding) {
                                    (Some(origin), Some((spec, _))) => if !paths::is_absolute(&origin) && origin != ".." && !origin.starts_with("../") && !origin.starts_with("..\\") { Some(format!("export type {{ {name} }} from {};\n", json_string(&spec, false))) } else { None },
                                    _ => render_in_format(format, name, definition, &taken, &scope),
                                }
                            };
                            let Some(rendered) = rendered else {
                                refused.push(format!("{format} {name} {relative_target}"));
                                continue;
                            };
                            type_text = Some(rendered.clone());
                            if format != TS {
                                appended.push(rendered);
                                add_one(&mut added, format);
                            }
                            present = true;
                        } else if !present && format == TS && closing {
                            type_text = render_ts_type(name, definition, Some(&*scope));
                            present = type_text.is_some();
                        } else if !present && format == RUST {
                            rust_absent.push(format!("{name} {relative_target}"));
                            continue;
                        }
                        if format == TS && (!declares_parser(&source, name) || replaces(&target, name)) {
                            let context = Context::new(&helper, document_id.clone(), &index, &target, &siblings, &sources, &promised, true, Some(document.clone()), export_set.clone());
                            let rendered = if present { render_parser(name, definition, &context, declared_optional_fields(&sources.declarations(&target), name).as_ref()) } else { None };
                            if rendered.is_none() && present { refused.push(format!("parser {name} {relative_target}")); }
                            let mut local = context.local.borrow().clone();
                            local.remove(name);
                            let foreign = context.foreign.borrow().clone();
                            if let Some(plan) = plans.get_mut(&target) { plan.entries.insert(name, Entry { type_text, typed: present, parser: rendered, local, foreign }); }
                        }
                    }
                    if format == TS || appended.is_empty() || !options.apply || dry { continue; }
                    let text = format!("{}\n\n{}\n", trim_end(&source), trim_end(&appended.join("\n")));
                    sources.write(&target, &text).map_err(|error| write_failure(root, &target, error))?;
                    touched.insert(relative_target);
                }
            }
        }
        for (owner, plan) in plans.iter() { for (name, entry) in plan.entries.iter() { if entry.parser.is_some() { promised.insert(parser_key(owner, name)); } } }
    }
    let emit = settle(root, &plans, closing || !replace.is_empty() || !restated.is_empty(), &sources, &mut refused, &replaces);
    let spread = &options.distribute;
    let mut drifted: HashSet<ParserKey> = HashSet::new();
    if !spread.is_empty() { for row in audit_leaves(root, under, Some(&catalog), probe)?.drift { drifted.insert(parser_key(&paths::join(&[root, &row.leaf]), &row.name)); } }
    let distributes = |target: &str| spread.iter().any(|folder| portable(root, target).starts_with(&format!("{folder}/")));
    let mut kept: HashMap<String, Vec<String>> = HashMap::new();
    let mut fresh: HashMap<String, Vec<String>> = HashMap::new();
    for (target, plan) in plans.iter() {
        let keep = sorted(emit.iter().map(|key| parser_key_parts(key)).filter(|(owner, _)| owner == target).map(|(_, name)| name.to_owned()));
        let leaf = sources.read(target);
        let region = leaf.find(PARSER_REGION);
        let names = match region { Some(start) if distributes(target) => owned_parser_names(&leaf[start..]).into_iter().filter(|name| plan.export_set.contains(name) && !keep.contains(name) && !replaces(target, name) && !drifted.contains(&parser_key(target, name))).collect(), _ => Vec::new() };
        kept.insert(target.clone(), keep);
        fresh.insert(target.clone(), names);
    }
    let mut pins: HashMap<String, Rc<HashSet<String>>> = HashMap::new();
    for (target, plan) in plans.iter() {
        let files = ParserFiles::new(&sources, target, Pin::None);
        let keep = &kept[target];
        let names = sorted(plan.exports.iter().filter(|name| keep.contains(name) || files.defining_file(name).is_some()).cloned());
        let local: HashMap<String, HashSet<String>> = keep.iter().filter_map(|name| plan.entries.get(name).map(|entry| (name.clone(), entry.local.clone()))).collect();
        pins.insert(target.clone(), pinned_parsers(&sources, target, &names, &local, &fresh[target].iter().cloned().collect()));
    }
    let moving: HashMap<String, HashSet<String>> = fresh.iter().map(|(target, names)| (target.clone(), names.iter().cloned().collect())).collect();
    let homes = ParserHomes::new(&sources, pins, specifiers.keys().cloned().collect(), moving);
    for (target, plan) in plans.iter() {
        let keep = &kept[target];
        let spreads = distributes(target);
        let files = homes.files(target);
        let promotions: Vec<String> = plan.exports.iter().filter(|name| files.defining_file(name).is_some_and(|file| file != *target) && files.placement_of(name) == *target).cloned().collect();
        if keep.is_empty() && !spreads && promotions.is_empty() { continue; }
        let mut writer = LeafWriter::new(&sources, root, target, &plan.helper, options.apply, &specifiers, &homes);
        for name in keep {
            let Some(entry) = plan.entries.get(name) else { continue };
            if let Some(block) = &entry.type_text { if !declares(TS, &sources.declarations(target), name) { writer.add_type(block); add_one(&mut added, TS); } }
            let text = entry.parser.clone().unwrap_or_default();
            let foreign: Vec<(String, String)> = entry.foreign.iter().map(|(key, binding)| (key.clone(), binding.clone())).collect();
            let closed_call = text.contains(&format!("{}Closed(", plan.helper));
            if replaces(target, name) && defines_parser(&sources.parsers(target), name) {
                add_one(&mut added, "restated");
                writer.restate(name, &text, &foreign, closed_call)?;
            } else {
                writer.add(name, &text, &foreign, closed_call);
                add_one(&mut added, "parser");
            }
        }
        if spreads { writer.distribute(&fresh[target]); }
        writer.promote(&promotions)?;
        for file in writer.finish()? { touched.insert(file); }
    }
    Ok(ProjectionReport { mode: if options.apply { "apply" } else { "report" }.to_owned(), under: under.to_owned(), closing, added: added.iter().map(|(key, count)| (key.clone(), *count)).collect(), files_touched: touched.len(), refused, rust_absent, touched: touched.into_iter().collect() })
}

/// 🌊️ A projected parser that no longer equals what the current schema and renderers produce: `path` is the file that holds it, `leaf` the leaf of its schema document.
#[derive(Clone)]
pub struct ParserDrift { pub path: String, pub leaf: String, pub name: String, pub reason: DriftReason, pub actual: String, pub expected: Option<String> }

/// 🕵️ What one audit found: the drifted parsers, and the leaves whose parsers call `<prefix>Closed` without a helper block that defines it.
pub struct ParserAudit { pub drift: Vec<ParserDrift>, pub helperless: Vec<String> }

fn map_conversions(text: &str) -> usize { text.matches("Object.entries(").count() }

/// 🍂️ Re-renders every parser below a parser region in the files of each leaf's module tree and lists the ones whose text differs from the projection of the current schema, the ones defined in two files, and the leaves that call `<prefix>Closed` without defining it, or that hold parser regions without a helper block.
pub fn audit_leaves(root: &str, under: &str, catalog: Option<&Rc<SchemaCatalog>>, probe: &Probe<'_>) -> Result<ParserAudit, Failure> {
    let catalog = catalog.cloned().unwrap_or_else(|| Rc::new(SchemaCatalog::new(root, &GitLister)));
    let index: OwnerIndex = build_owner_index(root, &catalog);
    let sources = SourceStore::new();
    let promised: HashSet<ParserKey> = HashSet::new();
    let mut drift: Vec<ParserDrift> = Vec::new();
    let mut helperless: Vec<String> = Vec::new();
    let mut audited: HashSet<String> = HashSet::new();
    let self_call = regex(r#"^export function parse(\w+)\(value: unknown, at = "\$"\): \1 \{\n  return parse\1\(value[^\n]*\n\}\n"#, "gmu");
    for module in catalog.modules(under) {
        probe.step(&module)?;
        let document_paths = catalog.documents(&module);
        let siblings: Vec<String> = document_paths.iter().map(|other| leaf_path(root, &module, &facet_of(&module, other), TS)).collect();
        for path in &document_paths {
            let document = catalog.store.read(path);
            let target = leaf_path(root, &module, &facet_of(&module, path), TS);
            let Some(document) = document else { continue };
            if !exists(&target) { continue; }
            let regions: Vec<(String, Rc<str>, usize)> = sources.owned(&target).iter().filter_map(|file| { let text = sources.read(file); text.find(PARSER_REGION).map(|region| (file.clone(), text, region)) }).collect();
            if regions.is_empty() { continue; }
            let source = sources.read(&target);
            let helper = existing_helper(&source).unwrap_or_else(|| helper_prefix(document.get("$id")));
            let relative_target = portable(root, &target);
            if audited.insert(target.clone()) {
                let closed_call = format!("{helper}Closed(");
                let defined = regex(&format!(r"^export const {}Closed\b", escape_regexp(&helper)), "m").is_match(&source);
                if (regions.iter().any(|(_, text, _)| text.contains(&closed_call)) && !defined) || !source.contains(PARSER_REGION) { helperless.push(relative_target.clone()); }
            }
            let exports = exports_of(&document);
            let reserved = Rc::new(exports.names());
            let document_id: Option<String> = document.get("$id").and_then(Value::string).map(str::to_owned);
            for (name, definition) in exports.items().iter().copied() {
                let mut found: Vec<(String, String)> = Vec::new();
                for (file, text, region) in &regions {
                    if let Some((start, end)) = parser_range(text, name) { if start >= *region { found.push((portable(root, file), text[start..end].to_owned())); } }
                }
                let mut rows = found.into_iter();
                let first = rows.next();
                for (extra_path, extra_text) in rows { drift.push(ParserDrift { path: extra_path, leaf: relative_target.clone(), name: name.to_owned(), reason: DriftReason::Duplicate, actual: extra_text, expected: None }); }
                let Some((first_path, first_text)) = first else { continue };
                let render = |closed: bool| {
                    let context = Context::new(&helper, document_id.clone(), &index, &target, &siblings, &sources, &promised, closed, Some(document.clone()), Some(reserved.clone()));
                    render_parser(name, definition, &context, declared_optional_fields(&sources.declarations(&target), name).as_ref())
                };
                let rendered = render(true);
                if rendered.as_deref() == Some(first_text.as_str()) { continue; }
                let open = if rendered.is_some() { render(false) } else { None };
                let reason = match &rendered {
                    None => DriftReason::Unrenderable,
                    Some(text) => if open.as_deref() == Some(first_text.as_str()) { DriftReason::Open } else if map_conversions(text) > map_conversions(&first_text) { DriftReason::UntypedMap } else { DriftReason::Stale },
                };
                drift.push(ParserDrift { path: first_path, leaf: relative_target.clone(), name: name.to_owned(), reason, actual: first_text, expected: rendered });
            }
            for (file, text, region) in &regions {
                for call in self_call.find_iter(text) {
                    if call.start < *region { continue; }
                    let shown = portable(root, file);
                    let called = call.group(text, 1).unwrap_or("").to_owned();
                    match drift.iter().position(|entry| entry.path == shown && entry.name == called) {
                        Some(already) => drift[already].reason = DriftReason::SelfCall,
                        None => drift.push(ParserDrift { path: shown, leaf: relative_target.clone(), name: called, reason: DriftReason::SelfCall, actual: text[call.start..call.end].to_owned(), expected: None }),
                    }
                }
            }
        }
    }
    Ok(ParserAudit { drift, helperless })
}

/// 🩺️ The freshness verdict of the projection over a scope.
pub struct ParserCheck { pub pending: Vec<String>, pub dangling: Vec<String>, pub helperless: Vec<String>, pub drift: Vec<ParserDrift>, pub orphans: Vec<UnownedParser>, pub unowned: usize, pub ok: bool }

/// 🚦️ Freshness gate over the checked scopes: the closing projection must write nothing and leave no call dangling, every parser must equal the projection of its schema (the listed unowned parsers excepted), every call of `<prefix>Closed` needs its helper, and a listed parser must still drift.
pub fn check_parsers(root: &str, scopes: Option<&[String]>, unowned: Option<&[UnownedParser]>, probe: &Probe<'_>) -> Result<ParserCheck, Failure> {
    let mut pending: Vec<String> = Vec::new();
    let mut dangling: Vec<String> = Vec::new();
    let mut helperless: Vec<String> = Vec::new();
    let mut found: Vec<ParserDrift> = Vec::new();
    let catalog = Rc::new(SchemaCatalog::new(root, &GitLister));
    let requested: Vec<String> = scopes.map_or_else(|| CHECKED_SCOPES.iter().map(|scope| (*scope).to_owned()).collect(), <[String]>::to_vec);
    let checked: Vec<String> = requested.iter().filter(|scope| !catalog.modules(scope).is_empty()).cloned().collect();
    if checked.is_empty() {
        let shown = format!("[{}]", requested.iter().map(|scope| json_string(scope, false)).collect::<Vec<_>>().join(","));
        return Err(Failure::new(format!("no schema module under {shown}."), format!("kein Schema-Modul unter {shown}.")));
    }
    let registry: Vec<UnownedParser> = match unowned { Some(rows) => rows.to_vec(), None => load_unowned()? };
    let dangles = regex(r"^parser \S+ \S+ needs ", "u");
    for under in &checked {
        let options = ProjectionOptions { root: root.to_owned(), apply: false, under: under.clone(), formats: HashSet::from([TS.to_owned()]), closing: true, replace: HashSet::new(), restate: Vec::new(), distribute: Vec::new(), unowned: None, catalog: Some(catalog.clone()) };
        let closing = project_parsers(&options, probe)?;
        pending.extend(closing.touched);
        dangling.extend(closing.refused.into_iter().filter(|row| row.starts_with("dangling ") || dangles.is_match(row)));
        let audit = audit_leaves(root, under, Some(&catalog), probe)?;
        found.extend(audit.drift);
        helperless.extend(audit.helperless);
    }
    let listed: HashSet<String> = registry.iter().map(|row| unowned_key(&row.path, &row.name)).collect();
    let drifted: HashSet<String> = found.iter().map(|row| unowned_key(&row.path, &row.name)).collect();
    let total = found.len();
    let drift: Vec<ParserDrift> = found.into_iter().filter(|row| !listed.contains(&unowned_key(&row.path, &row.name))).collect();
    let orphans: Vec<UnownedParser> = registry.into_iter().filter(|row| checked.iter().any(|scope| row.path == *scope || row.path.starts_with(&format!("{scope}/"))) && !drifted.contains(&unowned_key(&row.path, &row.name))).collect();
    let ok = pending.is_empty() && dangling.is_empty() && helperless.is_empty() && drift.is_empty() && orphans.is_empty();
    Ok(ParserCheck { unowned: total - drift.len(), pending, dangling, helperless, drift, orphans, ok })
}

/// 📓️ The verdict as the gate prints it.
pub fn render_parser_check(check: &ParserCheck) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.extend(check.pending.iter().map(|path| format!("PENDING {path}")));
    lines.extend(check.dangling.iter().map(|row| format!("DANGLING {row}")));
    lines.extend(check.helperless.iter().map(|path| format!("HELPERLESS {path}")));
    lines.extend(check.drift.iter().map(|row| format!("DRIFT {} {} {}", row.reason.name(), row.name, row.path)));
    lines.extend(check.orphans.iter().map(|row| format!("ORPHAN {} {}", row.name, row.path)));
    lines.push(format!("[schema parsers check] {}: pending={} dangling={} helperless={} drift={} orphans={} unowned={}", if check.ok { "fresh" } else { "stale" }, check.pending.len(), check.dangling.len(), check.helperless.len(), check.drift.len(), check.orphans.len(), check.unowned));
    format!("{}\n", lines.join("\n"))
}

fn count(value: usize) -> Value { Value::Num(Num { value: value as f64, big: None }) }

/// 🧾️ The report as the command prints it: one JSON summary line, then the first refusals, the Rust entities that exist nowhere and every touched leaf.
pub fn render_projection_report(report: &ProjectionReport) -> String {
    let mut added = Dict::new();
    for (key, total) in &report.added { added.set(key, count(*total)); }
    let mut summary = Dict::new();
    summary.set("mode", Value::Str(report.mode.clone()));
    summary.set("under", Value::Str(report.under.clone()));
    summary.set("closing", Value::Bool(report.closing));
    summary.set("added", Value::Obj(added));
    summary.set("filesTouched", count(report.files_touched));
    summary.set("refused", count(report.refused.len()));
    summary.set("rustAbsent", count(report.rust_absent.len()));
    let mut lines = vec![json_value(&Value::Obj(summary), false)];
    lines.extend(report.refused.iter().take(60).map(|row| format!("REFUSED {row}")));
    lines.extend(report.rust_absent.iter().take(30).map(|row| format!("RUST-ABSENT {row}")));
    lines.extend(report.touched.iter().map(|path| format!("TOUCHED {path}")));
    format!("{}\n", lines.join("\n"))
}
