//! 🚪️ One native repository process selects domain, build and explicit MCP ports.

#[path = "🔌️mcp/🦀️.rs"]
mod mcp;
pub use mcp::serve_native_mcp;
pub(crate) use mcp::domain_mcp;

/// 🔎 Selects private worker discovery only for a possible internal option.
pub fn may_select_private_worker(first: Option<&std::ffi::OsStr>) -> bool {
    let Some(argument) = first else { return false };
    let bytes = argument.as_encoded_bytes();
    bytes.starts_with(b"--")
        && !matches!(bytes, b"--help" | b"--version" | b"--lang" | b"--repo" | b"--json")
        && !bytes.starts_with(b"--lang=")
        && !bytes.starts_with(b"--repo=")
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

static SELECTED_REPOSITORY: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// 🪢️ Binds the canonical repository selected at process startup.
pub fn bind_repository(path: &std::path::Path) {
    SELECTED_REPOSITORY.set(path.to_path_buf()).expect("one public repository selector");
}

pub(super) fn selected_repository() -> Option<&'static std::path::Path> {
    SELECTED_REPOSITORY.get().map(std::path::PathBuf::as_path)
}

fn port_prefix_option<T: AsRef<std::ffi::OsStr>>(argv: &[T]) -> Option<(bool, usize)> {
    let first = argv.first()?.as_ref().as_encoded_bytes();
    match first {
        b"--repo" | b"--lang" if argv.len() >= 2 => Some((first == b"--repo", 2)),
        value if value.starts_with(b"--repo=") => Some((true, 1)),
        value if value.starts_with(b"--lang=") => Some((false, 1)),
        _ => None,
    }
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
        if word == "--lang" {
            selected = Some(words.next().map_or("", String::as_str));
        } else if let Some(value) = word.strip_prefix("--lang=") {
            selected = Some(value);
        } else {
            arguments.push(word.clone());
        }
    }
    Ok((selected.map(|value| super::help::domain_language(Some(value))).transpose()?, arguments))
}

/// 🗣️ Resolves only the language prefix owned by the workspace launcher.
pub fn workspace_language_prefix(argv: &[String]) -> Result<(usize, Option<&'static str>), String> {
    let mut width = 0;
    while let Some((false, step)) = port_prefix_option(&argv[width..]) { width += step; }
    let (language, _) = port_arguments(&argv[..width])?;
    Ok((width, language))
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
    if argv.iter().map(String::as_str).take(4).eq(["dev", "mcp", "stdio", "os"]) {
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
    declared || is_build("cache") && semio_framework_repo_task_cache_status::selects(argv)
}

/// 🧭️ Selects the prospective native owner before that owner parses its own command.
pub fn native_build_owner(argv: &[String]) -> Option<&str> {
    let index = build_operation_index(argv)?;
    let mut command = argv[index].as_str();
    if command == "build" {
        let nested = &argv[index + 1..];
        command = nested[build_operation_index(nested)?].as_str();
    }
    (!command.starts_with('-')).then_some(command)
}

fn build_value_option(flag: &str) -> bool {
    matches!(flag, "--lang" | "--workers" | "--graph-policy" | "--tool")
}

pub(super) fn build_operation_index(argv: &[String]) -> Option<usize> {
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
pub fn run_native_build(args: &[String]) -> Option<i32> {
    let owner = native_build_owner(args)?;
    let handlers = native_handlers(owner);
    if handlers.is_empty() { return None; }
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
 fn stage_build_plan_matches_public_argument_vectors() {
     use semio_framework_repo_stage_lock::ingress::{self, Operation};
     let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🧪️tests/ingress.json")).unwrap();
     for row in fixture["cases"].as_array().unwrap() {
         let arguments: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
         let plan = super::plan_native_entrypoint(&arguments);
         let observed = (plan.kind == "build" && super::native_build_owner(&plan.arguments) == Some("stage"))
             .then(|| ingress::parse(&plan.arguments)).flatten().map(|request| {
                 let arguments: &[String] = match request.operation { Operation::Lock => &[], Operation::Metadata { args, .. } => args };
                 serde_json::json!({"command":request.operation.name(),"stage":request.stage,"json":request.json,"arguments":arguments})
             });
         assert_eq!(serde_json::json!(observed), row["selection"], "{}", row["name"]);
     }
 }

 #[test]
 fn native_build_owner_matches_public_argument_vectors() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/build-owner.json")).unwrap();
     for row in cases.as_array().unwrap() {
         let args = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
         assert_eq!(super::native_build_owner(&args).unwrap_or("none"), row["owner"].as_str().unwrap(), "{args:?}");
     }
 }
 #[test]
 fn repository_prefix_matches_shared_os_argument_cases() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/repo-prefix.json")).unwrap();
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
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/port-language.json")).unwrap();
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
 fn mcp_public_profile_and_root_options_follow_shared_cases() {
     let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/mcp-options.json")).unwrap();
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
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/🔣️.json")).unwrap();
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
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/🔣️.json")).unwrap();
  assert_eq!(serde_json::json!(super::workspace_commands()), fixture["workspaceCommands"]);
  for row in fixture["vectors"].as_array().unwrap().iter().filter(|row| row["workspaceHelp"].is_string()) {
   let argv=row["argv"].as_array().unwrap();
   let language=argv.last().unwrap().as_str().unwrap().strip_prefix("--lang=").unwrap();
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
  let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/🔣️.json")).unwrap();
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
     let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚪️entrypoint/private-worker-selection.json")).unwrap();
     for row in rows.as_array().unwrap() {
         let arguments: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
         let first = arguments.first().map(std::ffi::OsStr::new);
         assert_eq!(super::may_select_private_worker(first), row["probeWorkers"].as_bool().unwrap(), "{arguments:?}");
     }
 }

}
