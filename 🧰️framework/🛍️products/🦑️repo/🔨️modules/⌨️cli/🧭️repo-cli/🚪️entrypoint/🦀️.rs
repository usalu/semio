//! 🚪️ One native repository process selects domain, build and explicit MCP ports.

#[path = "🔌️mcp/🦀️.rs"]
mod mcp;
pub use mcp::serve_native_mcp;
pub(crate) use mcp::domain_mcp;
use super::version::{build_operation_index, build_value_option};

/// 🔎 Selects private worker discovery only for a possible internal option.
pub fn may_select_private_worker(first: Option<&std::ffi::OsStr>) -> bool {
    let Some(argument) = first else { return false };
    let bytes = argument.as_encoded_bytes();
    bytes.starts_with(b"--")
        && !matches!(bytes, b"--help" | b"--version" | b"--language" | b"--repo" | b"--json")
        && !bytes.starts_with(b"--language=")
        && !bytes.starts_with(b"--repo=")
}

/// 🚫️ Refuses the former lease spelling before any native or script selection.
pub fn legacy_cache_lease_v1(args: &[String]) -> bool {
    let Some(mut at) = build_operation_index(args) else { return false; };
    if args[at] == "build" { let Some(next) = build_operation_index(&args[at+1..]) else { return false; }; at += next+1; }
    if args[at] != "cache" { return false; }
    let tail = &args[at+1..];
    build_operation_index(tail).is_some_and(|command| tail[command] == "gc" && tail[command+1..].iter().any(|word| word == "--lease" || word.starts_with("--lease=")))
}

/// 🚪 Replaces the frontend with its selected executable on Unix.
#[cfg(unix)]
pub fn execute_handoff(mut command: std::process::Command) -> std::io::Result<i32> {
    use std::os::unix::process::CommandExt;
    semio_framework_repo_profile::flush();
    Err(command.exec())
}

/// 🪟 Keeps the selected executable in an owned job and shares console interrupts on Windows.
#[cfg(windows)]
pub fn execute_handoff(mut command: std::process::Command) -> std::io::Result<i32> {
    use super::script_runtime::windows_child::{ChildJob, ConsoleInterruptGuard, configure_console, exit_code};
    configure_console(&mut command);
    let _console = ConsoleInterruptGuard::new().ok_or_else(std::io::Error::last_os_error)?;
    let (mut child, _job) = ChildJob::spawn(&mut command, true)?;
    semio_framework_repo_profile::phase("spawn.repo",None,||child.wait().map(exit_code))
}

fn port_prefix_option<T: AsRef<std::ffi::OsStr>>(argv: &[T]) -> Option<(bool, usize)> {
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

/// 🧭️ Places the workspace selector first while retaining operating-system paths and the command tail.
pub fn order_repository_prefix(argv: &mut [std::ffi::OsString]) -> Result<(), &'static str> {
    let mut index = 0;
    let mut selected = None;
    while let Some((repo, width)) = port_prefix_option(&argv[index..]) {
        if repo && selected.replace((index, width)).is_some() {
            return Err("--repo specified twice / --repo zweimal angegeben");
        }
        index += width;
    }
    if let Some((index, width)) = selected.filter(|(index, _)| *index != 0) {
        argv[..index + width].rotate_right(width);
    }
    Ok(())
}

/// 🗣️ Resolves the native port's explicit language before passing the remaining words to its own parser.
pub fn port_arguments(argv: &[String]) -> Result<(Option<&'static str>, Vec<String>), String> {
    let mut arguments = Vec::with_capacity(argv.len());
    let mut selected = None;
    let mut words = argv.iter();
    while let Some(word) = words.next() {
        if word == "--" {
            arguments.push(word.clone());
            arguments.extend(words.cloned());
            break;
        }
        if word == "--repo" {
            arguments.push(word.clone());
            arguments.extend(words.next().cloned());
            continue;
        }
        if word == "--language" {
            selected = Some(words.next().map_or("", String::as_str));
        } else if let Some(value) = word.strip_prefix("--language=") {
            selected = Some(value);
        } else {
            arguments.push(word.clone());
        }
    }
    Ok((selected.map(|value| super::help::domain_language(Some(value))).transpose()?, arguments))
}

fn language_prefix_width(argv: &[String]) -> usize {
    let mut width = 0;
    while let Some((false, step)) = port_prefix_option(&argv[width..]) { width += step; }
    width
}

/// 🗣️ Resolves only the language prefix owned by the workspace launcher.
pub fn workspace_language_prefix(argv: &[String]) -> Result<(usize, Option<&'static str>), String> {
    let width = language_prefix_width(argv);
    let (language, _) = port_arguments(&argv[..width])?;
    Ok((width, language))
}

#[path = "../../../📚️library/🎛️commands/✅️verify/🧹️root-hygiene/🦀️.rs"]
mod root_hygiene;

