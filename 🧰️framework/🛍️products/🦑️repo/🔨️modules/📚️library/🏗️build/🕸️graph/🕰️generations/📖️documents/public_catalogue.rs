//! 🗂️ Reads the direct public catalogue through the existing local generation authority.

use semio_framework_repo_graph_pinned_snapshot as pinned_snapshot;
use semio_framework_repo_suites_aggregate::{self as canonical_aggregate, AggregateAuthority};
use super::{catalogue, current_catalogue, CatalogueHead, GraphGenerationFiles, HeadError, WorkspaceImplementation, POLICY, SCHEMA};
use semio_framework_repo_cache_custody::{read_graph_generations, GraphReservationError, GraphServed};
pub use semio_framework_repo_graph_registry::{RegistryAuthority, RegistryError};
use std::path::Path;
use std::time::Instant;

const CAPTURE_ATTEMPTS: usize = 3;

pub use semio_framework_repo_cache_custody::GraphStoreBackend;

/// 🔖️ The whole-project and whole-target views owned by the sealed catalogue.
#[derive(Clone, Copy)]
pub enum Subject { Projects, Targets }

/// 🧭️ A supported public catalogue query with its complete invocation selection.
pub struct Query<'a> { pub subject: Subject, pub json: bool, pub file: Option<&'a str> }

/// 🏷️ Identifies a complete catalogue or one literal owner in the existing pin.
pub enum PinnedQuery<'a> { Catalogue(Query<'a>), Project { name:&'a str, file:Option<&'a str> }, Graph(Option<&'a str>) }

/// 🧬️ The authored selector law for the exact workspace owner check.
pub const ADMISSION: &str = include_str!("../../../🧬️schema/🚪️admission.json");
static ADMISSION_SCHEMA: std::sync::LazyLock<serde_json::Value> =
    std::sync::LazyLock::new(|| serde_json::from_str(ADMISSION).expect("owner selection contract"));

/// 🧬️ The exact native current route and worker contract.
pub const CONTRACT: &str = include_str!("📡️worker/🔣️.json");

impl<'a> Query<'a> {
    /// 📥️ Selects supported current catalogue syntax from the shared finite ingress policy.
    pub fn parse(args:&'a [String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str) -> Option<Self> {
        let Arguments { words, json, file, .. } = current_arguments(args, environment, default_backend,cfg!(unix),None)?;
        catalogue_query(words,json,file)
    }

    /// 📏️ Bounds a Graph query's allocated output with the same authored worker policy.
    pub fn maximum_output_bytes() -> u64 {
        super::worker::wire()["definitions"]["Policy"]["const"]["maximumOutputBytes"].as_u64().unwrap()
    }

    /// ⏱️ The existing maximum admitted catalogue duration.
    pub fn duration() -> std::time::Duration {
        let maximum = super::worker::wire()["definitions"]["Policy"]["const"]["maximumMilliseconds"].as_u64().unwrap();
        std::time::Duration::from_millis(maximum)
    }
}

impl<'a> PinnedQuery<'a> {
    /// 📌️ Resolves a read-only query held by an existing, exactly scoped Semio pin.
    pub fn parse(args:&'a [String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str) -> Option<(std::path::PathBuf,String,Self)> {
        let (path,digest)=pinned_snapshot::coordinates(environment)?;
        let original=|name:&str| match name {
            "SEMIO_BUILD_REUSE_GRAPH" | "SEMIO_BUILD_GRAPH_PATH" | "SEMIO_BUILD_GRAPH_DIGEST" => None,
            _ => environment(name),
        };
        let rules=&super::worker::wire()["definitions"]["PinnedCatalogue"]["const"];
        let Arguments { words, json, file, .. }=current_arguments(args,&original,default_backend,cfg!(unix),Some(rules["backend"].as_str()?))?;
        let ingress=&super::worker::wire()["definitions"]["Ingress"]["const"];
        let report=|subject:&str| file.is_none() ||
            rules["reportSubjects"].as_array().is_some_and(|subjects|subjects.iter().any(|entry|entry==subject));
        #[cfg(unix)]
        if file.is_some_and(|name| !semio_framework_repo_cache_custody::report_name(name)) { return None; }
        let query=if let [operation,subject,name]=words.as_slice() {
            if *operation!=ingress["operation"].as_str()? || *subject!=ingress["projectSubject"].as_str()?
                || !report(subject) || !literal_project(name,&rules["projectAliasPrefixes"])? { return None; }
            Self::Project {name,file}
        } else if let [operation]=words.as_slice() {
            if *operation!=ingress["graphOperation"].as_str()? || !report(operation) { return None; }
            Self::Graph(file)
        } else {
            if !report(words.get(1)?) { return None; }
            Self::Catalogue(catalogue_query(words,json,file)?)
        };
        Some((path,digest,query))
    }

    /// 📄️ Returns the Diagnostics destination selected by this pinned query.
    pub fn file(&self) -> Option<&'a str> {
        match self { Self::Catalogue(query)=>query.file, Self::Project {file,..}|Self::Graph(file)=>*file }
    }

    /// 🔑️ Binds the exact query to the selection published by the retained Graph owner.
    pub fn selection(&self) -> serde_json::Value {
        let rules=&super::worker::wire()["definitions"]["PinnedCatalogue"]["const"];
        match self {
            Self::Catalogue(_) | Self::Graph(_) => rules["admission"].clone(),
            Self::Project {name,..} => {
                let mut selection=rules["projectAdmission"].clone();
                selection["projects"]=serde_json::json!([name]);
                selection
            }
        }
    }
}

