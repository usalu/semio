//! 🧰️ Read-only inventory of the authored tool registry and this workspace's tool installations.

use super::version;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const REGISTRY_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json";
const REGISTRY: &str = inventory_registry::SOURCE;
const TOOLCHAINS: &str = include_str!("../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json");
const NATIVE_COMPILER: &str = include_str!("../../../../../../🔨️modules/🏃️process/🧰️tools/🛠️native-compiler/🧬️schema/🔣️.json");
const BACKENDS: &str = include_str!("../../../📚️library/🏗️build/🔌️backends/📋️registry/🔣️.json");

#[path = "../../../../../../🔨️modules/🏃️process/🧰️tools/📖️registry/🦀️.rs"]
mod inventory_registry;

#[path = "📌️pin/🦀️.rs"]
mod pin;

#[path = "🚀️exec/🦀️.rs"]
mod exec;
pub use exec::try_light_exec;
pub(crate) use exec::{prepare_light_probe,prepare_inherited_tool,prepare_admitted_go_test};

fn array(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
fn path_text(path: &Path) -> String { path.to_string_lossy().into_owned() }
fn document(source: &str) -> Value { serde_json::from_str(source).expect("authored tool declaration") }

fn executable(path: &Path) -> bool {
    if !path.is_file() { return false; }
    #[cfg(unix)]
    {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        unsafe extern "C" { fn access(path: *const std::ffi::c_char, mode: std::ffi::c_int) -> std::ffi::c_int; }
        CString::new(path.as_os_str().as_bytes()).is_ok_and(|path| unsafe { access(path.as_ptr(), 1) == 0 })
    }
    #[cfg(not(unix))]
    true
}

fn directory_names(path: &Path) -> Vec<String> {
    fs::read_dir(path).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok()).collect()
}

#[derive(Default)]
struct Command {
    path: String,
    prefix: Vec<String>,
    suffix: Vec<String>,
}

impl Command {
    fn new(path: &Path) -> Self { Self { path: path_text(path), ..Self::default() } }
}

struct Resolution {
    command: Option<Command>,
    source: String,
    tried: Vec<String>,
    pin: Value,
}

struct Host<'a> {
    pins: std::cell::RefCell<pin::Sources>,
    root: &'a Path,
    registry: &'a Value,
    platform: &'a str,
    arch: &'a str,
    runtime: Option<Command>,
    env: version::Environment<'a>,
}

