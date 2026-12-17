//! 🧩️ Turns the declared targets of a project into neutral graph targets and writes the assembly stream (member rows, end row, project frames) that the current readers project, so a sealed native generation answers `graph` and `show project` without any inference worker.
//! @see ../📜️contract/🟦️.ts neutralBuildTargetV1, the oracle of the target vectors
//! @see ../🕰️generations/🧩️assembly/💾️publication/🟨️.mjs publishGenerationAssemblyV1, the oracle of the stream layout

use super::seal::Leaf;
use super::targets;
use semio_framework_hash::sha256_hex;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::sync::LazyLock;

static RULES: LazyLock<Value> = LazyLock::new(|| super::policy::schema()["definitions"]["Assembly"]["const"].clone());

const FIXED: [&str; 14] = ["kind", "program", "ownerArguments", "nativeOwnerCommand", "executor", "inputs", "outputs", "dependsOn", "cache", "continuous", "parallelism", "metadata", "defaultConfiguration", "configurations"];

fn arguments(options: &Map<String, Value>) -> Result<(), String> {
    if let Some(program) = options.get("program") {
        if !program.as_str().is_some_and(|text| !text.is_empty()) || options.contains_key("command") || options.contains_key("commands") { return Err("literal build program".into()); }
    }
    if let Some(args) = options.get("args") {
        if !args.as_array().is_some_and(|items| items.iter().all(Value::is_string)) { return Err("literal build arguments".into()); }
    }
    Ok(())
}

fn configuration(base: &Map<String, Value>, value: &Value) -> Result<(), String> {
    let configuration = value.as_object().ok_or("build configuration options")?;
    if let Some(env) = configuration.get("env") {
        if !env.as_object().is_some_and(|map| map.values().all(Value::is_string)) { return Err("build configuration environment".into()); }
    }
    arguments(configuration)?;
    if configuration.keys().any(|key| FIXED.contains(&key.as_str()) || key == "options") { return Err("build configuration changes identity".into()); }
    let has = |map: &Map<String, Value>, key: &str| map.contains_key(key);
    if has(base, "program") && (has(configuration, "command") || has(configuration, "commands"))
        || has(configuration, "command") && (has(configuration, "commands") || has(base, "commands"))
        || has(configuration, "commands") && has(base, "command") { return Err("build configuration changes command form".into()); }
    Ok(())
}

/// 🔄️ Removes the executor name of one declared target exactly as the portable contract does.
pub fn neutral_target(target: &Value) -> Result<Value, String> {
    let mut rest = target.as_object().ok_or("target object")?.clone();
    let executor = rest.remove("executor");
    let command = rest.remove("command");
    let declared = match rest.remove("options") { None => Map::new(), Some(Value::Object(map)) => map, Some(_) => return Err("options object".into()) };
    let configurations = rest.remove("configurations");
    let mut options = declared.clone();
    if let Some(command) = command {
        if !command.is_string() || declared.contains_key("command") || declared.contains_key("commands") { return Err("one command form".into()); }
        options.insert("command".into(), command);
    }
    arguments(&options)?;
    let kind = match executor.as_ref().map(Value::as_str) {
        None | Some(Some("repo:script")) => "command",
        Some(Some("repo:noop")) => "noop",
        _ => return Err("unsupported project executor".into()),
    };
    let mut execution = Map::new();
    execution.insert("kind".into(), json!(kind));
    execution.extend(options.clone());
    rest.insert("execution".into(), Value::Object(execution));
    match configurations {
        None | Some(Value::Null) => {}
        Some(Value::Object(map)) => {
            let mut result = Map::new();
            for (name, value) in map {
                configuration(&options, &value)?;
                result.insert(name, json!({"execution": value}));
            }
            rest.insert("configurations".into(), Value::Object(result));
        }
        Some(_) => return Err("configurations object".into()),
    }
    Ok(Value::Object(rest))
}

fn cargo_target(name: &str, manifest: &str) -> Result<Value, String> {
    let script = RULES["cargoScript"].as_str().unwrap_or_default();
    let tests = name == "test";
    let group = if tests { "nativeTestSources" } else { "nativeSources" };
    let mut target = json!({
        "executor": "repo:script", "cache": true, "outputs": [], "inputs": [group, format!("^{group}")],
        "options": {"cwd": ".", "command": format!("repo {} native cargo {name} --manifest {}", Value::String(script.into()), Value::String(manifest.into()))},
        "metadata": {"semio": {"execution": {"version": 1, "kind": "native", "scope": if tests { "test" } else { "production" }}}},
    });
    if name != "build" { target["parallelism"] = json!(false); }
    targets::build_modes(name, target)
}

