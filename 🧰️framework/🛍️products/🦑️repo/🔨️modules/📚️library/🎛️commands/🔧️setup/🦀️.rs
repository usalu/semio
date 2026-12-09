//! 🔧️ Native `setup [postinstall|git|native|deps|prepare|devcontainer]`: it answers every subcommand itself, with the devcontainer lifecycle in [`devcontainer`] and the Windows temporary alias in [`temporary`], and hands only `deps` to the TypeScript owner script. The behaviour follows the retired `SetupScript`, whose vectors live in `🧫️fixtures/🔣️.json`.
//! @see 🧫️fixtures/🔣️.json
//! @see 🏷️texts/🔣️.json

use serde_json::Value;
use std::path::{Path, PathBuf};

/// 🪟️ The Windows temporary root of the native bootstrap.
#[path = "🪟️temporary/🦀️.rs"]
pub mod temporary;

/// 🐳️ The devcontainer lifecycle.
#[path = "🐳️devcontainer/🦀️.rs"]
pub mod devcontainer;
use std::sync::LazyLock;

static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🏷️texts/🔣️.json")).expect("setup text catalog"));
static DEPENDENCIES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json")).expect("native dependency schema"));
static BOOTSTRAP: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json")).expect("native bootstrap schema"));

/// 🧷️ The repo-local git settings `setup git` writes; the user's global git configuration is never touched.
pub const REPO_LOCAL_GIT_CONFIG: [(&str, &str); 2] = [("core.symlinks", "true"), ("core.longpaths", "true")];
/// 🔗️ The agent instruction aliases that point at the canonical `AGENTS.md`.
pub const AGENT_INSTRUCTION_ALIASES: [&str; 1] = ["CLAUDE.md"];
/// 📜️ The TypeScript owner of `deps`.
pub const OWNER: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🔧️setup/📜️script.ts";
const BOOTSTRAP_DIRECTORY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap";
const MCP_ARTIFACT: &str = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/dist/build";
const MCP_TARGET: &str = "@semio-tech/framework-os-mcp-rs:build";
const SOURCES_SCHEMA: &str = "semio.cargo.binary-sources/v1";
const TICKETS: &str = ".🧬semio/🦑️repo/🎫️tickets";
/// 📦️ The package manager of the hosting runtime and its `add` operation, as the runtime registry row of bun declares them.
/// @see 🧰️framework/🔨️modules/⚙️runtime/🧭️selection/🟦️.ts
pub const PACKAGE_MANAGER: &str = "bun";
pub const PACKAGE_ADD: [&str; 2] = ["add", "--no-save"];

/// 🖨️ Renders one catalog message in a language.
pub fn text(key: &str, language: &str, values: &[(&str, &str)]) -> String {
    let mut message = TEXTS[key][language].as_str().map_or_else(|| format!("setup.{key}"), str::to_owned);
    for (name, value) in values { message = message.replace(&format!("{{{name}}}"), value); }
    message
}

/// 🚦️ What a validated command line does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan { Full, Prepare, Postinstall, Git, Native(String), Deps(String), Devcontainer(String) }

impl Plan {
    /// 🏷️ A stable label for vectors and progress.
    pub fn label(&self) -> String {
        match self {
            Self::Full => "full".into(), Self::Prepare => "prepare".into(), Self::Postinstall => "postinstall".into(), Self::Git => "git".into(),
            Self::Native(command) => format!("native {command}"), Self::Deps(kind) => format!("deps {kind}"), Self::Devcontainer(step) => format!("devcontainer {step}"),
        }
    }
}

fn members(value: &Value) -> Vec<&str> { value.as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(Value::as_str).collect()) }

