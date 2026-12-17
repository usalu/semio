//! 📚️ Prepares a private task overlay from the selected, physically verified project declarations.

use semio_framework_filesystem_workspace::{EntryFacts, IndexedRead, Workspace};
use semio_framework_hash::sha256_hex;
use semio_framework_repo_graph_producer::{assembly, native, seal, targets, Error};
use semio_framework_repo_library_build_graph::{projection::{current::HeadError, task_overlay}, public_catalogue::{RegistryAuthority, RegistryError}, run_many_request::{pinned_plan::Plan, ParseError}};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path, sync::LazyLock};

pub(super) const SCHEMA: &str = include_str!("../../../📚️library/🏗️build/🕸️graph/🏭️native-producer/🧬️schema/task-overlay.json");
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("private task overlay limits"));

struct Selection<'a> {
    project: &'a str,
    target: &'a str,
    direct: bool,
    explicit_configuration: bool,
}

impl<'a> Selection<'a> {
    fn from_plan(plan: &'a Plan) -> Result<Self, HeadError> {
        if !plan.dry_run || plan.report.is_some() || plan.git.is_some() || plan.single.is_none() {
            return Err(HeadError::Unsupported);
        }
        let (key, direct) = match plan.admission["kind"].as_str() {
            Some("closure") => ("roots", false),
            Some("tasks") if plan.admission["excludeDependencies"] == true => ("tasks", true),
            _ => return Err(HeadError::Unsupported),
        };
        let row = match plan.admission[key].as_array().map(Vec::as_slice) {
            Some([row]) => row,
            _ => return Err(HeadError::Unsupported),
        };
        let explicit_configuration = match row["configuration"].as_str() {
            Some("prototype" | "release") => true,
            None if direct && row.get("configuration").is_none() => false,
            _ => return Err(HeadError::Unsupported),
        };
        let project = row["project"].as_str().filter(|name| project_identifier(name)).ok_or(HeadError::Unsupported)?;
        let target = row["target"].as_str().filter(|name| identifier(name)).ok_or(HeadError::Unsupported)?;
        Ok(Self { project, target, direct, explicit_configuration })
    }
}

