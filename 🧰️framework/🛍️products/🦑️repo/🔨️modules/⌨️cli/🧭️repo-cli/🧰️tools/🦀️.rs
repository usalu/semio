//! 🧰️ Read-only inventory of the authored tool registry and this workspace's tool installations.

use super::version;
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const REGISTRY_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json";
const REGISTRY: &str = inventory_registry::SOURCE;
const BACKENDS: &str = include_str!("../../../📚️library/🏗️build/🔌️backends/📋️registry/🔣️.json");

use semio_framework_tool_registry::{self as inventory_registry, pin};

use inventory_registry::resolve::{Host, Resolver};

fn partition(root: &Path, name: &str, env: version::Environment<'_>) -> PathBuf {
    machine_state::path(root, [name], env)
}

fn tool_resolver<'a>(root: &'a Path, registry: &'a Value, host: Host<'a>) -> Resolver<'a> {
    Resolver::new(root, registry, host, partition)
}

#[path = "📋️list/🦀️.rs"]
mod list;

#[path = "🚀️exec/🦀️.rs"]
mod exec;
#[path = "✅️verify/🦀️.rs"]
pub(super) mod verify;
#[path = "native-warm-setup.rs"]
pub(super) mod setup_warm;
pub use exec::try_light_exec;
pub(crate) use exec::{prepare_light_probe,prepare_inherited_tool,prepare_admitted_go_test,prepare_owned_cargo};

fn array(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
#[cfg(test)]
fn path_text(path: &Path) -> String { path.to_string_lossy().into_owned() }
fn document(source: &str) -> Value { serde_json::from_str(source).expect("authored tool declaration") }

/// 🩺️ One registered tool of this platform as the doctor probes it: its pin and where the registry finds it.
pub(crate) struct DoctorTool{pub id:String,pub pin_state:String,pub pin_version:Option<String>,pub command:Option<(String,Vec<String>,Vec<String>)>,pub probe:Option<(Vec<String>,String)>}

/// 🩺️ Resolves every registered tool of one platform without starting any of them.
pub(crate) fn doctor_tools(root:&Path,platform:&str)->Option<Vec<DoctorTool>>{
    let env=|name:&str|std::env::var(name).ok();
    let launcher=version::registry(root).ok()?;
    let bytes=registry_bytes(root)?;
    let live;
    let registry=if bytes==REGISTRY.as_bytes(){inventory_registry::authored()}else{live=std::str::from_utf8(&bytes).ok().and_then(inventory_registry::read)?;&live};
    let runtime=env(text(&launcher["cache"]["runtimeEnvironment"])).filter(|runtime|!runtime.is_empty()).unwrap_or_else(||launcher["implementation"]["entries"]["build"]["runtime"].as_str().unwrap_or_else(||text(&launcher["selected"])).into());
    let path=version::runtime_location(root,&launcher["cache"],&runtime,&launcher["runtimes"][&runtime],&env).ok()?;
    let resolver=tool_resolver(root,registry,Host::current(path.as_deref(),&env));
    let words=|value:&Value|array(value).iter().map(|word|text(word).to_owned()).collect::<Vec<_>>();
    Some(array(&registry["tools"]).iter().filter(|entry|array(&entry["platforms"]).iter().any(|name|text(name)==platform)).map(|entry|{
        let resolution=resolver.command(entry,None);
        DoctorTool{
            id:text(&entry["id"]).to_owned(),pin_state:text(&entry["pin"]["state"]).to_owned(),pin_version:resolution.pin["version"].as_str().map(str::to_owned),
            command:resolution.command.map(|command|(command.path,command.prefix,command.suffix)),
            probe:entry["probe"].is_object().then(||(words(&entry["probe"]["arguments"]),text(&entry["probe"]["pattern"]).to_owned())),
        }
    }).collect())
}

pub(crate) struct NativeProvider{pub program:PathBuf,pub version:String,pub binding:String}

fn registry_bytes(root: &Path) -> Option<Vec<u8>> {
    super::script_runtime::namespace::bounded_file(&root.join(REGISTRY_PATH), 16 << 20)
}

/// 📸️ Reads one physical tool registry for the execution and reinstall decisions.
fn observe_registry(root: &Path, query: Option<(&str, &[String])>) -> inventory_registry::ExecutionObservation {
    registry_bytes(root).as_deref().map(|bytes| match query {
        Some((command, arguments)) => inventory_registry::observe_query_execution(bytes, command, arguments),
        None => inventory_registry::observe_execution(bytes),
    }).unwrap_or(inventory_registry::ExecutionObservation::Unavailable)
}

/// 🔒️ Admits formatting and tool summaries while supplying the compiled execution declaration.
fn trusted_registry(root: &Path) -> Option<&'static Value> {
    inventory_registry::execution(&registry_bytes(root)?)
}