/// 🧾️ The key under which a project document carries its direct native dependency owners until the assembly moves them into the closure table.
pub const NATIVE_DEPENDENCIES: &str = "nativeDependencies";

fn kind_of(target: &Value) -> Option<&str> { target["metadata"]["semio"]["execution"]["kind"].as_str() }

fn prepared_names(name: &str) -> bool {
    ["build", "check", "lint", "test", "wasm", "native", "component", "describe", "extension-package", "package", "font-tool", "bench"].iter().any(|head| name == *head || name.strip_prefix(head).is_some_and(|rest| rest.starts_with('-')))
}

/// 🏗️ Attaches generation to native leaves and expands the dependencies of a native target into the Cargo path-dependency closure, exactly as `withNativePreparation` does.
fn prepare_native(owner: &targets::Owner<'_>, stage: &targets::Stage<'_>, targets: &mut [(String, Value)]) -> Result<Map<String, Value>, String> {
    use super::native;
    let directory = if stage.native_root == "." { "" } else { stage.native_root };
    let mut closures: std::collections::BTreeMap<bool, Vec<String>> = std::collections::BTreeMap::new();
    if !stage.native.cargo(directory).is_some_and(|cargo| cargo.package) { return Ok(Map::new()); }
    let generated = stage.native.generator_targets(owner.name)?;
    let mut plans: std::collections::HashMap<bool, Vec<Value>> = std::collections::HashMap::new();
    for (name, target) in targets.iter_mut() {
        let kind = kind_of(target).map(str::to_owned);
        if kind.as_deref() == Some("source") || kind.is_none() && !prepared_names(name) || generated.contains(name.as_str()) { continue; }
        let tests = match kind.as_deref() { Some("native") => target["metadata"]["semio"]["execution"]["scope"] == "test", Some("orchestration") => false, _ => name.starts_with("test") && (name == "test" || name.starts_with("test-")) || name == "bench" || name.starts_with("bench-") };
        let roots = stage.native.dependency_roots(stage.native_root, tests)?;
        if !plans.contains_key(&tests) { plans.insert(tests, stage.native.preparation(&roots.iter().map(String::as_str).collect())?); }
        if target["inputs"].as_array().is_some_and(|inputs| inputs.iter().any(|input| input == "^nativeSources" || input == "^nativeTestSources")) {
            let mut dependencies = Vec::new();
            for root in roots.iter().filter(|root| root.as_str() != stage.native_root) {
                let key = if root == "." { "" } else { root.as_str() };
                dependencies.push(stage.native.owners.get(key).cloned().ok_or_else(|| format!("Native dependency has no build project owner: {root} (required by {}:{name})", owner.name))?);
            }
            dependencies.sort_by(|left, right| native::utf16(left, right));
            let snapshot = target.clone();
            let direct = stage.native.direct_owners(stage.native_root, tests)?;
            closures.insert(tests, direct);
            let expanded: Vec<Value> = snapshot["inputs"].as_array().into_iter().flatten().flat_map(|input| match input.as_str() { Some(text @ ("^nativeSources" | "^nativeTestSources")) => native::dependency_input(name, &snapshot, text, &dependencies, owner.name, tests), _ => vec![input.clone()] }).collect();
            target["inputs"] = Value::Array(expanded);
        }
        let selected = &plans[&tests];
        if selected.is_empty() { continue; }
        let mut depends: Vec<Value> = target["dependsOn"].as_array().cloned().unwrap_or_default();
        for contract in selected { if !depends.contains(&contract["target"]) { depends.push(contract["target"].clone()); } }
        target["dependsOn"] = Value::Array(depends);
        let mut inputs = target["inputs"].as_array().cloned().unwrap_or_else(|| vec![json!(if tests { "default" } else { "production" }), json!(if tests { "^default" } else { "^production" })]);
        inputs.push(json!({"dependentTasksOutputFiles": "**/*", "transitive": true}));
        target["inputs"] = Value::Array(inputs);
    }
    Ok(closures.into_iter().map(|(tests, direct)| (if tests { "tests" } else { "direct" }.to_owned(), json!(direct))).collect())
}

