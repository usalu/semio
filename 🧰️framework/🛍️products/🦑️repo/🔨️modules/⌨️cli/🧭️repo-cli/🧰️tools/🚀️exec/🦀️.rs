//! 🚀️ Executes registry tools whose invocation needs no external admission.
use super::{array, text, trusted_registry, valid_build_options, Command as ToolCommand, Host};
#[cfg(test)]
use super::{document, REGISTRY};
use crate::repo_cli::{owned_child as process, run_record::Run, script_runtime::{namespace, path_with_runtime, prepare_workspace, native_registry, runtime_environment_supported, runtime_executable}, version};
use serde_json::Value;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Arguments<'a> {
    tool: &'a str,
    cwd: Option<&'a str>,
    tail: &'a [String],
}

fn arguments<'a>(args: &'a [String], env: version::Environment<'_>) -> Option<Arguments<'a>> {
    let split = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let mut head = args[..split].iter().map(String::as_str);
    let mut words = Vec::new();
    let mut light = false;
    let mut cwd = None;
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    while let Some(argument) = head.next() {
        let (flag, value) = argument.split_once('=').map_or((argument, None), |(key, value)| (key, Some(value)));
        match flag {
            "--light" if words.starts_with(&["tools", "exec"]) && value.is_none() => light = true,
            "--cwd" if words.starts_with(&["tools", "exec"]) && cwd.is_none() => cwd = Some(value.or_else(|| head.next())?),
            "--tool" => tool = Some(value.or_else(|| head.next())?.into()),
            "--workers" => workers = Some(value.or_else(|| head.next())?.into()),
            "--lang" => { value.or_else(|| head.next())?; }
            word if !word.starts_with('-') => words.push(argument),
            _ => return None,
        }
    }
    let ["tools", "exec", name] = words.as_slice() else { return None };
    if !light || !valid_build_options(tool, workers) { return None; }
    Some(Arguments { tool: name, cwd, tail: args.get(split + 1..).unwrap_or_default() })
}

fn command_name(command: &str) -> &str {
    let name = command.rsplit(['/', '\\']).next().unwrap_or_default();
    name.rsplit_once('.').filter(|(_, suffix)| matches!(suffix.to_ascii_lowercase().as_str(), "exe" | "cmd" | "bat"))
        .map_or(name, |(stem, _)| stem)
}

fn owner<'a>(registry: &'a Value, name: &str, exact: bool) -> Option<&'a Value> {
    let tools = array(&registry["tools"]);
    exact.then(|| tools.iter().find(|entry| entry["id"] == name)).flatten()
        .or_else(|| tools.iter().find(|entry| array(&entry["commands"]).iter().any(|command| command == name)))
}

fn delegated_rustup(args: &[String]) -> Option<&str> {
    let mut args = args.iter().map(String::as_str);
    let start = args.find(|word| !matches!(*word, "--verbose" | "-v" | "--quiet" | "-q"))?;
    if start != "run" { return None; }
    args.find(|word| !matches!(*word, "--install" | "--"))?;
    args.find(|word| !matches!(*word, "--install" | "--"))
}

fn admitted_here(registry: &Value, entry: &Value, command: &str, args: &[String], platform: &str) -> bool {
    if platform == "win32" && (entry["id"] == "cc" || entry["id"] == "cargo" && command == "rustc") { return false; }
    let owner = if command == "rustup" { delegated_rustup(args).and_then(|name| owner(registry, command_name(name), false)).unwrap_or(entry) } else { entry };
    matches!(text(&owner["capacity"]["mode"]), "none" | "inherit")
}

fn wildcard(pattern: &str, name: &str, windows: bool) -> bool {
    let (pattern, name) = if windows { (pattern.to_uppercase(), name.to_uppercase()) } else { (pattern.into(), name.into()) };
    let mut parts = pattern.split('*');
    let Some(mut middle) = name.strip_prefix(parts.next().unwrap_or_default()) else { return false };
    let Some(last) = parts.next_back() else { return middle.is_empty() };
    let Some(without_suffix) = middle.strip_suffix(last) else { return false };
    middle = without_suffix;
    parts.all(|part| {
        let Some(index) = middle.find(part) else { return false };
        middle = &middle[index + part.len()..];
        true
    })
}

fn variable_name(name: &str, windows: bool) -> String {
    if windows { name.to_ascii_uppercase() } else { name.into() }
}

fn canonical_environment(ambient: BTreeMap<String, OsString>, windows: bool) -> BTreeMap<String, OsString> {
    if !windows { return ambient; }
    let mut variables = BTreeMap::new();
    for (name, value) in ambient { variables.entry(variable_name(&name, windows)).or_insert(value); }
    variables
}

