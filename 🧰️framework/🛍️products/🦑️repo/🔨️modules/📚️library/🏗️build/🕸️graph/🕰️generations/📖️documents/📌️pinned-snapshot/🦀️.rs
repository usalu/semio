use semio_framework_filesystem_workspace::{EntryFacts,IndexedRead,Workspace};
use semio_framework_repo_graph_registry::RegistryAuthority;
use semio_framework_schema_validator::{JsonBufferBounds,JsonValue,OwnedJsonSchemaValidator,parse_bounded_buffer};
use semio_framework_repo_cache_custody::{read_settled_repository_graph, GraphReservationError, GraphStoreBackend};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Instant;

/// 📋️ The single authored contract for a pinned public Inputs request.
pub const INGRESS: &str = include_str!("../../../../📥️inputs/⌨️command/ingress.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(INGRESS).expect("pinned Inputs contract"));

/// 🧭️ A top-level exact snapshot request resolved from registered arguments and its actual pin.
pub struct Request<'a> {
    pub target: &'a str,
    pub path: PathBuf,
    pub digest: String,
}

impl<'a> Request<'a> {
    /// 📥️ Selects only the plain Semio task form and hands other invocation shapes to their existing owner.
    pub fn parse(args: &'a [String], env: &dyn Fn(&str) -> Option<String>, default_backend: &str) -> Option<Self> {
        let policy = &CONTRACT["definitions"]["Policy"]["const"];
        let (path, digest) = coordinates(env)?;
        let mut backend = env("SEMIO_BUILD_TOOL").unwrap_or_else(|| default_backend.into());
        let mut graph_policy = env("SEMIO_BUILD_GRAPH_POLICY");
        let mut workers = env("SEMIO_BUILD_WORKERS");
        let mut flags = BTreeSet::new();
        let mut positionals = Vec::new();
        let mut args = args.iter().map(String::as_str);
        while let Some(arg) = args.next() {
            if !arg.starts_with('-') { positionals.push(arg); continue; }
            let (flag, value) = arg.split_once('=').map_or((arg, None), |(name, value)| (name, Some(value)));
            if !flags.insert(flag) { return None; }
            let value = value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?;
            match flag {
                "--tool" => backend = value.into(),
                "--graph-policy" => graph_policy = Some(value.into()),
                "--workers" => workers = Some(value.into()),
                "--language" => {},
                _ => return None,
            }
        }
        if backend != policy["backend"].as_str()?
            || graph_policy.as_deref().is_some_and(|value| value != "current")
            || workers.as_deref().is_some_and(|value| !matches!(value, "" | "on" | "off"))
        { return None; }
        let [operation, target] = positionals.as_slice() else { return None; };
        let parts: Vec<_> = target.split(':').take(4).collect();
        if *operation != policy["operation"].as_str()? || !(2..=3).contains(&parts.len()) || parts.contains(&"")
            || target.chars().count() > CONTRACT["properties"]["target"]["maxLength"].as_u64()? as usize
            || target.chars().any(|value| value.is_whitespace() || value.is_control())
        { return None; }
        Some(Self { target, path, digest })
    }
}

/// 📌️ Resolves the shared pin and declines nested or unproven Original namespaces.
pub fn coordinates(env: &dyn Fn(&str) -> Option<String>) -> Option<(PathBuf, String)> {
    let policy = &CONTRACT["definitions"]["Policy"]["const"];
    if env(policy["reuse"].as_str()?).as_deref() != Some("true")
        || policy["decliningEnvironment"].as_array()?.iter().any(|key| key.as_str().is_some_and(|key| env(key).is_some()))
        || env("SEMIO_BUILD_MODE").is_some_and(|mode| !matches!(mode.as_str(), "prototype" | "release"))
    { return None; }
    let path = PathBuf::from(env(policy["path"].as_str()?)?);
    let digest = env(policy["digest"].as_str()?)?;
    if !path.is_absolute() || digest.len() != 64 || !digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) { return None; }
    Some((path, digest))
}

const PROJECT_MODE_SCHEMA: &str = include_str!("../../../../🧬️schema/📋️project/🔣️.json");
fn mode_definitions(schema:&JsonValue) -> Option<(&JsonValue,&JsonValue)> {
    let definitions = schema.get("$defs")?;
    Some((definitions.get("BuildModeDeclaration")?,definitions.get("BuildMode")?))
}