#[path = "../../../📚️library/⚖️laws/🧰️direct-tool-declarations/🦀️.rs"]
mod tool_declarations;
mod tool_spawns;

/// 🔎 Runs supported repository verification at its native entry, before runtime admission.
pub fn run_native_verify(argv: &[String], root: Option<&std::path::Path>) -> Option<i32> {
    let (command, remaining) = argv[language_prefix_width(argv)..].split_first()?;
    if command != "verify" {
        return None;
    }
    let target = remaining.get(language_prefix_width(remaining))?.as_str();
    if !matches!(target, "root-hygiene" | "tool-declarations" | "tool-spawns") {
        return None;
    }
    let (explicit, arguments) = match port_arguments(argv) {
        Ok(arguments) => arguments,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let spawn_options = if target == "tool-spawns" {
        Some(match tool_spawns::Command::parse(arguments.get(2..)?) {
            Ok(command) => Ok(command?),
            Err(option) => Err(option),
        })
    } else {
        None
    };
    let language = match explicit.map_or_else(|| super::help::domain_language(None), Ok) {
        Ok(language) => language,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    if let Some(options) = spawn_options {
        return match options {
            Ok(options) => tool_spawns::run(options, root, language, argv),
            Err(option) => {
                let message = if language == "de" { "Unbekannte Option für das Bereinigen der Werkzeugaufrufe" }
                    else { "Unsupported tool-spawn prune option" };
                eprintln!("[verify tool-spawns] {message}: {option}");
                Some(2)
            }
        };
    }
    if target == "tool-declarations" {
        return run_native_tool_declarations(&arguments[2..], root, language, argv);
    }
    let usage = root_hygiene::usage(language);
    match &arguments[2..] {
        [flag] if matches!(flag.as_str(), "-h" | "--help") => { println!("{usage}"); return Some(0); }
        [] => {}
        _ => { eprintln!("{usage}"); return Some(2); }
    }
    let Some(root) = root else {
        eprintln!("{}", root_hygiene::missing_root(language));
        return Some(2);
    };
    match root_hygiene::run(root, language) {
        Ok(line) => { println!("{line}"); Some(0) }
        Err(lines) => { for line in lines { eprintln!("{line}"); } Some(1) }
    }
}


fn run_native_tool_declarations(args: &[String], root: Option<&std::path::Path>, language: &str, original: &[String]) -> Option<i32> {
    use semio_framework_repo_tool_process::capture_output_scoped;
    use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
    use std::time::{Duration, Instant};
    use tool_declarations::command::{self, ScanError};
    use tool_declarations::document::Rules;

    if !args.iter().all(|arg| matches!(arg.as_str(), "--report" | "--json")) {
        return None;
    }
    let Some(root) = root else {
        eprintln!("{}", if language == "de" { "Kein Repository für Werkzeugdeklarationen gefunden." } else { "No repository found for tool declarations." });
        return Some(2);
    };
    let failed = |reason: &dyn std::fmt::Display| {
        let message = if language == "de" { "Werkzeugdeklarationen konnten nicht geprüft werden" } else { "Cannot verify tool declarations" };
        eprintln!("[verify tool-declarations] {message}: {reason}");
        Some(1)
    };
    let Some(cancelled) = super::version::observe_cancellation() else {
        return failed(&if language == "de" { "Abbruchsignal ist nicht beobachtbar." } else { "Cancellation is unavailable." });
    };
    let valid = OwnedJsonSchemaValidator::compile(command::SCHEMA).and_then(|validator| {
        validator.validate_document_observing(command::AUTHORED, &ValidationControl::new(100_000), &cancelled)
    });
    if cancelled() {
        return Some(130);
    }
    if let Err(error) = valid {
        return failed(&error);
    }
    let document = match command::authored_document() {
        Ok(document) => document,
        Err(error) => return failed(&format_args!("{error:?}")),
    };
    let rules = match Rules::decode(&document) {
        Ok(rules) => rules,
        Err(error) => return failed(&format_args!("{error:?}")),
    };
    let listing = ["ls-files", "-co", "--exclude-standard", "-z"].map(str::to_owned);
    let Some(git) = super::tools::prepare_light_probe(root, root, "git", &listing, original) else {
        return failed(&if language == "de" { "Git konnte nicht vorbereitet werden." } else { "Git is unavailable." });
    };
    let mut last = Instant::now();
    let mut progress = || {
        if last.elapsed() >= Duration::from_secs(2) {
            let message = if language == "de" { "Werkzeugdeklarationen werden geprüft." } else { "Checking tool declarations." };
            eprintln!("[verify tool-declarations] {message}");
            last = Instant::now();
        }
    };
    let listing = capture_output_scoped(git, Duration::from_secs(120), 512 * 1024 * 1024, Some(&cancelled), &mut progress);
    if cancelled() {
        return Some(130);
    }
    let listing = match listing {
        Ok(listing) if listing.exit == Some(0) && !listing.overflow => listing.stdout,
        Ok(listing) if listing.interruption.is_some() => return listing.interruption.map(|signal| 128 + signal),
        Ok(listing) => return failed(&format_args!("git-ls-files-failed:{}", String::from_utf8_lossy(&listing.stderr).trim())),
        Err(error) => return failed(&error),
    };
    let report = command::scan(root, &listing, &rules, &cancelled, progress);
    if cancelled() {
        return Some(130);
    }
    match report {
        Ok(report) => {
            let json = args.iter().any(|arg| arg == "--json");
            let report_only = args.iter().any(|arg| arg == "--report");
            semio_framework_repo_profile::mark("verify.tool-declarations.native", None);
            match report.write(std::io::stdout().lock(), language, json, report_only) {
                Ok(code) => Some(code),
                Err(error) => failed(&error),
            }
        }
        Err(ScanError::EmptyScope) => failed(&"direct-tool-declarations-empty-scope"),
        Err(ScanError::Scope(error)) => failed(&error),
        Err(ScanError::Documents(error)) => failed(&format_args!("{error:?}")),
    }
}

/// 📍️ Reads a leading repository selector without converting filesystem arguments to Unicode.
pub fn repository_prefix(argv: &[std::ffi::OsString]) -> Result<(Option<&std::path::Path>, &[std::ffi::OsString]), &'static str> {
    let Some(first) = argv.first() else { return Ok((None, argv)); };
    let (value, rest) = if first == "--repo" {
        (argv.get(1).map(std::ffi::OsString::as_os_str), argv.get(2..).unwrap_or_default())
    } else if let Some(value) = first.as_encoded_bytes().strip_prefix(b"--repo=") {
        (Some(unsafe { std::ffi::OsStr::from_encoded_bytes_unchecked(value) }), &argv[1..])
    } else { return Ok((None, argv)); };
    let value = value.filter(|value| !value.is_empty() && !value.as_encoded_bytes().starts_with(b"-"))
        .ok_or("--repo requires a directory / --repo benötigt ein Verzeichnis")?;
    if rest.first().is_some_and(|word| word == "--repo" || word.as_encoded_bytes().starts_with(b"--repo=")) {
        return Err("--repo specified twice / --repo zweimal angegeben");
    }
    Ok((Some(std::path::Path::new(value)), rest))
}

/// 🧭️ The owned process route and its unchanged argument vector.
#[derive(Debug, PartialEq, Eq)]
pub struct NativeEntrypointPlan { pub kind: &'static str, pub arguments: Vec<String> }

/// 🧳️ Carries the parsed launcher input and original OS arguments through runtime admission.
pub struct RuntimeArguments<'a> {
    pub(super) arguments: &'a [String],
    pub(super) options: &'a [String],
    pub(super) script_path: Option<&'a std::ffi::OsStr>,
    pub(super) tail: &'a [std::ffi::OsString],
}

impl NativeEntrypointPlan {
    /// 🧳️ Separates launcher options from the operating-system arguments passed to a child.
    pub fn runtime_arguments<'a>(&'a self, raw: &'a [std::ffi::OsString], unicode_prefix: usize) -> Option<RuntimeArguments<'a>> {
        let (script_path, tail) = if unicode_prefix == raw.len() {
            (None, &[][..])
        } else {
            match self.kind {
                "workspace" => (None, raw.get(unicode_prefix..)?),
                "build" => {
                    let boundary = raw.get(..unicode_prefix)?.iter().position(|word| word == "--")?;
                    (None, &raw[boundary + 1..])
                }
                "script" => {
                    let index = script_index(&self.arguments)?;
                    if unicode_prefix < index { return None; }
                    (Some(raw.get(index)?.as_os_str()), &raw[index + 1..])
                }
                _ => return None,
            }
        };
        let options = &self.arguments[..self.arguments.len().checked_sub(tail.len())?];
        Some(RuntimeArguments { arguments: &self.arguments, options, script_path, tail })
    }
}

/// 🎯️ Reads the existing repository-root option before the generic MCP protocol starts.
pub fn read_native_mcp_root_option(arguments: &[String]) -> Result<Option<String>, String> {
 match arguments {
  [] => Ok(None),
  [flag, value] if flag == "--repo" && !value.is_empty() && !value.starts_with('-') => Ok(Some(value.clone())),
  [value] if value.starts_with("--repo=") && value.len() > 7 => Ok(Some(value[7..].to_owned())),
  _ => Err("Expected mcp [--repo <directory>] / Erwartet mcp [--repo <Verzeichnis>]".into()),
 }
}

/// 🔌 Public MCP command options. The protocol itself receives only a validated profile and root.
pub struct McpOptions {
    pub profile: semio_framework_repo_mcp::Profile,
    pub root: Option<String>,
    pub dry_run: bool,
}

impl McpOptions {
    pub fn parse(arguments: &[String], environment_profile: &str) -> Result<Self, String> {
        let mut words = arguments.iter().map(String::as_str);
        let mut kind = None;
        let mut root = None;
        let mut dry_run = false;
        while let Some(word) = words.next() {
            if word == "--dry-run" {
                dry_run = true;
            } else if word == "--repo" || word.starts_with("--repo=") {
                let value = word.strip_prefix("--repo=").or_else(|| words.next())
                    .filter(|value| !value.is_empty() && !value.starts_with('-'))
                    .ok_or("--repo requires a directory / --repo benötigt ein Verzeichnis")?;
                if root.replace(value.to_owned()).is_some() { return Err("--repo specified twice / --repo zweimal angegeben".into()); }
            } else if word.starts_with('-') || kind.replace(word).is_some() {
                return Err("Expected mcp [kind] [--repo <directory>] [--dry-run] / Erwartet mcp [Profil] [--repo <Verzeichnis>] [--dry-run]".into());
            }
        }
        let profile = semio_framework_repo_mcp::Profile::parse(kind.unwrap_or(environment_profile)).map_err(|error| error.to_string())?;
        Ok(Self { profile, root, dry_run })
    }
}


/// 🏠️ Binds a native MCP process to a validated explicit or discovered repository directory.
pub fn resolve_native_mcp_root(arguments: &[String], current: &std::path::Path) -> Result<std::path::PathBuf, String> {
 let selected = read_native_mcp_root_option(arguments)?;
 let workspace = std::env::var_os("SEMIO_WORKSPACE_ROOT");
 let repo = std::env::var_os("REPO_ROOT");
 semio_framework_repo_workspace::select_mcp_root(current, selected.as_deref().map(std::path::Path::new), workspace.as_deref().map(std::path::Path::new), repo.as_deref().map(std::path::Path::new))
}

/// 🧲️ Selects the process port before domain flag parsing.
pub fn plan_native_entrypoint(argv: &[String]) -> NativeEntrypointPlan {
    plan_with(argv, |name| BUILD_VERBS.contains(&name))
}

/// 🔨️ Plans with explicit build verbs.
pub fn plan_native_entrypoint_with(verbs: &[String], argv: &[String]) -> NativeEntrypointPlan {
    plan_with(argv, |name| verbs.iter().any(|verb| verb == name))
}

fn plan_with(argv: &[String], is_build: impl Fn(&str) -> bool) -> NativeEntrypointPlan {
    let preserve = |kind| NativeEntrypointPlan { kind, arguments: argv.to_vec() };
    if argv.iter().map(String::as_str).take(4).eq(["dev", "mcp", "stdio", "os"]) || argv.iter().map(String::as_str).take(4).eq(["dev", "mcp", "inspector", "os"]) {
        return preserve("workspace");
    }
    let mut prefix = 0;
    while let Some((_, width)) = port_prefix_option(&argv[prefix..]) { prefix += width; }
    if let Some((_, rest)) = argv[prefix..].split_first().filter(|(word, _)| word.as_str() == "journeys") {
        let arguments = argv[..prefix].iter().cloned().chain(JOURNEYS_ARGUMENTS.iter().map(|word| (*word).to_owned()))
            .chain(rest.iter().cloned()).collect();
        return NativeEntrypointPlan { kind: "build", arguments };
    }
    if let Some(kind) = argv.get(prefix).and_then(|word| match word.as_str() {
        "mcp" => Some("mcp"), "dashboard" => Some("dashboard"), _ => None,
    }) {
        let arguments = argv[..prefix].iter().chain(&argv[prefix + 1..]).cloned().collect();
        return NativeEntrypointPlan { kind, arguments };
    }
    let Some(first) = argv.first() else { return preserve("build"); };
    if let Some(index) = build_operation_index(argv).filter(|index| {
        argv[*index] == "build" && is_build("stage") && native_build_owner(argv) == Some("stage")
    }) {
        return NativeEntrypointPlan { kind: "build", arguments: argv[..index].iter().chain(&argv[index + 1..]).cloned().collect() };
    }
    if let Some(arguments) = plan_build_alias(argv) { return NativeEntrypointPlan { kind: "build", arguments }; }
    match first.as_str() {
        "--help" | "-h" | "--version" | "-V" | "--tool" => preserve("build"),
        _ if first.starts_with("--tool=") || first.starts_with("--service=") => preserve("build"),
        _ if script_index(&argv[prefix..]).is_some() => preserve("script"),
        _ if is_build(first) || first.starts_with("--") && prefixed_build_operation(argv, &is_build) => preserve("build"),
        _ if argv.get(prefix).is_some_and(|word| is_workspace_command(word)) => preserve("workspace"),
        _ => preserve("domain"),
    }
}

/// 🧭️ `repo journeys <suite> …` runs the os-dev `journeys` target as a native-owner command (neutral vector `journeysArguments`).
const JOURNEYS_ARGUMENTS: [&str; 4] = ["run", "@semio-tech/framework-os-dev:journeys", "--output=stream", "--"];

/// 🧭️ Lists the workspace registry commands served by the script router.
pub fn workspace_commands() -> &'static [&'static str] {
    WORKSPACE_COMMANDS
}