/// 🧩️ The graph project of one owner: declared targets over the Cargo build, check and test targets in declaration order, normalized by the ported target inference, with the interned command closure groups and their recipes.
pub fn project_document(owner: &targets::Owner<'_>, node: &Value, declared_targets: &Value, cargo_manifest: Option<&str>, order: &[String]) -> Result<Value, String> {
    let (name, root) = (owner.name, owner.root);
    let mut declared: Vec<(String, Value)> = Vec::new();
    let mut put = |key: String, value: Value| match declared.iter_mut().find(|(known, _)| *known == key) { Some(slot) => slot.1 = value, None => declared.push((key, value)) };
    if let Some(manifest) = cargo_manifest {
        for target in super::policy::POLICY.cargo_targets.iter() { put(target.clone(), cargo_target(target, manifest)?); }
    }
    if let Some(targets) = declared_targets.as_object() {
        for key in order.iter().filter(|key| targets.contains_key(key.as_str())).chain(targets.keys().filter(|key| !order.contains(key))) { put(key.clone(), targets[key].clone()); }
    }
    let mut normalized: Vec<(String, Value)> = Vec::new();
    for (key, value) in declared { normalized.push((key.clone(), targets::normalize(&key, &value, owner).map_err(|reason| format!("{name}:{key}: {reason}"))?)); }
    let closures = match &owner.stage { Some(stage) => prepare_native(owner, stage, &mut normalized).map_err(|reason| format!("{name}: {reason}"))?, None => Map::new() };
    let mut targets = Map::new();
    for (key, value) in normalized { targets.insert(key.clone(), neutral_target(&value).map_err(|reason| format!("{name}:{key}: {reason}"))?); }
    let mut project = json!({"name": name, "root": root, "namedInputs": node["namedInputs"].clone(), "targets": targets});
    if project["namedInputs"].is_null() { project["namedInputs"] = json!({}); }
    if let Some(dependencies) = node.get("dependencies") { project["dependencies"] = dependencies.clone(); }
    if !closures.is_empty() { project[NATIVE_DEPENDENCIES] = Value::Object(closures); }
    if let Some(stage) = &owner.stage {
        let session = stage.session.borrow();
        let (groups, symbolic) = session.groups();
        for (group, inputs) in groups { project["namedInputs"][group] = inputs; }
        if !session.recipes.is_empty() {
            project["closureRecipes"] = Value::Object(session.recipes.iter().map(|(key, recipe)| (key.clone(), recipe.clone())).collect());
            project["closureInputs"] = Value::Object(session.recipes.values().flat_map(|recipe| [&recipe["target"]["inputsDigest"], &recipe["fallback"]["target"]["inputsDigest"]]).filter_map(Value::as_str).filter_map(|digest| session.literals.get(digest).map(|inputs| (digest.to_owned(), inputs.clone()))).collect());
            project["symbolicGroups"] = Value::Array(symbolic);
        }
    }
    Ok(project)
}

pub(crate) fn utf16(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

/// 🪢️ Expands every `{"env": SEMIO_CARGO_LOCK_<digest>}` token to the files its lock contract names, spliced into arrays exactly as the TypeScript portable expansion does; `Err` names a token without contract.
pub fn expand_locks(value: &mut Value, locks: &std::collections::BTreeMap<String, String>) -> Result<(), String> {
    fn files(object: &Map<String, Value>, locks: &std::collections::BTreeMap<String, String>) -> Result<Option<Vec<Value>>, String> {
        let Some(name) = object.get("env").and_then(Value::as_str).filter(|_| object.len() == 1) else { return Ok(None); };
        if !name.strip_prefix("SEMIO_CARGO_LOCK_").is_some_and(|digest| digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))) { return Ok(None); }
        let contract: Value = serde_json::from_str(locks.get(name).ok_or_else(|| format!("lock contract {name}"))?).map_err(|error| error.to_string())?;
        let manifest = contract["manifest"].as_str().ok_or("lock contract manifest")?;
        Ok(Some(vec![json!("{workspaceRoot}/Cargo.lock"), json!(format!("{{workspaceRoot}}/{manifest}"))]))
    }
    match value {
        Value::Array(items) => {
            let mut expanded = Vec::with_capacity(items.len());
            for mut item in std::mem::take(items) {
                match item.as_object().map(|object| files(object, locks)).transpose()?.flatten() {
                    Some(entries) => expanded.extend(entries),
                    None => { expand_locks(&mut item, locks)?; expanded.push(item); }
                }
            }
            *items = expanded;
        }
        Value::Object(object) => match files(object, locks)? {
            Some(entries) => *value = Value::Array(entries),
            None => for child in object.values_mut() { expand_locks(child, locks)?; },
        },
        _ => {}
    }
    Ok(())
}

