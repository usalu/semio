//! 🚀️ The process entry and the projections: `run` on the process streams and the JSON projections the language-agnostic test adapters read.

use super::command_tree::DEFAULT_TIMEOUT_NANOSECONDS;
use super::root_command;
use semio_framework_repo_cli_command_framework::{parse, CliError, Config, FlagValue, Invocation, InvocationRoot};
use semio_framework_repo_cli_event_stream::{go_json, graphql_events, render, Event, Format, EXIT_ERROR, EXIT_OK};
use semio_framework_repo_cli_mcp_verb::RepoRepository;
use semio_framework_repo_cli_tree_source_and_search::export_entities;
use semio_framework_repo_graphql::RecordingContext;
use serde_json::{json, Map, Value as Json};
use std::collections::BTreeMap;
use std::io::Write;

//#region 🧭️RepoCli
//#region 🧪️Projection

/// 🧾️ Parses one argv against the repo command tree and projects the selected command path, the
/// operands, only the flags the caller passed, and whether `--help` short-circuited, as JSON text.
pub fn projection(argv: &[String]) -> Result<String, String> {
    let root = root_command();
    let parsed = parse(&root, argv)?;
    let path: Vec<Json> = parsed.chain.iter().map(|command| Json::String(command.name().to_string())).collect();
    let positional: Vec<Json> = if parsed.help { Vec::new() } else { parsed.positional.iter().cloned().map(Json::String).collect() };
    let flags: Map<String, Json> = parsed.flags.iter().filter(|(_, (_, changed))| *changed).map(|(name, (value, _))| (name.clone(), value.projection())).collect();
    let mut projection = Map::new();
    projection.insert("path".to_string(), Json::Array(path));
    projection.insert("positional".to_string(), Json::Array(positional));
    projection.insert("flags".to_string(), Json::Object(flags));
    projection.insert("help".to_string(), Json::Bool(parsed.help));
    Ok(go_json(&Json::Object(projection)))
}

/// 📖️ The usage text of one command path below the root, `None` when no such command exists.
pub fn usage(path: &[String]) -> Option<String> {
    let root = root_command();
    let mut command = &root;
    for name in path {
        command = command.child(name)?;
    }
    Some(command.help())
}

/// 🗺️ Every command path of the tree, root first, each as `/`-joined names.
pub fn command_paths() -> Vec<String> {
    let root = root_command();
    let mut paths = vec![String::new()];
    for child in &root.children {
        paths.push(child.name().to_string());
        for grandchild in &child.children {
            paths.push(format!("{}/{}", child.name(), grandchild.name()));
        }
    }
    paths
}

/// 🔤️ The format a projection names: `json`, `md`, anything else is the human text.
fn projection_format(raw: &str) -> Format {
    Format::parse(raw)
}

/// 🖨️ Renders one recorded event stream given as JSON text and answers `out`, `err` and
/// `exitCode` as JSON text.
pub fn render_stream_json(events: &str, format: &str, is_tty: bool, verbose: bool, elapsed_ms: i64) -> Result<String, String> {
    let events: Vec<Event> = serde_json::from_str(events).map_err(|error| error.to_string())?;
    let rendered = render(&events, projection_format(format), is_tty, verbose, elapsed_ms);
    Ok(go_json(&json!({ "out": rendered.out, "err": rendered.err, "exitCode": rendered.exit_code })))
}

/// 🕸️ Executes one document against a recorded repository and answers the three renderings of the
/// stream plus its exit code, as JSON text.
pub fn graphql_roundtrip_json(records: &str, query: &str, variables: &str) -> Result<String, String> {
    let recording = RecordingContext::from_text(records).map_err(|error| error.message)?;
    let variables: Map<String, Json> = if variables.trim().is_empty() { Map::new() } else { serde_json::from_str(variables).map_err(|error| error.to_string())? };
    let events = graphql_events(&recording, query, &variables);
    let ndjson = render(&events, Format::Json, false, false, 0);
    let human = render(&events, Format::Text, false, false, 0);
    let markdown = render(&events, Format::Markdown, false, false, 0);
    Ok(go_json(&json!({ "ndjson": ndjson.out, "human": human.out, "markdown": markdown.out, "exitCode": ndjson.exit_code })))
}