fn is_workspace_command(word: &str) -> bool {
    workspace_commands().contains(&word)
}

fn prefixed_build_operation(argv: &[String], is_build: &impl Fn(&str) -> bool) -> bool {
    let declared = build_operation_index(argv).and_then(|index| argv.get(index)).is_some_and(|word| {
        matches!(word.as_str(), "--help" | "-h" | "--version" | "-V") || is_build(word)
    });
    declared || is_build("cache") && semio_framework_repo_task_cache_status::selects(argv, std::env::var("SEMIO_BUILD_TOOL").ok().as_deref())
}

/// 🧭️ Selects the prospective native owner before that owner parses its own command.
pub fn native_build_owner(argv: &[String]) -> Option<&str> {
    let owner = argv[native_build_operation_index(argv)?].as_str();
    (!owner.starts_with('-')).then_some(owner)
}

fn native_build_operation_index(argv: &[String]) -> Option<usize> {
    let index = build_operation_index(argv)?;
    if argv[index] == "build" { return Some(index + 1 + build_operation_index(&argv[index + 1..])?); }
    Some(index)
}

struct BuildAlias {
    command: &'static str,
    operation: &'static str,
    path_operands: bool,
    any_of: &'static [&'static str],
    insert: &'static [&'static str],
}

fn has_path_operands(args: &[String]) -> bool {
    let mut operands_only = false;
    let mut path = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if !operands_only {
            match word.as_str() {
                "--" => { operands_only = true; continue; }
                "--json" | "--bail" | "--local" | "--remote-only" => continue,
                value if build_value_option(value.split_once('=').map_or(value, |(flag, _)| flag)) => {
                    if !value.contains('=') && words.next().is_none() { return false; }
                    continue;
                }
                _ => {}
            }
        }
        if word.is_empty() || (!operands_only && word.starts_with('-')) || word.contains("://") { return false; }
        path |= word.contains(['/', '\\', '.']);
    }
    path || operands_only
}

