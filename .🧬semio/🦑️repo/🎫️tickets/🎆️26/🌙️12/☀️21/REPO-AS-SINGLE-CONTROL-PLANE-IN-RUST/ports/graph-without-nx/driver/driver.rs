//! 🚚️ Fills the facts of one project from the tree and writes its input groups into the project node, in the producer's composition order.
//! Oracle: `inferProjectInputs` of the TypeScript producer with `sourceRepresentation: "hash"` and late closures.

mod compaction;
mod component_targets;
mod facts;
mod fields;
pub mod generated_dependencies;
mod generator_outputs;
mod interning;
mod named_groups;
mod native_groups;
mod precision;
mod print_documents;
pub mod release_preparation;
mod script_providers;
pub mod toolchain_targets;

use crate::native::{self, Session};
use precision::Host;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::LazyLock;

fn embedded(text: &str) -> Value { serde_json::from_str(text).unwrap_or_default() }

static CACHING: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../⚡️caching/🔣️policy.json")));
static TAXONOMY: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../🔣️taxonomy.json")));
static OWNERSHIP: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../🗂️workspaces/🔣️policy.json")));
static LIMITS: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../📥️inputs/🧬️schema/🔣️.json"))["definitions"]["Limits"]["const"].clone());
static INTERFACE: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../📥️inputs/🔭️interface/🧬️schema/🔣️.json"))["definitions"]["Policy"]["const"].clone());
static DESCRIPTOR: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json"))["definitions"]["RelativePreservationProtocol"]["const"].clone());
static RETIREMENT: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧬️schema/🔣️.json"))["definitions"]["Policy"]["const"].clone());
static SCHEDULING: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../📥️source/🔏️closure/🗓️scheduling/🔣️.json")));
static MANAGERS: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🔣️policy.json")));
static BUN: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🍞️bun/🔣️.json")));
static NPM: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📦️npm/🔣️.json")));
static RECEIPTS: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../🧾️store-receipt/🧬️schema/🔣️.json"))["definitions"]["Policy"]["const"].clone());
static CARGO_MANAGER: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🦀️cargo/🔣️.json")));
static MANAGER_LIST: LazyLock<[&'static Value; 3]> = LazyLock::new(|| [&BUN, &NPM, &CARGO_MANAGER]);
static PRECISION: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../../📥️inputs/🎯️precision/🔣️.json")));
static PROVIDERS: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("../../📥️inference/🧭️script-inputs/🔌️provider-closures/🔣️.json")));
static DRIVER: LazyLock<Value> = LazyLock::new(|| embedded(include_str!("driver.json"))["policy"].clone());

/// 📌️ One project as the producer holds it: `node` is the authored `project.json` with `tags` and `namedInputs`, `group_order` and `target_order` their authored key order.
pub struct Subject<'a> {
    pub workspace: &'a Path,
    pub root: &'a str,
    pub node: &'a Value,
    pub group_order: &'a [String],
    pub target_order: &'a [String],
    pub native_root: &'a str,
    pub contracts: Option<&'a Value>,
    pub generated: &'a generated_dependencies::Walker,
}

fn strings<'a>(value: &'a Value) -> impl Iterator<Item = &'a str> { value.as_array().into_iter().flatten().filter_map(Value::as_str) }

/// 🔂️ Object spread: a later value of a known name replaces it at its first position.
fn put(groups: &mut Vec<(String, Vec<Value>)>, name: &str, inputs: Vec<Value>) {
    match groups.iter_mut().find(|(known, _)| known == name) { Some(slot) => slot.1 = inputs, None => groups.push((name.to_owned(), inputs)) }
}

fn closure(session: &mut Session, project: &mut Value, entries: Vec<String>, extras: Vec<Value>, role: &str) -> Value {
    let recipe = json!({"fn": "closure-of", "entries": entries, "extras": extras, "role": role});
    let key = native::recipe_key(&recipe);
    session.recipes.insert(key.clone(), recipe.clone());
    project["closureRecipes"][key.as_str()] = recipe;
    json!({"closureRef": key})
}

/// 🗓️ The helper files a compacted group names: those no scheduling domain declares output-neutral.
fn helpers(listed: &Value, scheduling: &Value) -> Vec<String> {
    let prefixes: Vec<&str> = scheduling["domains"].as_array().into_iter().flatten().flat_map(|domain| strings(&domain["prefixes"])).collect();
    strings(listed).filter(|path| !prefixes.iter().any(|prefix| path.starts_with(prefix))).map(str::to_owned).collect()
}

