//! 🎁️ Digest-locked nested Cargo package projection: the authority catalog, the destination-layout package authority and the frozen
//! JCO adapter preview. Only the reachable path is ported: the preview asks for `jcoprobe-guest` in destination layout, so the WGPU
//! manifest/workspace branch and the source layout of the authority are not available natively.
//! @see 🟦️.ts
//! @see ../📦️package-projection-contracts/🟦️.ts

use semio_framework_repo_js_regex::Regex;
use crate::owned_files::{exact_owner_regular_file, OwnerFile};
use crate::package_contracts::{authored_fragment_problem, authored_fragment_problems_destination, exact_owner_path, fold, joined_path_binding_records, joined_path_destination_problems, list, parse_current_jco_package_destination, text};
use crate::package_source::{classify_package_source, Grammar};
use crate::path_budget::path_budget_codes;
use crate::taxonomy::Taxonomy;
use crate::Stop;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// 🔌️ One canonical package entry: its repository-relative path and exact bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter { pub path: String, pub content: String }

fn grammar(taxonomy: &Taxonomy, id: &str) -> Result<Grammar, String> {
    Grammar::from_value(taxonomy.get("packageGlueGrammar").get(id).unwrap_or(&Value::Null)).ok_or_else(|| format!("Package source grammar required: {id}"))
}

fn role_of(taxonomy: &Taxonomy, language: &str, content: &str) -> Result<&'static str, String> { Ok(classify_package_source(content, &grammar(taxonomy, language)?).role.as_str()) }

fn sha256(bytes: &[u8]) -> String { semio_framework_hash::sha256_hex(bytes) }