fn plan_build_alias(argv: &[String]) -> Option<Vec<String>> {
    let index = build_operation_index(argv)?;
    let command = argv.get(index)?;
    let alias = BUILD_ALIASES.iter().find(|row| row.command == command)?;
    let rest = &argv[index + 1..];
    let head = rest.iter().map(String::as_str).take_while(|word| *word != "--");
    let contains = |flag: &str| head.clone().any(|word| word == flag);
    if !alias.any_of.iter().any(|flag| contains(flag)) && !(alias.path_operands && has_path_operands(rest)) { return None; }
    let mut result = argv[..index].to_vec();
    result.push(alias.operation.to_owned());
    result.extend(alias.insert.iter().filter(|flag| !contains(flag)).map(|flag| (*flag).to_owned()));
    result.extend_from_slice(rest);
    Some(result)
}

/// 📜️ The script file extensions a script route accepts (neutral vector `scriptExtensions`).
const SCRIPT_EXTENSIONS: [&str; 3] = [".ts", ".mjs", ".js"];

/// 🔢️ The index of the script argument when only the neutral watch and cwd options precede it.
pub(super) fn script_index(argv: &[String]) -> Option<usize> {
 let mut index = 0;
 while index < argv.len() { if argv[index] == "--watch" || argv[index].starts_with("--cwd=") { index += 1; } else if argv[index] == "--cwd" { index += 2; } else { break; } }
 (index < argv.len() && SCRIPT_EXTENSIONS.iter().any(|extension| argv[index].ends_with(extension))).then_some(index)
}