/// 🧪️ The invocations the `test` verb would announce for one snapshot and one operand list, as
/// JSON text: the `Running: …` lines in order plus the planner's refusals. Nothing executes.
pub fn test_verb_lines_json(snapshot: &str, operands: &[String]) -> Result<String, String> {
    let snapshot: semio_framework_repo_test_runner::FilesystemSnapshot = serde_json::from_str(snapshot).map_err(|error| error.to_string())?;
    let identity = semio_framework_repo_test_runner::PendingIdentity;
    let scopes = match semio_framework_repo_test_runner::resolve_test_scopes(operands, &snapshot, &identity, &identity) {
        Ok(scopes) => scopes,
        Err(problem) => return Ok(go_json(&json!({ "lines": [], "problems": [problem.to_string()] }))),
    };
    let plan = semio_framework_repo_test_runner::plan_scopes(&snapshot, &scopes);
    let lines: Vec<String> = plan.invocations.iter().map(|invocation| format!("Running: {} (in {})", invocation.argv.join(" "), invocation.cwd)).collect();
    Ok(go_json(&json!({ "lines": lines, "problems": plan.problems })))
}

/// 📤️ The event batch the `export` verb would append for one recorded repository, as JSON text:
/// the snapshot digest, the per-kind counts in taxonomy order and every input id and record.
pub fn export_records_json(records: &str) -> Result<String, String> {
    let recording = RecordingContext::from_text(records).map_err(|error| error.message)?;
    let entities = export_entities(&recording)?;
    let snapshot = semio_framework_repo_events::build_export_snapshot(&entities, &semio_framework_repo_events::Uninterrupted).map_err(|error| error.to_string())?;
    let counts: Vec<Json> = ["technology", "bundle", "folder", "file", "section", "definition"].iter().map(|kind| json!({ "kind": kind, "count": snapshot.count(kind) })).collect();
    let ids: Vec<String> = snapshot.inputs.iter().map(|input| input.id.clone()).collect();
    let encoded: Vec<String> = snapshot.inputs.iter().map(|input| format!("{}\u{1}{}", input.kind, input.data.text())).collect();
    Ok(go_json(&json!({ "snapshot": snapshot.snapshot, "counts": counts, "inputIds": ids, "records": encoded })))
}

/// 🪝️ What the `hook` verb would write for one native invocation, as JSON text. The environment and
/// the test-file resolver are the inert ones, so the projection is a pure function of the request.
pub fn hook_verb_dispatch_json(request: &str) -> Result<String, String> {
    let request: Map<String, Json> = serde_json::from_str(request).map_err(|error| error.to_string())?;
    let text = |key: &str| request.get(key).and_then(Json::as_str).unwrap_or_default().to_string();
    let input = request.get("input").cloned().filter(|input| !input.is_null());
    let mut tool_name = text("toolName");
    if tool_name.is_empty() {
        tool_name = semio_framework_repo_hooks::extract_tool_name(input.as_ref());
    }
    let client = text("client");
    let (event, resolved_parent) = semio_framework_repo_hooks::resolve_hook_event(&text("event"), &client, &tool_name, input.as_ref()).map_err(|error| error.message)?;
    let mut parent = text("parent");
    if parent.is_empty() {
        parent = resolved_parent;
    }
    let context = semio_framework_repo_hooks::HookContext {
        event: event.as_str().to_string(),
        client: client.clone(),
        second: text("second"),
        repo_root: text("repoRoot"),
        tool_name,
        tool_args: text("toolArgs"),
        file_path: text("file"),
        parent_info: parent.clone(),
        extra: BTreeMap::new(),
        input: input.clone(),
    };
    let result = semio_framework_repo_hooks::dispatch_hook(&context, &semio_framework_repo_hooks::InertEnvironment, &semio_framework_repo_hooks::InertTestFileResolver);
    let native = semio_framework_repo_hooks::resolve_native_event_name(&client, event, &parent, input.as_ref());
    let output = semio_framework_repo_hooks::render_hook_output(&client, event, &parent, &native, &result, request.get("json").and_then(Json::as_bool).unwrap_or(false));
    Ok(go_json(&json!({ "stdout": output.stdout, "stderr": output.stderr, "exitCode": output.exit_code })))
}

