//! 🧮️ Walks every schema module, reads its documents and derives the scope catalog and every finding, branch by branch like the TypeScript
//! `inventorySchemaScopes`; the catalog bytes and the finding list are byte-identical to the TypeScript result.
//! @see ../../🧾️schema-scope-catalog/🟦️.ts (`inventorySchemaScopes`)

use crate::corpus::{is_schema_definition_document, schema_embedded_example_authority, schema_root_authority, schema_test_corpus_definition};
use crate::document::{Document, Rules};
use crate::export_scan::Source;
use crate::json::{self, Json};
use crate::taxonomy::Taxonomy;
use crate::walk::{walk_schema_tree, Walk};
use crate::{Diagnostic, Log, Stop};
use semio_framework_hash::sha256_hex;
use semio_framework_repo_command_context::Context;
use semio_framework_repo_js_regex::Regex;
use semio_framework_repo_discovery::path_matching::PathMatcher;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// 🚫️ The twin formats whose export completeness is not checked: the leaf is hand-curated, not a name-for-name twin of the exports.
pub const EXPORT_COMPLETENESS_EXCLUDED_FORMATS: [&str; 1] = ["📜️wit"];

const RETIRED_SCHEMA_DIR: &str = "🛂️schema";
const COLLECTION_LEAF: &str = r"^(?:(?:📐️|🔣️|🧬️)?schema\.json|.+\.schema\.json)$";

/// 🎚️ One schema module on disk together with the owner level that admits it.
#[derive(Debug, Clone)]
pub struct Module {
    pub module_path: String,
    pub owner_path: String,
    pub level: Option<String>,
    pub facet_kind_id: String,
    pub scope_id: Option<String>,
    pub formats: Vec<(String, String)>,
    pub documents: Vec<Document>,
    pub hashes: Vec<(String, String)>,
}

/// 📚️ Where one export is declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogExport {
    pub file: String,
    pub facet: String,
}

/// 📇️ One catalog row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogScope {
    pub path: String,
    pub level: String,
    pub facet_kind: String,
    pub formats: Vec<(String, String)>,
    pub exports: Vec<(String, CatalogExport)>,
    pub depends_on: Vec<String>,
    pub hashes: Vec<(String, String)>,
}

/// ➕️ Provenance header plus the deterministic scope table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    pub contract_id: String,
    pub generator: String,
    pub taxonomy_schema_version: u64,
    pub json_schema_dialect: String,
    pub scopes: Vec<(String, CatalogScope)>,
}

impl Catalog {
    /// 🔎️ One catalog row by scope id.
    pub fn scope(&self, id: &str) -> Option<&CatalogScope> { self.scopes.binary_search_by(|(name, _)| name.as_str().cmp(id)).ok().map(|at| &self.scopes[at].1) }
}

/// 📋️ Everything one repository walk produced.
#[derive(Debug, Clone)]
pub struct Inventory {
    pub modules: Vec<Module>,
    pub catalog: Catalog,
    pub diagnostics: Vec<Diagnostic>,
    pub placement: Vec<Diagnostic>,
    pub definition_modules: Vec<String>,
}

struct Tools<'a> {
    taxonomy: &'a Taxonomy,
    matcher: RefCell<PathMatcher>,
    roots: Vec<&'a str>,
    root_memo: RefCell<HashMap<String, bool>>,
    collection_leaf: Regex,
}

impl<'a> Tools<'a> {
    fn new(taxonomy: &'a Taxonomy) -> Result<Self, String> {
        let levels = &taxonomy.owner_levels;
        let tools = Self {
            taxonomy,
            matcher: RefCell::new(PathMatcher::default()),
            roots: levels.fixture_owner_path_patterns.iter().filter(|pattern| !pattern.ends_with("/**")).map(String::as_str).collect(),
            root_memo: RefCell::new(HashMap::new()),
            collection_leaf: Regex::new(COLLECTION_LEAF, "u")?,
        };
        let patterns = levels.fixture_owner_path_patterns.iter().chain(&levels.excluded_owner_path_patterns).chain(levels.levels.iter().flat_map(|level| &level.path_patterns)).chain(&taxonomy.resolution.forbidden_placement_patterns);
        for pattern in patterns { let _ = tools.matcher.borrow_mut().matches("", pattern)?; }
        Ok(tools)
    }

