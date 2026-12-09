//! 📦️ Exact package-projection contracts: owner path identity, the single current JCO package destination, reviewed authored fragments
//! and joined-path bindings. Catalog rows stay `serde_json` values; every check reads them exactly as the TypeScript contract does.
//! Offsets are byte offsets; only their relative order is ever observed.
//! @see 🟦️.ts

use crate::emoji_identity::nfc;
use serde_json::Value;

const JCO_OWNER: &str = "🧰️framework/🛍️products/💻️os/🧪️testing/🧩️jcoprobe/👽️guest";

/// 🔎️ A string field, empty when absent or not a string.
pub fn text<'a>(value: &'a Value, key: &str) -> &'a str { value[key].as_str().unwrap_or_default() }

/// 📋️ An array field, empty when absent or not an array.
pub fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] { value[key].as_array().map_or(&[], Vec::as_slice) }

/// 🛤️ True for a canonical repository-relative path without traversal, backslashes, control characters or compose roots.
pub fn exact_owner_path(path: &str) -> bool {
    !path.is_empty() && path == nfc(path) && !path.starts_with('/') && !path.contains('\\') && !path.chars().any(|c| (c as u32) < 0x20)
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
        && !["compose", "temp/compose"].iter().any(|root| path == *root || path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/')))
}

/// 🪞️ Collision key of a path: NFC, variation selectors removed, root-locale lower case.
pub fn fold(path: &str) -> String { nfc(path).replace('\u{fe0f}', "").to_lowercase() }

/// 🌊️ The explicit coordinates of the single current JCO package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentJco {
    pub semantic_owner_root: String,
    pub package_root: String,
    pub cargo_manifest_path: String,
    pub cargo_lock_path: String,
    pub component_path: String,
    pub wit_path: String,
    pub adapter_path: String,
}

/// 🌊️ Rejects noncanonical, colliding or historical coordinates for the single current JCO package.
pub fn parse_current_jco_package_destination(input: &Value) -> Result<CurrentJco, String> {
    let package_root = format!("{JCO_OWNER}/📦️packages/🦀️rust");
    let expected = [
        ("kind", "jco-canonical-package-v1".to_owned()), ("packageId", "jcoprobe-guest".to_owned()), ("semanticOwnerRoot", JCO_OWNER.to_owned()), ("packageRoot", package_root.clone()),
        ("cargoManifestPath", format!("{package_root}/Cargo.toml")), ("cargoLockPath", format!("{package_root}/Cargo.lock")), ("componentPath", format!("{JCO_OWNER}/🧩️component/🦀️.rs")),
        ("witPath", format!("{package_root}/🧬️schema/📜️world.wit")), ("adapterPath", format!("{package_root}/📚️library/🦀️.rs")),
    ];
    let Some(object) = input.as_object() else { return Err("Current JCO destination must be an object".to_owned()) };
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    let mut expected_keys: Vec<&str> = expected.iter().map(|(key, _)| *key).collect();
    expected_keys.sort_unstable();
    if keys != expected_keys || expected.iter().any(|(key, value)| input[*key].as_str() != Some(value.as_str())) { return Err("Current JCO destination differs from its explicit handpicked authority".to_owned()); }
    let get = |key: &str| expected.iter().find(|(name, _)| *name == key).map(|(_, value)| value.clone()).unwrap_or_default();
    let current = CurrentJco { semantic_owner_root: get("semanticOwnerRoot"), package_root: get("packageRoot"), cargo_manifest_path: get("cargoManifestPath"), cargo_lock_path: get("cargoLockPath"), component_path: get("componentPath"), wit_path: get("witPath"), adapter_path: get("adapterPath") };
    let paths = [&current.cargo_manifest_path, &current.cargo_lock_path, &current.component_path, &current.wit_path, &current.adapter_path];
    let folded: Vec<String> = paths.iter().map(|path| fold(path)).collect();
    let unique = folded.iter().collect::<std::collections::HashSet<_>>().len() == paths.len();
    let nested = folded.iter().enumerate().any(|(index, path)| folded.iter().enumerate().any(|(other, candidate)| index != other && candidate.starts_with(&format!("{path}/"))));
    if paths.iter().any(|path| !exact_owner_path(path)) || !unique || nested { return Err("Current JCO paths are invalid or collide".to_owned()); }
    Ok(current)
}

fn sorted_keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value.as_object().map(|object| object.keys().map(String::as_str).collect()).unwrap_or_default();
    keys.sort_unstable();
    keys
}