fn environment(registry: &Value, entry: &Value, ambient: BTreeMap<String, OsString>, root: &Path, windows: bool) -> BTreeMap<String, OsString> {
    let rules = &entry["environment"];
    let matching = |list: &Value, name: &str| array(list).iter().any(|pattern| wildcard(text(pattern), name, windows));
    let mut allowed = canonical_environment(ambient, windows);
    allowed.retain(|name, _| {
        !matching(&registry["environment"]["deny"], name) && !matching(&rules["deny"], name)
            && (rules["mode"] != "allowlist" || matching(&registry["environment"]["base"], name) || matching(&rules["pass"], name))
    });
    if let Some(set) = rules["set"].as_object() {
        allowed.extend(canonical_environment(set.iter().map(|(name, value)| (name.clone(), text(value).into())).collect(), windows));
    }
    for name in array(&rules["rootVariables"]) { allowed.insert(variable_name(text(name), windows), root.as_os_str().into()); }
    if let Some(cache) = rules["cacheDirectories"].as_object() {
        for (name, segments) in cache {
            allowed.entry(variable_name(name, windows)).or_insert_with(|| root.join(".🧬semio/🦑️repo/⚡️cache").join(array(segments).iter().map(text).collect::<PathBuf>()).into_os_string());
        }
    }
    allowed.insert("SEMIO_TOOL_RUN".into(), text(&entry["id"]).into());
    allowed
}

fn direct_bun_command(command: &str, arguments: &[String]) -> bool {
    match arguments.first().map(String::as_str) {
        Some("--version" | "-v" | "--revision") => true,
        Some("-e" | "--eval" | "-p" | "--print") => command == "bun" && arguments.get(2..).is_some_and(|tail| {
            tail.iter().take_while(|word| word.as_str() != "--").all(|word| !word.starts_with('-'))
        }),
        None => command == "bun",
        Some("build") => command == "bun",
        Some(operand) => command == "bun" && !operand.starts_with('-')
            && crate::repo_cli::entrypoint::script_index(arguments) == Some(0),
    }
}

fn prepare(parsed: &Arguments<'_>, args: &[String], root: &Path, env: version::Environment<'_>, guarded_tests: bool, admitted_go_test: bool, completed: &mut Option<i32>) -> Option<(Command, Value, bool)> {
    if env("SEMIO_KILL_LEDGER").is_some_and(|value| !value.is_empty()) { return None; }
    let registry = trusted_registry(root)?;
    let launcher = native_registry(root)?;
    if !runtime_environment_supported(&launcher["cache"]) { return None; }
    let protocol = version::language_protocol(root, &launcher).ok()?;
    let cache = &launcher["cache"];
    let runtime_name = env(text(&cache["runtimeEnvironment"])).filter(|value| !value.is_empty())
        .unwrap_or_else(|| launcher["implementation"]["entries"]["build"]["runtime"].as_str().unwrap_or_else(|| text(&launcher["selected"])).into());
    let runtime = &launcher["runtimes"][&runtime_name];
    let self_path = std::env::current_exe().ok()?.canonicalize().ok()?;
    #[cfg(windows)]
    let self_path = namespace::windows_spelling(&self_path)?;
    let known = owner(&registry, parsed.tool, true).or_else(|| owner(&registry, command_name(parsed.tool), false))?;
    let requested = if known["id"] == parsed.tool { text(&known["commands"][0]) } else { command_name(parsed.tool) };
    let platform = match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other };
    let go_test=admitted_go_test&&known["id"]=="go"&&requested=="go"&&known["capacity"]["mode"]=="admit";
    if !go_test&&!admitted_here(&registry, known, requested, parsed.tail, platform) { return None; }
    let language = version::language(&protocol, array(&registry["languages"]), args, env, version::system_languages).ok()?;
    let cwd = parsed.cwd.map_or_else(std::env::current_dir, std::path::absolute).ok()?;
    if !namespace::allowed_path(&cwd) || !cwd.is_dir() { return None; }
    let guarded = match (known["id"].as_str(), requested, parsed.tail.first().map(String::as_str)) {
        (Some("bun"), "bun", Some("test")) if guarded_tests => Some(semio_framework_repo_test_runner::guarded_bun::guarded_entry(root, &cwd, &parsed.tail[1..])?),
        (Some("bun"), _, _) if !direct_bun_command(requested, parsed.tail) => return None,
        _ => None,
    };
    let executable = if known["id"] == "bun" && known["id"] == runtime_name {
        runtime_executable(root, &launcher, &runtime_name, args, env, completed)?
    } else {
        let stores = version::runtime_stores(root, cache, &runtime_name, runtime, env).ok()?;
        crate::repo_cli::script_runtime::probe_runtime(&stores, root, &launcher, args, env, completed)??
    };
    let windows = cfg!(windows);
    let original = std::env::vars_os().map(|(key, value)| Some((key.into_string().ok()?, value))).collect::<Option<_>>()?;
    let mut ambient = canonical_environment(original, windows);
    let path = ambient.get("PATH").cloned();
    let launch = runtime["launch"]["environment"].as_object()?.iter()
        .map(|(name, value)| Some((name.clone(), value.as_str()?.into()))).collect::<Option<_>>()?;
    ambient.extend(canonical_environment(launch, windows));
    ambient.insert("PATH".into(), path_with_runtime(executable.parent()?, self_path.parent()?, path.as_deref()));
    ambient.insert("SEMIO_LANGUAGE".into(), language.into());
    let lookup = |key: &str| ambient.get(&variable_name(key, windows)).and_then(|v| v.to_str().map(str::to_owned));
    let host = Host { pins: Default::default(), root, registry: &registry, 
        runtime: Some(ToolCommand::new(&executable)), env: &lookup, platform,
        arch: match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", other => other },
    };
    let resolution = host.resolve_command(known, 0, Some(requested)).command?;
    let program = Path::new(&resolution.path);
    if !program.is_absolute() || (cfg!(windows) && !program.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")))
        || (program == executable && known["id"] != runtime_name) {
        return None;
    }
    let mut command = Command::new(program);
    command.current_dir(cwd).env_clear().envs(environment(&registry, known, ambient, root, windows));
    if let Some(guard) = &guarded {
        if !resolution.prefix.is_empty() || !resolution.suffix.is_empty() { return None; }
        command.arg(guard).arg(std::process::id().to_string()).env("SEMIO_WORKSPACE_ROOT", root);
    }
    command.args(resolution.prefix.iter().chain(parsed.tail).chain(&resolution.suffix));
    Some((command, launcher, guarded.is_some()))
}