    fn matches(&self, path: &str, pattern: &str) -> bool { self.matcher.borrow_mut().matches(path, pattern).unwrap_or(false) }

    fn root_matches(&self, prefix: &str) -> bool {
        if let Some(known) = self.root_memo.borrow().get(prefix) { return *known; }
        let found = self.roots.iter().any(|pattern| self.matches(prefix, pattern));
        self.root_memo.borrow_mut().insert(prefix.to_owned(), found);
        found
    }

    fn collection_path(&self, path: &str) -> bool {
        let member = &self.taxonomy.owner_levels.module_member_dir_name;
        let mut previous: Option<&str> = None;
        let mut start = 0;
        loop {
            let end = path[start..].find('/').map_or(path.len(), |offset| start + offset);
            let segment = &path[start..end];
            let skip = previous.is_some_and(|before| before == member);
            if !skip && self.root_matches(&path[..end]) { return true; }
            if end == path.len() { return false; }
            previous = Some(segment);
            start = end + 1;
        }
    }

    fn collection_contract_path(&self, path: &str) -> bool {
        let facet = &self.taxonomy.owner_levels.facet_dir_name;
        let mut start = 0;
        for segment in path.split('/') {
            let prefix = if start == 0 { "" } else { &path[..start - 1] };
            if (segment == facet || segment == RETIRED_SCHEMA_DIR) && self.collection_path(prefix) { return true; }
            start += segment.len() + 1;
        }
        self.collection_path(path) && path.rsplit('/').next().is_some_and(|last| self.collection_leaf.is_match(last))
    }

    fn owner_excluded(&self, owner: &str) -> bool { self.taxonomy.owner_levels.excluded_owner_path_patterns.iter().any(|pattern| self.matches(owner, pattern)) || self.collection_path(owner) }

    fn owner_level(&self, owner: &str) -> Option<&'a str> {
        if self.owner_excluded(owner) { return None; }
        self.taxonomy.owner_levels.levels.iter().find(|level| level.path_patterns.iter().any(|pattern| self.matches(owner, pattern))).map(|level| level.id.as_str())
    }

    fn module_owner_path(&self, module_path: &str) -> String {
        let parent = module_path.rfind('/').map_or("", |at| &module_path[..at]);
        if self.owner_level(parent).is_some() { parent.to_owned() } else if self.owner_level(module_path).is_some() { module_path.to_owned() } else { parent.to_owned() }
    }
}

fn read_text(root: &Path, path: &str) -> Option<String> { std::fs::read(root.join(path)).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned()) }

fn definition_module_paths(files: &[String], module_dir: &str, root: &Path, excluded: &dyn Fn(&str) -> bool) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut rejected = HashSet::new();
    for path in files {
        if !path.ends_with(".json") { continue; }
        let directories: Vec<&str> = path.split('/').collect();
        let directories = &directories[..directories.len() - 1];
        let Some(at) = directories.iter().rposition(|segment| *segment == module_dir) else { continue };
        let module_path = directories[..=at].join("/");
        if found.contains(&module_path) || rejected.contains(&module_path) { continue; }
        if excluded(&module_path) { rejected.insert(module_path); continue; }
        if let Some(text) = read_text(root, path) {
            if text.contains("json-schema.org") && json::parse(&text).is_ok_and(|parsed| is_schema_definition_document(&parsed)) { found.insert(module_path); }
        }
    }
    found
}

fn declared_semantic_kind(root: &Path, owner: &str, descriptor: &str) -> Option<String> {
    let text = read_text(root, &format!("{owner}/{descriptor}"))?;
    let parsed = json::parse(&text).ok()?;
    parsed.field("semanticKind").and_then(Json::as_str).filter(|kind| !kind.is_empty()).map(str::to_owned)
}

fn sort_diagnostics(list: &mut [Diagnostic]) { list.sort_by(|left, right| left.path.cmp(&right.path).then_with(|| left.code.cmp(&right.code)).then_with(|| left.detail.cmp(&right.detail))); }