/// 📇️ The install scope file of the selected javascript package manager.
fn scope_config(selected: Option<String>) -> Result<String, String> {
    let id = selected.filter(|id| !id.is_empty()).or_else(|| MANAGERS["selection"]["javascript"].as_str().map(str::to_owned)).unwrap_or_default();
    let descriptor = match id.as_str() { "bun" => &BUN, "npm" => &NPM, _ => return Err(format!("unknown javascript package manager: {id}")) };
    descriptor["configurations"]["scope"][0].as_str().map(str::to_owned).ok_or_else(|| format!("package manager without a scope file: {id}"))
}

fn tree_host<'a>(workspace: &'a Path, source_set: &'a dyn Fn(&str, bool) -> Value) -> precision::host::TreeHost<'a> {
    precision::host::TreeHost {
        workspace, taxonomy: &TAXONOMY, toolchain: &CACHING["toolchains"]["cargo"]["files"], manager_policy: &MANAGERS, managers: &*MANAGER_LIST,
        generated: &CACHING["generatedDirectories"], source_set, inexact: Default::default(), locks: Default::default(), manifests: Default::default(),
    }
}

/// 🏭️ The walker of one workspace: the outputs the contracts and project declarations produce, the workspace packages and the tool entries the walk stops at.
pub fn walker<'a>(workspace: &Path, contracts: Option<&Value>, roots: impl Iterator<Item = &'a str>) -> generated_dependencies::Walker {
    let read = |path: String| std::fs::read_to_string(workspace.join(path)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let artifacts = embedded(include_str!("../../../../⚡️caching/📦️artifacts/💾️storage/🧬️schema/🔣️.json"));
    let files: Vec<String> = strings(&artifacts["definitions"]["Protocol"]["const"]["files"]).map(str::to_owned).collect();
    let binding = embedded(include_str!("../../../../⚡️caching/📦️artifacts/🟦️typescript/🔗️binding/🧬️schema/🔣️.json"));
    let public = binding["$defs"]["Protocol"]["const"]["publicDirectory"].as_str().unwrap_or_default();
    let providers = script_providers::DESIGNATION.rsplit_once('/').map_or("", |(head, _)| head);
    let mut walker = generated_dependencies::Walker::default();
    walker.workspace = workspace.to_owned();
    for (_, tool) in PROVIDERS["tools"]["closures"].as_object().into_iter().flatten() {
        walker.stops.extend(strings(&tool["entries"]).map(|entry| precision::normalize(&format!("{providers}/{entry}"))));
    }
    if let Some(contracts) = contracts { walker.producers.contracts(contracts); }
    for root in roots {
        let at = |name: &str| precision::normalize(&format!("{root}/{name}"));
        if let Some(declaration) = read(at("📋️project.json")) { walker.producers.project(root, &declaration, public, &files); }
        if let Some(name) = read(at("package.json")).and_then(|manifest| manifest["name"].as_str().map(str::to_owned)) { walker.packages.insert(name, root.to_owned()); }
    }
    walker
}

/// 🧩️ The component targets of the crate at `root`.
pub fn components(root: &str, manifest: &Value) -> Result<Vec<(String, Value)>, String> { component_targets::declare(root, manifest, &CACHING["toolchains"]["cargo"], &RECEIPTS) }

/// 🖨️ The declared targets with the Print catalogue of the project expanded; other projects keep theirs.
pub fn catalogued(workspace: &Path, root: &str, authored: &Value, declared: &Value, session: &mut Session) -> Result<Value, String> {
    let Some(path) = authored["metadata"]["printCatalog"].as_str() else { return Ok(declared.clone()) };
    let catalog: Value = serde_json::from_str(&std::fs::read_to_string(workspace.join(path)).map_err(|error| format!("{path}: {error}"))?).map_err(|error| format!("{path}: {error}"))?;
    let no_sources = |_: &str, _: bool| Value::Null;
    let host = tree_host(workspace, &no_sources);
    let scope = scope_config(std::env::var("SEMIO_PACKAGE_MANAGER_JAVASCRIPT").ok())?;
    let facts = print_documents::Facts {
        root, catalog_path: path, targets: declared, scope_config: &scope,
        command_inputs: &|script| host.import_closure(&[script.to_owned()]),
        is_directory: &|path| std::fs::metadata(workspace.join(path)).map(|found| found.is_dir()).map_err(|error| format!("{path}: {error}")),
    };
    let mut targets = declared.clone();
    for (name, target) in print_documents::declare(&facts, &catalog, &mut |inputs| session.intern(Value::Array(inputs)))? { targets[name.as_str()] = target; }
    Ok(targets)
}

/// 📑️ Leaves the shared closure groups of the provider project symbolic.
fn provide(workspace: &Path, root: &str, declared: &str, session: &mut Session, project: &mut Value) -> Result<(), String> {
    script_providers::designated(root, declared)?;
    let path = workspace.join(script_providers::DESIGNATION);
    let designation: Value = serde_json::from_str(&std::fs::read_to_string(path).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
    let mut marks = project["symbolicGroups"].as_array().cloned().unwrap_or_default();
    for (name, recipe) in script_providers::groups(&designation, &PROVIDERS) {
        if !project["namedInputs"][name.as_str()].is_null() { return Err(format!("assembly.duplicate-script-provider-group: {name}")); }
        let key = native::recipe_key(&recipe);
        session.recipes.insert(key.clone(), recipe.clone());
        project["closureRecipes"][key.as_str()] = recipe;
        project["namedInputs"][name.as_str()] = json!([{"closureRef": key}]);
        marks.push(json!([name, false]));
    }
    project["symbolicGroups"] = Value::Array(marks);
    Ok(())
}

/// 🏷️ The script command a target inherits and the workspace paths it writes.
fn identity_of(target: &Value, authored: &Value, root: &str) -> (Option<String>, Vec<String>) {
    let command = [&authored["options"]["command"], &authored["command"], &target["options"]["command"]].iter().find_map(|held| held.as_str()).map(str::to_owned);
    let outputs = strings(&target["outputs"]).filter_map(|output| output.strip_prefix("{workspaceRoot}/").map(str::to_owned).or_else(|| output.strip_prefix("{projectRoot}/").map(|rest| precision::normalize(&format!("{root}/{rest}"))))).collect();
    (command, outputs)
}

/// 🗃️ Narrows the broad inherited inputs of one cached target to what its precision rule derives; where the host cannot answer exactly the inputs stay.
fn narrow(host: &precision::host::TreeHost<'_>, identity: &precision::Identity<'_>, target: &mut Value, session: &mut Session, sources: &mut Vec<(String, Vec<Value>)>) -> Result<(), String> {
    let Some(rule) = (if target["cache"] == true && target["inputs"].is_array() { precision::select_rule(&PRECISION, identity) } else { None }) else { return Ok(()) };
    let decision = json!({"version": 1, "rule": rule["id"], "evidence": rule["evidence"]});
    if !matches!(rule["evidence"].as_str(), Some("whole" | "assumed")) {
        host.inexact.set(false);
        let derived = precision::derive(&PRECISION, rule, identity, host).map_err(|error| format!("Input precision rule {} cannot bound {}:{}: {error}", rule["id"].as_str().unwrap_or_default(), identity.project, identity.target))?;
        if host.inexact.get() { return Ok(()); }
        let held = target["inputs"].as_array().cloned().unwrap_or_default();
        let mut inputs: Vec<Value> = held.into_iter().filter(|input| !strings(&derived["drops"]).any(|dropped| input == dropped)).collect();
        for key in ["patterns", "groups", "markers"] { inputs.extend(derived[key].as_array().cloned().unwrap_or_default()); }
        let files: Vec<Value> = strings(&derived["files"]).map(|file| json!(format!("{{workspaceRoot}}/{file}"))).collect();
        if !files.is_empty() {
            let name = session.intern(Value::Array(files.clone()));
            if !sources.iter().any(|(known, _)| *known == name) { sources.push((name.clone(), files)); }
            inputs.push(json!(name));
        }
        target["inputs"] = Value::Array(inputs);
    }
    target["metadata"]["semio"]["inputPrecision"] = decision;
    Ok(())
}

/// 🚚️ Writes the input groups of the project and returns the `(key, contract)` documents its closure tokens name. `source_set` answers the `rust-source-set` document of a crate root, with or without tests.
pub fn apply(subject: &Subject<'_>, source_set: &dyn Fn(&str, bool) -> Value, session: &mut Session, project: &mut Value) -> Result<Vec<(String, String)>, String> {
    let (workspace, root) = (subject.workspace, subject.root);
    let owner = facts::owner_of(root, &TAXONOMY["testDeliveryScopeDirectoryNames"]).to_owned();
    let owned = owner != root;
    let tagged = |tag: &str| strings(&subject.node["tags"]).any(|held| held == tag);
    let artifact = tagged("role:artifact") && tagged("language:typescript");
    let contracts: Vec<&Value> = subject.contracts.and_then(Value::as_object).into_iter().flatten().map(|(_, contract)| contract).filter(|contract| contract["ownership"] == "owned" && contract["ownerPath"] == root).collect();
    let owner_private = owned && CACHING["ownerViews"].as_array().into_iter().flatten().any(|view| view["owner"] == owner.as_str());
    let shown_workspace = workspace.display().to_string();
    let name = project["name"].as_str().unwrap_or_default().to_owned();
    let host = tree_host(workspace, source_set);
    let mut command_sources: Vec<(String, Vec<Value>)> = Vec::new();
    if let Some(targets) = project["targets"].as_object_mut() {
        let augmented = fields::Facts { root, workspace: &shown_workspace, artifact, owner_private, authored: &subject.node["targets"], order: subject.target_order, receipts: &RECEIPTS, contracts: &contracts, fingerprints: &CACHING["generatorInputs"] };
        fields::augment(targets, &augmented, &mut |target_name, target| {
            let (command, outputs) = identity_of(target, &subject.node["targets"][target_name], root);
            let identity = precision::Identity { project: &name, target: target_name, command: command.as_deref(), outputs: &outputs };
            for reason in subject.generated.target(&name, root, target_name, target)? { session.inexact.push(format!("{name}:{target_name}: {reason}")); }
            narrow(&host, &identity, target, session, &mut command_sources)
        })?;
    }
    let tools = facts::tools(workspace, root, &project["targets"], &CACHING["toolchains"], false);
    let cargo = tools.iter().any(|tool| tool == "cargo");
    let sources = |tests: bool| if cargo { source_set(subject.native_root, tests).get("files").cloned().unwrap_or(Value::Null) } else { Value::Null };
    let (native_sources, native_tests) = (sources(false), sources(true));
    let native_manifest = if subject.native_root == "." { "Cargo.toml".to_owned() } else { format!("{}/Cargo.toml", subject.native_root) };
    let protocol = json!({"prefixes": [DESCRIPTOR["capsulePrefix"], RETIREMENT["markerPrefix"]], "digestHex": DESCRIPTOR["capsuleDigestHex"]});
    let policy = json!({"ownerViews": CACHING["ownerViews"], "generatedDirectories": CACHING["generatedDirectories"], "opaquePrefixes": protocol["prefixes"]});
    let (shared, private) = if owned { facts::owner_tree(workspace, &owner, &tools, native_tests.is_array(), &policy) } else { Default::default() };
    let declarations = &subject.node["namedInputs"];
    let mut scopes = vec!["{projectRoot}/**/*".to_owned()];
    scopes.extend(shared.iter().cloned());
    scopes.extend(declarations.as_object().into_iter().flatten().flat_map(|(_, inputs)| strings(inputs)).map(str::to_owned));
    scopes.extend(strings(&native_sources).chain(strings(&native_tests)).map(str::to_owned));
    let derived = project["targets"].as_object().into_iter().flatten().map(|(name, _)| name).filter(|name| !subject.target_order.contains(name));
    let outputs: Vec<&str> = subject.target_order.iter().chain(derived).flat_map(|name| strings(&project["targets"][name.as_str()]["outputs"])).collect();
    let mut exclusions = facts::output_exclusions(root, &owner, &outputs, &scopes, &policy).ok_or("invalid output ownership")?;
    let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
    for name in subject.group_order {
        if let Some(inputs) = declarations[name.as_str()].as_array() { put(&mut groups, name, inputs.clone()); }
    }
    let lock = (cargo && workspace.join(&native_manifest).exists()).then(|| native::lock(&native_manifest));
    if let Some((name, text)) = &lock { session.locks.insert(name.clone(), text.clone()); }
    let mut composed = json!({
        "root": root, "owner": owner, "runner": DRIVER["runner"], "tools": tools, "toolchains": CACHING["toolchains"], "ownerTree": shared, "nativeTests": native_tests,
        "default": declarations["default"], "production": declarations["production"], "exclusions": exclusions, "runtimeStateDirectories": CACHING["runtimeStateDirectories"],
        "generatedDirectories": CACHING["generatedDirectories"], "ephemeralOwnerGlobs": CACHING["ephemeralOwnerGlobs"], "opacity": protocol,
        "exampleCollections": OWNERSHIP["collections"]["names"], "moduleMember": OWNERSHIP["collections"]["moduleMember"],
    });
    let base = named_groups::named_groups(&composed);
    if owned && cargo {
        for glob in strings(&CACHING["ephemeralOwnerGlobs"]) {
            exclusions.extend([json!(format!("!{{workspaceRoot}}/{owner}/{glob}")), json!(format!("!{{workspaceRoot}}/{owner}/{glob}/**/*"))]);
        }
    }
    let examples: Vec<Value> = ["{projectRoot}", "{workspaceRoot}"].iter().flat_map(|at| named_groups::examples(at, &composed)).collect();
    let mut opaque = named_groups::opaque("{projectRoot}", &protocol);
    if owned { opaque.extend(named_groups::opaque(&format!("{{workspaceRoot}}/{owner}"), &protocol)); }
    let extra = json!({
        "nativeManifest": native_manifest, "nativeSources": native_sources, "declarations": declarations, "examples": examples, "opaque": opaque, "exclusions": exclusions,
        "ownerPrivate": private, "cargoFiles": CACHING["toolchains"]["cargo"]["files"], "lockToken": lock.as_ref().map(|(name, _)| name),
    });
    for (key, value) in extra.as_object().into_iter().flatten() { composed[key.as_str()] = value.clone(); }
    let mut native_rows = native_groups::native_groups(&composed).into_iter().peekable();
    while let Some((name, inputs)) = native_rows.next_if(|(name, _)| name == "cargoToolchain" || name == "ownerPrivate") { put(&mut groups, &name, inputs); }
    for (name, inputs) in base.into_iter().chain(native_rows) { put(&mut groups, &name, inputs); }
    let mut symbolic: Vec<(String, Vec<Value>)> = Vec::new();
    let script = format!("{root}/📜️script.ts");
    if artifact && owned && workspace.join(&script).exists() {
        let text = std::fs::read_to_string(workspace.join(&script)).map_err(|error| error.to_string())?;
        let mut entries = vec![format!("{owner}/🟦️.ts")];
        entries.extend(suites(&text, &owner, &|path| workspace.join(path).exists()));
        let mut sources = vec![closure(session, project, entries, vec![json!("{projectRoot}/package.json")], "artifact-sources")];
        sources.extend(exclusions.iter().cloned());
        sources.extend(declarations["artifactSources"].as_array().into_iter().flatten().cloned());
        let javascript = &CACHING["toolchains"]["javascript"];
        let mut extras = vec![json!(format!("{{workspaceRoot}}/{}", scope_config(std::env::var("SEMIO_PACKAGE_MANAGER_JAVASCRIPT").ok())?)), json!({"externalDependencies": ["typescript"]})];
        extras.extend(strings(&javascript["environment"]).map(|name| json!({"env": name})));
        extras.extend(strings(&javascript["commands"]).map(|runtime| json!({"runtime": runtime})));
        extras.push(json!({"runtime": "node -p \"process.platform.concat(process.arch)\""}));
        let mut command = vec![closure(session, project, vec![script], extras, "artifact-command")];
        command.extend(declarations["artifactCommandSources"].as_array().into_iter().flatten().cloned());
        symbolic.push(("artifactSources".to_owned(), sources));
        symbolic.push(("artifactCommandSources".to_owned(), command));
    }
    let mut documents = Vec::new();
    let helpers = helpers(&DRIVER["helpers"], &SCHEDULING);
    groups.retain(|(name, _)| !symbolic.iter().any(|(held, _)| held == name));
    for (name, inputs) in &mut groups {
        let unique = named_groups::deduplicate(std::mem::take(inputs), root);
        let mut terms = json!({
            "root": root, "chunkMinimum": LIMITS["closureChunkMinimum"], "chunkModulus": LIMITS["closureChunkModulus"],
            "helpers": helpers, "digestFiles": DRIVER["digestFiles"],
        });
        if name == "nativeInterface" { terms["interfaceMembers"] = INTERFACE["members"].clone(); }
        let (compacted, published) = compaction::compact(&unique, &terms).ok_or_else(|| format!("{name}: unsupported input glob"))?;
        *inputs = compacted;
        documents.extend(published);
    }
    if project["namedInputs"].is_null() { project["namedInputs"] = json!({}); }
    for (name, inputs) in command_sources {
        let terms = json!({"root": root, "chunkMinimum": LIMITS["closureChunkMinimum"], "chunkModulus": LIMITS["closureChunkModulus"], "helpers": helpers, "digestFiles": DRIVER["digestFiles"]});
        let (compacted, published) = compaction::compact(&inputs, &terms).ok_or_else(|| format!("{name}: unsupported input glob"))?;
        project["namedInputs"][name.as_str()] = Value::Array(compacted);
        documents.extend(published);
    }
    session.locks.extend(host.locks.take());
    let interned = interning::intern(&groups).ok_or("shared source group identity collision")?;
    if project["namedInputs"].is_null() { project["namedInputs"] = json!({}); }
    for (name, inputs) in interned { project["namedInputs"][name.as_str()] = Value::Array(inputs); }
    for (name, inputs) in symbolic {
        project["namedInputs"][name.as_str()] = Value::Array(inputs);
        let mut marks = project["symbolicGroups"].as_array().cloned().unwrap_or_default();
        marks.push(json!([name, true]));
        project["symbolicGroups"] = Value::Array(marks);
    }
    if let Some(declared) = subject.node["metadata"]["semio"]["scriptProviders"].as_str() { provide(workspace, root, declared, session, project)?; }
    Ok(documents)
}

/// 🧪️ The suites a package script names literally, relative to the artifact folder, in order of appearance; only those that exist.
fn suites(script: &str, artifact: &str, exists: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for line in script.lines() {
        let mut rest = line;
        while let Some(start) = rest.find(['"', '\'']) {
            let literal = &rest[start + 1..];
            let Some(end) = literal.find(['"', '\'']) else { break; };
            let name = &literal[..end];
            if name.contains("🧪️tests/") && (name.ends_with(".ts") || name.ends_with(".tsx")) {
                let path = format!("{artifact}/{}", name.trim_start_matches("./"));
                if exists(&path) { found.push(path); }
                rest = &literal[end + 1..];
            } else {
                rest = literal;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[test]
    fn the_scope_file_and_the_helpers_follow_their_tables() {
        assert_eq!(super::scope_config(None).unwrap(), "bunfig.toml");
        assert_eq!(super::scope_config(Some("npm".to_owned())).unwrap(), ".npmrc");
        assert!(super::scope_config(Some("other".to_owned())).is_err());
        assert_eq!(super::helpers(&json!(["a/x", "b/y"]), &json!({"domains": [{"prefixes": ["a/"]}]})), ["b/y"]);
    }

    #[test]
    fn the_shared_case_writes_the_groups_of_an_artifact() {
        let case: Value = serde_json::from_str::<Value>(include_str!("driver.json")).unwrap()["case"].clone();
        let workspace = std::env::temp_dir().join(format!("semio-input-driver-{}", std::process::id()));
        for (path, content) in case["files"].as_object().unwrap() {
            let path = workspace.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content.as_str().unwrap()).unwrap();
        }
        let root = case["root"].as_str().unwrap();
        let mut walker = super::generated_dependencies::Walker::default();
        walker.workspace = workspace.clone();
        let subject = super::Subject { workspace: &workspace, root, node: &case["node"], group_order: &[], target_order: &[], native_root: root, contracts: None, generated: &walker };
        let mut project = json!({"targets": {}});
        let mut session = crate::native::Session::default();
        let documents = super::apply(&subject, &|_, _| Value::Null, &mut session, &mut project).unwrap();
        for name in case["groups"].as_array().unwrap() { assert!(project["namedInputs"][name.as_str().unwrap()].is_array(), "{name}"); }
        assert_eq!(project["symbolicGroups"], case["symbolicGroups"]);
        assert_eq!(project["closureRecipes"].as_object().unwrap().len(), 2);
        assert!(!documents.is_empty());
        std::fs::remove_dir_all(workspace).unwrap();
    }
}