fn identifier(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn project_identifier(name: &str) -> bool {
    match name.strip_prefix('@') {
        Some(scoped) => scoped.split_once('/').is_some_and(|(scope, name)| identifier(scope) && identifier(name)),
        None => identifier(name),
    }
}

fn bound(key: &str) -> usize {
    POLICY["$defs"]["limits"]["const"][key].as_u64().expect("private overlay bound") as usize
}

fn interrupt(cancelled: &dyn Fn() -> bool) -> HeadError {
    if cancelled() { HeadError::Cancelled } else { HeadError::Changed }
}

fn registry_error(error: RegistryError) -> HeadError {
    match error {
        RegistryError::Cancelled => HeadError::Cancelled,
        RegistryError::Changed => HeadError::Changed,
        _ => HeadError::Unsupported,
    }
}

struct Source {
    manifest: String,
    facts: EntryFacts,
    digest: String,
    absent: Vec<String>,
    maximum: u64,
}

impl Source {
    fn observe(workspace: &Workspace, manifest: &str, cancelled: &dyn Fn() -> bool) -> Result<(Self, String), HeadError> {
        let facts = workspace.entry_facts(manifest, cancelled).ok().flatten().ok_or_else(|| {
            if cancelled() { HeadError::Cancelled } else { HeadError::Unsupported }
        })?;
        Self::from_facts(workspace, manifest, facts, bound("declarationBytes"), cancelled)
    }

    fn companion(workspace: &Workspace, name: &str, maximum: usize, cancelled: &dyn Fn() -> bool) -> Result<Option<(Self, String)>, HeadError> {
        workspace.entry_facts(name, cancelled).map_err(|_| interrupt(cancelled))?
            .map(|facts| Self::from_facts(workspace, name, facts, maximum, cancelled))
            .transpose()
    }

    fn from_facts(workspace: &Workspace, manifest: &str, facts: EntryFacts, maximum: usize, cancelled: &dyn Fn() -> bool) -> Result<(Self, String), HeadError> {
        let mut source = Self { manifest: manifest.into(), facts, digest: String::new(), absent: Vec::new(), maximum: maximum as u64 };
        if source.facts.directory || source.facts.link_count() != 1 || source.facts.byte_length() > source.maximum {
            return Err(HeadError::Unsupported);
        }
        let bytes = source.read(workspace, cancelled)?;
        source.digest = sha256_hex(&bytes);
        let text = String::from_utf8(bytes).map_err(|_| HeadError::Unsupported)?;
        Ok((source, text))
    }

    fn holds_absence(&self, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> bool {
        self.absent.iter().all(|file| matches!(workspace.entry_facts(file, cancelled), Ok(None)))
    }

    fn read(&self, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, HeadError> {
        let mut bytes = Vec::new();
        let observation = workspace.observe_entry_bytes(&self.manifest, self.maximum, &self.facts, cancelled, &mut |part| bytes.extend_from_slice(part));
        match observation {
            Ok(IndexedRead::Observed) => Ok(bytes),
            _ => Err(interrupt(cancelled)),
        }
    }

    fn matches(&self, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> bool {
        self.holds_absence(workspace, cancelled) && self.read(workspace, cancelled).is_ok_and(|bytes| sha256_hex(&bytes) == self.digest)
    }
}


fn generator_contracts(workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Result<(Option<Source>, Value), HeadError> {
    let path = native::taxonomy_path();
    let facts = workspace.entry_facts(path, cancelled).map_err(|_| interrupt(cancelled))?;
    let Some(facts) = facts else { return Ok((None, json!({}))); };
    let (source, text) = Source::from_facts(workspace, path, facts, bound("taxonomyBytes"), cancelled)?;
    let document: Value = serde_json::from_str(&text).map_err(|_| HeadError::Unsupported)?;
    let contracts = document.get("generatorContracts").cloned().unwrap_or_else(|| json!({}));
    if !contracts.as_object().is_some_and(|rows| rows.values().all(Value::is_object)) { return Err(HeadError::Unsupported); }
    Ok((Some(source), contracts))
}

fn dependency<'a>(project: &'a str, value: &'a Value) -> Option<(&'a str, &'a str)> {
    let literal = value.as_str()?;
    let (owner, target) = literal.split_once(':').unwrap_or((project, literal));
    (project_identifier(owner) && identifier(target)).then_some((owner, target))
}

fn simple_go_module(text: &str) -> bool {
    let mut lines = text.lines().map(|line| line.split("//").next().unwrap_or("").trim()).filter(|line| !line.is_empty());
    let module: Vec<_> = lines.next().unwrap_or("").split_ascii_whitespace().collect();
    let version: Vec<_> = lines.next().unwrap_or("").split_ascii_whitespace().collect();
    matches!(module.as_slice(), ["module", path] if path.split('/').all(identifier))
        && matches!(version.as_slice(), ["go", value] if (2..=3).contains(&value.split('.').count())
            && value.split('.').all(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())))
        && lines.next().is_none()
}

fn script_target(key: &str, root: &str, target: &Value, named_inputs: &Value) -> bool {
    let Some(fields) = target.as_object() else { return false };
    let Some(groups) = named_inputs.as_object() else { return false };
    let command = format!("./{}", targets::script_basename());
    let literal = target["options"]["command"].as_str().and_then(|text| native::literal_tokens(text).ok());
    fields.keys().all(|field| matches!(field.as_str(), "executor" | "cache" | "inputs" | "outputs" | "options"))
        && target["options"].as_object().is_some_and(|options| options.len() == 2 && target["options"]["cwd"] == root)
        && literal.is_some_and(|words| words == ["repo", command.as_str(), key])
        && fields.get("cache").is_none_or(Value::is_boolean)
        && fields.get("outputs").is_none_or(|value| value == &json!([]))
        && target["inputs"].as_array().is_some_and(|inputs| inputs.len() <= bound("targetsPerOwner") && inputs.iter().all(|input| {
            input.as_str().is_some_and(|name| matches!(name, "default" | "^default") || groups.contains_key(name))
        }))
        && groups.len() <= bound("targetsPerOwner")
        && groups.iter().all(|(name, values)| identifier(name) && !matches!(name.as_str(), "default" | "production")
            && values.as_array().is_some_and(|values| values.len() <= bound("targetsPerOwner") && values.iter().all(|value| {
                matches!(value.as_str(), Some("{workspaceRoot}/go.work" | "{workspaceRoot}/go.work.sum"))
                    || value.as_object().is_some_and(|row| row.len() == 1 && value["env"].as_str().is_some_and(|name| {
                        identifier(name) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                    }))
            })))
}

fn owner(name: &str, root: &str, path: &Path, text: &str, document: &Value, selected: Option<&str>, owns_script: bool, direct_script: bool) -> Result<seal::Owner, HeadError> {
    let unsupported = HeadError::Unsupported;
    let fields = document.as_object().ok_or(unsupported)?;
    let mut declared = document["targets"].as_object().ok_or(unsupported)?.clone();
    if document["name"] != name || declared.is_empty() || declared.len() > bound("targetsPerOwner") { return Err(unsupported); }
    let mut ordered = native::ordered_keys(text, "targets");
    if ordered.len() != declared.len() { return Err(unsupported); }
    let named_inputs = if let Some(selected) = selected {
        if fields.keys().any(|key| !matches!(key.as_str(), "name" | "targets" | "$schema" | "namedInputs") && (key != "projectType" || !direct_script))
            || fields.get("projectType").is_some_and(|kind| !matches!(kind.as_str(), Some("library" | "application")))
            || fields.get("$schema").is_some_and(|schema| !schema.is_string())
            || fields.get("namedInputs").is_some_and(|inputs| !inputs.is_object())
            || !declared.contains_key(selected) { return Err(unsupported); }
        declared.retain(|key, _| key == selected);
        ordered.retain(|key| key == selected);
        fields.get("namedInputs").cloned().unwrap_or_else(|| json!({}))
    } else {
        if fields.keys().any(|key| !matches!(key.as_str(), "name" | "targets")) { return Err(unsupported); }
        json!({})
    };
    for (key, target) in &declared {
        if direct_script {
            if !script_target(key, root, target, &named_inputs) { return Err(unsupported); }
            continue;
        }
        let fields = target.as_object().ok_or(unsupported)?;
        if !identifier(key) || target["executor"] != "repo:noop"
            || fields.keys().any(|key| !matches!(key.as_str(), "executor" | "cache" | "inputs" | "outputs" | "dependsOn") && (key != "metadata" || !owns_script))
            || fields.get("outputs").is_some_and(|outputs| outputs != &json!([]))
            || fields.get("metadata").is_some_and(|value| value != &json!({"semio":{"cache":{"version":1,"class":"aggregate","reason":"orders-prerequisites"}}})) {
            return Err(unsupported);
        }
        let cache = fields.get("cache");
        let inputs = fields.get("inputs");
        if selected.is_some() {
            if cache.is_some_and(|value| value != false) || inputs.is_some_and(|value| value != &json!([])) { return Err(unsupported); }
        } else if cache != Some(&json!(false)) || inputs != Some(&json!([])) {
            return Err(unsupported);
        }
        if let Some(dependencies) = target.get("dependsOn") {
            let dependencies = dependencies.as_array().ok_or(unsupported)?;
            if dependencies.len() > bound("dependenciesPerTarget") || dependencies.iter().any(|entry| dependency(name, entry).is_none()) {
                return Err(unsupported);
            }
        }
    }
    let node = json!({"root":root,"name":name,"dependencies":[],"namedInputs":named_inputs});
    let spec = targets::Owner { name, root, workspace: path.to_str().ok_or(unsupported)?, owns_script, native: false, stage: None };
    let project = assembly::project_document(&spec, &node, &Value::Object(declared), None, &ordered).map_err(|_| unsupported)?;
    if project["targets"].as_object().ok_or(unsupported)?.values().any(|target| {
        if direct_script {
            target["execution"]["kind"] != "command" || target["continuous"] == true
                || target.get("dependsOn").is_some_and(|edges| edges != &json!([]))
                || target["metadata"]["semio"]["buildMode"].get("fixed").is_some()
                || target["metadata"]["semio"].get("arguments").is_some()
                || target["defaultConfiguration"] != "prototype"
        } else {
            target["execution"]["kind"] != "noop" || (selected.is_none() && (target["inputs"] != json!([]) || target["cache"] != false) || owns_script && target["cache"] != false)
        }
    }) { return Err(unsupported); }
    Ok(seal::Owner { name: name.into(), root: root.into(), targets: ordered, node, project, edges: Vec::new(), config: None, facts: Vec::new() })
}

struct Prepared<'a> {
    request: &'a Plan,
    pinned: Option<Plan>,
    registry: RegistryAuthority,
    workspace: Workspace,
    sources: BTreeMap<String, Vec<Source>>,
    taxonomy: Option<Source>,
    authority: Value,
    bundle: seal::TaskOverlay,
}

fn prepare<'a>(root: &Path, plan: &'a Plan, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Prepared<'a>, HeadError> {
    if cancelled() { return Err(HeadError::Cancelled); }
    let selection = Selection::from_plan(plan)?;
    let registry = RegistryAuthority::capture(root, cancelled).map_err(registry_error)?;
    let declared = registry.declared_registry(cancelled).map_err(registry_error)?;
    let workspace = Workspace::new(root).map_err(|_| interrupt(cancelled))?;
    let (taxonomy, contracts) = generator_contracts(&workspace, cancelled)?;
    let mut sources: BTreeMap<String, Vec<Source>> = BTreeMap::new();
    let mut owners: BTreeMap<String, seal::Owner> = BTreeMap::new();
    let root_task = (selection.project.to_owned(), selection.target.to_owned());
    let mut pending = vec![root_task.clone()];
    let mut demanded = BTreeSet::from([root_task]);
    while let Some((name, key)) = pending.pop() {
        if cancelled() { return Err(HeadError::Cancelled); }
        if !owners.contains_key(&name) {
            if owners.len() == bound("owners") { return Err(HeadError::Unsupported); }
            let member = declared.owner(&name).ok_or(HeadError::Unsupported)?;
            if !native::generator_targets(&contracts, &name).is_empty() || contracts.as_object().is_some_and(|rows| rows.values().any(|row| row["ownerPath"] == member.root.as_str())) { return Err(HeadError::Unsupported); }
            let (mut declaration, text) = Source::observe(&workspace, &member.manifest, cancelled)?;
            let document: Value = serde_json::from_str(&text).map_err(|_| HeadError::Unsupported)?;
            let direct_script = selection.direct && document["targets"][&key]["executor"] == "repo:script";
            if !direct_script && !selection.explicit_configuration || direct_script && plan.request["args"] != json!([]) {
                return Err(HeadError::Unsupported);
            }
            let script = format!("{}/{}", member.root, targets::script_basename());
            let go_module = format!("{}/go.mod", member.root);
            declaration.absent = ["Cargo.toml", "package.json"].map(|file| format!("{}/{file}", member.root)).to_vec();
            let go = if direct_script {
                let (source, text) = Source::companion(&workspace, &go_module, bound("declarationBytes"), cancelled)?.ok_or(HeadError::Unsupported)?;
                if !simple_go_module(&text) { return Err(HeadError::Unsupported); }
                Some(source)
            } else {
                declaration.absent.push(go_module);
                None
            };
            let script_source = if direct_script || !selection.direct {
                Source::companion(&workspace, &script, bound("managedScriptBytes"), cancelled)?.map(|(source, _)| source)
            } else { None };
            if script_source.is_none() {
                if direct_script { return Err(HeadError::Unsupported); }
                declaration.absent.push(script);
            }
            if !declaration.holds_absence(&workspace, cancelled) {
                return Err(if cancelled() { HeadError::Cancelled } else { HeadError::Unsupported });
            }
            let selected = (selection.direct || script_source.is_some()).then_some(key.as_str());
            let prepared = owner(&name, &member.root, root, &text, &document, selected, script_source.is_some(), direct_script)?;
            sources.insert(name.clone(), std::iter::once(declaration).chain(script_source).chain(go).collect());
            owners.insert(name.clone(), prepared);
        }
        let target = owners[&name].project["targets"].get(&key).ok_or(HeadError::Unsupported)?;
        if selection.direct { continue; }
        for entry in target["dependsOn"].as_array().into_iter().flatten().rev() {
            let (other, target) = dependency(&name, entry).ok_or(HeadError::Unsupported)?;
            let task = (other.to_owned(), target.to_owned());
            if demanded.insert(task.clone()) {
                if demanded.len() > bound("tasks") { return Err(HeadError::Unsupported); }
                pending.push(task);
            }
        }
    }
    let rows = sources.values().flatten()
        .map(|source| (&source.manifest, &source.digest, &source.absent)).collect::<Vec<_>>();
    let digest = sha256_hex(&serde_json::to_vec(&json!([registry.source_digest(), taxonomy.as_ref().map(|source| &source.digest), rows])).map_err(|_| HeadError::Unsupported)?);
    let pinned = if selection.explicit_configuration {
        None
    } else {
        let single = plan.single.as_ref().ok_or(HeadError::Unsupported)?;
        let mode = single.mode(None, Some("prototype")).ok_or(HeadError::Unsupported)?;
        let task = format!("{}:{}:{mode}", selection.project, selection.target);
        let request = Plan::parse(&["run", &task, "--dry-run", "--exclude-dependencies"], Some(mode), cancelled)
            .map_err(|error| match error { ParseError::Cancelled => HeadError::Cancelled, _ => HeadError::Unsupported })?
            .ok_or(HeadError::Unsupported)?;
        Some(request)
    };
    let admission = &pinned.as_ref().unwrap_or(plan).admission;
    let authority = json!({"version":1,"source":digest,"selection":admission,"owners":owners.keys().collect::<Vec<_>>(),"providers":[],"externalInputs":[]});
    let sealing = seal::Sealing {
        identity: registry.identity().into(), registry_source: Some(digest.clone()), implementation: digest.clone(),
        env: digest.clone(), membership: digest, owners: owners.into_values().collect(),
        global: json!({"edges":[],"externalNodes":{}}), unavailable: Vec::new(),
    };
    let bundle = seal::task_overlay(&sealing, &authority, cancelled).map_err(|error| {
        match error { Error::Cancelled => HeadError::Cancelled, Error::Io(_) => HeadError::Unsupported }
    })?;
    Ok(Prepared { request: plan, pinned, registry, workspace, sources, taxonomy, authority, bundle })
}

impl Prepared<'_> {
    fn render(&self, cancelled: &dyn Fn() -> bool) -> Result<String, HeadError> {
        let plan = self.pinned.as_ref().unwrap_or(self.request);
        let authority = self.authority.to_string();
        let matches = |bytes: &[u8]| bytes == authority.as_bytes()
            && self.registry.recheck(cancelled).is_ok()
            && self.taxonomy.as_ref().map_or_else(
                || matches!(self.workspace.entry_facts(native::taxonomy_path(), cancelled), Ok(None)),
                |source| source.matches(&self.workspace, cancelled),
            )
            && self.sources.values().flatten().all(|source| source.matches(&self.workspace, cancelled))
            && self.registry.recheck(cancelled).is_ok();
        task_overlay::read_task_plan(&self.bundle.manifest, &self.bundle.manifest_digest, &self.bundle.frames, plan, &matches, cancelled)
    }
}