fn literal_project(name:&str, aliases:&serde_json::Value) -> Option<bool> {
    let rules=&ADMISSION_SCHEMA["$defs"]["execOwnerSelection"]["const"];
    Some(!name.is_empty() && name.encode_utf16().count()<=rules["maximumSelectorCharacters"].as_u64()? as usize
        && !aliases.as_array()?.iter().chain(rules["rosterPrefixes"].as_array()?)
            .filter_map(serde_json::Value::as_str).any(|prefix|name.starts_with(prefix))
        && !rules["rosterMetacharacters"].as_array()?.iter().filter_map(serde_json::Value::as_str).any(|part|name.contains(part)))
}

/// 🪪️ Observes the physical registry and confirms its exact declared project name.
pub fn project_owner(root:&Path, name:&str, cancelled:&dyn Fn()->bool) -> Option<RegistryAuthority> {
    let (registry,manifest)=RegistryAuthority::capture_for_owner(root,Some(name),cancelled).ok()?;
    manifest.map(|_|registry)
}

fn catalogue_query<'a>(words:Vec<&'a str>,json:bool,file:Option<&'a str>) -> Option<Query<'a>> {
    let rules = &super::worker::wire()["definitions"]["Ingress"]["const"];
    let [operation, subject] = words.as_slice() else { return None; };
    if *operation != rules["operation"].as_str()? || !rules["subjects"].as_array()?.iter().any(|entry| entry == subject) { return None; }
    let subject = match *subject { "projects" => Subject::Projects, "targets" => Subject::Targets, _ => return None };
    Some(Query { subject, json:json || file.is_some(), file })
}

/// 🎟️ Selects the public graph read's optional inherited booking for later physical validation.
pub enum CapacityContext {
    Direct,
    Borrowed { grant: String, plan: String },
}

impl CapacityContext {
    pub fn from_environment(environment:&dyn Fn(&str)->Option<String>) -> Option<Self> {
        let rules=&super::worker::wire()["definitions"]["Ingress"]["const"];
        if rules["decliningEnvironment"].as_array()?.iter().any(|name| name.as_str().is_some_and(|name| environment(name).is_some()))
            || environment("SEMIO_BUILD_REUSE_GRAPH").as_deref()==Some("true") { return None; }
        let keys=rules["inheritedCapacity"].as_array()?;
        match (environment(keys.first()?.as_str()?), environment(keys.get(1)?.as_str()?)) {
            (None,None)=>Some(Self::Direct),
            (Some(grant),Some(plan)) if !grant.is_empty() && !plan.is_empty()=>Some(Self::Borrowed{grant,plan}),
            _=>None,
        }
    }
}

/// 🧭️ The words, output selection and graph policy of one supported graph query.
pub(super) struct Arguments<'a> { pub words:Vec<&'a str>, pub json:bool, pub file:Option<&'a str>, pub explicit:bool, pub fresh:bool, pub backend:String }

pub(super) fn current_arguments<'a>(args:&'a [String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str, file_option:bool, required_backend:Option<&str>) -> Option<Arguments<'a>> {
    let parsed=parsed_arguments(args,environment,default_backend,file_option,required_backend)?;
    (!parsed.fresh).then_some(parsed)
}