/// 🧰️ Runs a lightweight registry command when the prepared checkout and policy allow direct execution.
pub fn try_light_exec(args: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let parsed = arguments(args, &env)?;
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let mut completed = None;
    let prepared = prepare(&parsed, args, root, &env, true, false, &mut completed);
    if completed.is_some() { return completed; }
    let (mut command, launcher, guarded) = prepared?;
    if let Err(code) = prepare_workspace(root, &launcher, args, &env, false)? { return Some(code); }
    let record = Run::start(root, args, &env);
    if let Some(record) = &record { record.command_environment(&mut command); }
    if guarded { semio_framework_repo_profile::mark("tools.bun-test.guarded", None); }
    Some(process::run(command, record))
}

/// 🧭️ Prepares a registered read-only tool for a native owner that retains its bounded child.
pub(crate) fn prepare_light_probe(root:&Path,cwd:&Path,tool:&str,tail:&[String],args:&[String]) -> Option<Command> {
    let cwd=cwd.to_str()?;
    let parsed=Arguments{tool,cwd:Some(cwd),tail};
    let env=|name:&str|std::env::var(name).ok();
    let mut completed=None;
    let (command,_,_)=prepare(&parsed,args,root,&env,false,false,&mut completed)?;
    Some(command)
}

/// 📜️ Prepares a registered child under the native command's existing tool and setup policy.
pub(crate) fn prepare_inherited_tool(root:&Path,cwd:&Path,tool:&str,tail:&[String],args:&[String])->Result<Command,i32>{
    let parsed=Arguments{tool,cwd:Some(cwd.to_str().ok_or(75)?),tail};
    let env=|name:&str|std::env::var(name).ok();
    let mut completed=None;
    let (command,launcher,_)=prepare(&parsed,args,root,&env,false,false,&mut completed).ok_or_else(||completed.unwrap_or(75))?;
    prepare_workspace(root,&launcher,args,&env,false).ok_or(75)??;
    Ok(command)
}

/// 🐹️ Resolves Go under the verified parent test-file grant without taking another tool grant.
pub(crate) fn prepare_admitted_go_test(root:&Path,cwd:&Path,tail:&[String])->Option<Command>{
    if tail.len()!=2||tail[0]!="test" { return None; }
    let parsed=Arguments{tool:"go",cwd:Some(cwd.to_str()?),tail};
    let env=|name:&str|std::env::var(name).ok();
    let (command,_,_)=prepare(&parsed,&[],root,&env,false,true,&mut None)?;
    crate::repo_cli::capacity_observation::verify_test_file_parent(root)?;
    Some(command)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