struct NativeHandler {
    name: &'static str,
    run: fn(&[String]) -> Option<i32>,
}
include!(concat!(env!("OUT_DIR"), "/build-verbs.rs"));

/// 🎛️ Gives only the selected operation's registered native handlers the invocation.
fn route_subcommand(args: &[String]) -> Option<&str> {
    super::version::build_options::subcommand(&args[native_build_operation_index(args)? + 1..])
}

/// 🏠️ Whether a native query may be served before the account mesh is checked.
pub fn is_local_native_query(args: &[String]) -> bool {
    native_build_owner(args).is_some_and(|owner| local_native_query(owner, route_subcommand(args)))
}

/// 🏛️ Whether the sealed mode variable of the environment asks to promote the implementation, which only the sealed front door does: no native handler may answer such a start, or the promotion would be skipped without a word.
/// @see ../../../📚️library/🏗️build/🏛️sealed/🔣️.json
pub(super) fn promotion_requested(env: impl Fn(&str) -> Option<String>) -> bool {
    static SEALED: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../../📚️library/🏗️build/🏛️sealed/🔣️.json")).expect("sealed door policy"));
    SEALED["modeVariable"].as_str().and_then(|variable| env(variable)).is_some_and(|value| value.eq_ignore_ascii_case("promote"))
}

