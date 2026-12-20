//! 🔖️ Read-only native launcher, runtime and implementation version reporting, and the launcher context every native command resolves first: the bound repository, the registry, the languages, the runtime stores and the cancellation observation.

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

#[path = "../../../🚀️launcher/🗂️registry/🦀️.rs"]
pub mod registry;

#[cfg(unix)]
#[path = "📣️interrupt/🦀️.rs"]
mod interrupt;
#[cfg(unix)]
pub use interrupt::Interrupt as PreparationInterrupt;
#[cfg(windows)]
pub use semio_framework_process_owned_child::windows_child::ConsoleInterruptGuard as PreparationInterrupt;

static SELECTED_REPOSITORY: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// 🪢️ Binds the canonical repository selected at process startup.
pub fn bind_repository(path: &Path) {
    SELECTED_REPOSITORY.set(path.to_path_buf()).expect("one public repository selector");
}

/// 🧭️ The repository bound at process startup, if any.
pub fn selected_repository() -> Option<&'static Path> {
    SELECTED_REPOSITORY.get().map(PathBuf::as_path)
}

/// 🛑️ Temporarily observes a terminal cancellation while an in-process command waits.
pub fn observe_cancellation() -> Option<impl Fn() -> bool + Send + Sync> {
    let interrupt = PreparationInterrupt::new()?;
    Some(move || interrupt.interrupted())
}

/// 🔌️ The store gate with its bilingual skip notice.
pub mod store_gate {
    pub use semio_framework_store_gate::{deadline, probe, probe_observed, read_bounded, read_observed};

    pub fn skip(access: &str) -> serde_json::Value {
        let text = |language| semio_framework_store_gate::skip_text(access, language);
        serde_json::json!({"access":access,"en":text("en"),"de":text("de")})
    }
}

pub const REGISTRY_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";

pub mod build_options;

/// 🧭️ Whether a build-level option takes a value.
pub fn build_value_option(flag: &str) -> bool {
    build_options::BuildValueOption::named(flag).is_some()
}

/// 🧭️ The index of the first word of an argument list that is not a build-level option.
pub fn build_operation_index(argv: &[String]) -> Option<usize> {
    let mut args = argv.iter().enumerate();
    while let Some((index, word)) = args.next() {
        let (flag, value) = word.split_once('=').map_or((word.as_str(), None), |(key, value)| (key, Some(value)));
        if build_value_option(flag) {
            if value.is_none() { args.next()?; }
        } else if flag != "--service" || value.is_none() {
            return Some(index);
        }
    }
    None
}

/// 🚫️ Refuses the former lease spelling before any native or script selection.
pub fn legacy_cache_lease_v1(args: &[String]) -> bool {
    let Some(mut at) = build_operation_index(args) else { return false; };
    if args[at] == "build" { let Some(next) = build_operation_index(&args[at+1..]) else { return false; }; at += next+1; }
    if args[at] != "cache" { return false; }
    let tail = &args[at+1..];
    build_operation_index(tail).is_some_and(|command| tail[command] == "gc" && tail[command+1..].iter().any(|word| word == "--lease" || word.starts_with("--lease=")))
}

/// 🧷️ The width of the global prefix option at the start of an argument list and whether it selects the repository.
pub fn port_prefix_option<T: AsRef<std::ffi::OsStr>>(argv: &[T]) -> Option<(bool, usize)> {
    let first = argv.first()?.as_ref().as_encoded_bytes();
    match first {
        b"--repo" | b"--language" if argv.len() >= 2 => Some((first == b"--repo", 2)),
        value if value.starts_with(b"--repo=") => Some((true, 1)),
        value if value.starts_with(b"--language=") => Some((false, 1)),
        _ => None,
    }
}

/// 🧾️ The command words after the global prefix options (`--repo`, `--language`), by the same grammar the parser uses.
pub fn command_words(argv: &[String]) -> &[String] {
    let mut prefix = 0;
    while let Some((_, width)) = port_prefix_option(&argv[prefix..]) { prefix += width; }
    &argv[prefix..]
}

/// 📍️ Locates the registered operation through the public build prefix.
pub fn native_build_operation_index(argv: &[String]) -> Option<usize> {
    let index = build_operation_index(argv)?;
    if argv[index] == "build" { return Some(index + 1 + build_operation_index(&argv[index + 1..])?); }
    Some(index)
}