/// 📌️ Resolves an authored tool pin for plans that need no installed executable.
pub(crate) fn declared_tool_version(root:&Path,id:&str)->Option<String>{
    let registry=trusted_registry(root)?;
    let entry=array(&registry["tools"]).iter().find(|row|row["id"]==id&&row["pin"]["state"]=="pinned")?;
    pin::bounded_version(root,&entry["pin"]["version"])
}

/// 🧪️ Finds the directory of the registered executable of one tool (the environment pin, else the provisioned store) so a native verb can put a prepared runner on `PATH` without the caller's environment carrying it; `None` for an unregistered, missing or wrapped tool.
pub(crate) fn registered_tool_directory(root:&Path,id:&str)->Option<PathBuf>{
    let env=|name:&str|std::env::var(name).ok();
    let registry=trusted_registry(root)?;
    let known=array(&registry["tools"]).iter().find(|row|row["id"]==id)?;
    let tool=tool_resolver(root,registry,Host::current(None,&env)).command(known,None).command?;
    if !tool.prefix.is_empty()||!tool.suffix.is_empty(){return None;}
    PathBuf::from(tool.path).parent().map(Path::to_path_buf)
}

/// 🔑️ Resolves the managed native provider and verifies its recorded executable before reusing a tool observation.
pub(crate) fn verified_native_provider(root:&Path,id:&str,cancelled:&dyn Fn()->bool)->Option<NativeProvider>{
    let read=crate::repo_cli::script_runtime::namespace::bounded_file;
    let env=|name:&str|std::env::var(name).ok();
    let registry=trusted_registry(root)?;
    let known=array(&registry["tools"]).iter().find(|row|row["id"]==id)?;
    let host=Host::current(None,&env);
    let (platform,arch)=(host.platform,host.architecture);
    let resolved=tool_resolver(root,registry,host).command(known,None);
    if resolved.source!="provisioned"{return None;}
    let version=resolved.pin["version"].as_str()?;
    let distribution=array(&resolved.pin["digests"]).iter()
        .find(|row|row["platform"]==platform&&row["architecture"]==arch)?;
    let archive=distribution["sha256"].as_str()?;
    let identity=format!("{id}:{version}:{platform}-{arch}:{archive}");
    let tool=resolved.command?;
    if !tool.prefix.is_empty()||!tool.suffix.is_empty(){return None;}
    let selected=PathBuf::from(tool.path);
    let program=selected.canonicalize().ok()?;
    #[cfg(not(windows))]
    if selected!=program{return None;}
    #[cfg(windows)]
    if crate::repo_cli::script_runtime::namespace::windows_spelling(&selected)?!=
        crate::repo_cli::script_runtime::namespace::windows_spelling(&program)?{return None;}
    let filename=program.file_name()?.to_str()?;
    let (home,name)=if id=="tectonic"{(program.parent()?,filename.to_owned())}else{(program.parent()?.parent()?,format!("bin/{filename}"))};
    let receipt:Value=serde_json::from_slice(&read(&home.join(".toolchain.json"),16384)?).ok()?;
    let expected=if id=="tectonic"{
        semio_framework_repo_library_build_unit_exec::tex::print_executable_digest(&receipt,version,distribution["extras"]["target"].as_str()?,archive)?
    }else{
        if receipt["owner"]!="workspace:native-tools"||receipt["identity"]!=identity{return None;}
        receipt["files"][&name].as_str()?
    };
    let workspace=semio_framework_filesystem_workspace::Workspace::new(home).ok()?;
    let mut hash=semio_framework_hash::Sha256::new();
    workspace.observe_bytes(&name,64*1024*1024,cancelled,&mut|row|hash.update(row)).ok()?;
    let executable=semio_framework_hash::hex_lower(&hash.finalize());
    if expected!=executable{return None;}
    let binding=format!("{identity}:{executable}");
    Some(NativeProvider{program,version:version.into(),binding})
}