pub fn run_native_build(args: &[String]) -> Option<i32> {
    if promotion_requested(|name| std::env::var(name).ok()) { return None; }
    let owner = native_build_owner(args)?;
    let handlers = native_handlers(owner);
    if handlers.is_empty() { return None; }
    if query_route(owner, route_subcommand(args)) { super::run_record::declare_query(); }
    let result = semio_framework_repo_profile::phase("cli.native", Some(owner), || {
        handlers.iter().find_map(|handler| {
            let code = (handler.run)(args)?;
            semio_framework_repo_profile::mark("cli.native.handler", Some(handler.name));
            Some(code)
        })
    });
    if result.is_some() { semio_framework_repo_profile::mark("cli.native.served",Some(owner)); }
    result
}

#[cfg(test)]
mod tests {
 #[test]
 fn command_words_skip_every_global_prefix_option() {
     let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
     for line in ["run x", "--language=de run x", "--language de run x", "--repo=/r run x", "--repo /r --language=en run x"] { assert_eq!(super::command_words(&words(line)), &words("run x")[..], "{line}"); }
 }
 #[test]
 fn legacy_lease_refusal_precedes_selection() {
     for words in [vec!["cache", "gc", "--area=cargo-unit-hashes", "--lease"], vec!["--tool=nx", "cache", "gc", "--lease"], vec!["cache", "gc", "--lease"]] {
         let args: Vec<String> = words.into_iter().map(Into::into).collect();
         assert!(super::legacy_cache_lease_v1(&args));
     }
     let args: Vec<String> = ["cache", "cargo-unit-hashes-lease", "--store=/safe"].into_iter().map(Into::into).collect();
     assert!(!super::legacy_cache_lease_v1(&args));
     let child: Vec<String> = ["run", "cache", "gc", "--lease"].into_iter().map(Into::into).collect();
     assert!(!super::legacy_cache_lease_v1(&child));
 }
 #[test]
 fn stage_build_plan_matches_public_argument_vectors() {
     use semio_framework_repo_stage_lock::ingress::{self, Operation};
     let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🧪️tests/ingress.json")).unwrap();
     for row in fixture["cases"].as_array().unwrap() {
         let arguments: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
         let plan = super::plan_native_entrypoint(&arguments);
         let observed = (plan.kind == "build" && super::native_build_owner(&plan.arguments) == Some("stage"))
             .then(|| ingress::parse(&plan.arguments)).flatten().map(|request| {
                 let arguments: &[String] = match request.operation { Operation::Lock => &[], Operation::Cargo { args, .. } => args };
                 serde_json::json!({"command":request.operation.name(),"stage":request.stage,"json":request.json,"arguments":arguments})
             });
         assert_eq!(serde_json::json!(observed), row["selection"], "{}", row["name"]);
     }
 }