/// ✅ Admits the segments after `setup`; the error is the catalog key of the refusal.
pub fn plan(segments: &[String]) -> Result<Plan, &'static str> {
    let Some((first, rest)) = segments.split_first().filter(|(first, _)| !first.is_empty()) else { return Ok(Plan::Full) };
    match first.as_str() {
        "postinstall" => Ok(Plan::Postinstall),
        "git" => Ok(Plan::Git),
        "prepare" => Ok(Plan::Prepare),
        "native" => {
            let command = rest.first().map_or("setup", String::as_str);
            if rest.len() > 1 || !members(&BOOTSTRAP["definitions"]["BootstrapCommand"]["enum"]).contains(&command) { return Err("nativeArguments"); }
            Ok(Plan::Native(command.to_owned()))
        }
        "deps" => match rest {
            [kind] if members(&DEPENDENCIES["$defs"]["NativeDependencyKind"]["enum"]).contains(&kind.as_str()) => Ok(Plan::Deps(kind.clone())),
            _ => Err("dependencyArguments"),
        },
        "devcontainer" => match rest.first().map(String::as_str) {
            Some(step @ ("start" | "attach")) => Ok(Plan::Devcontainer(step.to_owned())),
            _ => Err("devcontainerUsage"),
        },
        _ => Err("usage"),
    }
}

/// 🪟️ Reads `LongPathsEnabled` from `reg query` output: true for 1, false for any other number, `None` when the value is absent.
pub fn parse_windows_long_paths_enabled(output: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        let (name, kind, value) = (words.next()?, words.next()?, words.next()?);
        if !name.eq_ignore_ascii_case("LongPathsEnabled") || !kind.eq_ignore_ascii_case("REG_DWORD") || words.next().is_some() { return None; }
        let digits = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X"))?;
        u64::from_str_radix(digits, 16).ok().map(|number| number == 1)
    })
}

/// 🐧 Linux is glibc unless `ldd --version` reports musl.
pub fn linux_native_libc(ldd_version: &str) -> &'static str { if ldd_version.to_lowercase().contains("musl") { "musl" } else { "gnu" } }

/// 🧩️ The LightningCSS platform package of a host (`os/arch[/libc]` in Node vocabulary), `None` when the host has none.
pub fn lightningcss_package(platform: &str, architecture: &str, libc: &str) -> Option<&'static str> {
    Some(match (platform, architecture, libc) {
        ("win32", "x64", _) => "lightningcss-win32-x64-msvc", ("win32", "arm64", _) => "lightningcss-win32-arm64-msvc",
        ("darwin", "x64", _) => "lightningcss-darwin-x64", ("darwin", "arm64", _) => "lightningcss-darwin-arm64",
        ("linux", "x64", "gnu") => "lightningcss-linux-x64-gnu", ("linux", "x64", "musl") => "lightningcss-linux-x64-musl",
        ("linux", "arm64", "gnu") => "lightningcss-linux-arm64-gnu", ("linux", "arm64", "musl") => "lightningcss-linux-arm64-musl",
        _ => return None,
    })
}

/// 🌿️ The outside world of `setup`: child processes and captured tool output, behind one tool-independent interface.
pub trait Host {
    /// 🏃️ Runs a program with inherited streams and returns its exit status; a raised cancellation kills it and answers 130.
    fn run(&self, program: &Path, arguments: &[String], directory: &Path, environment: &[(String, String)], cancelled: &dyn Fn() -> bool) -> Result<i32, String>;
    /// 📸️ Standard output and error of a short probe; `None` when it cannot start.
    fn capture(&self, program: &str, arguments: &[&str]) -> Option<String>;
    /// 🪟️ The physical paths, junctions and drive aliases of this host.
    fn temporary(&self) -> &dyn temporary::Port;
    /// 📍️ This executable, which runs the owner script through its script route.
    fn executable(&self) -> PathBuf;
}

/// 🖥️ The operating system.
pub struct System;

impl Host for System {
    fn temporary(&self) -> &dyn temporary::Port { &temporary::System }

    fn run(&self, program: &Path, arguments: &[String], directory: &Path, environment: &[(String, String)], cancelled: &dyn Fn() -> bool) -> Result<i32, String> {
        let name = program.to_string_lossy();
        let mut child = semio_framework_repo_workspace::spawn_command(&name).args(arguments).current_dir(directory).envs(environment.iter().cloned()).spawn().map_err(|error| error.to_string())?;
        loop {
            if let Some(status) = child.try_wait().map_err(|error| error.to_string())? { return Ok(status.code().unwrap_or(1)); }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); return Ok(130); }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    fn capture(&self, program: &str, arguments: &[&str]) -> Option<String> {
        let output = semio_framework_repo_workspace::spawn_command(program).args(arguments).stdin(std::process::Stdio::null()).output().ok()?;
        Some(format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)))
    }

    fn executable(&self) -> PathBuf { std::env::current_exe().unwrap_or_else(|_| "repo".into()) }
}