static TARGET_MODE: LazyLock<(JsonValue,JsonValue,OwnedJsonSchemaValidator)> = LazyLock::new(|| {
    let schema = parse_bounded_buffer(PROJECT_MODE_SCHEMA,JsonBufferBounds::for_bytes(PROJECT_MODE_SCHEMA.len()),&||false)
        .expect("project mode schema");
    let (declaration,modes) = mode_definitions(&schema).expect("mode law");
    let mut definition = declaration.clone();
    definition.as_object_mut().unwrap().insert("$defs",schema["$defs"].clone());
    let validator = OwnedJsonSchemaValidator::compile_value(&definition).expect("target mode declaration");
    (declaration.clone(),modes.clone(),validator)
});

/// 🎚️ Records a single target's declared mode while retaining physical owner-and-manifest identity.
pub struct RunMode {
    registry: RegistryAuthority,
    manifest: Option<(String,EntryFacts)>,
    maximum: u64,
    pub fixed: Option<&'static str>,
    pub default: Option<&'static str>,
}

impl RunMode {
    /// 🔎️ Observes exactly the manifest used by the retained single-target selection.
    pub fn observe(root:&Path, project:&str, target:&str, maximum:u64, cancelled:&dyn Fn()->bool) -> Option<Self> {
        let (registry,manifest) = RegistryAuthority::capture_for_owner(root,Some(project),cancelled).ok()?;
        let mut observed = Self { registry,manifest:None,maximum,fixed:None,default:None };
        if let Some(path) = manifest.filter(|path| path.rsplit('/').next() == Some("📋️project.json")) {
            let workspace = Workspace::new(root).ok()?;
            let facts = workspace.entry_facts(&path,cancelled).ok()??;
            if facts.directory || facts.link_count() != 1 || facts.byte_length() > maximum { return None; }
            let mut source = Vec::new();
            if workspace.observe_entry_bytes(&path,maximum,&facts,cancelled,&mut |part|source.extend_from_slice(part)).ok()? != IndexedRead::Observed {
                return None;
            }
            if !project_mode_contract(&workspace,maximum,cancelled) { return None; }
            let value = parse_bounded_buffer(std::str::from_utf8(&source).ok()?,JsonBufferBounds::for_bytes(source.len()),cancelled).ok()?;
            if value["name"].as_str() != Some(project) { return None; }
            if let Some(target) = value["targets"].get(target) {
                (observed.fixed,observed.default) = target_mode(target,cancelled)?;
            }
            observed.manifest = Some((path,facts));
        }
        observed.recheck(root,cancelled).then_some(observed)
    }

    /// 🔁️ Confirms the same bound registry and selected manifest before delivery.
    pub fn recheck(&self, root:&Path, cancelled:&dyn Fn()->bool) -> bool {
        !cancelled() && self.registry.recheck(cancelled).is_ok() && self.manifest.as_ref().is_none_or(|(path,facts)| {
            Workspace::new(root).is_ok_and(|workspace|workspace.entry_facts(path,cancelled).ok().flatten().as_ref() == Some(facts)
                && project_mode_contract(&workspace,self.maximum,cancelled))
        })
    }
}

fn project_mode_contract(workspace:&Workspace, maximum:u64, cancelled:&dyn Fn()->bool) -> bool {
    let path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json";
    let mut bytes = Vec::new();
    if workspace.observe_indexed_bytes(path,maximum,None,cancelled,&mut |part|bytes.extend_from_slice(part)).ok() != Some(IndexedRead::Observed) {
        return false;
    }
    std::str::from_utf8(&bytes).ok()
        .and_then(|source|parse_bounded_buffer(source,JsonBufferBounds::for_bytes(bytes.len()),cancelled).ok())
        .is_some_and(|schema| mode_definitions(&schema) == Some((&TARGET_MODE.0,&TARGET_MODE.1)))
}