fn parsed_arguments<'a>(args:&'a [String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str, file_option:bool, required_backend:Option<&str>) -> Option<Arguments<'a>> {
    use std::collections::BTreeSet;
    let rules = &super::worker::wire()["definitions"]["Ingress"]["const"];
    let fresh_policy = rules["freshPolicy"].as_str()?;
    let policy = |value:&str| (value==fresh_policy || rules["options"]["--graph-policy"].as_array()?.iter().any(|entry| entry == value)).then_some(());
    let allows = |choices:&serde_json::Value, value:&str| choices.as_array().is_some_and(|rows| rows.iter().any(|entry| entry == value));
    CapacityContext::from_environment(environment)?;
    let mut backend = environment("SEMIO_BUILD_TOOL").unwrap_or_else(|| default_backend.into());
    let mut graph_policy = environment("SEMIO_BUILD_GRAPH_POLICY");
    if environment("SEMIO_BUILD_WORKERS").is_some_and(|value| !value.is_empty() && !allows(&rules["options"]["--workers"], &value))
        || environment("SEMIO_BUILD_MODE").is_some_and(|value| !matches!(value.as_str(), "prototype" | "release")) { return None; }
    let mut options = BTreeSet::new();
    let mut words = Vec::new();
    let mut file = None;
    let mut args = args.iter().map(String::as_str);
    while let Some(argument) = args.next() {
        if !argument.starts_with('-') { words.push(argument); continue; }
        let (flag, value) = argument.split_once('=').map_or((argument,None),|(flag,value)|(flag,Some(value)));
        if !options.insert(flag) { return None; }
        if flag == "--json" && value.is_none() { continue; }
        let value = value.or_else(||args.next())?;
        match flag {
            "--tool" => backend = value.into(),
            "--graph-policy" => graph_policy = Some(value.into()),
            report if file_option && Some(report)==rules["reportOption"].as_str() && !value.is_empty() && !value.starts_with('-') => file=Some(value),
            _ if allows(&rules["options"][flag], value) => (),
            _ => return None,
        }
    }
    if required_backend.is_some_and(|required| required != backend.as_str()) || !allows(&rules["backends"], &backend) || policy(graph_policy.as_deref().unwrap_or("current")).is_none() { return None; }
    Some(Arguments { words, json:options.contains("--json"), file, explicit:graph_policy.is_some(), fresh:graph_policy.as_deref()==Some(fresh_policy), backend })
}

/// 🌱️ Whether a supported show, graph or inputs query asks for a fresh seal before it reads the sealed generation.
pub fn seals_first(args:&[String], environment:&dyn Fn(&str)->Option<String>, default_backend:&str) -> bool {
    let Some(parsed)=parsed_arguments(args,environment,default_backend,cfg!(unix),None) else { return false; };
    if !parsed.fresh { return false; }
    let rules = &super::worker::wire()["definitions"]["Ingress"]["const"];
    let word=|name:&str| rules[name].as_str();
    match parsed.words.as_slice() {
        [operation] => word("graphOperation")==Some(*operation),
        [operation,subject] if word("operation")==Some(*operation) => rules["subjects"].as_array().is_some_and(|rows| rows.iter().any(|row| row==subject)),
        [operation,_] => word("inputsOperation")==Some(*operation),
        [operation,subject,name] => word("operation")==Some(*operation) && word("projectSubject")==Some(*subject) && !name.is_empty(),
        _ => false,
    }
}

/// 🔁️ The same arguments with the graph policy replaced by the one a finished seal makes readable.
pub fn current_policy_arguments(args:&[String]) -> Vec<String> {
    let mut rewritten=Vec::with_capacity(args.len()+1);
    let mut tail=false;
    let mut words=args.iter();
    while let Some(word)=words.next() {
        if tail || word=="--" { tail=true; rewritten.push(word.clone()); }
        else if word=="--graph-policy" { words.next(); }
        else if !word.starts_with("--graph-policy=") { rewritten.push(word.clone()); }
    }
    let position=rewritten.iter().position(|word|word=="--").unwrap_or(rewritten.len());
    rewritten.insert(position,"--graph-policy=current".into());
    rewritten
}

/// 💽️ Selects the supported physical read adapter under the exact live storage declaration.
pub fn storage_backend(workspace:&Path, env:&dyn Fn(&str)->Option<String>, cancelled:&dyn Fn()->bool) -> Option<GraphStoreBackend> {
    checked_storage_backend(workspace, env, cancelled).ok()
}

/// 🧭️ The first failed authority check before the current graph read can begin.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CurrentAdmissionRefusal {
    CapacityAuthorityLost,
    ReaderContractUnverified,
    LanguageUnavailable,
    StorageContractUnavailable,
    StorageContractChanged,
    StorageBackendUnavailable,
    Cancelled,
}

impl CurrentAdmissionRefusal {
    /// 🏷️ The authored diagnostic code shared by command output and profiling.
    pub fn code(self) -> &'static str {
        match self {
            Self::CapacityAuthorityLost => "capacity-authority-lost",
            Self::ReaderContractUnverified => "reader-contract-unverified",
            Self::LanguageUnavailable => "language-unavailable",
            Self::StorageContractUnavailable => "storage-contract-unavailable",
            Self::StorageContractChanged => "storage-contract-changed",
            Self::StorageBackendUnavailable => "storage-backend-unavailable",
            Self::Cancelled => "cancelled",
        }
    }
}