/// 🗂️ The launcher registry document when its runtime is supported on this host.
pub fn native_registry(root: &Path) -> Option<Value> {
    let registry = registry::load(&root.join(REGISTRY_PATH)).ok()?;
    registry.supported.then_some(registry.document)
}

/// 🗂️ Whether every selector and environment variable the runtime cache reads is valid text.
pub fn runtime_environment_supported(cache: &Value) -> bool {
    let selectors = ["runtimeEnvironment", "environment", "mirrorEnvironment"].into_iter()
        .filter_map(|field| cache[field].as_str());
    selectors.chain(["SEMIO_MACHINE_STATE_DIRECTORY", "HOME", "XDG_CACHE_HOME", "LOCALAPPDATA",
        "SEMIO_FLEET_STORE_ROOT", "SEMIO_FLEET_FETCH", "CARGO_NET_OFFLINE"])
        .all(|name| std::env::var_os(name).is_none_or(|value| value.to_str().is_some()))
}
const VERSION: &str = "1.1.0";
const CONTRACT: i64 = 1;
const BUILTIN_LANGUAGES: [&str; 2] = ["en", "de"];
pub type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;

fn array(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

use semio_framework_runtime_language::expand;

fn bilingual(english: &str, german: &str, values: &[(&str, &str)]) -> String {
    expand(&format!("{english}\n{german}"), values)
}

fn launcher_line(language: &str) -> String {
    match language {
        "de" => format!("repo Launcher {VERSION} (Vertrag {CONTRACT})"),
        _ => format!("repo launcher {VERSION} (contract {CONTRACT})"),
    }
}

fn no_repository() -> Vec<String> {
    BUILTIN_LANGUAGES.into_iter().map(launcher_line).chain([
        "no repository here: runtime and implementation versions need a checkout".to_string(),
        "kein Repository hier: Laufzeit- und Implementierungsversion brauchen einen Checkout".to_string(),
    ]).collect()
}

pub fn start_directory(env: Environment<'_>) -> io::Result<PathBuf> {
    if let Some(selected) = selected_repository() { return Ok(selected.to_path_buf()); }
    let path = ["SEMIO_WORKSPACE_ROOT", "REPO_ROOT"].into_iter()
        .filter_map(env).find(|value| !value.trim().is_empty())
        .map_or_else(std::env::current_dir, |value| std::path::absolute(value.trim()))?;
    let mut resolved = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => { resolved.pop(); }
            part => resolved.push(part),
        }
    }
    Ok(resolved)
}

fn plain_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file())
}

pub fn paired_root(start: &Path) -> Result<Option<&Path>, String> {
    let depth = if selected_repository() == Some(start) { 1 } else { 32 };
    for directory in start.ancestors().take(depth) {
        let package = directory.join("package.json");
        if !plain_file(&directory.join("📋️project.json")) || !plain_file(&package) {
            continue;
        }
        let file = package.to_string_lossy();
        let bytes = fs::read(&package).map_err(|_| bilingual("The file {file} cannot be read.", "Die Datei {file} ist nicht lesbar.", &[("file", &file)]))?;
        let value: Value = serde_json::from_slice(&bytes).ok().filter(|value: &Value| value.is_object() || value.is_null())
            .ok_or_else(|| bilingual("The file {file} is not valid JSON.", "Die Datei {file} ist kein gültiges JSON.", &[("file", &file)]))?;
        if value["workspaces"].is_object() || value["workspaces"].is_array() {
            return Ok(Some(directory));
        }
    }
    Ok(None)
}

pub fn required_root(start: &Path) -> Result<&Path, String> {
    paired_root(start)?.ok_or_else(|| format!("No repository found: {0} and its parents lack a paired package.json (with workspaces) and 📋️project.json. Run repo inside a checkout, or set SEMIO_WORKSPACE_ROOT.\nKein Repository gefunden: {0} und seine übergeordneten Ordner haben kein gepaartes package.json (mit workspaces) und 📋️project.json. Starte repo in einem Checkout oder setze SEMIO_WORKSPACE_ROOT.", start.display()))
}

pub fn registry(root: &Path) -> Result<Value, String> {
    registry::validated(&root.join(REGISTRY_PATH))
}