/// 🎬️ One invocation: the checkout, the language, the host platform in Node vocabulary and the streams.
pub struct Context<'a> {
    pub root: &'a Path,
    pub language: &'a str,
    pub platform: &'a str,
    pub architecture: &'a str,
    pub environment: &'a dyn Fn(&str) -> Option<String>,
    pub cancelled: &'a dyn Fn() -> bool,
    pub out: &'a dyn Fn(&str),
    pub err: &'a dyn Fn(&str),
}

impl Context<'_> {
    fn say(&self, key: &str, values: &[(&str, &str)]) { (self.out)(&text(key, self.language, values)); }
    fn warn(&self, key: &str, values: &[(&str, &str)]) { (self.err)(&text(key, self.language, values)); }
    fn fail(&self, key: &str, values: &[(&str, &str)]) -> String { text(key, self.language, values) }
    fn variable(&self, name: &str) -> Option<String> { (self.environment)(name).filter(|value| !value.is_empty()) }
}

fn display(path: &Path) -> String {
    let shown = path.to_string_lossy();
    shown.strip_prefix(r"\\?\").unwrap_or(&shown).to_owned()
}

/// 🎫️ The generated directory of the ticket selected by `SEMIO_TICKET_DIR`, validated as a physical directory inside the ticket.
pub fn ticket_generated(root: &Path, ticket: &str) -> Result<PathBuf, String> {
    let directory = std::fs::canonicalize(root.join(ticket)).map_err(|error| error.to_string())?;
    let tickets = std::fs::canonicalize(root.join(TICKETS)).map_err(|error| error.to_string())?;
    if directory == tickets || !directory.starts_with(&tickets) || !directory.join("🎫️ticket.json").exists() { return Err(format!("{} is not a ticket below the ticket root", directory.display())); }
    let generated = directory.join("🗑️generated");
    for path in [generated.clone(), generated.join("nx")] {
        std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        if std::fs::canonicalize(&path).map_err(|error| error.to_string())? != path { return Err(format!("{} is not physical", path.display())); }
    }
    Ok(generated)
}

fn delegate(context: &Context<'_>, host: &dyn Host, arguments: &[&str]) -> i32 {
    context.say("delegating", &[("command", &arguments.join(" "))]);
    let owner = context.root.join(OWNER);
    let mut command = vec![display(&owner), "setup".to_owned()];
    command.extend(arguments.iter().map(|word| (*word).to_owned()));
    match host.run(&host.executable(), &command, context.root, &[], context.cancelled) {
        Ok(code) => code,
        Err(reason) => { context.warn("startFailed", &[("program", "repo"), ("reason", &reason)]); 1 }
    }
}

fn git_config(context: &Context<'_>, host: &dyn Host) -> Result<(), String> {
    for (key, value) in REPO_LOCAL_GIT_CONFIG {
        let arguments = ["config", "--local", key, value].map(str::to_owned);
        match host.run(Path::new("git"), &arguments, context.root, &[], context.cancelled) {
            Ok(0) => {}
            Ok(status) => return Err(context.fail("gitConfigFailed", &[("key", key), ("value", value), ("status", &status.to_string())])),
            Err(reason) => return Err(context.fail("startFailed", &[("program", "git"), ("reason", &reason)])),
        }
    }
    Ok(())
}

fn long_paths(context: &Context<'_>, host: &dyn Host) {
    let output = host.capture("reg.exe", &["query", "HKLM\\SYSTEM\\CurrentControlSet\\Control\\FileSystem", "/v", "LongPathsEnabled"]).unwrap_or_default();
    let enabled = parse_windows_long_paths_enabled(&output);
    context.say("readiness", &[("enabled", match enabled { None => "unknown", Some(true) => "1", Some(false) => "0" })]);
    if enabled != Some(true) { context.warn("longPathsDisabled", &[]); }
}

fn hook_shell(context: &Context<'_>) {
    let variable = |name: &str| (context.environment)(name).or_else(|| std::env::vars().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value));
    let on_path = variable("PATH").unwrap_or_default().split(';').filter(|part| !part.is_empty()).any(|part| Path::new(part).join("sh.exe").exists());
    if on_path { return; }
    let roots = ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"].iter().filter_map(|name| variable(name)).chain(variable("LOCALAPPDATA").map(|base| format!("{base}\\Programs")));
    let bundled = roots.flat_map(|base| [format!("{base}\\Git\\usr\\bin\\sh.exe"), format!("{base}\\Git\\bin\\sh.exe")]).find(|path| Path::new(path).exists());
    let key = if bundled.is_some() { "hooks.shell-bundled" } else { "hooks.shell-missing" };
    (context.err)(&semio_framework_repo_commit::texts::text(key, context.language, &[("path", bundled.unwrap_or_default())]));
}

