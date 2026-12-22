//! 🏃️ Executes script and workspace commands whose runtime and dependency namespace are attached.

pub(super) use semio_framework_repo_launcher_workspaces as namespace;

use semio_framework_repo_runtime_adoption as adoption;
use semio_framework_repo_library_build_graph::native_graph_output;

use super::version::{registry, runtime_environment_supported, PreparationInterrupt};
pub(crate) use super::version::observe_cancellation;

#[cfg(windows)]
pub(super) use semio_framework_process_owned_child::windows_child;

use super::{entrypoint::script_index, run_record::Run, version};
#[path = "🅿️parking/🦀️.rs"]
mod parking;
use namespace::{Namespace, allowed_path, clean_path, relative_name};
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

fn text_list(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|item| item.as_str().map(str::to_owned)).collect()
}

fn script_arguments<'a>(runtime: &Value, args: &'a [String]) -> Option<(Vec<String>, &'a str, &'a [String])> {
    let index = script_index(args)?;
    let mut leading = args[..index].iter().map(String::as_str);
    let mut flags = Vec::new();
    while let Some(word) = leading.next() {
        let name = word.strip_prefix("--")?;
        let (name, value) = match name.split_once('=') {
            Some(parts) => parts,
            None if name == "cwd" => (name, leading.next()?),
            None => (name, ""),
        };
        if let Some(translation) = runtime["launch"]["options"].get(name) {
            flags.extend(text_list(translation)?.into_iter().map(|flag| flag.replace("{value}", value)));
        }
    }
    Some((flags, &args[index], &args[index + 1..]))
}

fn launch_arguments(before: &[String], flags: &[String], script: &OsStr, prefix: &[String], rest: &[String]) -> Vec<OsString> {
    before.iter().chain(flags).map(OsString::from).chain([script.to_owned()])
        .chain(prefix.iter().chain(rest).map(OsString::from)).collect()
}

fn build_version(root: &Path, cwd: &Path, registry: &Value, script: &str, tail: &[String]) -> bool {
    let build = &registry["implementation"]["entries"]["build"];
    let Some(relative) = build["script"].as_str() else { return false; };
    let Some(prefix) = build["prefix"].as_array() else { return false; };
    tail.len() >= 2 && prefix.len() == 1 && prefix[0] == tail[0]
        && matches!(tail[1].as_str(), "--version" | "-V")
        && clean_path(&cwd.join(script)) == root.join(relative)
}

pub(super) fn path_with_runtime(directory: &Path, launcher: &Path, current: Option<&OsStr>) -> OsString {
    let separator = if cfg!(windows) { ";" } else { ":" };
    let mut path = directory.as_os_str().to_os_string();
    if launcher != directory {
        path.push(separator);
        path.push(launcher);
    }
    if let Some(value) = current.filter(|value| !value.is_empty()) {
        path.push(separator);
        path.push(value);
    }
    path
}

fn explicit_workspace_args<'a>(root: &Path, cwd: &Path, args: &'a [String]) -> Option<&'a [String]> {
    let (script, words) = args.split_first()?;
    let router = matches!(script.as_str(), "📜️script.ts" | "./📜️script.ts") || cfg!(windows) && script == r".\📜️script.ts";
    (root == cwd && !words.is_empty() && router).then_some(words)
}

#[cfg(test)]
#[test]
fn workspace_script_help_matches_the_invocation_contract() {
    let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/workspace-script-help.json")).unwrap();
    let root = Path::new("repo");
    for row in cases.as_array().unwrap() {
        let argv = row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let expected = if cfg!(windows) { row.get("windowsWorkspace").unwrap_or(&row["workspace"]) } else { &row["workspace"] };
        assert_eq!(explicit_workspace_args(root, root, &argv).is_some(), expected.as_bool().unwrap(), "{argv:?}");
        assert!(explicit_workspace_args(root, &root.join("nested"), &argv).is_none());
    }
}

#[cfg(test)]
fn accepts_route(kind: &str, namespace: Option<Namespace>, runtime: bool) -> bool {
    matches!(kind, "script" | "workspace" | "build") && namespace == Some(Namespace::Managed) && runtime
}

fn declared_names(entries: &serde_json::Map<String, Value>) -> String {
    let mut names: Vec<_> = entries.keys().map(String::as_str).collect();
    names.sort_unstable();
    names.join(", ")
}

fn prepare(kind: &str, input: &super::entrypoint::RuntimeArguments<'_>, root: &Path, cwd: &Path, launcher: &Path, env: version::Environment<'_>, path: Option<&OsStr>, registry: &Value, completed: &mut Option<i32>) -> Option<Command> {
    let args = input.options;
    if kind == "script" && input.script_path.is_none() {
        if let Some(index) = script_index(args) {
            if build_version(root, cwd, &registry, &args[index], &args[index + 1..]) {
                *completed = Some(version::show_build_version(root, &registry, args, env));
                return None;
            }
        }
    }
    let entries = registry["implementation"]["entries"].as_object()?;
    let entry = entries.get(kind).unwrap_or(&Value::Null);
    let entry_path = match kind {
        "script" => None,
        "workspace" | "build" => {
            if entry.is_null() {
                report_message(root, registry, args, env, "entryUnknown", &[("name", kind), ("declared", &declared_names(entries))]);
                *completed = Some(2);
                return None;
            }
            let path = root.join(entry["script"].as_str().filter(|path| relative_name(path))?);
            if !allowed_path(&path) { return None; }
            if !std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
                report_message(root, registry, args, env, "entryMissing", &[("path", &path.to_string_lossy())]);
                *completed = Some(2);
                return None;
            }
            Some(path)
        }
        _ => return None,
    };
    let cache = &registry["cache"];
    let entry_runtime = entry["runtime"].as_str().filter(|value| !value.is_empty()).unwrap_or(registry["selected"].as_str()?);
    let name = env(cache["runtimeEnvironment"].as_str()?).filter(|value| !value.is_empty()).unwrap_or_else(|| entry_runtime.into());
    let runtimes = registry["runtimes"].as_object()?;
    let Some(runtime) = runtimes.get(&name) else {
        report_message(root, registry, args, env, "runtimeUnknown", &[("name", &name), ("declared", &declared_names(runtimes))]);
        *completed = Some(2);
        return None;
    };
    if kind == "build" {
        if let Some(code) = super::help::refuse_build_syntax(args, registry, env) {
            *completed = Some(code);
            return None;
        }
    }
    let (flags, script, prefix, rest) = if let Some(path) = entry_path {
        (Vec::new(), path.into_os_string(), text_list(&entry["prefix"])?, args)
    } else {
        let (flags, script, rest) = script_arguments(runtime, args)?;
        (flags, input.script_path.unwrap_or(OsStr::new(script)).to_owned(), Vec::new(), rest)
    };
    let executable = runtime_executable(root, registry, &name, args, env, completed)?;
    if let Err(code) = prepare_workspace(root, &registry, args, env, true)? {
        *completed = Some(code);
        return None;
    }
    let task_cache_args = (kind == "build" && semio_framework_repo_task_cache_status::translates_usage_json(rest))
        .then(|| rest.iter().filter(|word| *word != "--json").cloned().collect::<Vec<_>>());
    let argv = launch_arguments(&text_list(&runtime["launch"]["before"])?, &flags, &script, &prefix, task_cache_args.as_deref().unwrap_or(rest));
    let mut command = Command::new(&executable);
    command.args(argv).args(input.tail);
    configure_launch_environment(&mut command,runtime,executable.parent()?,launcher,path)?;
    Some(command)
}