pub fn language<'a>(protocol: &Value, offered: &'a [Value], args: &[String], env: Environment<'_>, system: impl FnOnce() -> Vec<String>) -> Result<&'a str, String> {
    let exact = |value: &str| offered.iter().map(text).find(|language| !language.is_empty() && *language == value);
    let subtag = |value: &str| exact(value.trim().to_ascii_lowercase().split(|character| text(&protocol["subtagSeparators"]).contains(character)).next().unwrap_or_default());
    let refuse = |kind, value, name| {
        let choice = offered.iter().map(text).collect::<Vec<_>>().join("|");
        offered.iter().map(|locale| {
            let row = &protocol["refusal"][kind];
            let template = row[text(locale)].as_str().unwrap_or_else(|| text(&row["en"]));
            expand(template, &[("choice", &choice), ("value", value), ("name", name)])
        }).collect::<Vec<_>>().join("\n")
    };
    let flag = text(&protocol["flag"]);
    let prefix = format!("{flag}=");
    let mut args = args.iter().map(String::as_str).take_while(|argument| *argument != text(&protocol["argumentsEnd"]));
    let mut explicit = None;
    while let Some(argument) = args.next() {
        if argument == flag {
            explicit = Some(args.next().unwrap_or_default());
        } else if let Some(value) = argument.strip_prefix(&prefix) {
            explicit = Some(value);
        }
    }
    if let Some(value) = explicit {
        return exact(value).ok_or_else(|| refuse("flag", value, flag));
    }
    let variable = text(&protocol["explicitVariable"]);
    if let Some(value) = env(variable).filter(|value| !value.is_empty()) {
        return subtag(&value).ok_or_else(|| refuse("variable", &value, variable));
    }
    if let Some(selected) = env(text(&protocol["preferenceListVariable"]))
        .and_then(|value| value.split(text(&protocol["preferenceListSeparator"])).find_map(subtag)) {
        return Ok(selected);
    }
    if let Some(selected) = array(&protocol["environmentOrder"]).iter().map(text).filter_map(env)
        .find(|value| !value.is_empty()).and_then(|value| subtag(&value)) {
        return Ok(selected);
    }
    system().iter().find_map(|value| subtag(value)).ok_or_else(|| refuse("none", "", ""))
}

pub use semio_framework_runtime_language::system_languages;

#[derive(Debug)]
pub enum StoreError {
    Unsupported { platform: &'static str, arch: &'static str, libc: &'static str },
    Cache(&'static str),
}

fn user_cache(env: Environment<'_>) -> Result<PathBuf, StoreError> {
    let path = |name| env(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        path("LOCALAPPDATA").ok_or(StoreError::Cache("%LocalAppData% is not defined"))
    } else if cfg!(target_os = "macos") {
        Ok(path("HOME").ok_or(StoreError::Cache("$HOME is not defined"))?.join("Library/Caches"))
    } else if let Some(cache) = path("XDG_CACHE_HOME") {
        cache.is_absolute().then_some(cache).ok_or(StoreError::Cache("path in $XDG_CACHE_HOME is relative"))
    } else {
        Ok(path("HOME").ok_or(StoreError::Cache("neither $XDG_CACHE_HOME nor $HOME are defined"))?.join(".cache"))
    }
}

pub fn runtime_location(root: &Path, cache: &Value, name: &str, runtime: &Value, env: Environment<'_>) -> io::Result<Option<PathBuf>> {
    match runtime_stores(root, cache, name, runtime, env) {
        Ok(stores) => stores.locate(false, None),
        Err(_) => Ok(None),
    }
}

pub fn observation_error(registry:&Value, language:&str, error:&io::Error)->String {
    if error.kind()==io::ErrorKind::TimedOut { text(&registry["messages"]["runtimeObservationTimeout"][language]).to_owned() }
    else { expand(text(&registry["messages"]["unexpected"][language]),&[("reason",&error.to_string())]) }
}

pub struct RuntimeStores<'a> {
    pub tools: PathBuf,
    pub user: PathBuf,
    pub archive: &'a str,
    pub executable: &'a str,
    pub distribution: &'a Value,
    pub maximum_extracted_bytes: u64,
}

pub fn runtime_stores<'a>(root: &Path, cache: &Value, name: &str, runtime: &'a Value, env: Environment<'_>) -> Result<RuntimeStores<'a>, StoreError> {
    let platform = match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other };
    let arch = match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", other => other };
    let musl = cfg!(target_os = "linux") && fs::read_dir("/lib").into_iter().flatten().filter_map(Result::ok)
        .any(|entry| entry.file_name().to_str().is_some_and(|name| name.starts_with("ld-musl-") && name.ends_with(".so.1")));
    let libc = if musl { "musl" } else { "gnu" };
    let distribution = array(&runtime["distributions"]).iter().find(|row| row["platform"] == platform && row["arch"] == arch && (row["libc"] == "any" || row["libc"] == libc))
        .ok_or(StoreError::Unsupported { platform, arch, libc: if musl { "/musl" } else { "" } })?;
    let archive = text(&distribution["sha256"]);
    let executable = text(&runtime["executable"][if cfg!(windows) { "windows" } else { "unix" }]);
    let user = if let Some(cache) = env(text(&cache["environment"])).filter(|value| !value.is_empty()) { PathBuf::from(cache) }
        else { user_cache(env)?.join(array(&cache["user"]).iter().map(text).collect::<PathBuf>()) };
    let user = if user.is_absolute() { user } else {
        std::path::absolute(user).map_err(|_| StoreError::Cache("the current directory is unavailable"))?
    };
    let tools = machine_state::path(root, array(&cache["toolsPartition"]).iter().map(text), env);
    Ok(RuntimeStores {
        tools: tools.join(name).join(archive),
        user: user.join(name).join(archive),
        archive,
        executable,
        maximum_extracted_bytes: runtime["download"]["maximumExtractedBytes"].as_u64().unwrap_or(0),
        distribution,
    })
}