/// 🗣️ Renders the authored admission diagnostic without exposing the failed input.
pub fn admission_diagnostic(language: &str, refusal: CurrentAdmissionRefusal) -> Option<String> {
    let code = refusal.code();
    let message = super::worker::wire()["definitions"]["CurrentAdmissionDiagnostics"]["const"][language][code].as_str()?;
    Some(format!("graph [{code}] {message}"))
}

/// 💰️ The authored budget of the cache partitions: the graph partition names the directory whose backing owns the physical reader.
const BUDGET_POLICY: &str = include_str!("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json");

/// 🧾️ Proves the exact storage declaration and resolves the physical reader from the backing of the graph partition, or from the host selection while the partition is unborn.
pub fn checked_storage_backend(workspace:&Path, env:&dyn Fn(&str)->Option<String>, cancelled:&dyn Fn()->bool) -> Result<GraphStoreBackend, CurrentAdmissionRefusal> {
    use CurrentAdmissionRefusal::{Cancelled, StorageBackendUnavailable, StorageContractChanged, StorageContractUnavailable};
    use semio_framework_filesystem_workspace::{ErrorKind, Workspace};
    use semio_framework_native_storage_backend_selection::{observe_anchors, platform_for_target, select_anchored_environment, SCHEMA_SOURCE};
    if cancelled() { return Err(Cancelled); }
    let ingress = &super::worker::wire()["definitions"]["Ingress"]["const"];
    let path = ingress["storageSchema"].as_str().ok_or(StorageContractUnavailable)?;
    let mut expected = Some(SCHEMA_SOURCE.as_bytes());
    let root = Workspace::new(workspace).map_err(|_| if cancelled() { Cancelled } else { StorageContractUnavailable })?;
    let observation = root.observe_bytes(path, SCHEMA_SOURCE.len() as u64, cancelled, &mut |chunk| {
        expected = expected.and_then(|remaining| remaining.strip_prefix(chunk));
    });
    if cancelled() { return Err(Cancelled); }
    observation.map_err(|error| match error.kind {
        ErrorKind::Cancelled => Cancelled,
        ErrorKind::TooLarge => StorageContractChanged,
        _ => StorageContractUnavailable,
    })?;
    if expected != Some(&[]) { return Err(StorageContractChanged); }
    let platform = platform_for_target(std::env::consts::OS).ok_or(StorageBackendUnavailable)?;
    let policy: serde_json::Value = serde_json::from_str(BUDGET_POLICY).map_err(|_| StorageContractChanged)?;
    let directory = policy["partitions"]["graph"]["directory"].as_str().ok_or(StorageContractUnavailable)?;
    let partition = semio_framework_process_machine_state::path(workspace, directory.split('/'), env);
    let anchors = observe_anchors(&partition, platform).ok_or(StorageBackendUnavailable)?;
    if cancelled() { return Err(Cancelled); }
    let selected = select_anchored_environment(platform, &|name| env(name).map(std::ffi::OsString::from), &anchors).ok_or(StorageBackendUnavailable)?;
    match selected.id.as_str() { "directory-partition" => Ok(GraphStoreBackend::Directory), "mounted-image" => Ok(GraphStoreBackend::Mounted), _ => Err(StorageBackendUnavailable) }
}

/// 🧾️ The complete stdout payload and the notices from its exact retained generation.
pub struct Catalogue {
    pub document: String,
    pub generation: u64,
    pub owners: usize,
    pub modified_ms: Option<u64>,
    pub stale: bool,
    pub unavailable: serde_json::Value,
}

/// 📤️ Publishes a projected view while its exact current generation and Source remain held.
pub type ReportConsumer<'a> = Box<dyn FnOnce(Catalogue, &dyn Fn() -> bool) -> Result<Catalogue, HeadError> + 'a>;