/// 📤️ One owner as the assembly needs it.
pub struct Member<'a> { pub name: &'a str, pub fragment: &'a str, pub project: &'a Value, pub edges: &'a [Value] }

/// 🧾️ The assembly document and the receipt the manifest carries for it.
pub struct Assembled { pub leaf: Leaf, pub receipt: Value }

/// 🏗️ Writes the member rows in code point order, then the end row; `None` when the stream would exceed the declared bound.
pub fn assemble(members: &[Member<'_>], global_edges: &[Value], unavailable: &[Value], registry: &str, registry_source: &str, manifest_bytes: usize) -> Option<Assembled> {
    assemble_cancellable(members, global_edges, unavailable, registry, registry_source, manifest_bytes, usize::MAX, &|| false)
}

pub(crate) fn assemble_cancellable(members: &[Member<'_>], global_edges: &[Value], unavailable: &[Value], registry: &str, registry_source: &str, manifest_bytes: usize, limit: usize, cancelled: &dyn Fn() -> bool) -> Option<Assembled> {
    let policy = &super::policy::runtime()["generations"]["definitions"]["Policy"]["const"];
    let maximum = (policy["maximumAssemblyBytes"].as_u64()? as usize).min(limit);
    let names: BTreeSet<&str> = members.iter().map(|member| member.name).collect();
    let mut ordered: Vec<&Member<'_>> = members.iter().collect();
    ordered.sort_by(|left, right| left.name.cmp(right.name));
    let mut bytes = Vec::new();
    let mut frames = Map::new();
    let mut edges: Vec<(String, Value)> = Vec::new();
    let mut closures = Map::new();
    for member in ordered {
        if cancelled() { return None; }
        let offset = bytes.len();
        let mut row = json!({"kind": "member", "name": member.name, "fragment": member.fragment, "project": member.project});
        if let Some(direct) = row["project"].as_object_mut().and_then(|project| project.remove(NATIVE_DEPENDENCIES)) { closures.insert(member.name.to_owned(), direct); }
        let row = serde_json::to_vec(&row).ok()?;
        bytes.extend_from_slice(&row);
        bytes.push(b'\n');
        if bytes.len() > maximum { return None; }
        let mut neighbors: Vec<&str> = member.edges.iter().filter_map(|edge| edge["target"].as_str()).filter(|target| *target == "*" || names.contains(target)).collect::<BTreeSet<_>>().into_iter().collect();
        neighbors.sort_by(|left, right| utf16(left, right));
        frames.insert(member.name.to_owned(), json!({"neighbors": neighbors, "offset": offset, "length": bytes.len() - offset, "sha256": sha256_hex(&bytes[offset..])}));
        for edge in member.edges { edges.push((serde_json::to_string(edge).ok()?, edge.clone())); }
    }
    for edge in global_edges {
        if cancelled() { return None; }
        edges.push((serde_json::to_string(edge).ok()?, edge.clone()));
    }
    edges.sort_by(|left, right| utf16(&left.0, &right.0));
    edges.dedup_by(|left, right| left.0 == right.0);
    let dependencies: Vec<Value> = edges.into_iter().map(|(_, edge)| edge).collect();
    let mut end = json!({"kind": "end", "dependencies": dependencies, "namedInputs": super::policy::runtime()["build"]["namedInputs"].clone(), "externalNodes": {}, "unavailable": unavailable});
    if !closures.is_empty() { end["nativeClosures"] = Value::Object(closures); }
    let end = serde_json::to_vec(&end).ok()?;
    let end_offset = bytes.len();
    bytes.extend_from_slice(&end);
    bytes.push(b'\n');
    let end_receipt = json!({"offset": end_offset, "length": bytes.len() - end_offset, "sha256": sha256_hex(&bytes[end_offset..])});
    if bytes.len() > maximum { return None; }
    if cancelled() { return None; }
    let digest = sha256_hex(&bytes);
    let mut receipt = json!({"sha256": digest, "bytes": bytes.len(), "registry": registry, "registrySource": registry_source, "end": end_receipt});
    let budget = (policy["maximumManifestBytes"].as_u64()? as usize).saturating_sub(manifest_bytes).min(maximum);
    let frames = Value::Object(frames);
    if serde_json::to_vec(&frames).ok()?.len() <= budget { receipt["projectFrames"] = frames; }
    Some(Assembled { leaf: Leaf { directory: super::seal::FRAGMENTS, name: format!("{digest}{}", super::policy::runtime()["generations"]["definitions"]["Policy"]["const"]["assemblySuffix"].as_str()?), bytes, kind: "" }, receipt })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_targets_equal_the_typescript_contract() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/assembly-targets.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let actual = neutral_target(&case["target"]);
            match case.get("expected") {
                Some(expected) => assert_eq!(actual.as_ref().unwrap(), expected, "{}", case["id"]),
                None => assert!(actual.is_err(), "{}", case["id"]),
            }
        }
    }

    #[test]
    fn lock_tokens_expand_to_the_lock_and_manifest_files_in_place() {
        let (name, text) = super::super::native::lock("crates/a/Cargo.toml");
        let locks = std::collections::BTreeMap::from([(name.clone(), text)]);
        let mut project = json!({"targets": {"build": {"inputs": ["default", {"env": name}, {"env": "SEMIO_BUILD_MODE"}]}}, "other": {"env": name}});
        expand_locks(&mut project, &locks).unwrap();
        assert_eq!(project["targets"]["build"]["inputs"], json!(["default", "{workspaceRoot}/Cargo.lock", "{workspaceRoot}/crates/a/Cargo.toml", {"env": "SEMIO_BUILD_MODE"}]));
        assert_eq!(project["other"], json!(["{workspaceRoot}/Cargo.lock", "{workspaceRoot}/crates/a/Cargo.toml"]));
        assert!(expand_locks(&mut json!([{"env": name}]), &Default::default()).is_err());
    }

    /// 📏️ The real checkout's sealed assembly outgrew the former 64 MiB bound and every native current read declined; the declared bound must keep holding a generous checkout.
    #[test]
    fn assembles_a_checkout_larger_than_the_former_sixty_four_mebibyte_bound() {
        let padding = "x".repeat(1 << 20);
        let projects: Vec<Value> = (0..96).map(|index| json!({"name": format!("p{index}"), "root": format!("r{index}"), "targets": {}, "padding": padding})).collect();
        let names: Vec<String> = (0..96).map(|index| format!("p{index}")).collect();
        let members: Vec<Member<'_>> = projects.iter().zip(&names).map(|(project, name)| Member { name, fragment: "f", project, edges: &[] }).collect();
        let assembled = assemble(&members, &[], &[], "registry", "source", 0).expect("a 96 MiB assembly fits the declared bound");
        assert!(assembled.leaf.bytes.len() > 64 << 20);
        assert_eq!(assembled.receipt["bytes"].as_u64(), Some(assembled.leaf.bytes.len() as u64));
    }
}