impl RuntimeStores<'_> {
    pub fn locate(&self, warm: bool, cancelled:Option<&dyn Fn()->bool>) -> io::Result<Option<PathBuf>> {
        let mut stores = [self.tools.clone(), self.user.clone()];
        if warm || cfg!(windows) { stores.swap(0, 1); }
        let candidate_count = if warm && cfg!(windows) { 1 } else { stores.len() };
        let executable=self.executable.to_owned();
        let archive=self.archive.to_owned();
        let maximum=self.maximum_extracted_bytes;
        semio_framework_store_gate::read_with_deadline(semio_framework_store_gate::deadline(),cancelled,move || {
            stores.into_iter().take(candidate_count).find_map(|directory| {
                let path=directory.join(&executable);
                let info=fs::symlink_metadata(&path).ok().filter(|info|info.is_file())?;
                if info.len()==0||info.len()>maximum{return None;}
                #[cfg(unix)]
                if std::os::unix::fs::PermissionsExt::mode(&info.permissions())&0o100==0{return None;}
                let receipt_path=directory.join(".toolchain.json");
                use semio_framework_repo_launcher_workspaces::{allowed_path,bounded_file};
                if warm && (!path.is_absolute()||!allowed_path(&path)){return None;}
                let receipt:Value=serde_json::from_slice(&bounded_file(&receipt_path,8192)?).ok()?;
                let bytes=match receipt.get("bytes"){None|Some(Value::Null)=>0,Some(value)=>value.as_u64()?};
                (receipt["archive"]==archive&&(bytes==0||bytes==info.len())).then_some(path)
            })
        })
    }
}

fn version_lines(root: &Path, registry: &Value, protocol: &Value, args: &[String], env: Environment<'_>, system: impl FnOnce() -> Vec<String>) -> Result<Vec<String>, String> {
    let language = language(protocol, array(&registry["languages"]), args, env, system)?;
    let messages = &registry["messages"];
    let mut lines = vec![launcher_line(language)];
    let selected = text(&registry["selected"]);
    let mut runtimes = BTreeSet::from([selected]);
    if let Some(entries) = registry["implementation"]["entries"].as_object() {
        runtimes.extend(entries.values().map(|entry| entry["runtime"].as_str().filter(|name| !name.is_empty()).unwrap_or(selected)));
    }
    for name in runtimes {
        let runtime = &registry["runtimes"][name];
        let version = text(&runtime["version"]);
        let installed = runtime_location(root, &registry["cache"], name, runtime, env).map_err(|error| observation_error(registry,language,&error))?;
        let path = installed.as_ref().map(|path| path.to_string_lossy()).unwrap_or_default();
        let key = if installed.is_some() { "versionRuntimeReady" } else { "versionRuntimeAbsent" };
        lines.push(expand(text(&messages[key][language]), &[("runtime", name), ("version", version), ("path", &path)]));
    }
    let implementation = &registry["implementation"]["version"];
    let source = text(&implementation["file"]);
    let document = json(&root.join(source));
    let version = document.as_ref().map(|value| text(&value[text(&implementation["key"])])).filter(|value| !value.is_empty());
    let key = if version.is_some() { "versionImplementation" } else { "versionImplementationUnknown" };
    lines.push(expand(text(&messages[key][language]), &[("source", source), ("version", version.unwrap_or_default())]));
    Ok(lines)
}