/// 🧷 Prepares the exact retained Print storage issuer under the ordinary build Original.
pub(super) fn prepare_print_custody(root:&Path, frontend:&Path, registry:&Value, env:version::Environment<'_>) -> Option<Command> {
    let args = ["tools".to_owned(), "verify".to_owned(), "tectonic".to_owned()];
    let input = super::entrypoint::RuntimeArguments { arguments:&args, options:&args, script_path:None, tail:&[] };
    let path=std::env::var_os("PATH");
    let mut completed=None;
    let mut command=prepare("build",&input,root,root,frontend.parent()?,env,path.as_deref(),registry,&mut completed)?;
    command.current_dir(root);
    configure_build_executable(&mut command,frontend);
    super::source_materialization::configure(&mut command,frontend);
    super::snapshot_inventory::configure(&mut command,frontend);
    super::source_digests::configure(&mut command);
    semio_framework_repo_fleet_status_readers::native::configure_reader(&mut command,frontend);
    Some(command)
}

pub(super) fn configure_launch_environment(command:&mut Command,runtime:&Value,directory:&Path,launcher:&Path,path:Option<&OsStr>)->Option<()>{
    command.env("PATH",path_with_runtime(directory,launcher,path));
    for (name,value) in runtime["launch"]["environment"].as_object()? {
        command.env(name,value.as_str()?);
    }
    Some(())
}

pub(super) fn probe_runtime(stores: &version::RuntimeStores<'_>, root: &Path, registry: &Value, args: &[String], env: version::Environment<'_>, completed: &mut Option<i32>) -> Option<Option<PathBuf>> {
    let interrupt = PreparationInterrupt::new()?;
    match stores.locate(true, Some(&|| interrupt.interrupted())) {
        Ok(installed) => Some(installed),
        Err(error) => {
            *completed = Some(if error.kind() == std::io::ErrorKind::TimedOut {
                report_message(root, registry, args, env, "runtimeObservationTimeout", &[]);
                75
            } else {
                report_workspace_failure(&error, root, registry, args, env)
            });
            None
        }
    }
}

/// 🧭️ Resolves the existing ancestry of a runtime path before comparing partition boundaries.
fn runtime_resolved_path(path: &Path) -> std::io::Result<PathBuf> {
    let mut current = path;
    let mut tail = Vec::new();
    let mut resolved = loop {
        match std::fs::canonicalize(current) {
            Ok(value) => break value,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tail.push(current.file_name().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?.to_owned());
                current = current.parent().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
            }
            Err(error) => return Err(error),
        }
    };
    for component in tail.into_iter().rev() { resolved.push(component); }
    Ok(resolved)
}

/// 🛡️ Keeps a workspace-partition executable out of a long-lived child unless it was adopted into a separate user store.
fn runtime_custody_route(selected: &Path, tools: &Path, user: &Path, executable: &str) -> &'static str {
    let Some(root) = tools.parent().and_then(Path::parent) else { return "refuse"; };
    if !selected.starts_with(root) { return "use"; }
    if selected != tools.join(executable) || user.starts_with(root) { "refuse" } else { "adopt" }
}

pub(super) fn runtime_executable(root: &Path, registry: &Value, name: &str, args: &[String], env: version::Environment<'_>, completed: &mut Option<i32>) -> Option<PathBuf> {
    let cache = &registry["cache"];
    let runtime = &registry["runtimes"][name];
    let stores = match version::runtime_stores(root, cache, name, runtime, env) {
        Ok(stores) => stores,
        Err(error) => {
            match error {
                version::StoreError::Cache(reason) => report_message(root, registry, args, env, "cacheUnavailable", &[("reason", reason)]),
                version::StoreError::Unsupported { platform, arch, libc } => report_message(root, registry, args, env, "runtimeUnsupported",
                    &[("runtime", name), ("version", runtime["version"].as_str()?), ("platform", platform), ("arch", arch), ("libc", libc)]),
            }
            *completed = Some(2);
            return None;
        }
    };
    let installed = probe_runtime(&stores, root, registry, args, env, completed)?;
    let fleet = installed.is_none().then(|| adoption::fleet_archive::store(root, env)).flatten();
    match installed {
        Some(executable) => {
            let paths = runtime_resolved_path(&executable).and_then(|selected| Ok((selected, runtime_resolved_path(&stores.tools)?, runtime_resolved_path(&stores.user)?)));
            let (selected, tools, user) = match paths {
                Ok(paths) => paths,
                Err(error) => { *completed = Some(report_workspace_failure(&error, root, registry, args, env)); return None; }
            };
            match runtime_custody_route(&selected, &tools, &user, stores.executable) {
            "use" => Some(executable),
            "adopt" => {
                let interrupt = PreparationInterrupt::new()?;
                match adoption::adopt(&stores.tools, &stores.user, stores.executable, stores.archive, stores.maximum_extracted_bytes, || interrupt.interrupted()) {
                    Ok(path) => Some(path),
                    Err(error) => { *completed = Some(report_workspace_failure(&error, root, registry, args, env)); None }
                }
            }
            _ => { eprintln!("A runtime outside the replaceable tools partition is required. / Eine Laufzeit außerhalb der austauschbaren Werkzeugpartition ist erforderlich."); *completed = Some(2); None }
            }
        },
        None => {
            let interrupt = PreparationInterrupt::new()?;
            let mirror = env(cache["mirrorEnvironment"].as_str()?);
            let offline = env("CARGO_NET_OFFLINE").is_some_and(|value| matches!(value.as_str(), "true" | "1"));
            let result = acquire_runtime(&stores, fleet.as_deref(), name, runtime, mirror.as_deref(), offline,
                || interrupt.interrupted(), || message_language(root, registry, args, env), &registry["messages"]);
            match result {
                Ok(executable) => Some(executable),
                Err(error) => {
                    *completed = error;
                    return None;
                }
            }
        }
    }
}