fn alias(context: &Context<'_>) -> Result<(), String> {
    let source = context.root.join("AGENTS.md");
    for name in AGENT_INSTRUCTION_ALIASES {
        let path = context.root.join(name);
        let failed = |error: std::io::Error| context.fail("aliasFailed", &[("alias", name), ("target", "AGENTS.md"), ("reason", &error.to_string())]);
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(failed)?; }
        if std::fs::symlink_metadata(&path).is_ok() { std::fs::remove_file(&path).map_err(failed)?; }
        let target = if let Some(parent) = path.parent() { pathdiff(parent, &source) } else { "AGENTS.md".to_owned() };
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &path).map_err(failed)?;
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(&target, &path).is_err() { std::fs::hard_link(&source, &path).map_err(failed)?; }
    }
    Ok(())
}

fn pathdiff(from: &Path, to: &Path) -> String {
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    let mut parts: Vec<String> = from[shared..].iter().map(|_| "..".to_owned()).collect();
    parts.extend(to[shared..].iter().map(|part| part.as_os_str().to_string_lossy().into_owned()));
    parts.join("/")
}

fn git(context: &Context<'_>, host: &dyn Host) -> Result<(), String> {
    git_config(context, host)?;
    if context.platform == "win32" { long_paths(context, host); }
    let cancelled = std::sync::Arc::new(|| false);
    let repository = semio_framework_repo_commit::git::Git::open(std::sync::Arc::new(semio_framework_repo_commit::git::SystemGit), context.root, cancelled);
    semio_framework_repo_commit::hooks::install_micro_commit_git_hooks(&repository);
    if context.platform == "win32" { hook_shell(context); }
    alias(context)
}

fn postinstall(context: &Context<'_>, host: &dyn Host) -> i32 {
    let manifest = context.root.join("node_modules/lightningcss/package.json");
    let Ok(document) = std::fs::read_to_string(&manifest) else { return 0 };
    let Some(version) = serde_json::from_str::<Value>(&document).ok().and_then(|value| value["version"].as_str().map(str::to_owned)) else { return 0 };
    let libc = if context.platform == "linux" { linux_native_libc(&host.capture("ldd", &["--version"]).unwrap_or_default()) } else { "" };
    let Some(package) = lightningcss_package(context.platform, context.architecture, libc) else { return 0 };
    if context.root.join("node_modules").join(package).exists() { return 0 }
    let arguments: Vec<String> = PACKAGE_ADD.iter().map(|word| (*word).to_owned()).chain([format!("{package}@{version}")]).collect();
    host.run(Path::new(PACKAGE_MANAGER), &arguments, context.root, &[], context.cancelled).unwrap_or_else(|reason| { context.warn("startFailed", &[("program", PACKAGE_MANAGER), ("reason", &reason)]); 1 })
}

/// 🪟️ The ASCII roots a junction may be made below: the home and the local application data of the user.
pub fn temporary_candidates(home: Option<&str>, local: Option<&str>) -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();
    for root in [home.map(|home| format!("{home}\\.semio\\native-temp")), local.map(|local| format!("{local}\\semio\\native-temp"))].into_iter().flatten() { if !roots.contains(&root) { roots.push(root); } }
    roots
}