pub fn language_protocol(root: &Path, registry: &Value) -> Result<Value, String> {
    let path = text(&registry["language"]["protocol"]);
    json(&root.join(path)).filter(|protocol| {
        ["flag", "argumentsEnd", "explicitVariable", "preferenceListSeparator", "subtagSeparators"].into_iter().all(|key| !text(&protocol[key]).is_empty())
            && !array(&protocol["environmentOrder"]).is_empty() && protocol["refusal"].as_object().is_some_and(|row| !row.is_empty())
    }).ok_or_else(|| bilingual("The language protocol {path} cannot be used.", "Das Sprachprotokoll {path} ist nicht verwendbar.", &[("path", path)]))
}

fn report(args: &[String], env: Environment<'_>) -> Result<Vec<String>, String> {
    let start = start_directory(env).map_err(|error| bilingual("Unexpected error: {reason}", "Unerwarteter Fehler: {reason}", &[("reason", &error.to_string())]))?;
    let Some(root) = paired_root(&start)? else { return Ok(no_repository()) };
    let registry = registry(root)?;
    report_at(root, &registry, args, env)
}

fn report_at(root: &Path, registry: &Value, args: &[String], env: Environment<'_>) -> Result<Vec<String>, String> {
    let protocol = language_protocol(root, registry)?;
    version_lines(root, registry, &protocol, args, env, system_languages)
}

fn print_report(report: Result<Vec<String>, String>) -> i32 {
    match report {
        Ok(lines) => { let _ = writeln!(io::stdout().lock(), "{}", lines.join("\n")); 0 }
        Err(error) => { let _ = writeln!(io::stderr().lock(), "{error}"); 2 }
    }
}

/// 🔖 Reports the version of the registered build entry using its checkout and language options.
pub fn show_build_version(root: &Path, registry: &Value, args: &[String], env: Environment<'_>) -> i32 {
    print_report(report_at(root, registry, args, env))
}

fn version_requested(args: &[String]) -> bool {
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        match word {
            "--version" | "-V" => return true,
            "--language" if words.next().is_some_and(|value| !value.is_empty() && !value.starts_with('-')) => {}
            _ if word.strip_prefix("--language=").is_some_and(|value| !value.is_empty() && !value.starts_with('-')) => {}
            _ => return false,
        }
    }
    false
}