pub(super) fn prepare_workspace(root: &Path, registry: &Value, args: &[String], env: version::Environment<'_>, allow_detached: bool) -> Option<Result<(), i32>> {
    use crate::repo_cli::capacity_observation::refuse as deny;
    let interrupt = PreparationInterrupt::new().or_else(|| deny("workspaceInterrupt", root, "cancellation observer"))?;
    let classification = match namespace::observe(root, root, |relative| machine_state::path(root, [relative], env), &|| interrupt.interrupted()) {
        Ok(value) => value.or_else(|| deny("workspaceUnclassified", root.join("node_modules"), root.display()))?,
        Err(error) => return Some(Err(report_workspace_failure(&error, root, registry, args, env))),
    };
    match classification {
        Namespace::Managed => Some(Ok(())),
        Namespace::Detached if !allow_detached => deny("workspaceDetached", root.join("node_modules"), root.display()),
        Namespace::Drifted if !allow_detached => {
            if let Some(code) = crate::repo_cli::build_request::reinstall::heal(args) { return Some(Err(code)); }
            deny("workspaceDrifted", root.join(namespace::rejected_declaration(root).unwrap_or("node_modules")), root.display())
        }
        Namespace::Detached | Namespace::Drifted => Some(Ok(())),
        Namespace::Cold | Namespace::Unmanaged => {
            Some(namespace::prepare_local(root, || interrupt.interrupted()).or_else(|| deny("workspaceUnpublishable", root, "node_modules"))?
                .map_err(|error| report_workspace_failure(&error, root, registry, args, env)))
        }
    }
}

fn report_workspace_failure(error: &std::io::Error, root: &Path, registry: &Value, args: &[String], env: version::Environment<'_>) -> i32 {
    if error.kind() == std::io::ErrorKind::TimedOut {
        report_message(root, registry, args, env, "workspaceObservationTimeout", &[]);
        return 75;
    }
    let cancelled = error.kind() == std::io::ErrorKind::Interrupted;
    let message = if cancelled { "cancelled" } else { "unexpected" };
    match message_language(root, registry, args, env) {
        Ok(language) => print_message(&registry["messages"], language, message, &[("reason", &error.to_string())]),
        Err(language_error) => eprintln!("{}", workspace_failure_fallback(error, &language_error)),
    }
    if cancelled { 130 } else { 1 }
}

fn workspace_failure_fallback(error: &std::io::Error, language_error: &str) -> String {
    format!("{error}\n{language_error}")
}

fn message_language<'a>(root: &Path, registry: &'a Value, args: &[String], env: version::Environment<'_>) -> Result<&'a str, String> {
    let protocol = version::language_protocol(root, registry)?;
    let offered = registry["languages"].as_array().ok_or("Languages unavailable / Sprachen fehlen")?;
    version::language(&protocol, offered, args, env, version::system_languages)
}

fn report_message(root: &Path, registry: &Value, args: &[String], env: version::Environment<'_>, message: &str, fields: &[(&str, &str)]) {
    match message_language(root, registry, args, env) {
        Ok(language) => print_message(&registry["messages"], language, message, fields),
        Err(error) => eprintln!("{error}"),
    }
}

fn print_message(messages: &Value, locale: &str, id: &str, fields: &[(&str, &str)]) {
    let Some(text) = messages[id][locale].as_str() else { return; };
    let message = super::language::expand(text, fields);
    eprintln!("{message}");
}