#[cfg(test)]
mod project_tests {
    use super::*;

    #[test]
    fn declared_targets_carry_the_inferred_inputs_outputs_and_cache() {
        let node = json!({"targets": {"build": {"command": "echo a", "inputs": ["default"]}, "serve": {}, "test": {"command": "repo x"}}, "namedInputs": {"b": ["a"]}});
        let owner = targets::Owner { name: "@x/a", root: "libs/a", workspace: "/w", owns_script: false, native: false, stage: None };
        let project = project_document(&owner, &node, &node["targets"], None, &[]).unwrap();
        let build = &project["targets"]["build"];
        assert_eq!(build["execution"], json!({"kind": "command", "command": "echo a"}));
        assert_eq!(build["inputs"], json!(["default", "schedulingSourceExclusions", "testSourceExclusions"]));
        assert_eq!(build["cache"], json!(false));
        assert_eq!(build["metadata"]["semio"]["cache"], json!({"version": 1, "class": "side-effecting", "reason": "mutates-workspace"}));
        let serve = &project["targets"]["serve"];
        assert_eq!((&serve["inputs"], &serve["cache"], &serve["continuous"]), (&Value::Null, &json!(false), &json!(true)));
        let test = &project["targets"]["test"];
        assert_eq!(test["cache"], json!(false));
        assert_eq!(test["metadata"]["semio"]["cache"], json!({"version": 1, "class": "deterministic", "reason": "check-without-outputs"}));
        assert_eq!(test["inputs"][0], json!("default"));
        assert_eq!(test["inputs"][1], json!("^default"));
        assert_eq!(project["namedInputs"], json!({"b": ["a"]}));
    }
}