/// 📖️ Projects the current local catalogue after source, boot, partition and generation admission.
pub fn read(workspace:&Path, budget_root:&Path, backend:GraphStoreBackend, subject:Subject, json:bool,
    deadline:Instant, cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str), report:Option<ReportConsumer<'_>>) -> Result<Catalogue,HeadError> {
    let (mut answer, moved) = admitted(workspace, budget_root, backend, deadline, cancelled, progress, |files, registry, implementation, stopped, source_holds| {
        let mut head = current_catalogue(files, registry.identity(), implementation, stopped)?;
        head.stale = sealed_before(head.stale, head.document.get("assembly").and_then(|receipt| receipt["registrySource"].as_str()), registry.source_digest());
        let subject = match subject { Subject::Projects => "projects", Subject::Targets => "targets" };
        let presentation = if json { "json" } else { "text" };
        let mut value = catalogue::project(&head.document, subject, Some(presentation), stopped)
            .map_err(|_| if stopped() { HeadError::Cancelled } else { crate::unsupported("catalogue-projection") })?;
        let limit = Query::maximum_output_bytes() as usize;
        let Some(serde_json::Value::String(document)) = value.get_mut("document").map(serde_json::Value::take) else { return Err(HeadError::Corrupt); };
        if document.len().saturating_add(1) > limit { return Err(crate::unsupported("output-bounds")); }
        let answer=from_head(files, &head, document, value["unavailable"].take())?;
        finish_read(files,&head,implementation,stopped,source_holds,answer,report)
    })?;
    answer.stale |= moved;
    Ok(answer)
}

/// 🕰️ Whether a sealed generation predates the live sources: its implementation differs, or the registry text it was assembled from is not the registry text on disk.
pub(super) fn sealed_before(implementation_differs: bool, sealed_registry_source: Option<&str>, live_registry_source: &str) -> bool {
    implementation_differs || sealed_registry_source.is_some_and(|sealed| sealed != live_registry_source)
}

pub(super) fn finish_read(files:&GraphGenerationFiles<'_>, head:&CatalogueHead, implementation:&str, cancelled:&dyn Fn()->bool,
    source_holds:&dyn Fn()->bool, answer:Catalogue, report:Option<ReportConsumer<'_>>) -> Result<Catalogue,HeadError> {
    let Some(report)=report else { return Ok(answer); };
    let identity=head.document["identity"].as_str().ok_or(HeadError::Corrupt)?;
    let held=|| source_holds() && super::read_head(identity,implementation,cancelled,&mut super::reserved_visit(files))
        .is_ok_and(|latest| latest.digest==head.digest);
    report(answer,&held)
}

pub(super) fn from_head(files: &GraphGenerationFiles<'_>, head: &CatalogueHead, document: String, unavailable: serde_json::Value) -> Result<Catalogue,HeadError> {
    let modified_ms = files.modified_ms(&format!("{}/{}.json", POLICY.manifests, head.digest));
    Ok(Catalogue { document, generation: head.document["generation"].as_u64().ok_or(HeadError::Corrupt)?,
        owners: head.document["owners"].as_object().ok_or(HeadError::Corrupt)?.len(), modified_ms, stale: head.stale, unavailable })
}

/// 🔏️ Runs a body over the sealed generation and reports whether the live sources moved while it was served; a moved or unobservable source marks the answer stale and never refuses it.
pub(super) fn admitted<R>(workspace:&Path, budget_root:&Path, backend:GraphStoreBackend, deadline:Instant,
    cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str),
    body: impl FnOnce(&GraphGenerationFiles<'_>, &RegistryAuthority, &str, &dyn Fn()->bool, &dyn Fn()->bool) -> Result<R,HeadError>) -> Result<(R,bool),HeadError> {
    let stopped = || cancelled() || Instant::now() >= deadline;
    let failure = || if stopped() { HeadError::Cancelled } else { crate::unsupported("gate-failed") };
    let enabled = std::env::var("SEMIO_REPO_PROFILE").is_ok_and(|value| !matches!(value.to_ascii_lowercase().as_str(), "" | "0" | "off" | "false"));
    let measure = |name:&str, begin:bool| if enabled { progress(&format!("profile:{}:{name}", if begin { "begin" } else { "end" })); };
    macro_rules! measured { ($name:literal, $body:expr) => {{ measure($name,true); let value = $body; measure($name,false); value }}; }
    let source = measured!("aggregate-capture", (0..CAPTURE_ATTEMPTS).find_map(|_| if stopped() { None } else { AggregateAuthority::capture(workspace, &stopped) })).ok_or_else(failure)?;
    let registry_memo = super::implementation::observation_directory("registry-observations");
    let registry = measured!("registry-capture", (0..CAPTURE_ATTEMPTS).map(|_| match &registry_memo { Some(directory) => RegistryAuthority::capture_remembered(workspace, directory, &stopped), None => RegistryAuthority::capture(workspace, &stopped) })
        .find(|attempt| !matches!(attempt, Err(RegistryError::Changed)) || stopped()).unwrap_or(Err(RegistryError::Changed))).map_err(|_| failure())?;
    let implementation = match measured!("implementation-capture", WorkspaceImplementation::capture(workspace, &stopped)) {
        Ok(implementation) => Some(implementation),
        Err(HeadError::Cancelled) => return Err(HeadError::Cancelled),
        Err(_) => None,
    };
    let source_holds=|| !stopped() && implementation.as_ref().is_some_and(|held| held.recheck(&stopped).is_ok())
        && registry.recheck(&stopped).is_ok() && source.recheck(&stopped);
    let (result, served) = measured!("store", read_graph_generations(budget_root, backend, deadline, &stopped, progress, |files, graph_holds| {
        let current = || source_holds() && graph_holds();
        let render = || measured!("generation-read", body(files, &registry, implementation.as_ref().map_or("", WorkspaceImplementation::digest), &stopped, &current));
        Ok(render())
    })).map_err(|error| match error {
        GraphReservationError::Cancelled => HeadError::Cancelled,
        GraphReservationError::Changed => HeadError::Changed,
        other => crate::unsupported(other.reason()),
    })?;
    let result = result?;
    let held = measured!("source-recheck", !stopped() && registry.recheck(&stopped).is_ok() && source.recheck(&stopped));
    if stopped() { return Err(HeadError::Cancelled); }
    Ok((result, !held || served == GraphServed::Retained))
}