/// 🧺️ A shared byte sink the stdio server writes its responses into.
#[derive(Clone, Default)]
struct SharedBuffer(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl Write for SharedBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// 🤝️ Serves a recorded conversation through the in-process repository server, twin of `McpVerbConversation`.
/// The compiled-executable contract is covered by `🧪️tests/🚪️public-process/🟦️.ts`.
pub fn mcp_conversation(profile: &str, requests: &[String]) -> Result<Vec<String>, String> {
    let profile = semio_framework_repo_mcp::Profile::parse(profile).map_err(|error| error.to_string())?;
    let root = semio_framework_repo_workspace::find_repo_root(&std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")));
    let server = std::sync::Arc::new(semio_framework_repo_mcp::repository_server(RepoRepository::open(&root, profile), profile, semio_framework_repo_mcp::Limits::default()).map_err(|error| error.to_string())?);
    let sink = SharedBuffer::default();
    let input = format!("{}\n", requests.join("\n"));
    match semio_framework_repo_mcp::serve(&server, "stdio", input.as_bytes(), sink.clone()) {
        Ok(()) | Err(semio_framework_repo_mcp::Error::PeerDropped) => {}
        Err(error) => return Err(error.to_string()),
    }
    let written = sink.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    Ok(String::from_utf8_lossy(&written).lines().filter(|line| !line.trim().is_empty()).map(str::to_string).collect())
}

//#endregion 🧪️Projection

//#region 🚀️Run

/// ▶️ Runs one repo CLI invocation on the process streams and answers its exit code.
pub fn run(argv: &[String]) -> i32 { run_selected(argv, None) }

/// 🛤️ Runs with a repository already selected by the public entry point.
pub fn run_selected(argv: &[String], selected: Option<&std::path::Path>) -> i32 {
    if argv.is_empty() || argv.first().is_some_and(|value| matches!(value.as_str(), "--help" | "-h")) { println!("Repository build commands: run, run-many, affected, exec, watch, dependencies, cargo, tools, reset, cache, preflight, show, graph, inputs, incremental, concurrency, capacity, leases, remote-execution\nHuman control plane: repo dashboard [arguments]\nMCP stdio: repo mcp (SEMIO_REPO_MCP_CLIENT selects the profile)\nOS MCP stdio: repo dev mcp stdio os [arguments]"); }
    use std::io::IsTerminal;
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let is_tty = stdout.is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty());
    run_on_root(argv, &mut stdout, &mut stderr, is_tty, selected, true)
}

/// 🏃️ Runs one repo CLI invocation on the given streams and answers its exit code.
#[cfg(test)]
pub fn run_with(argv: &[String], out: &mut dyn Write, err: &mut dyn Write, is_tty: bool) -> i32 {
    run_on_root(argv, out, err, is_tty, None, false)
}

fn run_on_root(argv: &[String], out: &mut dyn Write, err: &mut dyn Write, is_tty: bool, selected_root: Option<&std::path::Path>, process: bool) -> i32 {
    let root = semio_framework_repo_profile::phase("cli.tree", None, root_command);
    let parsed = match semio_framework_repo_profile::phase("cli.parse", None, || parse(&root, argv)) {
        Ok(parsed) => parsed,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return EXIT_ERROR;
        }
    };
    if selected_root.is_some() && parsed.flags.get("repo").is_some_and(|(_, changed)| *changed) {
        let _ = writeln!(err, "--repo specified twice / --repo zweimal angegeben");
        return EXIT_ERROR;
    }
    if parsed.selected().action.is_none() {
        if let Some(word)=parsed.positional.first() {
            let language=match super::help::domain_language(parsed.explicit_language()) {
                Ok(language)=>language,
                Err(message)=>{let _=writeln!(err,"{message}");return 2;}
            };
            let _=writeln!(err,"{}",super::help::unknown_domain_command(&parsed,word,language));
            return EXIT_ERROR;
        }
    }
    if let Some(page) = super::help::raw_help(&parsed) {
        return match page {
            Ok(help) => { let _ = writeln!(out, "{help}"); EXIT_OK }
            Err(message) => { let _ = writeln!(err, "{message}"); 2 }
        };
    }
    if parsed.help || parsed.selected().action.is_none() {
        let help = match super::help::domain_help(&parsed) {
            Ok(help) => help,
            Err(message) => { let _ = writeln!(err, "{message}"); return 2; }
        };
        let _ = out.write_all(help.as_bytes());
        return EXIT_OK;
    }
    if let Some(value) = parsed.explicit_language() {
        if let Err(message) = super::help::domain_language(Some(value)) {
            let _ = writeln!(err, "{message}");
            return 2;
        }
    }
    let selected = parsed.selected();
    let text = |name: &str| match parsed.flags.get(name) {
        Some((FlagValue::Text(value), _)) => value.clone(),
        _ => String::new(),
    };
    let switch = |name: &str| matches!(parsed.flags.get(name), Some((FlagValue::Bool(true), _)));
    let mut format = Format::parse(&text("format"));
    if switch("json") {
        format = Format::Json;
    } else if switch("text") {
        format = Format::Text;
    } else if switch("md") {
        format = Format::Markdown;
    }
    let timeout_nanoseconds = match parsed.flags.get("timeout") {
        Some((FlagValue::Duration(value), _)) => value.to_owned(),
        _ => DEFAULT_TIMEOUT_NANOSECONDS,
    };
    let config = Config { format, verbose: switch("verbose"), repo: text("repo"), timeout_nanoseconds };
    let Some(action) = selected.action else { return EXIT_ERROR; };
    let current = match std::env::current_dir() { Ok(path) => path, Err(error) => { let _ = writeln!(err, "{error}"); return EXIT_ERROR; } };
    let explicit = (parsed.flags.get("repo").is_some_and(|(_, changed)| *changed) || !config.repo.is_empty()).then(|| std::path::Path::new(&config.repo));
    let selection = selected_root.or(explicit);
    let repo_root = match semio_framework_repo_workspace::select_repo_root(&current, selection) { Ok(path) => path, Err(error) => { let _ = writeln!(err, "{error}"); return EXIT_ERROR; } };
    let repo_root = if selection.is_some() { InvocationRoot::Selected(repo_root) } else { InvocationRoot::Discovered(repo_root) };
    let blocker_table = process && parsed.chain.len() == 3 && parsed.chain[1].name() == "blocker" && !matches!(config.format, Format::Json);
    let control = if blocker_table || process && parsed.chain.len() == 2 && matches!(selected.name(), "export" | "os" | "semio" | "cpp" | "stdio" | "examples" | "generate" | "scale-fixture" | "setup" | "new" | "build" | "lint" | "format" | "schema" | "publish" | "components" | "release") {
        let language = match super::help::domain_language(parsed.explicit_language()) {
            Ok(language) => language,
            Err(error) => { let _ = writeln!(err, "{error}"); return EXIT_ERROR; }
        };
        let Some(cancelled) = super::script_runtime::observe_cancellation() else {
            let name = selected.name();
            let _ = writeln!(err, "{name} requires process cancellation / {name} benötigt Prozessabbruch");
            return EXIT_ERROR;
        };
        Some(semio_framework_repo_cli_command_framework::CommandControl { cancelled: std::sync::Arc::new(cancelled), language })
    } else { None };
    let mut invocation = Invocation::new(parsed, config, out, err, is_tty, repo_root, super::owned_child::registered_tool, super::help::domain_help).with_control(control);
    match semio_framework_repo_profile::phase("cli.action", None, || action(&mut invocation)) {
        Ok(()) => EXIT_OK,
        Err(CliError::InvalidOperand(operand)) => {
            let path: Vec<_> = invocation.parsed.chain.iter().skip(1).map(|command| command.name()).collect();
            let message = super::help::domain_language(invocation.parsed.explicit_language())
                .map(|language| super::command_tree::invalid_operand(&path, language, &operand))
                .unwrap_or_else(|error| error);
            let _ = writeln!(invocation.err, "{message}");
            EXIT_ERROR
        }
        Err(CliError::Exit(code)) => code,
        Err(CliError::Message(message)) => {
            let _ = writeln!(invocation.err, "{message}");
            EXIT_ERROR
        }
    }
}

//#endregion 🚀️Run
//#endregion 🧭️RepoCli

#[cfg(test)]
#[path = "../../🧪️tests/🏷️ticket/🦀️.rs"]
mod ticket_read_tests;

#[cfg(test)]
#[path = "../🚦️verbs/📊️code-metric-verbs/📚️documents/🧪️tests/🦀️.rs"]
mod document_tests;

#[cfg(test)]
#[path = "../../🧪️tests/🎯️test-verb-selectors/🦀️.rs"]
mod test_selection_tests;