fn digest(value: &str) -> bool { value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn count_at(contract: &Value, key: &str, index: usize) -> Option<u64> { contract[key].get(index).and_then(Value::as_u64) }

fn truthy(value: &Value) -> bool { !(value.is_null() || value == &Value::Bool(false) || value.as_str() == Some("") || value.as_f64() == Some(0.0)) }

fn registration_span(source: &str) -> Option<&str> {
    let start = source.find("#[cfg(target_arch = \"wasm32\")]")?;
    let end = start + source[start..].find("#[cfg(not(target_os = \"wasi\"))]\ninclude!(\"🦀️.rs\");")?;
    Some(&source[start..end])
}

fn validate_row(row: &Value, index: usize, contract: &Value, taxonomy: &Taxonomy, sources: &mut HashSet<String>, destinations: &mut HashSet<String>) -> Result<(), String> {
    let policy = taxonomy.get("collisionPolicy");
    let wgpu = text(row, "id") == "wgpu-renderer";
    let (source_root, destination_root, owner_root) = (text(row, "sourceRoot"), text(row, "destinationRoot"), text(row, "semanticOwnerRoot"));
    let mappings = list(row, "mappings");
    if !exact_owner_path(source_root) || !exact_owner_path(destination_root) || !exact_owner_path(owner_root) || destination_root != format!("{owner_root}/📦️packages/🦀️rust") || count_at(contract, "sourceLeafCounts", index) != Some(mappings.len() as u64) { return Err("Nested Cargo catalog boundary drift".to_owned()); }
    for mapping in mappings {
        let (source, destination) = (text(mapping, "sourcePath"), text(mapping, "destinationPath"));
        let key = fold(destination);
        let sized = mapping["sourceSize"].as_u64().is_some();
        if !exact_owner_path(source) || !exact_owner_path(destination) || !source.starts_with(&format!("{source_root}/")) || !destination.starts_with(&format!("{owner_root}/")) || !digest(text(mapping, "sourceHash")) || !sized
            || sources.contains(source) || destinations.contains(&key) || !path_budget_codes(destination, policy).is_empty() { return Err("Nested Cargo catalog leaf authority drift".to_owned()); }
        sources.insert(source.to_owned());
        destinations.insert(key);
    }
    let bindings = row["joinedPathBindings"].as_array();
    if bindings.is_none_or(|rows| count_at(contract, "joinedPathBindingCounts", index) != Some(rows.len() as u64) || rows.iter().map(|binding| &binding["id"]).collect::<HashSet<_>>().len() != rows.len()) { return Err("Nested Cargo joined-path binding census drift".to_owned()); }
    for binding in bindings.unwrap_or(&Vec::new()) { joined_path_binding_records(binding, row)?; }
    if row["authoredSourceFragments"].as_array().is_none_or(|rows| count_at(contract, "authoredFragmentCounts", index) != Some(rows.len() as u64)) || authored_fragment_problem(row).is_some() { return Err("Nested Cargo authored fragment census or ownership drift".to_owned()); }
    let retirements = row["generatedSourceRetirements"].as_array();
    let generated = mappings.iter().filter(|mapping| text(mapping, "disposition") == "generated").count();
    if retirements.is_none_or(|rows| count_at(contract, "generatedSourceRetirementCounts", index) != Some(rows.len() as u64) || rows.iter().map(|row| &row["sourcePath"]).collect::<HashSet<_>>().len() != rows.len() || generated != rows.len()) { return Err("Nested Cargo generated source retirement census drift".to_owned()); }
    for retirement in retirements.unwrap_or(&Vec::new()) {
        let mapping = mappings.iter().find(|mapping| mapping["sourcePath"] == retirement["sourcePath"]);
        let mut keys: Vec<&str> = retirement.as_object().map(|object| object.keys().map(String::as_str).collect()).unwrap_or_default();
        keys.sort_unstable();
        let owned = taxonomy.get("generatorContracts").get(text(retirement, "generatorContractId")).is_some_and(|generator| text(generator, "ownership") == "owned");
        if keys != ["destinationPath", "generatorContractId", "sourceMode", "sourcePath"] || !wgpu || mapping.is_none_or(|mapping| text(mapping, "disposition") != "generated" || mapping["destinationPath"] != retirement["destinationPath"])
            || text(retirement, "generatorContractId") != "wgpu-frame-worker" || retirement["sourceMode"].as_u64() != Some(0o644) || !owned { return Err("Nested Cargo generated source retirement authority drift".to_owned()); }
    }
    let leaves = row["derivedLeaves"].as_array();
    let expected_leaves = if wgpu { contract["derivedLeafCount"].as_u64() } else { Some(0) };
    if leaves.is_none_or(|rows| expected_leaves != Some(rows.len() as u64)) { return Err("Nested Cargo derived leaf census drift".to_owned()); }
    for leaf in leaves.unwrap_or(&Vec::new()) {
        let mapping = mappings.iter().find(|mapping| mapping["sourcePath"] == leaf["originSourcePath"]);
        let key = fold(text(leaf, "path"));
        let mut drift = text(leaf, "id") != "wgpu-renderer-registration" || text(leaf, "path") != format!("{owner_root}/🧊️renderer/📇️registry/🦀️.rs") || !exact_owner_path(text(leaf, "path"))
            || mapping.is_none_or(|mapping| leaf["originSourceHash"] != mapping["sourceHash"]) || !path_budget_codes(text(leaf, "path"), policy).is_empty() || destinations.contains(&key) || !truthy(taxonomy.get("semanticDirectoryKinds").get("registry").unwrap_or(&Value::Null));
        if !drift { drift = role_of(taxonomy, "rust", text(leaf, "content"))? != text(leaf, "expectedRole"); }
        if drift { return Err("Nested Cargo derived registration authority drift".to_owned()); }
        destinations.insert(key);
    }
    for adapter in list(row, "adapters") {
        let path = text(adapter, "path");
        let targets_unowned = list(adapter, "targetPaths").iter().any(|target| !mappings.iter().any(|mapping| mapping["destinationPath"] == *target) && !leaves.unwrap_or(&Vec::new()).iter().any(|leaf| leaf["path"] == *target));
        let mut drift = !exact_owner_path(path) || !path.starts_with(&format!("{destination_root}/")) || !path_budget_codes(path, policy).is_empty() || targets_unowned;
        if !drift { drift = role_of(taxonomy, text(adapter, "language"), text(adapter, "content"))? != text(adapter, "expectedRole"); }
        if drift { return Err("Nested Cargo adapter authority drift".to_owned()); }
    }
    let splices = row["sourceSplices"].as_array();
    if splices.is_none_or(|rows| rows.len() != if wgpu { 2 } else { 0 }) { return Err("Nested Cargo source splice census drift".to_owned()); }
    let splices: &[Value] = splices.map_or(&[], Vec::as_slice);
    for splice in splices {
        let owned = mappings.iter().any(|mapping| mapping["sourcePath"] == splice["sourcePath"] && mapping["destinationPath"] == splice["destinationPath"]);
        if !owned || text(splice, "oldValue").is_empty() || text(splice, "newValue").is_empty() { return Err("Nested Cargo source splice ownership drift".to_owned()); }
    }
    if wgpu {
        let (library, renderer) = (&splices[0], &splices[1]);
        let mapping = mappings.iter().find(|mapping| mapping["sourcePath"] == library["sourcePath"]).unwrap_or(&Value::Null);
        let old = text(library, "oldValue");
        let registration = registration_span(old);
        let split = registration.and_then(|span| span.find("#[cfg(not(target_os = \"wasi\"))]"));
        let wgpu_library = list(row, "adapters").iter().find(|adapter| text(adapter, "id") == "wgpu-library").map(|adapter| text(adapter, "content"));
        let merged = match (registration, split) { (Some(span), Some(at)) => Some((format!("{}{}", &span[..at], text(renderer, "oldValue")), format!("//! 📇️ Renderer macro registration.\n\n{}", &span[at..]))), _ => None };
        let drift = text(library, "id") != "library-adapter-replacement" || text(renderer, "id") != "renderer-registration-merge" || sha256(old.as_bytes()) != text(mapping, "sourceHash") || Some(old.len() as u64) != mapping["sourceSize"].as_u64()
            || Some(text(library, "newValue")) != wgpu_library || merged.is_none() || text(renderer, "destinationPath") != format!("{owner_root}/🧊️renderer/🦀️.rs")
            || merged.as_ref().is_none_or(|(renderer_value, leaf_value)| text(renderer, "newValue") != renderer_value || leaves.and_then(|rows| rows.first()).is_none_or(|leaf| text(leaf, "content") != leaf_value));
        if drift { return Err("Nested Cargo renderer registration merge authority drift".to_owned()); }
    }
    Ok(())
}

/// 📚️ Loads the digest-locked nested Cargo catalog; `None` when its leaf is absent.
pub fn projection_catalog(repo_root: &Path, taxonomy: &Taxonomy) -> Result<Option<Value>, String> {
    let contract = taxonomy.get("semanticPackageProjectionContracts").get("nested-cargo-packages-v1").filter(|contract| truthy(contract)).ok_or("Nested Cargo package projection contract required")?;
    let catalog_path = text(contract, "authorityCatalogPath");
    match exact_owner_regular_file(repo_root, catalog_path) {
        OwnerFile::Absent => return Ok(None),
        OwnerFile::Invalid => return Err("Nested Cargo catalog must be a no-follow regular file".to_owned()),
        OwnerFile::File => {}
    }
    let bytes = std::fs::read(repo_root.join(catalog_path)).map_err(|error| error.to_string())?;
    if sha256(&bytes) != text(contract, "authorityCatalogSha256") { return Err("Nested Cargo catalog digest drift".to_owned()); }
    let catalog: Value = serde_json::from_str(&String::from_utf8_lossy(&bytes)).map_err(|error| error.to_string())?;
    let rows = list(&catalog, "packages");
    let identities: Vec<&Value> = rows.iter().map(|row| &row["id"]).collect();
    let expected: Vec<&Value> = contract["packageIds"].as_array().map(|ids| ids.iter().collect()).unwrap_or_default();
    if catalog["schemaVersion"] != 1 || catalog["contractKind"] != contract["contractKind"] || !contract["packageIds"].is_array() || identities != expected { return Err("Nested Cargo catalog identity drift".to_owned()); }
    let (mut sources, mut destinations) = (HashSet::new(), HashSet::new());
    for (index, row) in rows.iter().enumerate() { validate_row(row, index, contract, taxonomy, &mut sources, &mut destinations)?; }
    let pure = rows.iter().flat_map(|row| list(row, "mappings")).filter(|mapping| !mapping["sourceRole"].is_null()).count() as u64;
    let adapters = rows.iter().map(|row| list(row, "adapters").len()).sum::<usize>() as u64;
    if contract["purityCount"].as_u64() != Some(pure) || contract["adapterCount"].as_u64() != Some(adapters) { return Err("Nested Cargo purity census drift".to_owned()); }
    let generator = taxonomy.get("generatorContracts").get("jco-package-adapter");
    let current = parse_current_jco_package_destination(generator.map_or(&Value::Null, |generator| &generator["currentPackageDestination"]))?;
    let drift = generator.is_none_or(|generator| {
        let patterns = list(generator, "inputPatterns");
        truthy(&generator["projectionActivation"]) || [&current.cargo_manifest_path, &current.cargo_lock_path, &current.component_path, &current.wit_path].iter().any(|path| !patterns.iter().any(|pattern| pattern.as_str() == Some(path.as_str())))
            || generator["outputRoots"] != serde_json::json!([{ "path": current.adapter_path, "inclusion": "tracked" }])
    });
    if drift { return Err("Current JCO generator destination authority drift".to_owned()); }
    Ok(Some(catalog))
}

fn cargo_field(content: &str, section: &str, key: &str) -> Option<Value> {
    let escape = |value: &str| value.chars().flat_map(|c| if ".*+?^${}()|[]\\".contains(c) { vec!['\\', c] } else { vec![c] }).collect::<String>();
    let stripped = Regex::new(r#""(?:\\.|[^"\\])*"|#[^\r\n]*"#, "u").ok()?.replace_all(content, &mut |found| if found.text(content).starts_with('#') { String::new() } else { found.text(content).to_owned() });
    let header = Regex::new(&format!(r"^\s*\[{}\]\s*(?:#.*)?$", escape(section)), "mu").ok()?;
    if header.find_iter(&stripped).len() != 1 { return None; }
    let body = crate::owner_markers::toml_table_body(&stripped, section)?;
    let values = Regex::new(&format!(r#"^\s*{}\s*=\s*("[^"\r\n]*"|false|true|\[[\s\S]*?\])\s*(?:#.*)?$"#, escape(key)), "mu").ok()?.find_iter(&body);
    let [only] = values.as_slice() else { return None };
    let literal = Regex::new(r",\s*\]", "u").ok()?.replace_all(only.group(&body, 1)?, &mut |_| "]".to_owned());
    serde_json::from_str(&literal).ok()
}

fn matches(pattern: &str, flags: &str, content: &str) -> Result<usize, String> { Ok(Regex::new(pattern, flags)?.find_iter(content).len()) }

fn trimmed(text: &str) -> &str { text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}') }

fn authority_problems(row: &Value, nodes: &[(String, String)], taxonomy: &Taxonomy) -> Result<Vec<String>, String> {
    let mut problems: Vec<String> = Vec::new();
    let owner_root = text(row, "semanticOwnerRoot");
    let members = taxonomy.get("semanticDirectoryMemberKinds").get("members-of-jco-guest").unwrap_or(&Value::Null);
    let required: Vec<&str> = list(row, "mappings").iter().map(|mapping| text(mapping, "destinationPath")).filter(|path| !path.starts_with(&format!("{owner_root}/📦️packages/"))).filter_map(|path| path.get(owner_root.len() + 1..)).map(|rest| rest.split('/').next().unwrap_or_default()).collect();
    let includes = |value: &Value, key: &str, name: &str| list(value, key).iter().any(|item| item.as_str() == Some(name));
    if !truthy(taxonomy.get("semanticDirectoryKinds").get("jco-guest").unwrap_or(&Value::Null)) || text(members, "source") != "registry" || !includes(members, "ownerKindIds", "jco-guest") || required.iter().any(|member| !includes(members, "memberNames", member)) { problems.push("Nested Cargo semantic owner/member registration is missing".to_owned()); }
    let boundary = taxonomy.get("packageBoundaryRules").get("🦀️rust").filter(|boundary| truthy(boundary));
    let entry = "rust-library-entry";
    let registered = |key: &str| truthy(taxonomy.get(key).get(entry).unwrap_or(&Value::Null));
    if boundary.is_none_or(|boundary| !registered("configurableEntryContracts") || !registered("packageSourceDispositions") || !includes(boundary, "allowedDirectoryKindIds", "library")) { problems.push("Nested Cargo package boundary prerequisite is missing".to_owned()); }
    let ecosystem = taxonomy.get("ecosystems").get("🦀️rust").unwrap_or(&Value::Null);
    if boundary.is_none_or(|boundary| !includes(boundary, "entryContractIds", entry) || !includes(ecosystem, "entryContractIds", entry)) { problems.push("Nested Cargo configured entry is absent from a package, ecosystem or target registry".to_owned()); }
    if !problems.is_empty() { return Ok(problems); }
    let adapters = list(row, "adapters");
    let mut expected: Vec<(&str, Option<&Value>)> = list(row, "mappings").iter().map(|mapping| (text(mapping, "destinationPath"), None)).collect();
    expected.extend(adapters.iter().map(|adapter| (text(adapter, "path"), Some(adapter))));
    expected.extend(list(row, "derivedLeaves").iter().map(|leaf| (text(leaf, "path"), None)));
    let admitted: HashSet<&str> = expected.iter().map(|(path, _)| *path).collect();
    let mut found: HashMap<&str, &str> = HashMap::new();
    for (path, content) in nodes {
        if !exact_owner_path(path) || found.contains_key(path.as_str()) || !admitted.contains(path.as_str()) { problems.push(format!("Unadmitted or duplicate nested Cargo node: {path}")); continue; }
        found.insert(path, content);
    }
    let mut seen: HashSet<&str> = HashSet::new();
    for (path, adapter) in &expected {
        if !seen.insert(path) { continue; }
        let Some(content) = found.get(path) else { problems.push(format!("Missing nested Cargo regular leaf: {path}")); continue };
        if adapter.is_some_and(|adapter| text(adapter, "content") != *content) { problems.push(format!("Nested Cargo canonical adapter bytes drift: {path}")); }
        if let Some(leaf) = list(row, "derivedLeaves").iter().find(|leaf| text(leaf, "path") == *path) { if text(leaf, "content") != *content { problems.push(format!("Nested Cargo canonical registration bytes drift: {path}")); } }
    }
    for splice in list(row, "sourceSplices") {
        let content = found.get(text(splice, "destinationPath")).copied().unwrap_or_default();
        let value = text(splice, "newValue");
        if !content.starts_with(value) || content.matches(value).count() != 1 { problems.push(format!("Nested Cargo registration or adapter splice drift: {}", text(splice, "id"))); }
    }
    let mut fragment_sources: Vec<&Value> = Vec::new();
    for fragment in list(row, "authoredSourceFragments") { if !fragment_sources.contains(&&fragment["sourcePath"]) { fragment_sources.push(&fragment["sourcePath"]); } }
    for source in fragment_sources {
        let Some(mapping) = list(row, "mappings").iter().find(|mapping| mapping["sourcePath"] == *source) else { return Err("TypeError: Cannot read properties of undefined".to_owned()) };
        let path = text(mapping, "destinationPath");
        problems.extend(authored_fragment_problems_destination(path, found.get(path).copied().unwrap_or_default(), row));
    }
    if problems.is_empty() {
        for binding in list(row, "joinedPathBindings") {
            let consumer = format!("{}/{}", text(row, "sourceRoot"), text(binding, "consumerRelativePath"));
            let Some(mapping) = list(row, "mappings").iter().find(|mapping| text(mapping, "sourcePath") == consumer) else { return Err("TypeError: Cannot read properties of undefined".to_owned()) };
            let path = text(mapping, "destinationPath");
            problems.extend(joined_path_destination_problems(path, found.get(path).copied().unwrap_or_default(), binding, row));
        }
    }
    let active = text(row, "destinationRoot");
    let content_of = |path: String| found.get(path.as_str()).copied().unwrap_or_default();
    let manifest = content_of(format!("{active}/Cargo.toml"));
    if cargo_field(manifest, "package", "name").as_ref() != row["identity"].get("cargoPackageName") { problems.push("Nested Cargo package name is not the exact registered identity".to_owned()); }
    if cargo_field(manifest, "lib", "path") != Some(Value::from("📚️library/🦀️.rs")) { problems.push("Nested Cargo library entry authority drift".to_owned()); }
    if cargo_field(manifest, "lib", "crate-type") != Some(serde_json::json!(["cdylib"])) { problems.push("Nested Cargo crate-type authority drift".to_owned()); }
    if text(row, "workspaceKind") == "standalone" {
        let workspace = crate::owner_markers::toml_table_body(manifest, "workspace");
        let comments = Regex::new(r"#[^\r\n]*", "u")?;
        let empty = workspace.as_deref().is_some_and(|body| trimmed(&comments.replace_all(body, &mut |_| String::new())).is_empty());
        if !empty || matches(r"^\s*\[workspace\]\s*$", "mu", manifest)? != 1 || cargo_field(manifest, "package", "publish") != Some(Value::Bool(false)) { problems.push("JCO requires its exact empty standalone workspace and non-publishing package".to_owned()); }
        let lock = content_of(format!("{active}/Cargo.lock"));
        if !lock.starts_with("# This file is automatically @generated by Cargo.\n") || !Regex::new(r"^version = 4$", "mu")?.is_match(lock) || !lock.contains("name = \"semio-jcoprobe-guest\"") { problems.push("JCO Cargo lock authority drift".to_owned()); }
        let wit = content_of(format!("{active}/🧬️schema/📜️world.wit"));
        if !wit.contains("package semio:jcoprobe@0.1.0;") || !Regex::new(r"\bworld\s+jcoprobe\s*\{", "u")?.is_match(wit) { problems.push("JCO WIT world identity drift".to_owned()); }
        let implementation = content_of(format!("{owner_root}/🧩️component/🦀️.rs"));
        if matches(r#"^wit_bindgen::generate!\(\{\s*path:\s*"🧬️schema\/📜️world\.wit",\s*world:\s*"jcoprobe",\s*async:\s*true,?\s*\}\);"#, "mu", implementation)? != 1 || matches(r"^wit_bindgen::generate!", "mu", implementation)? != 1 { problems.push("JCO WIT binding must retain its exact Cargo-manifest-relative authority".to_owned()); }
    } else { return Err("Nested Cargo package authority for non-standalone packages is not available natively".to_owned()); }
    for mapping in list(row, "mappings").iter().filter(|mapping| !mapping["sourceRole"].is_null() && !["adapter", "tool-metadata"].contains(&text(mapping, "disposition"))) {
        let path = text(mapping, "destinationPath");
        let language = if path.ends_with(".rs") { "rust" } else if path.ends_with(".js") { "javascript" } else { "typescript" };
        let grammar = grammar(taxonomy, language)?;
        if let Some(content) = found.get(path) { if Some(classify_package_source(content, &grammar).role.as_str()) != mapping["sourceRole"].as_str() { problems.push(format!("Nested Cargo implementation role drift: {path}")); } }
    }
    Ok(problems)
}

/// 📺️ The frozen adapter bytes of one package, rendered only after validating the complete current no-follow destination package.
pub fn adapter_preview(repo_root: &Path, package_id: &str, taxonomy: &Taxonomy, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str)) -> Result<Vec<Adapter>, Stop> {
    let stop = || if cancelled() { Err(Stop::Cancelled) } else { Ok(()) };
    let generator = taxonomy.get("generatorContracts").get("jco-package-adapter");
    let current = parse_current_jco_package_destination(generator.map_or(&Value::Null, |generator| &generator["currentPackageDestination"]))?;
    progress("catalog");
    stop()?;
    let catalog = projection_catalog(repo_root, taxonomy)?;
    let frozen = catalog.as_ref().and_then(|catalog| list(catalog, "packages").iter().find(|row| text(row, "id") == package_id));
    let frozen = frozen.filter(|row| list(row, "mappings").len() == 4 && list(row, "adapters").len() == 1 && text(&list(row, "adapters")[0], "id") == "jco-library").ok_or_else(|| Stop::Failed("JCO frozen adapter evidence is unavailable".to_owned()))?;
    let destinations = [&current.cargo_lock_path, &current.cargo_manifest_path, &current.component_path, &current.wit_path];
    let mut row = frozen.clone();
    row["semanticOwnerRoot"] = Value::from(current.semantic_owner_root.clone());
    row["destinationRoot"] = Value::from(current.package_root.clone());
    for (index, mapping) in row["mappings"].as_array_mut().unwrap_or(&mut Vec::new()).iter_mut().enumerate() { mapping["destinationPath"] = Value::from(destinations[index].clone()); }
    if let Some(adapter) = row["adapters"].get_mut(0) { adapter["path"] = Value::from(current.adapter_path.clone()); adapter["targetPaths"] = serde_json::json!([current.component_path]); }
    progress("inputs");
    let mut nodes: Vec<(String, String)> = Vec::new();
    for mapping in list(&row, "mappings") {
        stop()?;
        let path = text(mapping, "destinationPath");
        if exact_owner_regular_file(repo_root, path) != OwnerFile::File { return Err(Stop::Failed(format!("Current JCO input is absent or not a no-follow regular file: {path}"))); }
        nodes.push((path.to_owned(), String::from_utf8_lossy(&std::fs::read(repo_root.join(path)).map_err(|error| error.to_string())?).into_owned()));
    }
    let state = exact_owner_regular_file(repo_root, &current.adapter_path);
    if state == OwnerFile::Invalid { return Err(Stop::Failed("Current JCO adapter destination is not a no-follow regular file".to_owned())); }
    let canonical = text(&list(&row, "adapters")[0], "content").to_owned();
    nodes.push((current.adapter_path.clone(), if state == OwnerFile::File { String::from_utf8_lossy(&std::fs::read(repo_root.join(&current.adapter_path)).map_err(|error| error.to_string())?).into_owned() } else { canonical }));
    progress("authority");
    stop()?;
    let problems = authority_problems(&row, &nodes, taxonomy)?;
    if !problems.is_empty() { return Err(Stop::Failed(problems.join(" | "))); }
    Ok(list(&row, "adapters").iter().map(|adapter| Adapter { path: text(adapter, "path").to_owned(), content: text(adapter, "content").to_owned() }).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