fn identifier(value: &Value) -> bool {
    let Some(text) = value.as_str() else { return false };
    let mut chars = text.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == '$') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn slug(value: &Value) -> bool {
    let Some(text) = value.as_str() else { return false };
    let mut chars = text.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase()) && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// 📝️ The reason a package's reviewed authored fragments are malformed, `None` when they are sound.
pub fn authored_fragment_problem(owner: &Value) -> Option<&'static str> {
    let Some(fragments) = owner["authoredSourceFragments"].as_array() else { return Some("invalid or duplicated declaration") };
    let ids: std::collections::HashSet<&Value> = fragments.iter().map(|fragment| &fragment["id"]).collect();
    if fragments.len() > 64 || ids.len() != fragments.len() { return Some("invalid or duplicated declaration"); }
    let mappings = list(owner, "mappings");
    for fragment in fragments {
        let mapping = mappings.iter().find(|mapping| mapping["sourcePath"] == fragment["sourcePath"]);
        let kind = text(fragment, "kind");
        let (old, new) = (fragment["oldValue"].as_str(), fragment["newValue"].as_str());
        let malformed = sorted_keys(fragment) != ["id", "kind", "newValue", "oldValue", "sourcePath"] || !slug(&fragment["id"]) || !["reference-path", "cargo-runtime-coordinate", "tool-producer"].contains(&kind)
            || !fragment["sourcePath"].as_str().is_some_and(exact_owner_path) || mapping.is_none_or(|mapping| text(mapping, "disposition") == "generated")
            || old.is_none_or(|value| value.is_empty() || value.len() > 262_144) || new.is_none_or(|value| value.is_empty() || value.len() > 262_144)
            || kind == "cargo-runtime-coordinate" && !text(fragment, "sourcePath").ends_with(".rs");
        if malformed { return Some("unowned or malformed declaration"); }
    }
    None
}

/// 🔐️ Proves every reviewed fragment of one canonical destination leaf occurs exactly once and the spans do not overlap.
pub fn authored_fragment_problems_destination(path: &str, content: &str, owner: &Value) -> Vec<String> {
    let reject = |message: &str| vec![format!("Nested Cargo authored fragment: {message}")];
    if let Some(malformed) = authored_fragment_problem(owner) { return reject(malformed); }
    let Some(mapping) = list(owner, "mappings").iter().find(|mapping| text(mapping, "destinationPath") == path) else { return reject("unknown source or canonical owner") };
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for fragment in list(owner, "authoredSourceFragments").iter().filter(|fragment| fragment["sourcePath"] == mapping["sourcePath"]) {
        let value = text(fragment, "newValue");
        let Some(start) = content.find(value) else { return reject(&format!("missing or repeated span {}", text(fragment, "id"))) };
        if content[start + value.len()..].contains(value) { return reject(&format!("missing or repeated span {}", text(fragment, "id"))); }
        spans.push((start, start + value.len()));
    }
    spans.sort_unstable();
    if spans.windows(2).any(|pair| pair[1].0 < pair[0].1) { return reject("overlapping spans"); }
    Vec::new()
}

/// 🧵️ The consumer, source directory and read targets of one joined-path binding, rejected when ambiguous.
pub struct JoinedPathRecords<'a> { pub consumer: &'a Value, pub reads: Vec<&'a Value> }

