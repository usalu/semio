//! 🚪️ Checks the live task argument law on the public Repo front door.

use crate::repo_cli::build_request;
use semio_framework_repo_library_build_graph::run_many_request::{parse, parse_exec, parse_run, validate_affected, ParseError, SCHEMA};

pub(super) fn try_run_single(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "run", LIVE_SCHEMA, SCHEMA)?;
    let task = *tail.first()?;
    if task.starts_with('-') || !task.contains(':') || task.starts_with("@semio-tech/repo-dashboard-rs:")
        || tail.iter().take_while(|word| **word != "--").any(|word| word.is_empty() || *word == "--json" || word.starts_with("--json="))
    { return None; }
    let Err(ParseError::Refusal(message)) = parse_run(&tail, &|| false) else { return None; };
    build_request::refuse(&root, args, |_| format!("error: {message}")).map(|_| 1)
}

pub(super) fn try_affected(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "affected", LIVE_SCHEMA, SCHEMA)?;
    let Err(ParseError::Refusal(message)) = validate_affected(&tail, &|| false) else { return None; };
    build_request::refuse(&root, args, |_| format!("error: {message}")).map(|_| 1)
}

pub(super) fn try_exec(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "exec", LIVE_SCHEMA, SCHEMA)?;
    let Err(ParseError::Refusal(message)) = parse_exec(&tail, &|| false) else { return None; };
    build_request::refuse(&root, args, |_| format!("error: {message}")).map(|_| 1)
}

const LIVE_SCHEMA: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🏃️run-many/🧬️schema/🔣️.json";

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "run-many", LIVE_SCHEMA, SCHEMA)?;
    let Err(ParseError::Refusal(message)) = parse(&tail, &|| false) else { return None; };
    build_request::refuse(&root, args, |_| format!("error: {message}")).map(|_| 1)
}