fn valid_build_options(tool: Option<String>, workers: Option<String>) -> bool {
    workers.as_deref().is_none_or(|value| matches!(value, "" | "on" | "off"))
        && tool.is_none_or(|value| array(&document(BACKENDS)["backends"]).iter().any(|backend| backend["id"] == value))
}

#[derive(Debug)]
enum InventoryError { Registry(String), Output(io::Error) }

impl From<String> for InventoryError {
    fn from(error: String) -> Self { Self::Registry(error) }
}

impl From<io::Error> for InventoryError {
    fn from(error: io::Error) -> Self { Self::Output(error) }
}

fn inventory(root: &Path, args: &[String], env: version::Environment<'_>, output: &mut impl Write) -> Result<(), InventoryError> {
    let launcher = version::registry(root)?;
    let protocol = version::language_protocol(root, &launcher)?;
    let invalid = || format!("Cannot read tool registry / Werkzeugregistratur nicht lesbar: {REGISTRY_PATH}");
    let bytes = registry_bytes(root).ok_or_else(invalid)?;
    let live;
    let registry = if bytes == REGISTRY.as_bytes() { inventory_registry::authored() } else {
        live = std::str::from_utf8(&bytes).ok().and_then(inventory_registry::read).ok_or_else(invalid)?;
        &live
    };
    let language = version::language(&protocol, array(&registry["languages"]), args, env, version::system_languages)?;
    let runtime = env(text(&launcher["cache"]["runtimeEnvironment"])).filter(|runtime| !runtime.is_empty())
        .unwrap_or_else(|| launcher["implementation"]["entries"]["build"]["runtime"].as_str().unwrap_or_else(|| text(&launcher["selected"])).into());
    let path = version::runtime_location(root, &launcher["cache"], &runtime, &launcher["runtimes"][&runtime], env)
        .map_err(|error| version::observation_error(&launcher, language, &error))?;
    let resolver = tool_resolver(root, registry, Host::current(path.as_deref(), env));
    let entries = array(&registry["tools"]);
    if args.iter().take_while(|arg| *arg != "--").any(|arg| arg == "--json") {
        let rows = entries.iter().map(|entry| {
            let (resolution, tried) = resolver.inspect(entry, None);
            list::row(entry, resolution, tried)
        });
        let mut buffer = io::BufWriter::new(output);
        list::json_rows(&mut buffer, rows)?;
        return Ok(buffer.flush()?);
    }
    writeln!(output, "{}", text(&registry["messages"]["listHeader"][language]))?;
    output.flush()?;
    for entry in entries {
        let row = resolver.command(entry, None);
        let id = text(&entry["id"]);
        let label = row.pin["version"].as_str().or_else(|| row.pin["minimum"].as_str()).unwrap_or_else(|| text(&row.pin["state"]));
        let command = row.command.map_or_else(|| "-".into(), |command| std::iter::once(command.path).chain(command.prefix).collect::<Vec<_>>().join(" "));
        writeln!(output, "{id:11} {label:26} {:15} {command}", row.source)?;
        output.flush()?;
    }
    Ok(())
}

fn is_list(args: &[String], env: version::Environment<'_>) -> bool {
    let mut head = args.iter().map(String::as_str).take_while(|arg| *arg != "--");
    let mut words = Vec::new();
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    while let Some(argument) = head.next() {
        let (flag, value) = argument.split_once('=').map_or((argument, None), |(flag, value)| (flag, Some(value)));
        match flag {
            "--tool" => tool = Some(value.or_else(|| head.next()).unwrap_or_default().into()),
            "--workers" => workers = Some(value.or_else(|| head.next()).unwrap_or_default().into()),
            "--language" | "--agent" if value.is_none() => { head.next(); }
            "--help" | "-h" => return false,
            word if !word.starts_with('-') => words.push(word),
            _ => {}
        }
    }
    words.starts_with(&["tools", "list"]) && valid_build_options(tool, workers)
}