fn age_text(millis:u64) -> String {
    let seconds = millis.saturating_add(500) / 1000;
    if seconds < 60 { return format!("{seconds} s"); }
    let mut parts = Vec::new();
    let (days,hours,minutes) = (seconds/86_400, seconds%86_400/3_600, seconds%3_600/60);
    if days > 0 { parts.push(format!("{days} d")); }
    if days > 0 || hours > 0 { parts.push(format!("{hours} h")); }
    parts.push(format!("{minutes} min"));
    parts.join(" ")
}

impl Catalogue {
    /// 📣️ Renders the authored current and withheld notices in the selected public language.
    pub fn notices(&self, language:&str, now_ms:u64) -> Option<Vec<String>> {
        let messages = SCHEMA["definitions"]["Messages"]["const"].get(language)?;
        let render = |key:&str,fields:&[(&str,&str)]| render_message(messages,key,fields);
        let generation = self.generation.to_string();
        let mut notices = vec![render(if self.stale { "stale" } else { "current" }, &[("generation", &generation)])?];
        if let Some(modified) = self.modified_ms {
            let age = age_text(now_ms.saturating_sub(modified));
            notices.push(render("sealedAge", &[("generation",&generation), ("owners",&self.owners.to_string()), ("age",&age)])?);
        }
        notices.extend(withheld_notices(&self.unavailable,language)?);
        Some(notices)
    }
}

/// 🪪️ The registry identity, the implementation digest and the registry source digest a native producer stamps into the generation it publishes, so every reader of the current catalogue admits it.
pub fn producer_identity(workspace:&Path, cancelled:&dyn Fn()->bool) -> Result<(String,String,String),HeadError> {
    let registry = RegistryAuthority::capture(workspace, cancelled).map_err(|_| if cancelled() { HeadError::Cancelled } else { crate::unsupported("registry-capture") })?;
    let implementation = WorkspaceImplementation::capture(workspace, cancelled)?;
    Ok((registry.identity().to_owned(), implementation.digest().to_owned(), registry.source_digest().to_owned()))
}