impl Host<'_> {
    fn home(&self) -> PathBuf {
        [if self.platform == "win32" { "USERPROFILE" } else { "HOME" }, "HOME"].into_iter()
            .filter_map(self.env).find(|value| !value.is_empty()).map(PathBuf::from).or_else(std::env::home_dir).unwrap_or_default()
    }

    fn partition(&self, name: &str) -> PathBuf {
        super::machine_state::path(self.root, [self.registry["partitions"][name].as_str().unwrap_or(name)], self.env)
    }

    fn path_entries(&self) -> Vec<PathBuf> {
        (self.env)("PATH").or_else(|| (self.env)("Path")).into_iter()
            .flat_map(|path| std::env::split_paths(&path).filter(|path| !path.as_os_str().is_empty()).collect::<Vec<_>>()).collect()
    }

    fn with_suffix(&self, path: &Path) -> Option<Command> {
        if executable(path) { return Some(Command::new(path)); }
        if self.platform != "win32" { return None; }
        let path = path_text(path);
        let extensions = (self.env)("PATHEXT").unwrap_or_else(|| ".EXE;.CMD;.BAT".into());
        extensions.split(';').filter(|suffix| !suffix.is_empty()).map(|suffix| PathBuf::from(format!("{path}{}", suffix.to_lowercase())))
            .find(|path| executable(path)).map(|path| Command::new(&path))
    }

    fn package_roots(&self) -> Vec<PathBuf> {
        array(&self.registry["packageRoots"]).iter().flat_map(|root| {
            let original = self.root.join(text(root));
            let Some((head, tail)) = text(root).split_once("/*") else { return vec![original] };
            let resolved = self.root.join(head);
            directory_names(&resolved).into_iter().map(|name| resolved.join(name).join(tail.trim_start_matches('/'))).collect()
        }).collect()
    }

    fn python(&self, interpreter: &str) -> Option<PathBuf> {
        static DECLARATION: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| document(TOOLCHAINS));
        let python = &DECLARATION["python"];
        let series = text(&python["interpreters"][interpreter]["series"]);
        let host = format!("{}-{}", self.platform, self.arch);
        let distribution = array(&python["cpython"]["series"][series]["distributions"]).iter().find(|row| row["host"] == host)?;
        let mut path = self.partition("tools").join(text(&python["layout"]["interpreters"])).join(text(&distribution["directory"]));
        if distribution["binaryDirectory"] != "." { path.push(text(&distribution["binaryDirectory"])); }
        Some(path.join(text(array(&distribution["binaries"]).first()?)))
    }

    fn native_compiler(&self) -> Option<Command> {
        if self.platform != "linux" { return None; }
        static DECLARATION: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| document(NATIVE_COMPILER));
        let policy = &DECLARATION["definitions"]["Protocol"]["const"];
        if array(&policy["explicitEnvironment"]).iter().any(|name| (self.env)(text(name)).is_some()) {
            return None;
        }
        let machine = policy["architectures"][self.arch].as_str()?;
        if self.path_entries().iter().any(|directory| ["cc", "gcc", "clang"].into_iter().any(|name| executable(&directory.join(name)))) {
            return None;
        }
        let library = PathBuf::from(text(&policy["libraryDirectory"]));
        for base in [self.home().join(".local/share/flatpak/runtime"), PathBuf::from("/var/lib/flatpak/runtime")] {
            let base = base.join(text(&policy["sdk"])).join(machine);
            let branches = directory_names(&base);
            if branches.len() as u64 > policy["maximumBranches"].as_u64().unwrap_or(0) { continue; }
            let version = |name: &str| name.split_once('.').and_then(|(major, minor)| Some((major.parse::<u32>().ok()?, minor.parse::<u32>().ok()?)));
            let mut versions: Vec<_> = branches.iter().filter_map(|name| version(name).map(|version| (version, name))).collect();
            versions.sort_by_key(|(version, _)| std::cmp::Reverse(*version));
            for (_, branch) in versions {
                let path = base.join(branch).join("active/files/bin").join(text(&policy["compiler"]));
                if !executable(&path) { continue; }
                let canonical = path.canonicalize().ok()?;
                let root = canonical.parent()?.parent()?;
                let library = [library.clone(), library.join(format!("{machine}-linux-gnu"))].into_iter()
                    .find(|candidate| candidate.join("libc.so").exists()).unwrap_or_else(|| library.clone());
                return Some(Command { path: path_text(&canonical), prefix: Vec::new(), suffix: vec![
                    format!("-B{}", text(&policy["linkerDirectory"])), format!("-L{}", library.display()),
                    format!("-isystem{}", root.join("include").display()), format!("-isystem{}", root.join("include").join(format!("{machine}-linux-gnu")).display()),
                ] });
            }
        }
        None
    }

    fn via(&self, name: &str, depth: usize) -> Option<Command> {
        if depth > 4 { return None; }
        let entry = array(&self.registry["tools"]).iter().find(|entry| entry["id"] == name)?;
        self.resolve(entry, depth + 1).command
    }

    fn locate(&self, entry: &Value, rule: &Value, pin: &Value, tried: &mut Vec<String>, depth: usize, secondary: Option<&str>) -> Option<Command> {
        let id = text(&entry["id"]);
        let primary = text(&entry["commands"][0]);
        match text(&rule["kind"]) {
            "environment" => {
                let name = text(&rule["name"]);
                tried.push(name.into());
                let path = (self.env)(name).or_else(|| (self.env)(&format!("SEMIO_TOOL_{}", id.to_ascii_uppercase().replace('-', "_"))))?;
                (!path.is_empty() && Path::new(&path).exists()).then_some(Command { path, ..Command::default() })
            }
            "runtime" => {
                tried.push("runtime".into());
                let runtime = self.runtime.as_ref()?;
                let filename = Path::new(&runtime.path).file_name()?.to_str()?;
                let name = filename.strip_suffix(".exe").unwrap_or(filename);
                array(&entry["commands"]).iter().any(|command| command == name).then(|| Command::new(Path::new(&runtime.path)))
            }
            "provisioned" => {
                let host = format!("{}-{}", self.platform, self.arch);
                let digest = array(&pin["digests"]).iter().find(|row| {
                    (row["platform"] == self.platform || row["platform"] == "any")
                        && (row["architecture"] == self.arch || row["architecture"] == "any")
                        && pin::matches(&row["extras"], &entry["pin"]["digests"]["hostExtras"])
                });
                let mut directory = self.partition(text(&rule["partition"]));
                let mut needs_digest = false;
                for segment in array(&rule["segments"]).iter().map(text) {
                    needs_digest |= segment.contains("{sha256") || segment.contains("{extra:");
                    let name = provisioned_segment(segment, digest, text(&pin["version"]), &host);
                    if name != "." { directory.push(name); }
                }
                let executable = if let Some(name) = secondary {
                    let windows_name = format!("{name}.exe");
                    let binaries = array(&digest?["extras"]["binaries"]);
                    binaries.iter().any(|row| row == name || row == &windows_name).then_some(name)?
                } else {
                    text(&rule["executable"])
                };
                let path = directory.join(executable);
                tried.push(path_text(&path));
                (!needs_digest || digest.is_some()).then(|| self.with_suffix(&path)).flatten()
            }
            "managed-python" => {
                let path = self.python(text(&rule["interpreter"]))?;
                tried.push(path_text(&path));
                path.exists().then(|| Command::new(&path))
            }
            "package-script" | "script" => {
                let paths = if rule["kind"] == "script" { vec![self.root.join(text(&rule["path"]))] }
                    else { self.package_roots().into_iter().map(|root| root.join(text(&rule["package"])).join(text(&rule["script"]))).collect() };
                let via = self.via(text(&rule["via"]), depth);
                for path in paths {
                    tried.push(path_text(&path));
                    if let Some(mut found) = via.as_ref().filter(|_| path.exists()).map(|command| Command { path: command.path.clone(), prefix: command.prefix.clone(), suffix: Vec::new() }) {
                        found.prefix.push(path_text(&path));
                        found.prefix.extend(array(&rule["prefix"]).iter().map(|value| text(value).to_owned()));
                        return Some(found);
                    }
                }
                None
            }
            "native-compiler" => {
                tried.push("installed native compiler SDK".into());
                self.native_compiler()
            }
            "path" => {
                tried.push(format!("PATH {primary}"));
                let directories = self.path_entries().into_iter().chain(array(&rule["directories"]).iter().map(|path| match text(path) {
                    "~" => self.home(),
                    path => path.strip_prefix("~/").map_or_else(|| PathBuf::from(path), |tail| self.home().join(tail)),
                }));
                let names = secondary.map_or_else(|| rule["names"].as_array().map_or_else(|| vec![primary], |rows| rows.iter().map(text).collect()), |name| vec![name]);
                directories.flat_map(|directory| names.iter().map(move |name| directory.join(name))).find_map(|path| self.with_suffix(&path))
            }
            _ => None,
        }
    }

    fn resolve(&self, entry: &Value, depth: usize) -> Resolution {
        self.resolve_command(entry, depth, None)
    }

    fn resolve_command(&self, entry: &Value, depth: usize, requested: Option<&str>) -> Resolution {
        let pin = pin::read(&entry["pin"], self.root, &mut self.pins.borrow_mut());
        let mut result = Resolution { command: None, source: "missing".into(), tried: Vec::new(), pin };
        if !array(&entry["platforms"]).iter().any(|platform| platform == self.platform) {
            result.tried.push(format!("platform {}", self.platform));
            return result;
        }
        let secondary = requested.filter(|name| entry["commands"][0] != *name);
        if let Some(invocation) = secondary.and_then(|name| array(&entry["invocations"]).iter().find(|row| row["command"] == name)) {
            let mut primary = self.resolve(entry, depth);
            if let Some(command) = &mut primary.command { command.prefix.extend(array(&invocation["prefix"]).iter().map(|value| text(value).to_owned())); }
            return primary;
        }
        for rule in array(&entry["locate"]) {
            if secondary.is_some() && rule["kind"] != "path" && rule["kind"] != "provisioned" { continue; }
            if let Some(command) = self.locate(entry, rule, &result.pin, &mut result.tried, depth, secondary) {
                result.command = Some(command);
                result.source = text(&rule["kind"]).into();
                break;
            }
        }
        result
    }
}