/// 🛎️ Answers a version request using the global language selection.
pub fn show_fast_version(args: &[String]) -> Option<i32> {
    if !version_requested(args) { return None; }
    Some(print_report(report(args, &|name| std::env::var(name).ok())))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod store_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn version_flags_follow_the_global_language_prefix() {
        let cases: Value = serde_json::from_str(include_str!("../../../🚀️launcher/🧪️tests/🔖️version-contract/flags.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let args = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
            assert_eq!(version_requested(&args), row["version"].as_bool().unwrap(), "{args:?}");
        }
    }

    fn fixture() -> Value {
        serde_json::from_str(include_str!("../../../🚀️launcher/🧪️tests/🔖️version-contract/🔣️.json")).unwrap()
    }

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let root = base.join(format!("version-{nonce:x}"));
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn runtime_partition_uses_the_machine_state_character_budget() {
        let cases: Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/routing.json")).unwrap();
        let registry: Value = serde_json::from_str(include_str!("../../../🚀️launcher/🗂️registry/🔣️.json")).unwrap();
        let absolute = std::env::temp_dir();
        let volume = absolute.ancestors().last().unwrap();
        let prefix = volume.join("s");
        let base = prefix.to_str().unwrap();
        for row in cases.as_array().unwrap().iter().filter(|row| row["stateLength"].is_number()) {
            let length = row["stateLength"].as_u64().unwrap() as usize;
            let state = format!("{base}{}🌍","é".repeat(length-base.encode_utf16().count()-2));
            let env = |name:&str| match name {
                "SEMIO_MACHINE_STATE_DIRECTORY" => Some(state.clone()),
                "SEMIO_RUNTIME_CACHE" => Some(volume.join("user").to_string_lossy().into_owned()),
                _ => None,
            };
            let root = volume.join("checkout");
            let stores = runtime_stores(&root,&registry["cache"],"bun",&registry["runtimes"]["bun"],&env).unwrap();
            let expected = if row["expected"].as_str().unwrap().starts_with("$state") { PathBuf::from(&state) } else { root.join(".cache") };
            assert!(stores.tools.starts_with(expected));
        }
    }

    #[test]
    fn native_version_matches_shared_report_vectors() {
        let fixture = fixture();
        assert_eq!(json!(no_repository()), fixture["missingRepository"]);
        let mut registry: Value = serde_json::from_str(include_str!("../../../🚀️launcher/🗂️registry/🔣️.json")).unwrap();
        let protocol: Value = serde_json::from_str(semio_framework_runtime_language::PROTOCOL).unwrap();
        registry["implementation"]["version"]["file"] = json!("version.json");
        let runtime = &registry["runtimes"]["bun"];
        for case in array(&fixture["cases"]) {
            let workspace = Scratch::new();
            let cache = workspace.0.join("cache");
            let env = |name: &str| if name == "SEMIO_RUNTIME_CACHE" { Some(cache.to_string_lossy().into_owned()) } else { case["environment"][name].as_str().map(str::to_owned) };
            if let Some(version) = case["implementation"].as_str() {
                fs::write(workspace.0.join("version.json"), json!({"version": version}).to_string()).unwrap();
            }
            if case["ready"] == true {
                for row in array(&runtime["distributions"]) {
                    let archive = text(&row["sha256"]);
                    let directory = cache.join("bun").join(archive);
                    fs::create_dir_all(&directory).unwrap();
                    let executable = directory.join(text(&runtime["executable"][if cfg!(windows) { "windows" } else { "unix" }]));
                    fs::write(&executable, "runtime").unwrap();
                    #[cfg(unix)]
                    fs::set_permissions(executable, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
                    fs::write(directory.join(".toolchain.json"), json!({"archive": archive, "bytes": 7}).to_string()).unwrap();
                }
            }
            let path = runtime_location(&workspace.0, &registry["cache"], "bun", runtime, &env).unwrap();
            assert_eq!(path.is_some(), case["ready"] == true);
            let values = [("runtimeVersion", text(&runtime["version"])), ("source", "version.json")];
            let executable = path.as_ref().map(|path| path.to_string_lossy()).unwrap_or_default();
            let expected: Vec<_> = array(&case["lines"]).iter().map(|line| expand(&expand(text(line), &values), &[("executable", &executable)])).collect();
            let args = array(&case["args"]).iter().map(|arg| text(arg).to_owned()).collect::<Vec<_>>();
            assert_eq!(version_lines(&workspace.0, &registry, &protocol, &args, &env, Vec::new).unwrap(), expected);
        }
    }

    #[test]
    fn version_root_uses_environment_precedence_and_nearest_paired_markers() {
        let outer = Scratch::new();
        let inner = outer.0.join("inner");
        fs::create_dir(&inner).unwrap();
        for directory in [&outer.0, &inner] {
            fs::write(directory.join("package.json"), r#"{"workspaces":[]}"#).unwrap();
            fs::write(directory.join("📋️project.json"), "{}").unwrap();
        }
        let env = |name: &str| match name {
            "SEMIO_WORKSPACE_ROOT" => Some(inner.join("below").to_string_lossy().into_owned()),
            "REPO_ROOT" => Some(outer.0.to_string_lossy().into_owned()),
            _ => None,
        };
        assert_eq!(paired_root(&start_directory(&env).unwrap()).unwrap(), Some(inner.as_path()));
        fs::remove_file(inner.join("📋️project.json")).unwrap();
        assert_eq!(paired_root(&start_directory(&env).unwrap()).unwrap(), Some(outer.0.as_path()));
        assert_eq!(show_fast_version(&["tools".into(), "exec".into(), "--".into(), "-V".into()]), None);
    }
}