/// 🚫️ Renders the authored refusal of a current read on a machine that holds no sealed generation, as the build backend words it.
pub fn never_sealed(language:&str, project:Option<&str>) -> Option<String> {
    let messages = SCHEMA["definitions"]["Messages"]["const"].get(language)?;
    let text = match project {
        Some(name) => render_message(messages, "projectNeverSealed", &[("project", name)])?,
        None => render_message(messages, "neverSealed", &[("fleet", ""), ("progress", "")])?,
    };
    Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// 🧭️ Renders the authored notice that the native read declined and the retained TypeScript reader takes over.
pub fn native_declined(language:&str, reason:&str) -> Option<String> {
    let messages = SCHEMA["definitions"]["Messages"]["const"].get(language)?;
    render_message(messages, "nativeDeclined", &[("reason", reason)])
}

/// 🚫️ The bilingual notice of a native read that stops its query because no other reader answers it.
pub fn native_refused(language:&str, reason:&str) -> Option<String> {
    let messages = SCHEMA["definitions"]["Messages"]["const"].get(language)?;
    render_message(messages, "nativeRefused", &[("reason", reason)])
}

pub use super::{take_unsupported_reason,unsupported_reason_is};

/// 🧾️ Names the exact reason of an `Unsupported` decline in the requested language; an unlisted code is named as it is.
pub fn unsupported_reason(language:&str, code:&str) -> String {
    let (key, argument) = code.split_once(':').unwrap_or((code, ""));
    SCHEMA["definitions"]["Messages"]["const"].get(language).and_then(|messages|{
        let table = messages.get("unsupported")?;
        table.get(code).or_else(||table.get(key))?.as_str().map(|text|text.replace("{partition}", argument))
    })
        .unwrap_or_else(||if code.is_empty() { "Unsupported".to_owned() } else { code.to_owned() })
}

fn render_message(messages:&super::JsonValue,key:&str,fields:&[(&str,&str)]) -> Option<String> {
    let template = messages.get(key)?.as_str()?;
    let mut result = String::new();
    let mut remaining = template;
    while let Some((before, after)) = remaining.split_once('{') {
        result.push_str(before);
        let (name, tail) = after.split_once('}')?;
        result.push_str(fields.iter().find(|(key,_)| *key == name)?.1);
        remaining = tail;
    }
    result.push_str(remaining);
    Some(result)
}

/// 📣️ Formats only the withholding notices attached to the pinned graph, without current-generation notices.
pub fn withheld_notices(unavailable:&serde_json::Value,language:&str) -> Option<Vec<String>> {
    let messages = SCHEMA["definitions"]["Messages"]["const"].get(language)?;
    let mut notices = Vec::new();
    for row in unavailable.as_array()? {
        let project = row["project"].as_str().or_else(||row["root"].as_str())?;
        let source = row["source"].as_str()?;
        let sha = row["sha256"].as_str()?.get(..12)?;
        let reason = collapse_space(row["reason"].as_str().unwrap_or_default());
        let missing = row.get("missing").map(|list| list.as_array().and_then(|list| list.iter().map(serde_json::Value::as_str).collect::<Option<Vec<_>>>()).map(|items| items.join(", ")));
        let (key, target) = match missing { Some(Some(value)) => ("withheldDependency", value), Some(None) => return None, None => ("withheldSource", String::new()) };
        notices.push(render_message(messages,key, &[("project",project), ("source",source), ("sha",sha), ("target",&target), ("reason",&reason)])?);
    }
    Some(notices)
}

fn collapse_space(value:&str) -> String {
    let mut text = String::with_capacity(value.len());
    let mut space = false;
    for character in value.chars() {
        let next = canonical_aggregate::js_space(character);
        if !next { text.push(character); } else if !space { text.push(' '); }
        space = next;
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_ingress_and_retained_owner_selection() {
        let source: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/ingress.json")).unwrap();
        for row in source.as_array().unwrap() {
            let args = serde_json::from_value::<Vec<String>>(row["argv"].clone()).unwrap();
            let environment = |name:&str| row["environment"][name].as_str().map(str::to_owned);
            let actual = Query::parse(&args, &environment, row["default"].as_str().unwrap()).map(|value| match (value.subject, value.json) {
                (Subject::Targets, true) => "targets:json",
                (Subject::Targets, false) => "targets:text",
                (Subject::Projects, true) => "projects:json",
                (Subject::Projects, false) => "projects:text",
            });
            let expected = if row.get("file").is_some() && !cfg!(unix) { None } else { row["expected"].as_str() };
            assert_eq!(actual, expected, "{row}");
        }
    }

    #[test]
    fn pinned_ingress_requires_the_exact_semio_catalogue_or_project() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/pinned-catalogue.json")).unwrap();
        for row in corpus["cases"].as_array().unwrap() {
            let args = serde_json::from_value::<Vec<String>>(row["argv"].clone()).unwrap();
            let environment = |name:&str| row["env"].get(name).unwrap_or(&corpus["base"][name]).as_str().map(|value| {
                if cfg!(windows) && value.starts_with("/private") { format!("X:{value}") } else { value.to_owned() }
            });
            let actual=PinnedQuery::parse(&args,&environment,"nx").map(|(_,_,query)| match query {
                PinnedQuery::Project {name,file:None} => serde_json::json!(["project",name]),
                PinnedQuery::Project {name,file:Some(file)} => serde_json::json!(["project",name,file]),
                PinnedQuery::Graph(None) => serde_json::json!(["graph"]),
                PinnedQuery::Graph(Some(file)) => serde_json::json!(["graph",file]),
                PinnedQuery::Catalogue(query) => {
                    let subject=match query.subject { Subject::Projects=>"projects", Subject::Targets=>"targets" };
                    query.file.map_or_else(||serde_json::json!([subject,query.json]),|file|serde_json::json!([subject,file]))
                }
            });
            let expected=row.get("result").filter(|value|!value.is_null() && (cfg!(unix)||row["unix"]!=true)).cloned();
            assert_eq!(actual, expected,"{row}");
        }
    }

}

#[cfg(test)]
#[test]
fn current_graph_requires_a_complete_borrowed_capacity_claim() {
    let rules=&super::worker::wire()["definitions"]["Ingress"]["const"];
    let keys=rules["inheritedCapacity"].as_array().unwrap();
    let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/inherited-current.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let env=|name:&str| {
            if keys[0]==name { row["grant"].as_str().map(str::to_owned) }
            else if keys[1]==name { row["plan"].as_str().map(str::to_owned) }
            else if row["other"]==name { Some(String::from("1")) }
            else { None }
        };
        let observed=match CapacityContext::from_environment(&env) {
            Some(CapacityContext::Direct)=>"direct",
            Some(CapacityContext::Borrowed {..})=>"borrow",
            None=>"decline",
        };
        assert_eq!(row["expected"],observed,"{row}");
    }
}