fn acquire_runtime<'a>(
    stores: &version::RuntimeStores<'_>, fleet: Option<&Path>, name: &str, runtime: &Value,
    mirror: Option<&str>, offline: bool, mut cancelled: impl FnMut() -> bool,
    language: impl FnOnce() -> Result<&'a str, String>, messages: &Value,
) -> Result<PathBuf, Option<i32>> {
    use adoption::download::{self, Failure};
    let version = runtime["version"].as_str().ok_or(None)?;
    let download = &runtime["download"];
    let maximum = download["maximumExtractedBytes"].as_u64().ok_or(None)?;
    #[cfg(windows)]
    match adoption::adopt(&stores.tools, &stores.user, stores.executable, stores.archive, maximum, &mut cancelled) {
        Ok(path) => return Ok(path),
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Err(Some(130)),
        Err(_) => {}
    }
    let archive_name = stores.distribution["archive"].as_str().ok_or(None)?;
    let size = stores.distribution["bytes"].as_u64().filter(|size| (1..=1 << 30).contains(size)).ok_or(None)?;
    let base = download["base"].as_str().ok_or(None)?;
    let locale = language().map_err(|error| {
        eprintln!("{error}");
        Some(2)
    })?;
    let say = |id, fields: &[(&str, &str)]| print_message(messages, locale, id, fields);
    let destination = stores.user.join(stores.executable);
    if !allowed_path(&destination) {
        say("pathTooLong", &[("path", &destination.to_string_lossy()), ("limit", &namespace::path_limit().to_string())]);
        return Err(Some(2));
    }
    let provisioning = |source: &str| {
        let megabytes = (size >> 20).to_string();
        let row = stores.distribution;
        say("provisioning", &[
            ("runtime", name), ("version", version), ("platform", row["platform"].as_str().unwrap_or_default()),
            ("arch", row["arch"].as_str().unwrap_or_default()), ("megabytes", &megabytes), ("source", source),
        ]);
    };
    let probe_refusal = |actual: &str| {
        say("probeFailed", &[("runtime", name), ("actual", actual), ("expected", version)]);
        Some(2)
    };
    let base = match download::source(base, mirror) {
        Ok(base) => base,
        Err(_) => {
            say("mirrorRefused", &[("url", &download::display(mirror.unwrap_or(base))), ("source", &download::display(base))]);
            return Err(Some(2));
        }
    };
    let pin = adoption::Installation { directory: &stores.user, executable: stores.executable, digest: stores.archive };
    let archive_runtime = (|| {
        if download["format"] != "zip" { return None; }
        Some(adoption::fleet_archive::ArchiveRuntime {
            member: download["member"].as_str()?, maximum_bytes: maximum, version,
            probe: runtime["probe"]["arguments"].as_array()?.iter().map(Value::as_str).collect::<Option<_>>()?,
        })
    })();
    if let Some((fleet, archive_runtime)) = fleet.zip(archive_runtime.as_ref()) {
        match adoption::fleet_archive::acquire(fleet, stores, name, archive_runtime, &mut cancelled,
            || provisioning(fleet.to_str().unwrap_or_default()))
        {
            Ok(path) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                say("cancelled", &[]);
                return Err(Some(130));
            }
            Err(error) => {
                if let Some(actual) = adoption::fleet_archive::failed_probe(&error) { return Err(probe_refusal(actual)); }
            }
        }
    }
    let url = format!("{base}/{archive_name}");
    let reason = |reason: &str| {
        say("downloadFailed", &[("url", &download::display(&url)), ("reason", reason),
            ("source", &download::display(base)), ("directory", &stores.user.to_string_lossy())]);
        Some(2)
    };
    if offline {
        let offline = if locale == "de" { "Netzwerkzugriff deaktiviert" } else { "network access is disabled" };
        return Err(reason(offline));
    }
    let _lease = match adoption::download_lease(&pin, maximum, &mut cancelled, || {
        say("waitingForPeer", &[("runtime", name), ("version", version)]);
    }) {
        Ok(adoption::DownloadLease::Owned(guard)) => guard,
        Ok(adoption::DownloadLease::Installed(path)) => return Ok(path),
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
            say("cancelled", &[]);
            return Err(Some(130));
        }
        Err(error) => {
            say("cacheUnavailable", &[("reason", &error.to_string())]);
            return Err(Some(2));
        }
    };
    provisioning(&download::display(base));
    let mut next = 10;
    let mut last = std::time::Instant::now();
    let progress = |count: u64| {
        let actual = count * 100 / size;
        if actual >= next || last.elapsed().as_secs() >= 10 {
            say("downloading", &[("runtime", name), ("version", version), ("percent", &actual.to_string()),
                ("done", &(count >> 20).to_string()), ("total", &(size >> 20).to_string())]);
            next = actual / 10 * 10 + 10;
            last = std::time::Instant::now();
        }
    };
    let integrity = |what, actual: &str, expected: &str| {
        say("integrityFailed", &[("what", what), ("archive", archive_name), ("actual", actual), ("expected", expected)]);
        Some(2)
    };
    let archive = match download::fetch(&url, size, &mut cancelled, progress) {
        Ok(archive) => archive,
        Err(Failure::Unavailable) => return Err(None),
        Err(Failure::Cancelled) => { say("cancelled", &[]); return Err(Some(130)); }
        Err(Failure::Mirror) => return Err(Some(2)),
        Err(Failure::Redirect(url)) => { say("redirectRefused", &[("url", &url)]); return Err(Some(2)); }
        Err(Failure::TooLarge) => return Err(integrity("size", &format!("{size}+"), &size.to_string())),
        Err(Failure::Transport(refusal, _)) => return Err(reason(&refusal)),
    };
    if archive.len() as u64 != size { return Err(integrity("size", &archive.len().to_string(), &size.to_string())); }
    let digest = semio_framework_hash::sha256_hex(&archive);
    if digest != stores.archive { return Err(integrity("SHA-256", &digest, stores.archive)); }
    let archive = std::sync::Arc::new(archive);
    let installed = archive_runtime.as_ref()
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidData))
        .and_then(|runtime| adoption::fleet_archive::install_download(std::sync::Arc::clone(&archive), stores, name, runtime, &mut cancelled));
    match installed {
        Ok(executable) => {
            if let Some(fleet) = fleet { adoption::fleet_archive::seed(fleet, stores.archive, archive, &mut cancelled); }
            if cancelled() { say("cancelled", &[]); return Err(Some(130)); }
            say("ready", &[("runtime", name), ("version", version), ("path", &executable.to_string_lossy())]);
            Ok(executable)
        }
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
            say("cancelled", &[]);
            Err(Some(130))
        }
        Err(error) => Err(match adoption::fleet_archive::failed_probe(&error) {
            Some(actual) => probe_refusal(actual),
            None => reason(&error.to_string()),
        }),
    }
}

/// 🔐️ Verifies the registry before forwarding raw arguments to the retained launcher.
/// 🤝 Carries a verified registry argument and only the native provider authorized for its build route.
pub struct RegistryHandoff {
    binding: OsString,
    cargo_provider: Option<PathBuf>,
    fleet_reader: Option<PathBuf>,
}

fn fleet_run_route(args:&[String])->bool{
    let Some(index)=version::native_build_operation_index(args) else{return false;};
    if args[index]!="fleet"{return false;}
    let mut words=args[index+1..].iter().map(String::as_str);
    while let Some(word)=words.next(){
        if word=="--"{return false;}
        let (key,value)=word.split_once('=').map_or((word,None),|(key,value)|(key,Some(value)));
        if matches!(key,"--on"|"--language"|"--tool"|"--workers"|"--graph-policy"|"--platform"|"--capability"|"--headroom"|"--memory"|"--seconds"){
            if value.or_else(||words.next()).is_none_or(|value|value.is_empty()||value.starts_with('-')){return false;}
        }else if matches!(word,"--json"|"--detail") {continue;} else {return word=="run";}
    }
    false
}