fn native(context: &Context<'_>, host: &dyn Host, command: &str) -> i32 {
    let windows = context.platform == "win32";
    if !windows && context.platform != "darwin" && context.platform != "linux" { context.warn("nativeUnsupported", &[("platform", context.platform)]); return 1; }
    let name = if windows { "🔵️.ps1" } else { "🐚️.sh" };
    let script = context.root.join(BOOTSTRAP_DIRECTORY).join(name);
    if !script.exists() { context.warn("nativeMissing", &[("path", &display(&script)), ("name", name)]); return 1; }
    let mut environment = Vec::new();
    let mut held: Option<temporary::Lease> = None;
    if command == "rust" {
        let temporary = match context.variable("SEMIO_TICKET_DIR") {
            Some(ticket) => match ticket_generated(context.root, &ticket) { Ok(path) => Some(display(&path)), Err(reason) => { context.warn("ticketInvalid", &[("reason", &reason)]); return 1; } },
            None if windows => context.variable("TEMP").or_else(|| context.variable("TMP")).or_else(|| Some(display(&std::env::temp_dir()))),
            None => None,
        };
        match temporary {
            Some(target) if windows => {
                let home = context.variable("USERPROFILE").or_else(|| context.variable("HOME"));
                let local = context.variable("LOCALAPPDATA").or_else(|| home.as_ref().map(|home| format!("{home}\\AppData\\Local")));
                let candidates = temporary_candidates(home.as_deref(), local.as_deref());
                let ticket = context.variable("SEMIO_TICKET_DIR").map(|ticket| display(&context.root.join(ticket)));
                match temporary::acquire(&target, &candidates, ticket.as_deref(), host.temporary()) {
                    Ok(lease) => { environment.extend([("TEMP".to_owned(), lease.path.clone()), ("TMP".to_owned(), lease.path.clone())]); held = Some(lease); }
                    Err(reason) => { context.warn("ticketInvalid", &[("reason", &reason)]); return 1; }
                }
            }
            Some(target) => environment.push(("TMPDIR".to_owned(), target)),
            None => {}
        }
    }
    context.say("nativeRunning", &[("command", command)]);
    let (program, arguments) = if windows {
        (PathBuf::from("powershell.exe"), ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &display(&script), command].map(str::to_owned).to_vec())
    } else { (PathBuf::from("bash"), vec![display(&script), command.to_owned()]) };
    let code = host.run(&program, &arguments, context.root, &environment, context.cancelled).unwrap_or_else(|reason| { context.warn("startFailed", &[("program", &program.to_string_lossy()), ("reason", &reason)]); 1 });
    if let Some(Err(reason)) = held.map(temporary::Lease::close) { context.warn("ticketInvalid", &[("reason", &reason)]); return 1; }
    code
}

fn modified(path: &Path) -> Option<f64> {
    let elapsed = std::fs::metadata(path).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(elapsed.as_secs_f64() * 1000.0)
}

/// 🕰️ Whether a staged binary is still what its sources build: `Ok(count)` when fresh, otherwise the catalog reason.
pub fn binary_freshness(binary: &Path, record: Option<&str>, modified_at: &dyn Fn(&Path) -> Option<f64>) -> Result<usize, (&'static str, String)> {
    if modified_at(binary).is_none() { return Err(("reasonNoBinary", String::new())); }
    let Some(record) = record else { return Err(("reasonNoRecord", String::new())) };
    let parsed = serde_json::from_str::<Value>(record).ok().filter(|value| value["schema"] == SOURCES_SCHEMA);
    let Some((built, sources)) = parsed.as_ref().and_then(|value| Some((value["builtAtMs"].as_f64()?, value["sources"].as_array()?))) else { return Err(("reasonMalformed", String::new())) };
    let names: Vec<&str> = sources.iter().filter_map(Value::as_str).filter(|source| !source.is_empty()).collect();
    if names.len() != sources.len() { return Err(("reasonMalformed", String::new())); }
    for source in names {
        if !modified_at(Path::new(source)).is_some_and(|time| time <= built) { return Err(("reasonChanged", source.to_owned())); }
    }
    Ok(sources.len())
}