struct ScopeFacts<'a> {
    scope_id: Option<String>,
    path: &'a str,
    exports: HashSet<&'a str>,
}

/// 🧬️ Inventories the repository: modules, catalog and every finding; a cancellation stops between modules and files.
pub fn inventory_schema_scopes(context: &Context<'_>, log: &Log<'_>, taxonomy: &Taxonomy) -> Result<Inventory, Stop> {
    let root = context.root;
    let Walk { directories, files } = walk_schema_tree(context, log, taxonomy, "")?;
    let rules = Rules::new(taxonomy)?;
    let tools = Tools::new(taxonomy)?;
    let resolution = &taxonomy.resolution;
    let facet_dir = taxonomy.owner_levels.facet_dir_name.as_str();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut module_paths: Vec<String> = directories.iter().filter(|path| path.ends_with(&format!("/{facet_dir}")) || path.as_str() == facet_dir).cloned().collect();
    module_paths.sort();
    let module_path_set: HashSet<&str> = module_paths.iter().map(String::as_str).collect();
    let file_set: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut sorted_files = files.clone();
    sorted_files.sort();
    let files_under = |prefix: &str| -> &[String] {
        let marker = format!("{prefix}/");
        let start = sorted_files.partition_point(|file| file.as_bytes() < marker.as_bytes());
        let length = sorted_files[start..].iter().take_while(|file| file.starts_with(&marker)).count();
        &sorted_files[start..start + length]
    };
    let format_leaves = taxonomy.formats.iter().map(|(id, kind)| Ok((id.as_str(), taxonomy.canonical_primary_filename(kind)?))).collect::<Result<Vec<_>, String>>()?;
    let owner_paths: Vec<String> = module_paths.iter().map(|path| tools.module_owner_path(path)).collect();
    let nested_owners: HashSet<&str> = owner_paths.iter().map(String::as_str).collect();
    let facet_chain: HashSet<&str> = taxonomy.child_dirs.iter().map(String::as_str).collect();
    let owned_by_nested_scope = |path: &str, module_path: &str| -> bool {
        let rest = &path[module_path.len() + 1..];
        let segments: Vec<&str> = rest.split('/').collect();
        (1..segments.len()).any(|index| nested_owners.contains(format!("{module_path}/{}", segments[..index].join("/")).as_str()))
    };
    let canonical_leaves: HashSet<&str> = format_leaves.iter().map(|(_, leaf)| leaf.as_str()).collect();
    let normative_format_id = taxonomy.default_normative_format()?;
    let normative_json_leaf = taxonomy.normative_leaf(&taxonomy.default_facet_kind)?;
    let is_facet_leaf = |path: &str, module_path: &str| -> bool {
        let rest = &path[module_path.len() + 1..];
        let segments: Vec<&str> = rest.split('/').collect();
        let (last, parents) = segments.split_last().unwrap_or((&"", &[]));
        canonical_leaves.contains(last) && parents.iter().all(|segment| facet_chain.contains(segment))
    };
    let descriptor_leaf = taxonomy.canonical_primary_filename(&taxonomy.mutation_descriptor_file_kind_id)?;
    let inert_declarations: RefCell<HashMap<String, HashSet<String>>> = RefCell::new(HashMap::new());
    let inert_schema_data = |path: &str| -> bool {
        if tools.collection_contract_path(path) { return false; }
        let segments: Vec<&str> = path.split('/').collect();
        for index in (1..segments.len()).rev() {
            let case_file = format!("{}/{descriptor_leaf}", segments[..index].join("/"));
            if !file_set.contains(case_file.as_str()) { continue; }
            if !inert_declarations.borrow().contains_key(&case_file) {
                let named: HashSet<String> = read_text(root, &case_file)
                    .and_then(|text| json::parse(&text).ok())
                    .and_then(|parsed| parsed.field(&taxonomy.owner_levels.inert_schema_data_keyword).and_then(Json::as_array).map(|items| items.iter().filter_map(|entry| entry.as_str().map(str::to_owned)).collect()))
                    .unwrap_or_default();
                inert_declarations.borrow_mut().insert(case_file.clone(), named);
            }
            if inert_declarations.borrow().get(&case_file).is_some_and(|declared| declared.contains(&segments[index..].join("/"))) { return true; }
        }
        false
    };
    let definition_modules = definition_module_paths(&sorted_files, facet_dir, root, &|module_path| tools.collection_path(module_path));
    let mut modules: Vec<Module> = Vec::new();
    let mut root_scope_paths: HashMap<String, Option<Vec<String>>> = HashMap::new();
    let mut root_documents: HashMap<String, Document> = HashMap::new();
    for (index, module_path) in module_paths.iter().enumerate() {
        if context.stopped() { return Err(Stop::Cancelled); }
        if index % 500 == 499 { log.line(&context.say(format!("module {} of {}", index + 1, module_paths.len()), format!("Modul {} von {}", index + 1, module_paths.len()))); }
        let owner_path = &owner_paths[index];
        if tools.collection_path(module_path) { continue; }
        let level = tools.owner_level(owner_path).map(str::to_owned);
        if level.is_none() {
            diagnostics.push(Diagnostic::new("schema-owner-ineligible", module_path, format!("{} is not a declared schemaScopeOwnerLevels level.", if owner_path.is_empty() { "." } else { owner_path })));
        }
        let walked: Vec<&String> = files_under(module_path).iter().filter(|path| !owned_by_nested_scope(path, module_path) && !tools.owner_excluded(path) && is_facet_leaf(path, module_path)).collect();
        let mut hashes: Vec<(String, String)> = Vec::new();
        let mut owned: Vec<&String> = Vec::new();
        for path in walked {
            let Ok(bytes) = std::fs::read(root.join(path)) else { continue };
            owned.push(path);
            let relative = path[module_path.len() + 1..].to_owned();
            let digest = sha256_hex(&bytes);
            match hashes.iter_mut().find(|(name, _)| *name == relative) { Some(slot) => slot.1 = digest, None => hashes.push((relative, digest)) }
        }
        let facet_kind_id = taxonomy.resolve_facet_kind(module_path);
        let formats: Vec<(String, String)> = format_leaves.iter().filter(|(_, leaf)| file_set.contains(format!("{module_path}/{leaf}").as_str())).map(|(id, leaf)| ((*id).to_owned(), format!("{module_path}/{leaf}"))).collect();
        let json_leaf = taxonomy.normative_leaf(&facet_kind_id)?;
        let documents: Vec<Document> = if json_leaf.ends_with(".json") {
            owned.iter().filter(|path| path.ends_with(&format!("/{json_leaf}"))).filter_map(|path| rules.read_document(root, path, &mut diagnostics)).collect()
        } else { Vec::new() };
        let root_path = format!("{module_path}/{json_leaf}");
        let root_document = documents.iter().find(|document| document.path == root_path).cloned();
        let root_scope_id = root_document.as_ref().and_then(|document| document.scope_id.clone());
        let root_scope_path = root_document.as_ref().and_then(|document| document.scope_path.clone());
        root_scope_paths.insert(module_path.clone(), root_scope_path.clone());
        if let Some(document) = &root_document { root_documents.insert(module_path.clone(), document.clone()); }
        if (!documents.is_empty() || definition_modules.contains(module_path)) && root_scope_id.is_none() {
            diagnostics.push(Diagnostic::new("schema-module-id-missing", module_path, format!("{module_path}/{json_leaf} must declare the $id that names this module's scope.")));
        }
        let mutations_prefix = format!("{}/", taxonomy.owner_levels.mutations_facet_dir_name);
        for document in &documents {
            if document.path != root_path && document.id.as_deref().is_none_or(str::is_empty) {
                diagnostics.push(Diagnostic::new("schema-module-id-missing", &document.path, format!("Declare $id as {}<scope path>/<facet>.json.", resolution.id_base)));
            }
        }
        if let (Some(_), Some(root_scope_path)) = (&root_scope_id, &root_scope_path) {
            for document in &documents {
                if document.path == root_path { continue; }
                let Some(scope_path) = &document.scope_path else { continue };
                let relative = &document.path[module_path.len() + 1..];
                if relative == format!("{mutations_prefix}{json_leaf}") || relative.starts_with(&format!("{mutations_prefix}{mutations_prefix}")) { continue; }
                if scope_path.len() >= root_scope_path.len() && scope_path[..root_scope_path.len()].join("/") == root_scope_path.join("/") { continue; }
                diagnostics.push(Diagnostic::new("schema-module-id-inconsistent", &document.path, format!("$id {} must keep this module's scope path {}{}/ and vary only the facet filename; a facet document never deepens the scope.", json::quote(document.id.as_deref().unwrap_or_default()), resolution.id_base, root_scope_path.join("/"))));
            }
        }
        modules.push(Module { module_path: module_path.clone(), owner_path: owner_path.clone(), level, facet_kind_id, scope_id: root_scope_id, formats, documents, hashes });
    }
    let admitted_documents: HashSet<&str> = modules.iter().flat_map(|module| module.documents.iter().map(|document| document.path.as_str())).collect();
    for (position, path) in sorted_files.iter().enumerate() {
        if position % 5000 == 4999 {
            if context.stopped() { return Err(Stop::Cancelled); }
            if position % 50_000 == 49_999 { log.line(&context.say(format!("file {} of {}", position + 1, sorted_files.len()), format!("Datei {} von {}", position + 1, sorted_files.len()))); }
        }
        let collection = tools.collection_path(path);
        if collection && tools.collection_contract_path(path) {
            diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, format!("{path} defines schema authority inside examples; contract identity cannot be declared inert.")));
            continue;
        }
        if !path.ends_with(".json") || inert_schema_data(path) || admitted_documents.contains(path.as_str()) { continue; }
        let Some(parsed) = read_text(root, path).and_then(|text| json::parse(&text).ok()) else { continue };
        if collection {
            if schema_root_authority(&parsed) || schema_embedded_example_authority(&parsed) {
                diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, format!("{path} defines schema authority inside examples. Ordinary parser specimens require an explicit inert data declaration.")));
            }
            continue;
        }
        if !schema_root_authority(&parsed) || parsed.as_record().is_none() { continue; }
        let root_export = parsed.field(&resolution.root_export_keyword).and_then(Json::as_str).unwrap_or_default();
        if schema_test_corpus_definition(root_export, &parsed, &parsed) {
            diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, "The document defines a test corpus contract outside the admitted schema facets."));
        }
        for keyword in [resolution.exports_keyword.as_str(), "definitions"] {
            let Some(definitions) = parsed.field(keyword).and_then(Json::as_record) else { continue };
            for (name, value) in definitions.iter() {
                if schema_test_corpus_definition(name, value, &parsed) {
                    diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, format!("{name} defines a test corpus contract outside the admitted schema facets.")));
                }
            }
        }
    }
    let mutations_dir = taxonomy.owner_levels.mutations_facet_dir_name.as_str();
    let mutation_root_module = |leaf_owner: &str| -> Option<(String, usize)> {
        let segments: Vec<&str> = leaf_owner.split('/').collect();
        (1..segments.len()).rev().find(|&index| segments[index] == mutations_dir && segments[index - 1] == facet_dir).map(|index| (segments[..index].join("/"), segments.len() - index - 1))
    };
    let mut mutation_leaf_owners: Vec<String> = Vec::new();
    for path in &sorted_files {
        let Some(cut) = path.rfind('/') else { continue };
        if &path[cut + 1..] != descriptor_leaf { continue; }
        let owner = &path[..cut];
        let Some((_, depth)) = mutation_root_module(owner) else { continue };
        if !(1..=2).contains(&depth) || tools.collection_path(owner) { continue; }
        if declared_semantic_kind(root, owner, &descriptor_leaf).is_some() { mutation_leaf_owners.push(owner.to_owned()); }
    }
    for leaf_owner in &mutation_leaf_owners {
        let Some((enclosing_module, _)) = mutation_root_module(leaf_owner) else { continue };
        let enclosing_scope_path = root_scope_paths.get(&enclosing_module).cloned().flatten();
        let kind = declared_semantic_kind(root, leaf_owner, &descriptor_leaf);
        let mut expected_path: Vec<String> = enclosing_scope_path.unwrap_or_else(|| vec!["<enclosing scope path>".to_owned()]);
        expected_path.push(resolution.mutation_scope_segment.clone());
        expected_path.push(kind.unwrap_or_else(|| "<semanticKind>".to_owned()));
        expected_path.push(resolution.mutation_leaf_facet_filename.clone());
        let expected = format!("{}{}", resolution.id_base, expected_path.join("/"));
        let leaf_module_path = format!("{leaf_owner}/{facet_dir}");
        let Some(document) = root_documents.get(&leaf_module_path) else {
            diagnostics.push(Diagnostic::new("schema-mutation-leaf-schema-absent", &leaf_module_path, format!("The leaf is the authority for its own payload, so {leaf_module_path}/{normative_json_leaf} must exist and declare $id {expected}.")));
            continue;
        };
        if document.id.as_deref() == Some(expected.as_str()) { continue; }
        diagnostics.push(Diagnostic::new("schema-mutation-leaf-id", &document.path, format!("$id {} must be {expected}: a mutation leaf is its own scope, not a facet of its enclosing module.", id_text(document.id.as_deref()))));
    }
    for module in &modules {
        let Some(Some(root_scope_path)) = root_scope_paths.get(&module.module_path) else { continue };
        let aggregate_path = format!("{}/{mutations_dir}/{normative_json_leaf}", module.module_path);
        let Some(aggregate) = module.documents.iter().find(|document| document.path == aggregate_path) else { continue };
        let mut expected_path = root_scope_path.clone();
        expected_path.push(resolution.mutation_aggregate_facet_filename.clone());
        let expected = format!("{}{}", resolution.id_base, expected_path.join("/"));
        if aggregate.id.as_deref() == Some(expected.as_str()) { continue; }
        diagnostics.push(Diagnostic::new("schema-mutation-aggregate-id", &aggregate.path, format!("$id {} must be {expected}: an aggregate is the mutations facet of its own module and never deepens the scope.", id_text(aggregate.id.as_deref()))));
    }
    let mut documents_by_id: HashMap<&str, ScopeFacts<'_>> = HashMap::new();
    for module in &modules {
        for document in &module.documents {
            let Some(id) = document.id.as_deref().filter(|id| !id.is_empty()) else { continue };
            if let Some(existing) = documents_by_id.get(id) {
                diagnostics.push(Diagnostic::new("schema-document-id-duplicate", &document.path, format!("$id {id} is already declared by {}; a document $id is the resolution key and is unique repository-wide.", existing.path)));
                continue;
            }
            let scope_id = if module.level.is_some() { module.scope_id.clone() } else { None };
            documents_by_id.insert(id, ScopeFacts { scope_id, path: &document.path, exports: document.exports.iter().map(String::as_str).collect() });
        }
    }
    let mut by_scope: HashMap<&str, Vec<usize>> = HashMap::new();
    for (position, module) in modules.iter().enumerate() {
        if let (Some(scope_id), Some(_)) = (module.scope_id.as_deref(), module.level.as_deref()) { by_scope.entry(scope_id).or_default().push(position); }
    }
    let mut scope_ids: Vec<&str> = by_scope.keys().copied().collect();
    scope_ids.sort();
    let mut scopes: Vec<(String, CatalogScope)> = Vec::new();
    for scope_id in scope_ids {
        let claimants = &by_scope[scope_id];
        let owner = &modules[claimants[0]];
        if claimants.len() > 1 {
            for &claimant in claimants {
                let module = &modules[claimant];
                let leaf = taxonomy.normative_leaf(&module.facet_kind_id)?;
                let others: Vec<&str> = claimants.iter().filter(|&&other| other != claimant).map(|&other| modules[other].module_path.as_str()).collect();
                diagnostics.push(Diagnostic::new("schema-scope-ambiguous", &module.module_path, format!("Scope {scope_id} is declared by {}/{leaf} and by {}; {} holds the catalog row.", module.module_path, others.join(", "), owner.module_path)));
            }
        }
        let owner_scope_path = root_scope_paths.get(&owner.module_path).cloned().flatten();
        let mut exports: Vec<(String, CatalogExport)> = Vec::new();
        let mut export_index: HashMap<String, usize> = HashMap::new();
        let mut owner_documents: Vec<&Document> = owner.documents.iter().collect();
        owner_documents.sort_by(|left, right| left.path.cmp(&right.path));
        for document in owner_documents {
            let relative = &document.path[owner.module_path.len() + 1..];
            let suffix: Vec<String> = match (&owner_scope_path, &document.scope_path) {
                (Some(base), Some(path)) if path.len() >= base.len() => path[base.len()..].to_vec(),
                _ => Vec::new(),
            };
            let facet = match document.facet_filename.as_deref().filter(|name| !name.is_empty()) {
                Some(name) => suffix.iter().map(String::as_str).chain([name]).collect::<Vec<_>>().join("/"),
                None => { let parent = relative.rfind('/').map_or("", |at| &relative[..at]); if parent.is_empty() { taxonomy.default_facet_kind.clone() } else { parent.to_owned() } }
            };
            for export_id in &document.exports {
                if let Some(&at) = export_index.get(export_id) {
                    let existing = &exports[at].1;
                    if existing.file != relative {
                        diagnostics.push(Diagnostic::new("schema-export-id-duplicate", &document.path, format!("Export {export_id} is already declared by {}/{}; one scope resolves each export id to exactly one file.", owner.module_path, existing.file)));
                    }
                    continue;
                }
                export_index.insert(export_id.clone(), exports.len());
                exports.push((export_id.clone(), CatalogExport { file: relative.to_owned(), facet: facet.clone() }));
            }
        }
        let mut depends_on: Vec<String> = owner
            .documents
            .iter()
            .flat_map(|document| &document.references)
            .filter(|reference| !reference.local)
            .filter_map(|reference| documents_by_id.get(reference.reference.split('#').next().unwrap_or_default()).and_then(|facts| facts.scope_id.clone()))
            .filter(|target| target != scope_id)
            .collect();
        depends_on.sort();
        depends_on.dedup();
        let mut hashes = owner.hashes.clone();
        hashes.sort_by(|left, right| left.0.cmp(&right.0));
        let formats = owner.formats.iter().map(|(id, path)| (id.clone(), path[owner.module_path.len() + 1..].to_owned())).collect();
        exports.sort_by(|left, right| left.0.cmp(&right.0));
        scopes.push((scope_id.to_owned(), CatalogScope { path: owner.module_path.clone(), level: owner.level.clone().unwrap_or_default(), facet_kind: owner.facet_kind_id.clone(), formats, exports, depends_on, hashes }));
    }
    let scope_row = |id: &str| scopes.binary_search_by(|(name, _)| name.as_str().cmp(id)).ok().map(|at| &scopes[at].1);
    for module in &modules {
        for document in &module.documents {
            for reference in document.references.iter().filter(|reference| !reference.local) {
                let key = reference.reference.split('#').next().unwrap_or_default();
                let Some(target) = documents_by_id.get(key) else {
                    diagnostics.push(Diagnostic::new("schema-ref-unresolved", &document.path, format!("{} references {}; no catalogued document declares that $id.", reference.pointer, json::quote(&reference.reference))));
                    continue;
                };
                if let Some(export_id) = reference.target_export_id.as_deref().filter(|name| !name.is_empty()).filter(|name| !target.exports.contains(name)) {
                    diagnostics.push(Diagnostic::new("schema-ref-unresolved", &document.path, format!("{} references export {}, which {} does not declare.", reference.pointer, json::quote(export_id), target.path)));
                } else if target.scope_id.is_none() {
                    diagnostics.push(Diagnostic::new("schema-cross-scope-dependency-uncataloged", &document.path, format!("{} resolves into {}, which no catalogued scope owns; a module compiles only against the scopes its dependsOn names.", reference.pointer, target.path)));
                } else if let (Some(own), Some(_), Some(target_scope)) = (module.scope_id.as_deref(), module.level.as_deref(), target.scope_id.as_deref()) {
                    let first = by_scope.get(own).and_then(|claimants| claimants.first()).map(|&at| &modules[at]);
                    let declared = scope_row(own).is_some_and(|row| row.depends_on.iter().any(|dependency| dependency == target_scope));
                    if first.is_some_and(|candidate| candidate.module_path == module.module_path) && target_scope != own && !declared {
                        diagnostics.push(Diagnostic::new("schema-cross-scope-dependency-forbidden", &document.path, format!("{} crosses into scope {target_scope}, which {own} does not declare in dependsOn.", reference.pointer)));
                    }
                }
            }
        }
    }
    let mut sources: HashMap<String, Source> = HashMap::new();
    for (position, (scope_id, scope)) in scopes.iter().enumerate() {
        if position % 250 == 249 {
            if context.stopped() { return Err(Stop::Cancelled); }
            if position % 1000 == 999 { log.line(&context.say(format!("scope {} of {}", position + 1, scopes.len()), format!("Scope {} von {}", position + 1, scopes.len()))); }
        }
        let provided: Vec<&str> = scope.formats.iter().map(|(id, _)| id.as_str()).filter(|id| *id != normative_format_id.as_str() && !EXPORT_COMPLETENESS_EXCLUDED_FORMATS.contains(id)).collect();
        if provided.is_empty() { continue; }
        sources.clear();
        let mut restrictions: HashMap<&str, &Vec<String>> = HashMap::new();
        for &claimant in by_scope.get(scope_id.as_str()).map_or(&[][..], Vec::as_slice) {
            for document in &modules[claimant].documents { for (export_id, declared) in &document.export_formats { restrictions.insert(export_id.as_str(), declared); } }
        }
        for (export_id, declaration) in &scope.exports {
            let restricted = restrictions.get(export_id.as_str());
            for format_id in &provided {
                if restricted.is_some_and(|allowed| !allowed.iter().any(|name| name == format_id)) { continue; }
                let facet = declaration.file.rfind('/').map_or("", |at| &declaration.file[..=at]);
                let leaf = scope.formats.iter().find(|(id, _)| id == format_id).map_or("", |(_, path)| path.rsplit('/').next().unwrap_or_default());
                let path = format!("{}/{facet}{leaf}", scope.path);
                let source = sources.entry(path.clone()).or_insert_with(|| Source::new(read_text(root, &path).unwrap_or_default()));
                if source.declares(format_id, export_id) { continue; }
                diagnostics.push(Diagnostic::new("schema-export-incomplete", &path, format!("{scope_id} declares export {export_id} in {}; {format_id} carries no declaration of it. Provide it, or annotate the export with x-semio-formats to declare restricted support honestly.", declaration.file)));
            }
        }
    }
    let mut placement: Vec<Diagnostic> = Vec::new();
    let mut reported_ancestor: Option<String> = None;
    let mut everything: Vec<&String> = files.iter().chain(directories.iter()).collect();
    everything.sort();
    for path in everything {
        if resolution.placement_exceptions.contains(path) || module_path_set.contains(path.as_str()) || inert_schema_data(path) { continue; }
        if reported_ancestor.as_deref().is_some_and(|ancestor| path.starts_with(&format!("{ancestor}/"))) { continue; }
        let Some(pattern) = resolution.forbidden_placement_patterns.iter().find(|candidate| tools.matches(path, candidate)) else { continue };
        reported_ancestor = Some(path.clone());
        placement.push(Diagnostic::new("schema-placement-forbidden-filename", path, format!("{pattern} ceases to exist: move the contract into its owner's {facet_dir} module.")));
    }
    sort_diagnostics(&mut diagnostics);
    let mut definition_list: Vec<String> = definition_modules.into_iter().collect();
    definition_list.sort();
    let catalog = Catalog { contract_id: resolution.catalog_contract_id.clone(), generator: resolution.generator.clone(), taxonomy_schema_version: taxonomy.schema_version as u64, json_schema_dialect: taxonomy.json_dialect.clone(), scopes };
    Ok(Inventory { modules, catalog, diagnostics, placement, definition_modules: definition_list })
}

fn id_text(id: Option<&str>) -> String { id.map_or_else(|| "null".to_owned(), json::quote) }