impl RegistryHandoff {
    fn prepare(registry:&registry::Loaded,root:&Path,kind:Option<&str>,args:&[String])->Option<Self>{
        let binding=registry.handoff(root)?;
        let cargo_provider=(kind==Some("build")&&registry.supported&&runtime_environment_supported(&registry.document["cache"])
            &&super::entrypoint::native_build_owner(args)==Some("test-file")).then(native_frontend_executable).flatten();
        let fleet_reader=(kind==Some("build")&&registry.supported&&runtime_environment_supported(&registry.document["cache"])&&fleet_run_route(args)).then(native_frontend_executable).flatten();
        Some(Self {binding,cargo_provider,fleet_reader})
    }

    /// 📎 Supplies the registry argument before the original argv and the authorized Cargo provider.
    pub fn apply(&self,command:&mut Command){
        command.arg(&self.binding);
        if let Some(executable)=&self.cargo_provider{
            configure_build_executable(command,executable);
            super::test_file_cargo::configure(command,executable);
        }else{
            super::test_file_cargo::clear_binding(command);
        }
        if let Some(executable)=&self.fleet_reader{
            configure_build_executable(command,executable);
            command.env("SEMIO_FLEET_NATIVE_READER",executable);
        }
    }
}

fn native_frontend_executable()->Option<PathBuf>{
    let executable=std::env::current_exe().ok()?.canonicalize().ok()?;
    #[cfg(windows)]
    let executable=namespace::windows_spelling(&executable)?;
    Some(executable)
}

pub fn verify_handoff() -> Result<Option<RegistryHandoff>, String> {
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).map_err(|error| error.to_string())?;
    let root = version::required_root(&start)?;
    if root.to_str().is_none() { return Ok(None); }
    let registry = registry::load(&root.join(version::REGISTRY_PATH))?;
    RegistryHandoff::prepare(&registry,root,None,&[]).map(Some).ok_or_else(|| {
        "Cannot bind the runtime registry to this checkout. / Die Laufzeitregistratur kann nicht an diese Arbeitskopie gebunden werden.".into()
    })
}

pub(crate) mod native_graph;
mod selected_source;
mod stage_lock;
mod task_cache_status;


fn serve_fresh_direct(root: &Path, args: &[String], registry: &Value, env: version::Environment<'_>,
    run: &mut Option<Run>, words: &[&str]) -> Option<i32> {
    use semio_framework_process_stdio::WorkerOutput;
    use semio_framework_repo_library_build_graph::run_many_request::{self, pinned_plan};
    use std::io::Write;

    const BUILD: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
    const PHASE: &str = "run.native-fresh-direct";
    let stop = observe_cancellation()?;
    let finish = |run: &mut Option<Run>, code| {
        if let Some(record) = run.take() { record.finish(code); }
        Some(code)
    };
    if stop() { return finish(run, 130); }
    run.as_ref()?;
    let protocol = version::language_protocol(root, registry).ok()?;
    version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()?;
    let contracts = || [
        ("🧭️selection/🏃️run-many/🧬️schema/🔣️.json", run_many_request::SCHEMA),
        ("🧬️schema/🚪️admission.json", pinned_plan::ADMISSION),
        ("🕸️graph/🏭️native-producer/🧬️schema/task-overlay.json", selected_source::SCHEMA),
    ].iter().all(|(path, contract)| namespace::exact_file(&root.join(BUILD).join(path), contract.as_bytes()));
    let admitted = contracts();
    if stop() { return finish(run, 130); }
    if !admitted { return None; }
    let mode = env("SEMIO_BUILD_MODE");
    let result = semio_framework_repo_profile::phase(PHASE, None, || semio_framework_repo_library_build_graph::fresh_direct::attempt(
        words, mode.as_deref(), &stop, |plan| selected_source::plan(root, plan, &stop),
    ));
    let document = match result {
        Ok(Some(document)) => document,
        Ok(None) => return None,
        Err(code) => return finish(run, code),
    };
    let unchanged = contracts();
    if stop() { return finish(run, 130); }
    if !unchanged { return None; }

    let written = WorkerOutput::stdout(&stop).and_then(|mut output| {
        for part in document.as_bytes().chunks(32 * 1024) {
            if stop() { return Err(std::io::ErrorKind::Interrupted.into()); }
            output.write_all(part)?;
            if let Some(record) = run.as_mut() { record.copy(part); }
        }
        Ok(())
    });
    let code = if stop() { 130 } else if written.is_ok() { 0 } else { 1 };
    if code == 0 { semio_framework_repo_profile::mark("run.native-fresh-direct.served", None); }
    finish(run, code)
}

/// 🗓️ Carries the parsed read-only request from native startup to the current graph owner.
pub struct EarlyTaskPlan(super::build_queries::current_plan::ReadOnlyPlan);

pub fn early_task_plan(args: &[String]) -> Option<EarlyTaskPlan> {
    use super::{build_queries::current_plan, build_request::reinstall, entrypoint};
    let env = |name: &str| std::env::var(name).ok();
    current_plan::before_mesh_candidate(args, || {
        entrypoint::promotion_requested(&env)
            || semio_framework_repo_graph_pinned_snapshot::coordinates(&env).is_some()
            || reinstall::is_install(version::command_words(args))
    }).then(|| current_plan::request(args, &env)).flatten().map(EarlyTaskPlan)
}

fn allows_native_build(kind: &str, env: version::Environment<'_>) -> bool {
    kind == "build" && !super::entrypoint::promotion_requested(env)
}