fn target_mode(target:&JsonValue, cancelled:&dyn Fn()->bool) -> Option<(Option<&'static str>,Option<&'static str>)> {
    let mode = |value:Option<&JsonValue>| match value {
        None => Some(None),
        Some(value) => match value.as_str()? { "prototype"=>Some(Some("prototype")), "release"=>Some(Some("release")), _=>None },
    };
    target.as_object()?;
    let declaration = &target["metadata"]["semio"];
    if let Some(law) = declaration.get("buildMode") {
        TARGET_MODE.2.validate_value_observing(law,&Default::default(),cancelled).ok()?;
    }
    Some((mode(declaration["buildMode"].get("fixed"))?,mode(target.get("defaultConfiguration"))?))
}

#[cfg(test)]
#[test]
fn finite_ingress_preserves_the_original_tool_and_pin() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../📥️inputs/⌨️command/ingress-cases.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let argv: Vec<_> = row["argv"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let env = |name: &str| {
            let value = row["env"].get(name).unwrap_or(&fixture["base"][name]).as_str()?;
            if cfg!(windows) && value.starts_with("/private") { return Some(format!("X:{value}")); }
            Some(value.to_owned())
        };
        assert_eq!(Request::parse(&argv, &env, "nx").map(|request| request.target), row["target"].as_str(), "{row}");
    }
}

#[cfg(test)]
#[test]
fn terminal_interruption_and_missing_store_never_project() {
    let path = Path::new("not-a-physical-store");
    let observe = |_: &dyn Fn(&str,u64)->Result<Vec<u8>,i32>, _: &dyn Fn()->bool| -> Result<(),i32> {
        panic!("Property projection cannot run without custody")
    };
    for (cancelled, status) in [(true, 130), (false, 75)] {
        assert_eq!(read(path, GraphStoreBackend::Directory, path, &"0".repeat(64), 100,
            Instant::now()+std::time::Duration::from_secs(2), &||cancelled, &|_|{}, observe), Err(status));
    }
}

/// 📌️ Opens an existing exact pinned snapshot under the settled Store namespace and its content reader grant.
pub fn read<R>(
    budget: &Path,
    backend: GraphStoreBackend,
    path: &Path,
    digest: &str,
    maximum: u64,
    deadline: Instant,
    cancelled: &dyn Fn() -> bool,
    progress: &dyn Fn(&str),
    observe: impl FnOnce(&dyn Fn(&str, u64) -> Result<Vec<u8>, i32>, &dyn Fn() -> bool) -> Result<R, i32>,
) -> Result<R, i32> {
    let stopped = || cancelled() || Instant::now() >= deadline;
    let status = |failure| {
        progress(match failure {
            GraphReservationError::Unavailable(_) => "pinned-store-unavailable",
            GraphReservationError::ImageMissing(_) => "pinned-store-image-missing",
            GraphReservationError::LeaseBusy => "pinned-store-lease-busy",
            GraphReservationError::Changed => "pinned-store-changed",
            GraphReservationError::Invalid => "pinned-store-invalid",
            GraphReservationError::Unsupported => "pinned-store-unsupported",
            GraphReservationError::Cancelled => "pinned-store-interrupted",
        });
        if failure == GraphReservationError::Cancelled && cancelled() { 130 } else { 75 }
    };
    read_settled_repository_graph(budget, backend, deadline, &stopped, progress, |store| {
        store.with_snapshot(path, digest, maximum, &stopped, progress, |files| {
            progress("pinned-content-lease-held");
            observe(&|name, limit| files(name, limit).map_err(status), &stopped)
        })
    }).map_err(status)?.map_err(|exit| if exit == 130 && !cancelled() { 75 } else { exit })
}

#[test]
fn target_mode_applies_the_original_closed_declaration() {
    let inspect = |source:&str| {
        let target=parse_bounded_buffer(source,JsonBufferBounds::for_bytes(source.len()),&||false).unwrap();
        target_mode(&target,&||false)
    };
    assert_eq!(inspect(r#"{"defaultConfiguration":"release","metadata":{"semio":{"buildMode":{"fixed":"prototype","modes":["prototype","release"]}}}}"#), Some((Some("prototype"),Some("release"))));
    assert_eq!(inspect(r#"{"defaultConfiguration":"invalid"}"#), None);
    assert_eq!(inspect(r#"{"metadata":{"semio":{"buildMode":{"extra":"release"}}}}"#), None);
    assert_eq!(inspect(r#"{"execution":{"kind":"noop"}}"#), Some((None,None)));
}