#[cfg(test)]
#[test]
fn never_sealed_refusal_matches_the_typescript_oracle() {
    let oracle:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/never-sealed.json")).unwrap();
    for language in ["en","de"] {
        assert_eq!(never_sealed(language,None).as_deref(),oracle[language]["never"].as_str(),"{language}");
        assert_eq!(never_sealed(language,Some("@semio/x")).as_deref(),oracle[language]["project"].as_str(),"{language}");
    }
    assert_eq!(never_sealed("fr",None),None);
}

#[cfg(test)]
#[test]
fn a_declined_native_read_names_its_reason_in_both_languages_and_a_stale_seal_is_never_a_refusal() {
    assert!(native_declined("en","Corrupt").is_some_and(|text| text.contains("(Corrupt)") && text.contains("TypeScript")));
    assert!(native_declined("de","Corrupt").is_some_and(|text| text.contains("(Corrupt)") && text.contains("TypeScript-Leser")));
    assert_eq!(native_declined("fr","Corrupt"),None);
    let messages = &SCHEMA["definitions"]["Messages"]["const"];
    for language in ["en","de"] { assert!(messages[language]["stale"].as_str().is_some_and(|text| text.contains("--graph-policy fresh")), "{language}"); }
    assert!(!sealed_before(false, Some("a"), "a") && !sealed_before(false, None, "a"));
    assert!(sealed_before(true, Some("a"), "a") && sealed_before(false, Some("a"), "b"));
}

#[cfg(test)]
#[test]
fn the_physical_reader_follows_the_backing_of_the_graph_partition() {
    use semio_framework_native_storage_backend_selection::{environment, SCHEMA_SOURCE};
    let workspace = std::env::temp_dir().join(format!("semio-graph-reader-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&workspace);
    let contract = workspace.join(super::worker::wire()["definitions"]["Ingress"]["const"]["storageSchema"].as_str().unwrap());
    std::fs::create_dir_all(contract.parent().unwrap()).unwrap();
    std::fs::write(&contract, SCHEMA_SOURCE).unwrap();
    let partition = workspace.join(".cache").join("b").join("g");
    std::fs::create_dir_all(&partition).unwrap();
    std::fs::create_dir_all(workspace.join(".cache").join("b").join("d")).unwrap();
    std::fs::write(workspace.join(".cache").join("b").join("d").join("fixed.dir"), "x").unwrap();
    let nothing = |_: &str| -> Option<String> { None };
    let read = |env: &dyn Fn(&str) -> Option<String>| checked_storage_backend(&workspace, env, &|| false);
    let darwin = cfg!(target_os = "macos");
    assert_eq!(read(&nothing), Ok(if darwin { GraphStoreBackend::Mounted } else { GraphStoreBackend::Directory }), "an unborn graph partition follows the host selection, never its siblings");
    std::fs::write(partition.join("fixed.dir"), "x").unwrap();
    assert_eq!(read(&nothing), Ok(GraphStoreBackend::Directory), "a directory backing keeps its owner");
    let forced = |name: &str| (name == environment()[0]).then(|| "directory-partition".to_owned());
    assert_eq!(read(&forced), Ok(GraphStoreBackend::Directory));
    if darwin {
        let image = |name: &str| (name == environment()[0]).then(|| "mounted-image".to_owned());
        assert_eq!(read(&image), Err(CurrentAdmissionRefusal::StorageBackendUnavailable), "an explicit backend never overrides the owner of the backing");
        std::fs::remove_file(partition.join("fixed.dir")).unwrap();
        std::fs::write(partition.join("fixed.dmg"), "x").unwrap();
        assert_eq!(read(&nothing), Ok(GraphStoreBackend::Mounted), "an image backing is read through its mounted volume");
    }
    std::fs::remove_file(partition.join(if darwin { "fixed.dmg" } else { "fixed.dir" })).unwrap();
    std::fs::create_dir(partition.join("fixed.dir")).unwrap();
    assert_eq!(read(&nothing), Err(CurrentAdmissionRefusal::StorageBackendUnavailable), "a backing that is not a regular file is refused");
    let _ = std::fs::remove_dir_all(&workspace);
}