/// 🚀️ Runs an attached build, script or workspace entry, or seals its registry for the retained launcher.
pub fn try_run(
    kind: &str, input: super::entrypoint::RuntimeArguments<'_>, handoff: &mut Option<RegistryHandoff>,
    early_task_plan: Option<EarlyTaskPlan>, before_runtime: impl FnOnce(),
) -> Option<i32> {
    let args = input.options;
    let env = |name: &str| std::env::var(name).ok();
    let non_unicode = |name: &str| std::env::var_os(name).is_some_and(|value| value.to_str().is_none());
    if ["SEMIO_WORKSPACE_ROOT", "REPO_ROOT"].into_iter().any(non_unicode) { return None; }
    let start = match version::start_directory(&env) {
        Ok(start) => start,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let root = match version::required_root(&start) {
        Ok(root) => root,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let registry = match registry::load(&root.join(version::REGISTRY_PATH)) {
        Ok(registry) => registry,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let code = (|| {
        if !registry.supported || !runtime_environment_supported(&registry.document["cache"]) {
            return None;
        }
        let selected_runtime = registry.document["cache"]["runtimeEnvironment"].as_str()
            .and_then(&env).is_some_and(|runtime| !runtime.is_empty());
        if kind == "workspace" && !selected_runtime && input.tail.is_empty() {
            if let Some(code) = super::help::workspace_help(root, args, &registry.document, &env) { return Some(code); }
        }
        let cwd = std::env::current_dir().ok()?;
        if kind == "script" && !selected_runtime && input.script_path.is_none() && input.tail.is_empty() && registry.document["selected"] == "bun" {
            if let Some(words) = explicit_workspace_args(root, &cwd, args) {
                if let Some(code) = super::help::workspace_help(root, words, &registry.document, &env) { return Some(code); }
            }
        }
        let executable = native_frontend_executable()?;
        let launcher = executable.parent()?;
        let path = std::env::var_os("PATH");
        let mut record = None;
        let build_owner = if kind == "build" { super::entrypoint::native_build_owner(args) } else { None };
        let native_build = allows_native_build(kind, &env);
        let native_owner = build_owner.filter(|_| native_build);
        if native_owner == Some("stage") && !selected_runtime {
            if let Some(code) = stage_lock::try_run(&input, root, &cwd, &executable, &registry.document, &env) { return Some(code); }
        }
        if native_owner == Some("capacity") && !selected_runtime {
            if let Some(code)=super::capacity_observation::try_capacity_run(&CapacityRuntime,&super::capacity_observation::Invocation{arguments:input.arguments,options:input.options,tail:input.tail},root,&cwd,&executable,&registry.document,&env){return Some(code);}
        }
        if native_owner == Some("tools") && !selected_runtime && input.tail.is_empty() {
            if let Some(code) = super::tools::verify::serve(root, args, &registry.document, &env, &executable) { return Some(code); }
            if let Some(code) = super::tools::setup_warm::serve(root, args, &registry.document, &env) { return Some(code); }
        }
        let fresh = native_graph_output::fresh_route(native_owner, args, &env, selected_runtime,
            || !native_build, !input.tail.is_empty());
        if fresh == Some(native_graph_output::FreshRoute::Graph) {
            if let Some(cancelled) = observe_cancellation() {
                if let Some(code) = super::help::refuse_build_syntax(args, &registry.document, &env) { return Some(code); }
                return Some(native_graph::serve_fresh(root, &executable, args, &registry.document, &env, &cancelled));
            }
        }
        let requests = native_owner.map(super::entrypoint::native_graph_requests);
        let accepts = |request| native_build && input.tail.is_empty()
            && requests.is_none_or(|declared| declared.contains(&request));
        let fresh_plan = (native_owner == Some("run") && input.tail.is_empty() && !selected_runtime)
            .then(|| semio_framework_repo_library_build_graph::fresh_direct::words(args, &env, || super::build_queries::pinned_inputs::plan_words(args, &env))).flatten();
        let task_cache = native_build && input.tail.is_empty() && !selected_runtime
            && task_cache_status::selects(args, &registry.document, &env);
        let pinned = (accepts("pinned-inputs") && !selected_runtime).then(|| {
            use semio_framework_repo_graph_pinned_snapshot::Request;
                use semio_framework_repo_library_build_graph::{registered_default_tool};
            Request::parse(args, &env, registered_default_tool())
        }).flatten();
        let current_graph = accepts("current-graph").then(|| {
            use semio_framework_repo_library_build_graph::{projection::current,registered_default_tool};
            current::requested(args, &env, registered_default_tool())
        }).flatten();
        let pinned_plan = (accepts("pinned-task-plan") && !selected_runtime)
            .then(|| super::build_queries::pinned_inputs::pinned_plan_request(args,&env)).flatten();
        let current_plan = (accepts("current-task-plan") && !selected_runtime && pinned_plan.is_none())
            .then(|| early_task_plan.map(|request| request.0).or_else(|| super::build_queries::current_plan::request(args, &env)))
            .flatten();
        let catalogue = (accepts("current-catalogue") && !selected_runtime).then(|| {
            use semio_framework_repo_library_build_graph::{public_catalogue::Query, registered_default_tool};
            Query::parse(args, &env, registered_default_tool())
        }).flatten();
        let pinned_catalogue = ((accepts("pinned-catalogue") || accepts("pinned-graph")) && !selected_runtime).then(|| {
            use semio_framework_repo_library_build_graph::{public_catalogue::PinnedQuery, registered_default_tool};
            PinnedQuery::parse(args,&env,registered_default_tool())
        }).flatten();
        if fresh_plan.is_some() || task_cache || pinned.is_some() || current_graph.is_some() || pinned_plan.is_some() || current_plan.is_some() || catalogue.is_some() || pinned_catalogue.is_some() {
            if let Some(code) = super::help::refuse_build_syntax(args, &registry.document, &env) { return Some(code); }
            let entry = &registry.document["implementation"]["entries"]["build"];
            if entry["script"].as_str().filter(|path| relative_name(path)).is_some_and(|path| {
                let path = root.join(path);
                allowed_path(&path) && path.symlink_metadata().is_ok_and(|metadata| metadata.is_file())
            }) {
                let task_interrupt = task_cache.then(observe_cancellation).flatten();
                record = Run::start_build(root, input.arguments, &env);
                let result = if let Some(words) = fresh_plan {
                    serve_fresh_direct(root, args, &registry.document, &env, &mut record, &words)
                } else if task_cache {
                    task_interrupt.as_ref().and_then(|cancelled| task_cache_status::serve(root, args, &registry.document, &env, &mut record, cancelled))
                } else if let Some(request) = pinned {
                    super::build_queries::pinned_inputs::serve(root, args, &registry.document, &env, &mut record, request)
                } else if let Some(request) = current_graph {
                    super::build_queries::current_graph(root, args, &registry.document, &env, &mut record, request)
                } else if let Some(request) = pinned_plan {
                    super::build_queries::pinned_inputs::serve_plan(root,args,&registry.document,&env,&mut record,request)
                } else if let Some(plan) = current_plan {
                    super::build_queries::current_plan::serve(root,args,&registry.document,&env,&mut record,plan)
                } else if let Some(query) = catalogue {
                    super::build_queries::current_catalogue(root, args, &registry.document, &env, &mut record, query)
                } else if let Some(query) = pinned_catalogue {
                    super::build_queries::pinned_inputs::serve_catalogue(root,args,&registry.document,&env,&mut record,query)
                } else { None };
                if result.is_some() { return result; }
            }
        }
        before_runtime();
        if native_build && !selected_runtime {
            if let Some(cancelled) = observe_cancellation() {
                if let Some(code) = parking::door::park(native_owner, args, &env, &cancelled) {
                    if let Some(record) = record { record.finish(code); }
                    return Some(code);
                }
            }
        }
        let _runtime = semio_framework_repo_profile::enter("door.runtime", Some(kind));
        let mut completed = None;
        let command = prepare(kind, &input, root, &cwd, launcher, &env, path.as_deref(), &registry.document, &mut completed);
        let Some(mut command) = command else {
            if let Some(record) = record { record.finish(completed.unwrap_or(2)); }
            return completed;
        };
        if let Some((variable, value)) = parking::door::requester() { command.env(variable, value); }
        if kind == "script" { super::unit_plan::configure_script_planners(&mut command,&executable); }
        if kind == "build" {
            configure_build_executable(&mut command, &executable);
            super::source_materialization::configure(&mut command, &executable);
            super::snapshot_inventory::configure(&mut command, &executable);
            super::source_digests::configure(&mut command);
            super::build_queries::current_plan::configure(&mut command);
            semio_framework_repo_fleet_status_readers::native::configure_reader(&mut command, &executable);
            let head = args.iter().map(String::as_str).take_while(|word| *word != "--");
            let dry_run = head.clone().any(|word| matches!(word, "--dry-run" | "--dry-run=true" | "--graph") || word.starts_with("--graph="));
            let owner = build_owner;
            if owner==Some("capacity") && cfg!(any(target_os="macos",target_os="linux")){
                let variable=super::capacity_observation::scheduler_environment();
                if !selected_runtime && super::scheduler::supports(root,&env).is_some() && semio_framework_repo_scheduler_identity::supports(root){
                    command.env(variable,&executable);
                }else{command.env_remove(variable);}
            }
            if matches!(owner,Some("capacity"|"cargo")) {
                let variable=semio_framework_repo_scheduler_identity::worker::ENVIRONMENT;
                if semio_framework_repo_scheduler_identity::supports(root){command.env(variable,&executable);}
                else{command.env_remove(variable);}
            }
            if owner == Some("test-file") {
                super::test_file_go::configure(&mut command,&executable);
                super::test_file_cargo::configure(&mut command,&executable);
            }
            if owner == Some("cache") { semio_framework_repo_graph_verify::configure(&mut command,&executable); }
            if owner == Some("tools") { semio_framework_repo_tool_report::configure(&mut command,&executable); }
            if owner == Some("preflight") { semio_framework_repo_preflight::worker::configure(&mut command, &executable); }
            if owner == Some("doctor") { command.env("SEMIO_DOCTOR_DEPENDENCY_READER", &executable); }
            if owner == Some("dependencies") { semio_framework_repo_dependency_ownership::worker::configure(&mut command, &executable); }
            if owner == Some("typecheck") {
                super::typecheck::compiler::configure(&mut command, &executable);
                super::typecheck::local::configure(&mut command, &executable);
            }
            if owner == Some("units") { super::unit_plan::configure(&mut command, &executable); }
            if matches!(owner, Some("inputs" | "units" | "show" | "graph" | "run" | "run-many" | "affected" | "exec" | "reset")) {
                semio_framework_repo_library_build_graph::worker::configure(&mut command);
            }
            if !dry_run && matches!(owner, Some("run" | "run-many" | "affected")) {
                static TASK: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
                    serde_json::from_str(include_str!("../../../📚️library/🏗️build/🔧️tools/🐙️semio/🚀️exec/🪜️native-script/🧬️schema/🔣️.json")).expect("native Repo task contract")
                });
                command.env(TASK["definitions"]["Protocol"]["const"]["environment"].as_str().expect("native Repo task environment"), &executable);
            }
        }
        if record.is_none() && kind == "build" { record = Run::start_build(root, input.arguments, &env); }
        if let Some(record) = &record { record.command_environment(&mut command); }
        #[cfg(unix)]
        let _prelude = if kind == "workspace" {
            match prepare_os_mcp_prelude(root, args, input.tail.is_empty() && !selected_runtime, &registry.document, &mut command) {
                Ok(reader) => reader,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => return Some(130),
                Err(error) => return Some(launch_error(record, &error)),
            }
        } else { None };
        Some(run(command, record))
    })();
    if code.is_some() { return code; }
    *handoff = RegistryHandoff::prepare(&registry,root,Some(kind),args);
    if handoff.is_none() {
        eprintln!("Cannot bind the runtime registry to this checkout. / Die Laufzeitregistratur kann nicht an diese Arbeitskopie gebunden werden.");
        return Some(2);
    }
    None
}

/// 🌡️ Answers an eligible initial warm OS MCP request under the registered workspace launch.
#[cfg(unix)]
fn prepare_os_mcp_prelude(root: &Path, args: &[String], eligible: bool, registry: &Value, command: &mut Command) -> std::io::Result<Option<std::os::unix::net::UnixStream>> {
    use semio_framework_process_stdio::StdinPrelude;
    use semio_os_mcp_warm_ingress as ingress;
    command.env_remove(ingress::environment());
    let script = registry["implementation"]["entries"]["workspace"]["script"].as_str().unwrap_or_default();
    if !eligible || !ingress::selects(script,args) || ["SEMIO_BUILD_MODE","SEMIO_PLUGIN_CATALOG"].into_iter().any(|name| std::env::var_os(name).is_some()) {
        return Ok(None);
    }
    let Some(binary) = std::env::var_os("SEMIO_OS_MCP_BIN").filter(|value| !value.is_empty()) else { return Ok(None); };
    let Some(cancelled) = observe_cancellation() else { return Ok(None); };
    let binary = root.join(binary);
    if semio_framework_store_gate::read_observed(Some(&cancelled), move || ingress::executable_override(&binary)) != Some(true) {
        return Ok(None);
    }
    let Ok(source) = semio_framework_filesystem_workspace::Workspace::new(root) else { return Ok(None); };
    for (name, expected) in ingress::MATERIALS {
        let mut observed = Vec::new();
        if !source.observe_optional_bytes(name, expected.len() as u64, &cancelled, &mut |bytes| observed.extend_from_slice(bytes)).unwrap_or(false)
            || observed != expected || cancelled() { return Ok(None); }
    }
    let Ok(Some(prelude)) = StdinPrelude::take(ingress::maximum_bytes()) else { return Ok(None); };
    let _phase = semio_framework_repo_profile::enter("workspace.os-mcp.warm-prelude", None);
    let response = ingress::reply(prelude.bytes()).unwrap_or_default();
    if cancelled() { return Err(std::io::ErrorKind::Interrupted.into()); }
    prelude.transfer(command, ingress::environment(), &response).map(Some)
}

/// 🛤️ Supplies the script runtime's workspace and launcher preparation to the capacity commands.
pub struct CapacityRuntime;

impl super::capacity_observation::Runtime for CapacityRuntime {
    fn diagnostic(&self) -> super::capacity_observation::Diagnostic { super::write_terminal_diagnostic_raw }
    fn executable(&self, root: &Path, registry: &Value, name: &str, env: version::Environment<'_>) -> Option<PathBuf> { runtime_executable(root, registry, name, &[], env, &mut None) }
    fn prepare_workspace(&self, root: &Path, registry: &Value, args: &[String], env: version::Environment<'_>) -> Option<Result<(), i32>> { prepare_workspace(root, registry, args, env, false) }
    fn configure_build_executable(&self, command: &mut Command, executable: &Path) { configure_build_executable(command, executable) }
    fn configure_capacity_program(&self, command: &mut Command, root: &Path, registry: &Value, launcher: &Path, args: &[String], env: version::Environment<'_>) -> Option<Result<(), i32>> { configure_capacity_program(command, root, registry, launcher, args, env) }
}

/// 📌️ Binds registered workers to the immutable frontend selected for this build.
pub(crate) fn configure_capacity_program(command:&mut Command,root:&Path,registry:&Value,launcher:&Path,args:&[String],env:version::Environment<'_>)->Option<Result<(),i32>>{
    let name=registry["implementation"]["entries"]["build"]["runtime"].as_str().filter(|name|!name.is_empty()).or_else(||registry["selected"].as_str())?;
    let runtime=&registry["runtimes"][name];
    let stores=version::runtime_stores(root,&registry["cache"],name,runtime,env).ok()?;
    let mut completed=None;
    let directory=match probe_runtime(&stores,root,registry,args,env,&mut completed){
        Some(Some(executable))=>executable.parent()?.to_owned(),
        Some(None)=>launcher.to_owned(),
        None=>return completed.map(Err),
    };
    configure_launch_environment(command,runtime,&directory,launcher,std::env::var_os("PATH").as_deref())?;
    Some(Ok(()))
}

pub(crate) fn configure_build_executable(command: &mut Command, executable: &Path) {
    command.env("SEMIO_TOOL_REPO", executable);
    if std::env::var_os("SEMIO_REPO_BINARY").is_none_or(|value| value.is_empty()) {
        command.env("SEMIO_REPO_BINARY", executable);
    }
}

#[cfg(unix)]
pub(crate) fn run(mut command: Command, record: Option<Run>) -> i32 {
    use std::os::unix::process::CommandExt;
    semio_framework_repo_profile::flush();
    let Some(record) = record else { return launch_error(None, &command.exec()); };
    record.supervise(&mut command).unwrap_or_else(|error| launch_error(None, &error))
}

#[cfg(windows)]
pub(crate) fn run(mut command: Command, record: Option<Run>) -> i32 {
    use std::process::Stdio;
    use windows_child::{ChildJob, ConsoleInterruptGuard, configure_console};
    configure_console(&mut command);
    if record.is_some() { command.stdout(Stdio::piped()).stderr(Stdio::piped()); }
    let launched = ConsoleInterruptGuard::new().ok_or_else(std::io::Error::last_os_error)
        .and_then(|console| ChildJob::spawn(&mut command, true).map(|child| (child, console)));
    let ((mut child, _job), _console) = match launched {
        Ok(child) => child,
        Err(error) => return launch_error(record, &error),
    };
    let _child=semio_framework_repo_profile::enter("spawn.bun",None);
    let code = if let Some(record) = record {
        let stdout = child.stdout.take().expect("piped runtime stdout");
        let stderr = child.stderr.take().expect("piped runtime stderr");
        record.finish_piped(stdout, stderr, || {
            let status = child.wait();
            let waited = status.is_ok();
            (runtime_status(status), waited)
        })
    } else {
        runtime_status(child.wait())
    };
    code
}

#[cfg(windows)]
fn runtime_status(status: std::io::Result<std::process::ExitStatus>) -> i32 {
    match status {
        Ok(status) => windows_child::exit_code(status),
        Err(error) => {
            eprintln!("Cannot wait for runtime / Warten auf die Laufzeit fehlgeschlagen: {error}");
            2
        }
    }
}

fn launch_error(record: Option<Run>, error: &std::io::Error) -> i32 {
    eprintln!("Cannot start runtime / Start der Laufzeit fehlgeschlagen: {error}");
    if let Some(record) = record { record.finish(2); }
    2
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