 #[test]
 fn query_routes_match_public_argument_vectors() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/query-route.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let args = serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
         let owner = super::native_build_owner(&args).unwrap();
         assert_eq!(super::query_route(owner, super::route_subcommand(&args)), row["query"] == true, "{args:?}");
         assert_eq!(super::is_local_native_query(&args), row["localNative"] == true, "{args:?}");
     }
 }

 #[test]
 fn catalogue_queries_are_read_only_tools() {
     let surface: serde_json::Value = serde_json::from_str(include_str!("../../../🔌️mcp/🖼️assets/🏗️build-surface.json")).unwrap();
     for tool in surface["tools"].as_array().unwrap() {
         let operation = tool["operation"].as_str().unwrap();
         let subcommand = tool["subcommand"].as_str().filter(|value| !value.is_empty());
         if super::query_route(operation, subcommand) { assert_eq!(tool["kind"], "query", "{operation} {subcommand:?}"); }
     }
 }

 #[test]
 fn promotion_requests_match_public_environment_vectors() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/seal-promotion.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let value = row["value"].as_str().map(str::to_owned);
         assert_eq!(super::promotion_requested(|_| value.clone()), row["promotion"] == true, "{value:?}");
     }
 }

 #[test]
 fn native_build_owner_matches_public_argument_vectors() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/build-owner.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let args = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
         assert_eq!(super::native_build_owner(&args).unwrap_or("none"), row["owner"].as_str().unwrap(), "{args:?}");
     }
 }
 #[test]
 fn repository_prefix_matches_shared_os_argument_cases() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/repo-prefix.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let mut arguments: Vec<std::ffi::OsString> = row["args"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().into()).collect();
         let ordered = super::order_repository_prefix(&mut arguments);
         match ordered.and_then(|()| super::repository_prefix(&arguments)) {
             Ok((root, remaining)) => {
                 assert_eq!(serde_json::json!(root), row["root"]);
                 assert_eq!(serde_json::json!(remaining.iter().map(|value| value.to_str().unwrap()).collect::<Vec<_>>()), row["remaining"]);
             }
             Err(error) => assert!(error.contains(row["error"].as_str().expect("expected success")), "{error}"),
         }
     }
 }

 #[cfg(unix)]
 #[test]
 fn repository_prefix_preserves_nonunicode_paths_and_arguments() {
     use std::os::unix::ffi::{OsStrExt, OsStringExt};
     let arguments = [std::ffi::OsString::from_vec(b"--repo=raw-\xff".to_vec()), "probe.ts".into(), std::ffi::OsString::from_vec(b"value-\xfe".to_vec())];
     let (root, rest) = super::repository_prefix(&arguments).unwrap();
     assert_eq!(root.unwrap().as_os_str().as_bytes(), b"raw-\xff");
     assert_eq!(rest[1].as_bytes(), b"value-\xfe");
 }

 #[test]
 fn native_ports_resolve_only_their_own_language_flags() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/port-language.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let args = serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
         let result = super::port_arguments(&args);
         assert_eq!(result.is_err(), row["invalid"] == true, "{args:?}");
         if let Ok((language, remaining)) = result {
             assert_eq!(serde_json::json!(language), row["language"]);
             assert_eq!(serde_json::json!(remaining), row["remaining"]);
         }
     }
 }

 #[test]
 fn every_verb_accepts_the_language_flag_in_both_languages() {
  let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/language-flag.json")).unwrap();
  let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
  let mut listed: Vec<String> = super::super::help::known_command_words("en").split(", ").map(str::to_owned).chain(["help".to_owned(), "version".to_owned()]).collect();
  let mut declared = strings(&cases["verbs"]);
  listed.sort();
  listed.dedup();
  declared.sort();
  assert_eq!(declared, listed, "the fixture lists every verb");
  let root = super::super::root_command();
  for language in strings(&cases["languages"]) {
   for verb in &declared {
    for spelling in cases["spellings"].as_array().unwrap() {
     let words: Vec<String> = std::iter::once(verb.clone()).chain(strings(spelling).into_iter().map(|word| word.replace("<l>", &language))).collect();
     let (chosen, rest) = super::port_arguments(&words).unwrap();
     assert_eq!(chosen, Some(if language == "en" { "en" } else { "de" }), "{words:?}");
     assert_eq!(rest, [verb.clone()], "{words:?}");
    }
    for spelling in cases["leading"].as_array().unwrap() {
     let head: Vec<String> = strings(spelling).into_iter().map(|word| word.replace("<l>", &language)).collect();
     let words: Vec<String> = head.iter().cloned().chain([verb.clone(), "--help".into()]).collect();
     let (width, chosen) = super::workspace_language_prefix(&words).unwrap();
     assert_eq!((width, chosen), (head.len(), Some(if language == "en" { "en" } else { "de" })), "{words:?}");
    }
    if root.child(verb).is_some() {
     let fill = |spelling: &serde_json::Value| strings(spelling).into_iter().map(|word| word.replace("<l>", &language)).collect::<Vec<_>>();
     for spelling in cases["spellings"].as_array().unwrap() {
      let words: Vec<String> = std::iter::once(verb.clone()).chain(fill(spelling)).chain(["--help".to_owned()]).collect();
      let parsed = semio_framework_repo_cli_command_framework::parse(&root, &words).unwrap_or_else(|error| panic!("{words:?}: {error}"));
      assert_eq!(parsed.explicit_language(), Some(language.as_str()), "{words:?}");
     }
     for spelling in cases["leading"].as_array().unwrap() {
      let words: Vec<String> = fill(spelling).into_iter().chain([verb.clone(), "--help".to_owned()]).collect();
      let parsed = semio_framework_repo_cli_command_framework::parse(&root, &words).unwrap_or_else(|error| panic!("{words:?}: {error}"));
      assert_eq!(parsed.explicit_language(), Some(language.as_str()), "{words:?}");
     }
    }
    for refused in strings(&cases["refused"]) {
     let words = [verb.clone(), refused.replace("<l>", &language)];
     assert_eq!(super::port_arguments(&words).unwrap(), (None, words.to_vec()), "{words:?}");
    }
   }
  }
 }

 #[test]
 fn mcp_public_profile_and_root_options_follow_shared_cases() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/mcp-options.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let args = serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
         let parsed = super::McpOptions::parse(&args, row["env"].as_str().unwrap_or_default());
         assert_eq!(parsed.is_err(), row["invalid"] == true, "{args:?}");
         if let Ok(options) = parsed {
             assert_eq!(options.profile.kind(), row["profile"]);
             assert_eq!(serde_json::json!(options.root), row["root"]);
             assert_eq!(options.dry_run, row["dryRun"]);
         }
     }
 }

 #[test]
 fn native_mcp_repository_option_matches_shared_root_vectors() {
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🏠️workspace/🧭️root-selection/🧪️tests/🧫️fixtures/🔣️.json")).expect("shared root vectors");
  for row in fixture["optionCases"].as_array().expect("option cases") {
   let argv: Vec<String> = row["args"].as_array().expect("args").iter().map(|value| value.as_str().expect("argument").to_owned()).collect();
   let result = super::read_native_mcp_root_option(&argv);
   assert_eq!(result.is_ok(), row["accepted"].as_bool().expect("acceptance"));
   if let Ok(value) = result { assert_eq!(serde_json::json!(value), row["root"]); }
  }
 }

 #[test]
 fn native_entrypoint_matches_neutral_vectors() {
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/🔣️.json")).unwrap();
  assert_eq!(serde_json::json!(&*super::BUILD_VERBS), fixture["buildVerbs"]);
  for row in fixture["vectors"].as_array().unwrap() {
   let argv: Vec<String> = row["argv"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
   let actual = super::plan_native_entrypoint(&argv);
   let expected = row.get("native").unwrap_or(row);
   assert_eq!(actual.kind, expected["kind"].as_str().unwrap(), "{}", row["id"]);
   assert_eq!(serde_json::json!(actual.arguments), expected["arguments"], "{}", row["id"]);
  }
 }
 #[test]
 fn workspace_commands_match_neutral_vectors() {
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/🔣️.json")).unwrap();
  assert_eq!(serde_json::json!(super::workspace_commands()), fixture["workspaceCommands"]);
  for row in fixture["vectors"].as_array().unwrap().iter().filter(|row| row["workspaceHelp"].is_string()) {
   let argv=row["argv"].as_array().unwrap();
   let language=argv.last().unwrap().as_str().unwrap().strip_prefix("--language=").unwrap();
   assert_eq!(super::workspace_help_page(argv[0].as_str().unwrap(),language),row["workspaceHelp"].as_str());
  }
  for row in fixture["vectors"].as_array().unwrap().iter().filter(|row| row["native"]["kind"] == "script") {
   let argv=row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
   assert_eq!(super::plan_native_entrypoint(&argv).kind, "script");
   let (width, _) = super::workspace_language_prefix(&argv).unwrap();
   assert!(super::script_index(&argv[width..]).is_some());
  }
  for row in fixture["vectors"].as_array().unwrap().iter().filter(|row| row.get("workspacePrefix").is_some()) {
   let argv=row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
   let (width, language)=super::workspace_language_prefix(&argv).unwrap();
   assert_eq!(serde_json::json!({"width":width,"language":language}), row["workspacePrefix"]);
   assert_eq!(super::plan_native_entrypoint(&argv).kind, "workspace");
  }
  let registry: serde_json::Value = serde_json::from_str(include_str!("../../../📚️library/🎛️commands/🗂️registry/🔣️.json")).unwrap();
  let root = super::super::root_command();
  for row in registry["commands"].as_array().unwrap() {
   let name = row["id"].as_str().unwrap();
   for language in registry["languages"].as_array().unwrap() {
    assert_eq!(super::workspace_help_page(name, language.as_str().unwrap()).is_some(), name != "repo", "{name}");
   }
   assert_eq!(super::is_workspace_command(name), !super::BUILD_VERBS.contains(&name)
       && !matches!(name, "mcp" | "dashboard") && root.child(name).is_none(), "{name}");
  }
 }

 #[test]
 fn journeys_runs_as_a_native_owner_target() {
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/🔣️.json")).unwrap();
  assert_eq!(serde_json::json!(&super::JOURNEYS_ARGUMENTS), fixture["journeysArguments"]);
 }

 #[test]
 fn every_listed_command_dispatches() {
  let root = super::super::root_command();
  for language in ["en", "de"] {
   for word in super::super::help::known_command_words(language).split(", ") {
    let plan = super::plan_native_entrypoint(&[word.to_owned()]);
    assert!(plan.kind != "domain" || root.child(word).is_some(), "listed but unknown: {word}");
   }
  }
 }

 #[test]
 fn public_commands_skip_private_worker_discovery() {
     let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/private-worker-selection.json")).unwrap();
     for row in rows.as_array().unwrap() {
         let arguments: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
         let first = arguments.first().map(std::ffi::OsStr::new);
         assert_eq!(super::may_select_private_worker(first), row["probeWorkers"].as_bool().unwrap(), "{arguments:?}");
     }
 }

}