pub(crate) struct NativeProvider{pub program:PathBuf,pub version:String,pub binding:String}

fn registry_bytes(root: &Path) -> Option<Vec<u8>> {
    super::script_runtime::namespace::bounded_file(&root.join(REGISTRY_PATH), 16 << 20)
}

/// 🔒️ Admits formatting and tool summaries while supplying the compiled execution declaration.
fn execution_registry(bytes: &[u8]) -> Option<Value> {
    let compiled = document(REGISTRY);
    if bytes == REGISTRY.as_bytes() { return Some(compiled); }
    let mut live = inventory_registry::read(std::str::from_utf8(bytes).ok()?)?;
    let tools = live["tools"].as_array_mut()?;
    for (tool, original) in tools.iter_mut().zip(array(&compiled["tools"])) {
        tool["summary"] = original["summary"].clone();
    }
    (live == compiled).then_some(compiled)
}

fn trusted_registry(root: &Path) -> Option<Value> {
    execution_registry(&registry_bytes(root)?)
}

/// 📌️ Resolves an authored tool pin for plans that need no installed executable.
pub(crate) fn declared_tool_version(root:&Path,id:&str)->Option<String>{
    let registry=trusted_registry(root)?;
    let entry=array(&registry["tools"]).iter().find(|row|row["id"]==id&&row["pin"]["state"]=="pinned")?;
    pin::bounded_version(root,&entry["pin"]["version"])
}