/// 🌱️ Plans the bounded declared-owner closure and holds its observations through rendering.
pub(super) fn plan(root: &Path, request: &Plan, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<String, HeadError> {
    prepare(root, request, cancelled)?.render(cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf, sync::atomic::{AtomicU64, Ordering}};

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn create() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().canonicalize().unwrap()
                .join(format!("declared-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&root).unwrap();
            Self(root)
        }

        fn write(&self, path: &str, data: &Value) {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, serde_json::to_vec(data).unwrap()).unwrap();
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
    }

    #[test]
    fn declared_source_overlay_observes_only_its_literal_plan_scope() {
        let data: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/declared-task-overlay.json")).unwrap();
        for case in data["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let workspace = Sandbox::create();
            let mut neighbour = data["declarations"]["neighbor"].clone();
            let mut declaration = data["declarations"]["app"].clone();
            if name == "external" { declaration["targets"]["package"]["inputs"] = json!([{"externalDependencies":["tool"]}]); }
            if name == "caret" { declaration["targets"]["package"]["dependsOn"] = json!(["^prepare"]); }
            if name == "missing" { declaration["targets"]["package"]["dependsOn"] = json!(["lib:absent"]); }
            let taxonomy = json!({"generatorContracts":{"fixture":{"ownership":"owned","ownerPath":if name == "generator" { "apps/app" } else { "libs/neighbor" }, "target":if name == "generator" { "app:package" } else { "neighbor:prepare" }}}});
            workspace.write(native::taxonomy_path(), &taxonomy);
            workspace.write("📋️build-owners.json", &data["registry"]);
            workspace.write("apps/app/📋️project.json", &declaration);
            workspace.write("libs/lib/📋️project.json", &data["declarations"]["lib"]);
            workspace.write("libs/neighbor/📋️project.json", &neighbour);
            let selected = match name {
                "provider" => "neighbor:prepare:release",
                "selection" => "app:package",
                _ => "app:package:release",
            };
            let mut args = vec!["run", selected, "--dry-run"];
            if name == "direct" { args.push("--exclude-dependencies"); }
            let request = Plan::parse_current(&args, None, &|| false).unwrap().unwrap();
            let output = (|| {
                if name == "cancel" {
                    let calls = AtomicU64::new(0);
                    return plan(&workspace.0, &request, &|| calls.fetch_add(1, Ordering::Relaxed) >= 5);
                }
                let prepared = prepare(&workspace.0, &request, &|| false)?;
                match name {
                    "neighborEdit" => {
                        let before = prepared.render(&|| false)?;
                        neighbour["targets"]["elsewhere"] = json!({"executor":"unrelated"});
                        workspace.write("libs/neighbor/📋️project.json", &neighbour);
                        assert_eq!(before, plan(&workspace.0, &request, &|| false)?);
                    }
                    "selectedEdit" => {
                        declaration["targets"]["package"]["dependsOn"] = json!(["verify"]);
                        workspace.write("apps/app/📋️project.json", &declaration);
                    }
                    "taxonomyEdit" => workspace.write(native::taxonomy_path(), &json!({"generatorContracts":{}})),
                    "selectedSidecar" => workspace.write("libs/lib/package.json", &json!({"name":"now-external"})),
                    _ => {}
                }
                prepared.render(&|| false)
            })();
            if let Some(expected) = case["error"].as_str() {
                let error = match expected { "changed" => HeadError::Changed, "cancelled" => HeadError::Cancelled, _ => HeadError::Unsupported };
                assert_eq!(output, Err(error), "{name}");
            } else {
                let plan: Value = serde_json::from_str(&output.unwrap_or_else(|error| panic!("{name}: {error:?}"))).unwrap();
                let ids: BTreeSet<_> = plan["tasks"]["tasks"].as_object().unwrap().keys().map(String::as_str).collect();
                let expected: BTreeSet<_> = case["taskIds"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
                assert_eq!(ids, expected, "{name}");
                assert_eq!(plan["selected"], json!(["app:package:release"]), "{name}");
                if let Some(roots) = case["roots"].as_array() {
                    let mut actual = plan["tasks"]["roots"].as_array().unwrap().clone();
                    actual.sort_by_key(Value::to_string);
                    let mut expected = roots.clone();
                    expected.sort_by_key(Value::to_string);
                    assert_eq!(actual, expected, "{name}");
                }
                if let Some(edges) = case["edges"].as_array() {
                    let mut actual = Vec::new();
                    for (task, dependencies) in plan["tasks"]["dependencies"].as_object().unwrap() {
                        actual.extend(dependencies.as_array().unwrap().iter().map(|dependency| json!([task, dependency])));
                    }
                    actual.sort_by_key(Value::to_string);
                    let mut expected = edges.clone();
                    expected.sort_by_key(Value::to_string);
                    assert_eq!(actual, expected, "{name}");
                }
            }
            assert_eq!(fs::read_dir(&workspace.0).unwrap().count(), 4, "{name}: no global writes");
        }
    }
    #[test]
    fn direct_go_script_overlay_holds_sources_and_matches_the_official_plan() {
        let data: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/direct-script-overlay.json")).unwrap();
        for case in data["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let workspace = Sandbox::create();
            let work = &workspace.0;
            let root = data["registry"]["owners"][0]["root"].as_str().unwrap();
            let declared = data["registry"]["owners"][0]["manifest"].as_str().unwrap();
            let neighbour = data["registry"]["owners"][1]["manifest"].as_str().unwrap();
            let script = work.join(root).join(targets::script_basename());
            let module = work.join(root).join("go.mod");
            let mut registry = data["registry"].clone();
            let mut declaration = data["declaration"].clone();
            let mut go = data["goModule"].as_str().unwrap().to_owned();
            match name {
                "provider" => registry["catalogProviders"] = json!([{"ownerRoot":root,"sourcePath":format!("{root}/catalog.json"),"consumerRoots":[root]}]),
                "continuous" => declaration["targets"]["test"]["continuous"] = json!(true),
                "unknownInput" => declaration["targets"]["test"]["inputs"] = json!(["notDeclared"]),
                "externalInput" => declaration["targets"]["test"]["inputs"] = json!([{"externalDependencies":["go"]}]),
                "runtimeInput" => declaration["namedInputs"]["testEnv"] = json!([{"runtime":"forbidden"}]),
                "dynamicCommand" => declaration["targets"]["test"]["options"]["command"] = json!("repo ./📜️script.ts test && echo must-not-run"),
                "configurationOverride" => declaration["targets"]["test"]["configurations"] = json!({"prototype":{"command":"forbidden"}}),
                "goRequire" => go.push_str("require example.org/other v0.1.0\n"),
                "goReplace" => go.push_str("replace example.org/other => ../other\n"),
                _ => {}
            }
            workspace.write("📋️build-owners.json", &registry);
            workspace.write(declared, &declaration);
            workspace.write(neighbour, &json!({"name":"neighbor","targets":{"test":{"executor":"repo:noop"}}}));
            if name == "sourceGenerator" {
                workspace.write(native::taxonomy_path(), &json!({"generatorContracts":{"fixture":{"ownership":"owned","ownerPath":root,"target":format!("{}:test", declaration["name"].as_str().unwrap())}}}));
            }
            if name != "missingScript" { fs::write(&script, data["script"].as_str().unwrap()).unwrap(); }
            if name != "missingGoModule" { fs::write(&module, &go).unwrap(); }
            let mut args = vec!["run", case["selection"].as_str().unwrap()];
            if name != "execution" { args.push("--dry-run"); }
            if name != "closure" { args.push("--exclude-dependencies"); }
            let mut request = Plan::parse_current(&args, None, &|| false).unwrap().unwrap();
            if name == "forwardedArgument" { request.request["args"] = json!(["--forwarded"]); }
            let result = (|| {
                if name == "cancel" { return plan(work, &request, &|| true); }
                let prepared = prepare(work, &request, &|| false)?;
                match name {
                    "neighborEdit" => {
                        let before = prepared.render(&|| false)?;
                        workspace.write(neighbour, &json!({"name":"neighbor","targets":{"test":{"executor":"unrelated"}}}));
                        assert_eq!(before, plan(work, &request, &|| false)?);
                    }
                    "scriptEdit" => fs::write(&script, "// source changed").unwrap(),
                    "goModuleEdit" => fs::write(&module, format!("{go}toolchain go1.25.0")).unwrap(),
                    "goModuleRemoved" => fs::remove_file(&module).unwrap(),
                    _ => {}
                }
                prepared.render(&|| false)
            })();
            if let Some(error) = case["error"].as_str() {
                let expected = match error { "cancelled" => HeadError::Cancelled, "changed" => HeadError::Changed, _ => HeadError::Unsupported };
                assert_eq!(result, Err(expected), "{name}");
            } else {
                let mode = case["mode"].as_str().unwrap();
                let actual: Value = serde_json::from_str(&result.unwrap_or_else(|error| panic!("{name}: {error:?}"))).unwrap();
                assert_eq!(actual, data["expected"][mode], "{name}");
            }
            assert!(!work.join(".cache").exists(), "{name}");
        }
    }

    #[test]
    #[ignore = "requires the physically declared Go launcher owner"]
    fn plans_the_live_go_launcher_without_executing_its_script() {
        let data: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/direct-script-overlay.json")).unwrap();
        let root = std::env::current_dir().unwrap().canonicalize().unwrap();
        for (task, mode) in [("@semio-tech/repo-launcher-go:test", "prototype"), ("@semio-tech/repo-launcher-go:test:release", "release")] {
            let request = Plan::parse(&["run", task, "--dry-run", "--exclude-dependencies"], None, &|| false).unwrap().unwrap();
            let output: Value = serde_json::from_str(&plan(&root, &request, &|| false).unwrap()).unwrap();
            assert_eq!(output, data["expected"][mode], "{task}");
        }
    }

    #[test]
    fn managed_script_closure_holds_source_without_running_it() {
        let data: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/managed-closure-owner.json")).unwrap();
        for row in data["cases"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let workspace = Sandbox::create();
            let work = &workspace.0;
            let mut app = data["app"].clone();
            let script = work.join("apps/app").join(targets::script_basename());
            if name == "additionalDemand" {
                app["targets"]["generate"]["dependsOn"] = json!(["verify", "lib:generate"]);
                app["targets"]["verify"] = json!({"executor":"repo:noop","cache":false,"inputs":[]});
            }
            workspace.write("📋️build-owners.json", &data["registry"]);
            workspace.write("apps/app/📋️project.json", &app);
            fs::write(&script, data["script"].as_str().unwrap()).unwrap();
            if name == "generatedLeaf" {
                workspace.write("libs/lib/📋️project.json", &data["generatedLeaf"]);
                workspace.write(native::taxonomy_path(), &data["taxonomy"]);
                fs::write(work.join("libs/lib").join(targets::script_basename()), data["script"].as_str().unwrap()).unwrap();
                fs::write(work.join("libs/lib/Cargo.toml"), data["cargo"].as_str().unwrap()).unwrap();
            } else {
                workspace.write("libs/lib/📋️project.json", &data["lib"]);
            }
            let mut args = vec!["run", if name == "selectedSource" {"app:unrelated:release"} else {"app:generate:release"}, "--dry-run"];
            if name == "directStillDeclines" { args.push("--exclude-dependencies"); }
            let request = Plan::parse_current(&args, None, &|| false).unwrap().unwrap();
            let output = (|| {
                if name == "cancel" { return plan(work, &request, &|| true); }
                let prepared = prepare(work, &request, &|| false)?;
                let held = prepared.sources["app"].iter().find(|source| source.manifest.ends_with(targets::script_basename())).unwrap();
                assert_eq!(held.digest, sha256_hex(data["script"].as_str().unwrap().as_bytes()));
                match name {
                    "scriptMutation" => fs::write(&script, "// source changed").unwrap(),
                    "scriptRemoval" => fs::remove_file(&script).unwrap(),
                    _ => {}
                }
                prepared.render(&|| false)
            })();
            match row["error"].as_str() {
                Some("changed") => assert_eq!(output, Err(HeadError::Changed), "{name}"),
                Some("cancelled") => assert_eq!(output, Err(HeadError::Cancelled), "{name}"),
                Some("unsupported") => assert_eq!(output, Err(HeadError::Unsupported), "{name}"),
                _ => {
                    let actual: Value = serde_json::from_str(&output.unwrap()).unwrap();
                    let expected = &data["expected"];
                    let tasks: Vec<_> = actual["tasks"]["tasks"].as_object().unwrap().keys().cloned().collect();
                    assert_eq!(json!(tasks), expected["tasks"]);
                    assert_eq!(actual["selected"], expected["selected"]);
                    let edge = &expected["edge"];
                    assert_eq!(actual["tasks"]["dependencies"][edge[0].as_str().unwrap()], json!([edge[1]]));
                }
            }
            assert!(!work.join(".cache").exists(), "{name}");
        }
    }

    #[test]
    #[ignore = "requires locally retained authored styling owners"]
    fn holds_the_live_script_and_refuses_unresolved_generator_facts() {
        let root = std::env::current_dir().unwrap().canonicalize().unwrap();
        let data: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/live-fresh-closure-boundary.json")).unwrap();
        let registry = RegistryAuthority::capture(&root, &|| false).unwrap();
        let (declared, workspace) = registry.declared_registry(&|| false).unwrap();
        let owners = data["owners"].as_array().unwrap();
        let selected = owners[0]["name"].as_str().unwrap();
        let generator = owners[1]["name"].as_str().unwrap();
        let demand = data["name"].as_str().unwrap();
        let member = declared.owner(selected).unwrap();
        let (manifest, text) = Source::observe(&workspace, &member.manifest, &|| false).unwrap();
        let script_path = format!("{}/{}", member.root, targets::script_basename());
        let (script, _) = Source::companion(&workspace, &script_path, bound("managedScriptBytes"), &|| false).unwrap().unwrap();
        assert_eq!(json!(manifest.digest), owners[0]["declared"]);
        assert_eq!(json!(script.digest), owners[0]["script"]);
        let document = serde_json::from_str(&text).unwrap();
        let planned = owner(selected, &member.root, &root, &text, &document, Some(demand), true, false).unwrap();
        assert_eq!(planned.project["targets"][demand]["execution"]["kind"], "noop");
        assert_eq!(planned.project["targets"][demand]["dependsOn"], json!([format!("{generator}:{demand}")]));
        let leaf = declared.owner(generator).unwrap();
        for (file, field) in [(targets::script_basename(), "script"), ("Cargo.toml", "cargo")] {
            let path = format!("{}/{}", leaf.root, file);
            let facts = workspace.entry_facts(&path, &|| false).unwrap().unwrap();
            let maximum = bound(if field == "script" {"managedScriptBytes"} else {"declarationBytes"});
            let (source, _) = Source::from_facts(&workspace, &path, facts, maximum, &|| false).unwrap();
            assert_eq!(json!(source.digest), owners[1][field]);
        }
        let (_, contracts) = generator_contracts(&workspace, &|| false).unwrap();
        assert!(native::generator_targets(&contracts, generator).contains(demand));
        let target = format!("{selected}:{demand}:release");
        let request = Plan::parse_current(&["run", &target, "--dry-run"], None, &|| false).unwrap().unwrap();
        assert_eq!(plan(&root, &request, &|| false), Err(HeadError::Unsupported));
    }

}