/// 📋️ Answers the native inventory route without executing, fetching or provisioning tools.
pub fn show_fast_tools_list(args: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    if !is_list(args, &env) { return None; }
    let start = version::start_directory(&env).ok()?;
    let root = match version::required_root(&start) {
        Ok(root) => root,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    Some(match inventory(root, args, &env, &mut io::stdout().lock()) {
        Ok(()) => 0,
        Err(InventoryError::Output(error)) if error.kind() == io::ErrorKind::BrokenPipe => 0,
        Err(InventoryError::Output(error)) => { eprintln!("{error}"); 1 }
        Err(InventoryError::Registry(error)) => { eprintln!("{error}"); 2 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_registry_that_differs_from_the_compiled_one_is_a_newer_registry_and_not_a_broken_one() {
        let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let workspace = artifacts.join(format!("tool-newer-{}", std::process::id()));
        let file = workspace.join(REGISTRY_PATH);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, REGISTRY).unwrap();
        assert!(matches!(observe_registry(&workspace, None), inventory_registry::ExecutionObservation::Trusted(_)));
        let mut newer: Value = serde_json::from_str(REGISTRY).unwrap();
        newer["tools"][0]["capacity"] = json!({"rules": [{"command": "x", "lightExempt": true}]});
        fs::write(&file, newer.to_string()).unwrap();
        assert!(matches!(observe_registry(&workspace, None), inventory_registry::ExecutionObservation::Changed));
        fs::write(&file, "{ not json").unwrap();
        assert!(matches!(observe_registry(&workspace, None), inventory_registry::ExecutionObservation::Unavailable), "unreadable stays a repair case");
        fs::remove_file(&file).unwrap();
        assert!(matches!(observe_registry(&workspace, None), inventory_registry::ExecutionObservation::Unavailable), "missing stays a repair case");
        let _ = fs::remove_dir_all(&workspace);
    }

    #[test]
    fn execution_policy_checks_the_live_file_on_every_request() {
        let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let workspace = artifacts.join(format!("tool-policy-{}", std::process::id()));
        let file = workspace.join(REGISTRY_PATH);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, REGISTRY).unwrap();
        let first = trusted_registry(&workspace).unwrap();
        fs::write(&file, "{}").unwrap();
        assert!(trusted_registry(&workspace).is_none());
        fs::remove_file(&file).unwrap();
        assert!(trusted_registry(&workspace).is_none());
        fs::write(&file, REGISTRY).unwrap();
        assert!(std::ptr::eq(first, trusted_registry(&workspace).unwrap()));
        fs::remove_dir_all(workspace).unwrap();
    }

    #[test]
    fn tools_inside_declared_state_use_their_checkout_partition() {
        let root = std::env::current_dir().unwrap();
        let state = root.join("unused").join("..");
        let env = |name: &str| (name == "SEMIO_MACHINE_STATE_DIRECTORY").then(|| path_text(&state));
        let registry = document(REGISTRY);
        let name = registry["partitions"]["tools"].as_str().unwrap();
        assert_eq!(partition(&root, name, &env), root.join(name));
    }

    #[test]
    fn interpreter_and_path_resolution_use_existing_executables() {
        let registry = document(REGISTRY);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(7).unwrap();
        let launcher = version::registry(root).unwrap();
        let protocol = version::language_protocol(root, &launcher).unwrap();
        assert_eq!(version::language(&protocol, array(&registry["languages"]), &["--language=de".into()], &|_| None, Vec::new).unwrap(), "de");
        let command = std::env::current_exe().unwrap();
        let env = |name: &str| (name == "SEMIO_TOOL_GIT").then(|| path_text(&command));
        let mut report = Vec::new();
        inventory(root, &["--json".into(), "--language=en".into()], &env, &mut report).unwrap();
        let rows: Value = serde_json::from_slice(&report).unwrap();
        let git = array(&rows).iter().find(|entry| entry["id"] == "git").unwrap();
        assert_eq!(git["source"], "environment");
        assert_eq!(git["command"], path_text(&command));
        assert_eq!(git["tried"], json!(["SEMIO_TOOL_GIT"]));
        assert_eq!(show_fast_tools_list(&["tools".into(), "exec".into(), "--".into(), "list".into()]), None);
        assert_eq!(show_fast_tools_list(&["tools".into(), "list".into(), "--help".into()]), None);
        let vectors: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/build-owner.json")).unwrap();
        for row in array(&vectors).iter().filter(|row| row["owner"] == "tools") {
            let args = array(&row["args"]).iter().map(|value| text(value).to_owned()).collect::<Vec<_>>();
            assert!(is_list(&args, &|_| None), "{args:?}");
        }
        assert!(is_list(&["--tool=bazel".into(), "tools".into(), "list".into()], &|_| None));
        assert!(!is_list(&["tools".into(), "list".into(), "--tool=unknown".into()], &|_| None));
    }
}