/// 🔑️ Resolves the managed native provider and verifies its recorded executable before reusing a tool observation.
pub(crate) fn verified_native_provider(root:&Path,id:&str,cancelled:&dyn Fn()->bool)->Option<NativeProvider>{
    let read=crate::repo_cli::script_runtime::namespace::bounded_file;
    let env=|name:&str|std::env::var(name).ok();
    let registry=trusted_registry(root)?;
    let known=array(&registry["tools"]).iter().find(|row|row["id"]==id)?;
    let platform=match std::env::consts::OS{"macos"=>"darwin","windows"=>"win32",other=>other};
    let arch=match std::env::consts::ARCH{"x86_64"=>"x64","aarch64"=>"arm64",other=>other};
    let host=Host{pins:Default::default(),root,registry:&registry,
        platform,arch,runtime:None,env:&env};
    let resolved=host.resolve(known,0);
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

fn provisioned_segment(segment: &str, digest: Option<&Value>, version: &str, host: &str) -> String {
    let empty = Value::Null;
    let digest = digest.unwrap_or(&empty);
    let sha = text(&digest["sha256"]);
    let mut expanded = String::new();
    let mut remaining = segment;
    while let Some((head, substitution)) = remaining.split_once('{') {
        expanded.push_str(head);
        let Some((key, tail)) = substitution.split_once('}') else {
            expanded.push('{'); expanded.push_str(substitution);
            return expanded;
        };
        match key {
            "sha256" => expanded.push_str(sha),
            "version" => expanded.push_str(version),
            "host" => expanded.push_str(host),
            key if key.starts_with("sha256:") => {
                let length = key[7..].parse::<usize>().unwrap_or(sha.len());
                expanded.extend(sha.chars().take(length));
            }
            key if key.starts_with("extra:") => expanded.push_str(&pin::scalar(&digest["extras"][&key[6..]]).unwrap_or_default()),
            key => { expanded.push('{'); expanded.push_str(key); expanded.push('}'); }
        }
        remaining = tail;
    }
    expanded.push_str(remaining);
    expanded
}

fn inventory(root: &Path, args: &[String], env: version::Environment<'_>) -> Result<String, String> {
    let launcher = version::registry(root)?;
    let protocol = version::language_protocol(root, &launcher)?;
    let invalid = || format!("Cannot read tool registry / Werkzeugregistratur nicht lesbar: {REGISTRY_PATH}");
    let bytes = registry_bytes(root).ok_or_else(invalid)?;
    let registry = if bytes == REGISTRY.as_bytes() { document(REGISTRY) } else {
        std::str::from_utf8(&bytes).ok().and_then(inventory_registry::read).ok_or_else(invalid)?
    };
    let language = version::language(&protocol, array(&registry["languages"]), args, env, version::system_languages)?;
    let runtime = env(text(&launcher["cache"]["runtimeEnvironment"])).filter(|runtime| !runtime.is_empty())
        .unwrap_or_else(|| launcher["implementation"]["entries"]["build"]["runtime"].as_str().unwrap_or_else(|| text(&launcher["selected"])).into());
    let path = version::runtime_location(root, &launcher["cache"], &runtime, &launcher["runtimes"][&runtime], env)
        .map_err(|error| version::observation_error(&launcher, language, &error))?;
    let host = Host { pins: Default::default(), root, registry: &registry, 
        runtime: path.as_ref().map(|path| Command::new(path)), env,
        platform: match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other },
        arch: match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", other => other },
    };
    let rows = array(&registry["tools"]).iter().map(|entry| (entry, host.resolve(entry, 0)));
    if args.iter().take_while(|arg| *arg != "--").any(|arg| arg == "--json") {
        let rows: Vec<_> = rows.map(|(entry, row)| {
            let (command, prefix, suffix) = row.command.map_or((None, Vec::new(), Vec::new()), |command| (Some(command.path), command.prefix, command.suffix));
            json!({"id":entry["id"], "kind":entry["kind"], "summary":entry["summary"], "capabilities":entry["capabilities"], "adapter":entry["adapter"],
                "allowedCallers":entry["allowedCallers"], "pin":row.pin, "source":row.source, "command":command, "prefix":prefix, "suffix":suffix, "tried":row.tried})
        }).collect();
        return Ok(serde_json::to_string_pretty(&rows).expect("serialize inventory"));
    }
    let heading = text(&registry["messages"]["listHeader"][language]).to_owned();
    Ok(std::iter::once(heading).chain(rows.map(|(entry, row)| {
        let id = text(&entry["id"]);
        let label = row.pin["version"].as_str().or_else(|| row.pin["minimum"].as_str()).unwrap_or_else(|| text(&row.pin["state"]));
        let command = row.command.map_or_else(|| "-".into(), |command| std::iter::once(command.path).chain(command.prefix).collect::<Vec<_>>().join(" "));
        format!("{id:11} {label:26} {:15} {command}", row.source)
    })).collect::<Vec<_>>().join("\n"))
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
            "--lang" | "--agent" if value.is_none() => { head.next(); }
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
    Some(match inventory(root, args, &env) {
        Ok(report) => {
            let result = writeln!(io::stdout().lock(), "{report}");
            match result { Ok(()) => 0, Err(error) if error.kind() == io::ErrorKind::BrokenPipe => 0, Err(error) => { eprintln!("{error}"); 1 } }
        }
        Err(error) => { eprintln!("{error}"); 2 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn managed_wasm_paths_match_the_shared_resolver_vectors() {
        let registry = document(REGISTRY);
        let fixture = document(include_str!("../../../../../../🔨️modules/🏃️process/🧰️tools/🧪️tests/🔎️resolve/wasm-tools.json"));
        let digest = json!({"sha256":"a".repeat(64), "extras":{}});
        for row in array(&fixture) {
            let entry = array(&registry["tools"]).iter().find(|entry| entry["id"] == row["tool"]).unwrap();
            let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned").unwrap();
            let platform = text(&row["platform"]);
            let host = format!("{platform}-arm64");
            let partition = text(&registry["partitions"][text(&rule["partition"])]).to_owned();
            let directories = array(&rule["segments"]).iter().map(|segment| provisioned_segment(text(segment), Some(&digest), "130", &host));
            let executable = format!("{}{}", text(&rule["executable"]), if platform == "win32" { ".exe" } else { "" });
            let result = std::iter::once(partition).chain(directories).chain([executable]).collect::<Vec<_>>().join("/");
            assert_eq!(result, text(&row["path"]), "{row}");
        }
    }

    #[test]
    fn managed_cpp_paths_match_the_shared_resolver_vectors() {
        let registry = document(REGISTRY);
        let fixture = document(include_str!("../../../../../../🔨️modules/🏃️process/🧰️tools/🧪️tests/🔎️resolve/cpp-tools.json"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(7).unwrap();
        for row in array(&fixture) {
            let entry = array(&registry["tools"]).iter().find(|entry| entry["id"] == row["tool"]).unwrap();
            let rule = array(&entry["locate"]).iter().find(|rule| rule["kind"] == "provisioned").unwrap();
            let resolver = Host { pins: Default::default(), root, registry: &registry, 
                platform: text(&row["platform"]), arch: text(&row["arch"]), runtime: None, env: &|_| None };
            let pins = pin::read(&entry["pin"], root, &mut resolver.pins.borrow_mut());
            let command = text(&row["command"]);
            let secondary = (entry["commands"][0] != command).then_some(command);
            let mut tried = Vec::new();
            resolver.locate(entry, rule, &pins, &mut tried, 0, secondary);
            let expected = text(&row["path"]).trim_end_matches(".exe");
            assert_eq!(tried, [path_text(&root.join(expected))], "{row}");
        }
    }

    #[test]
    fn tools_inside_declared_state_use_their_checkout_partition() {
        let root = std::env::current_dir().unwrap();
        let state = root.join("unused").join("..");
        let env = |name: &str| (name == "SEMIO_MACHINE_STATE_DIRECTORY").then(|| path_text(&state));
        let registry = document(REGISTRY);
        let host = Host { pins: Default::default(), root: &root, registry: &registry,
            platform: "", arch: "", runtime: None, env: &env };
        assert_eq!(host.partition("tools"), root.join(registry["partitions"]["tools"].as_str().unwrap()));
    }

    #[test]
    fn interpreter_and_path_resolution_use_existing_executables() {
        let registry = document(REGISTRY);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(7).unwrap();
        let launcher = version::registry(root).unwrap();
        let protocol = version::language_protocol(root, &launcher).unwrap();
        assert_eq!(version::language(&protocol, array(&registry["languages"]), &["--lang=de".into()], &|_| None, Vec::new).unwrap(), "de");
        let command = std::env::current_exe().unwrap();
        let env = |name: &str| (name == "SEMIO_TOOL_GIT").then(|| path_text(&command));
        let report = inventory(root, &["--json".into(), "--lang=en".into()], &env).unwrap();
        let rows: Value = serde_json::from_str(&report).unwrap();
        let git = array(&rows).iter().find(|entry| entry["id"] == "git").unwrap();
        assert_eq!(git["source"], "environment");
        assert_eq!(git["command"], path_text(&command));
        assert_eq!(git["tried"], json!(["SEMIO_TOOL_GIT"]));
        assert_eq!(show_fast_tools_list(&["tools".into(), "exec".into(), "--".into(), "list".into()]), None);
        assert_eq!(show_fast_tools_list(&["tools".into(), "list".into(), "--help".into()]), None);
        let vectors: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/build-owner.json")).unwrap();
        for row in array(&vectors).iter().filter(|row| row["owner"] == "tools") {
            let args = array(&row["args"]).iter().map(|value| text(value).to_owned()).collect::<Vec<_>>();
            assert!(is_list(&args, &|_| None), "{args:?}");
        }
        assert!(is_list(&["--tool=bazel".into(), "tools".into(), "list".into()], &|_| None));
        assert!(!is_list(&["tools".into(), "list".into(), "--tool=unknown".into()], &|_| None));
    }
}