/// 🧵️ Validates one joined-path binding against its package owner.
pub fn joined_path_binding_records<'a>(binding: &Value, owner: &'a Value) -> Result<JoinedPathRecords<'a>, String> {
    let reject = |message: &str| -> Result<JoinedPathRecords<'a>, String> { Err(format!("Nested Cargo joined-path authority: {message}")) };
    let reads = binding["reads"].as_array();
    if !binding.is_object() || sorted_keys(binding) != ["consumerRelativePath", "destinationDirectory", "directoryBinding", "id", "kind", "reads", "rootBinding", "sourceDirectoryRelativePath"] || text(binding, "kind") != "source-owned-joined-path-bindings"
        || !slug(&binding["id"]) || text(binding, "destinationDirectory") != "semantic-owner" || !identifier(&binding["rootBinding"]) || !identifier(&binding["directoryBinding"])
        || !exact_owner_path(text(binding, "consumerRelativePath")) || !exact_owner_path(text(binding, "sourceDirectoryRelativePath")) || reads.is_none_or(|rows| rows.len() != 2) { return reject("invalid binding contract"); }
    let reads = reads.unwrap_or(&Vec::new()).clone();
    let names: std::collections::HashSet<&str> = [text(binding, "rootBinding"), text(binding, "directoryBinding")].into_iter().chain(reads.iter().map(|entry| text(entry, "binding"))).collect();
    if reads.iter().any(|entry| !entry.is_object() || sorted_keys(entry) != ["binding", "relativePath"] || !identifier(&entry["binding"]) || !exact_owner_path(text(entry, "relativePath"))) || names.len() != 4 { return reject("ambiguous read binding"); }
    let (source_root, mappings) = (text(owner, "sourceRoot"), list(owner, "mappings"));
    let consumer_path = format!("{source_root}/{}", text(binding, "consumerRelativePath"));
    let consumers: Vec<&Value> = mappings.iter().filter(|mapping| text(mapping, "sourcePath") == consumer_path).collect();
    if consumers.len() != 1 { return reject("consumer must have one exact mapped owner"); }
    let directory = format!("{source_root}/{}", text(binding, "sourceDirectoryRelativePath"));
    let targets: Vec<Vec<&Value>> = reads.iter().map(|entry| { let path = format!("{directory}/{}", text(entry, "relativePath")); mappings.iter().filter(|mapping| text(mapping, "sourcePath") == path).collect() }).collect();
    let owner_prefix = format!("{}/", text(owner, "semanticOwnerRoot"));
    if targets.iter().any(|rows| rows.len() != 1 || text(rows[0], "sourceRole") != "implementation" || !text(rows[0], "destinationPath").starts_with(&owner_prefix)) || targets[0][0]["sourcePath"] == targets[1][0]["sourcePath"] { return reject("read target must have one exact implementation owner"); }
    Ok(JoinedPathRecords { consumer: consumers[0], reads: targets.into_iter().map(|rows| rows[0]).collect() })
}

/// 🧭️ `path.posix.relative` of two normalized repository-relative paths.
pub fn posix_relative(from: &str, to: &str) -> String {
    let parts = |path: &str| -> Vec<String> { if path == "." || path.is_empty() { Vec::new() } else { path.split('/').map(str::to_owned).collect() } };
    let (from, to) = (parts(from), parts(to));
    let common = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    from[common..].iter().map(|_| "..".to_owned()).chain(to[common..].iter().cloned()).collect::<Vec<_>>().join("/")
}

/// 📂️ `path.posix.dirname` of a normalized repository-relative path.
pub fn posix_dirname(path: &str) -> &str { path.rfind('/').map_or(".", |at| &path[..at]) }

/// 🪢️ Proves the three reviewed literal operands of one joined-path binding in the canonical destination consumer.
pub fn joined_path_destination_problems(path: &str, content: &str, binding: &Value, owner: &Value) -> Vec<String> {
    let records = match joined_path_binding_records(binding, owner) { Ok(records) => records, Err(message) => return vec![format!("Error: {message}")] };
    let reject = |message: &str| vec![format!("Nested Cargo joined-path authority: {message}")];
    if path != text(records.consumer, "destinationPath") { return reject("consumer path or phase mismatch"); }
    let imports = ["import { readFileSync } from \"node:fs\";", "import { dirname, join } from \"node:path\";", "import { fileURLToPath } from \"node:url\";"];
    if !content.starts_with(&format!("{}\n", imports.join("\n"))) || imports.iter().any(|statement| content.matches(statement).count() != 1) { return reject("binding imports changed"); }
    let semantic = text(owner, "semanticOwnerRoot");
    let relative = posix_relative(posix_dirname(text(records.consumer, "destinationPath")), semantic);
    let values: Vec<String> = std::iter::once(if relative.is_empty() { ".".to_owned() } else { relative }).chain(records.reads.iter().map(|read| posix_relative(semantic, text(read, "destinationPath")))).collect();
    let quote = |value: &str| serde_json::to_string(value).unwrap_or_default();
    let (root, directory) = (text(binding, "rootBinding"), text(binding, "directoryBinding"));
    let mut statements = vec![format!("const {root} = dirname(fileURLToPath(import.meta.url));"), format!("const {directory} = join({root}, {});", quote(&values[0]))];
    statements.extend(list(binding, "reads").iter().enumerate().map(|(index, entry)| format!("const {} = readFileSync(join({directory}, {}), \"utf8\");", text(entry, "binding"), quote(&values[index + 1]))));
    let fragment = statements.join("\n    ");
    if content.matches(&fragment).count() != 1 || statements.iter().any(|statement| content.matches(statement.as_str()).count() != 1) { return reject("reviewed consecutive binding statements changed"); }
    Vec::new()
}
