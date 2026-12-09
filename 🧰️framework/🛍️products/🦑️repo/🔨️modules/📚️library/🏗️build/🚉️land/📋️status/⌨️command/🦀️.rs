//! ⌨️ The public `repo land status` route before script runtime selection.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_runtime_language as language;
use semio_framework_repo_land_status as land;
use serde_json::Value;
use std::io::{self, Write};
use std::sync::LazyLock;

static IDENTITY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/🔖️identity/🧬️schema/🔣️.json")).expect("process identity policy"));

fn arguments(args: &[String]) -> Option<bool> {
    let mut args = args.iter().map(String::as_str);
    let mut words = Vec::new();
    let mut json = false;
    while let Some(word) = args.next() {
        if word == "--" {
            words.extend(args);
            break;
        }
        let (key, inline) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        match key {
            "--language" if matches!(inline.or_else(|| args.next()), Some("en" | "de")) => {},
            "--tool" if inline.or_else(|| args.next()).is_some_and(semio_framework_repo_library_build_graph::is_build_tool) => {},
            "--workers" if matches!(inline.or_else(|| args.next()), Some("on" | "off")) => {},
            "--graph-policy" if matches!(inline.or_else(|| args.next()), Some("current" | "fresh")) => {},
            "--lane" | "--title" | "--wave" if inline.or_else(|| args.next()).is_some_and(|value| !value.is_empty() && !value.starts_with("--")) => {},
            "--json" if inline.is_none() => json = true,
            "--dry-run" | "--outage" | "--rebase" | "--no-wait" | "--bench" | "--list" if inline.is_none() => {},
            word if !word.starts_with('-') || word == "-" => words.push(word),
            _ => return None,
        }
    }
    matches!(words.as_slice(), ["land", "status", ..] | ["build", "land", "status", ..]).then_some(json)
}

/// 🚪️ Observes landing state through the native repository entry point.
pub fn try_run(args: &[String]) -> Option<i32> {
    let json = arguments(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let result = (|| {
        let start = version::start_directory(&env).map_err(|error| error.to_string())?;
        let root = version::required_root(&start)?;
        let registry = version::registry(root)?;
        let protocol = version::language_protocol(root, &registry)?;
        let offered = registry["languages"].as_array().expect("launcher languages");
        let locale = version::language(&protocol, offered, args, &env, version::system_languages)?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
        let tolerance = IDENTITY["definitions"]["Policy"]["const"]["toleranceMilliseconds"].as_u64().expect("process start tolerance");
        let status = land::status(root, now, |pid, started| session_store::alive(pid) && (started == 0
            || session_store::usage::process_start(pid).is_none_or(|current| current.abs_diff(started) <= tolerance)))
            .map_err(|error| language::expand(land::message(locale, "status.unavailable"), &[("reason", &error.to_string())]))?;
        let mut output = io::stdout().lock();
        if json {
            serde_json::to_writer_pretty(&mut output, &status).map_err(|error| error.to_string())?;
            writeln!(output).map_err(|error| error.to_string())?;
        } else {
            writeln!(output, "{}", status.lines(locale, language::expand).join("\n")).map_err(|error| error.to_string())?;
        }
        Ok::<(), String>(())
    })();
    Some(match result { Ok(()) => 0, Err(error) => { eprintln!("{error}"); 2 } })
}