fn full(context: &Context<'_>, host: &dyn Host) -> Result<(), String> {
    context.say("full", &[]);
    context.say("fullStaging", &[]);
    let name = if context.platform == "win32" { "semio-os-mcp.exe" } else { "semio-os-mcp" };
    let explicit = context.variable("SEMIO_OS_MCP_BIN");
    let binary = explicit.as_ref().map_or_else(|| context.root.join(MCP_ARTIFACT).join(name), |path| context.root.join(path));
    let require = || {
        let valid = std::fs::metadata(&binary).map_err(|error| error.to_string()).and_then(|meta| if meta.is_file() { Ok(()) } else { Err(context.fail("reasonNotFile", &[])) });
        valid.map_err(|reason| context.fail("binaryGate", &[("path", &display(&binary)), ("reason", &reason)]))
    };
    if explicit.is_some() { return require(); }
    let record = std::fs::read_to_string(binary.with_file_name("semio-os-mcp.sources.json")).ok();
    match binary_freshness(&binary, record.as_deref(), &modified) {
        Ok(count) => { context.warn("freshBinary", &[("reason", &context.fail("reasonFresh", &[("count", &count.to_string())]))]); return require(); }
        Err((key, source)) => context.warn("staleBinary", &[("reason", &context.fail(key, &[("source", &source)]))]),
    }
    let environment = [("CARGO_INCREMENTAL".to_owned(), context.variable("CARGO_INCREMENTAL").unwrap_or_else(|| "0".to_owned())), ("SEMIO_BUILD_OWNER_PID".to_owned(), std::process::id().to_string())];
    let arguments = ["run", MCP_TARGET, "--output=stream"].map(str::to_owned);
    match host.run(&host.executable(), &arguments, context.root, &environment, context.cancelled) {
        Ok(0) => {}
        Ok(status) => return Err(context.fail("stagingFailed", &[("target", MCP_TARGET), ("status", &status.to_string())])),
        Err(reason) => return Err(context.fail("startFailed", &[("program", "repo"), ("reason", &reason)])),
    }
    context.warn("stagedBinary", &[("path", &display(&binary))]);
    require()
}

fn devcontainer_step(context: &Context<'_>, step: &str) -> Result<i32, String> {
    let home = context.variable("HOME").or_else(|| context.variable("USERPROFILE")).map(PathBuf::from).ok_or_else(|| context.fail("homeMissing", &[]))?;
    let user = context.variable("USER").or_else(|| context.variable("USERNAME")).unwrap_or_default();
    let workspace = context.variable("containerWorkspaceFolder").map(PathBuf::from).unwrap_or_else(|| context.root.to_path_buf());
    let lifecycle = devcontainer::Context { workspace: &workspace, home: &home, user: &user, language: context.language, architecture: context.architecture, environment: context.environment, cancelled: context.cancelled };
    devcontainer::run(&devcontainer::System { directory: &workspace, cancelled: context.cancelled }, &lifecycle, step)
}

/// ▶️ Runs `setup` and returns the process exit code.
pub fn run(context: &Context<'_>, host: &dyn Host, segments: &[String]) -> i32 {
    let plan = match plan(segments) {
        Ok(plan) => plan,
        Err(key) => { context.warn(key, &[]); return 1; }
    };
    let outcome = match &plan {
        Plan::Prepare => { context.say("prepare", &[]); Ok(0) }
        Plan::Git => git(context, host).map(|()| 0),
        Plan::Full => full(context, host).map(|()| 0),
        Plan::Postinstall => Ok(postinstall(context, host)),
        Plan::Native(command) => Ok(native(context, host, command)),
        Plan::Deps(kind) => Ok(delegate(context, host, &["deps", kind])),
        Plan::Devcontainer(step) => devcontainer_step(context, step),
    };
    outcome.unwrap_or_else(|message| { (context.err)(&message); 1 })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
