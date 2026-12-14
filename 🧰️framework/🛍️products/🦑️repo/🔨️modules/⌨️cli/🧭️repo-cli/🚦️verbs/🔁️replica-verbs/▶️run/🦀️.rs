//! ▶️ `repo replica run`: runs the Rust replica daemon in this process. Its notices are NDJSON lines on stdout, each in both languages; a refusal to start is also said on the notice stream in the chosen languages; a cancellation stops the loop, which saves its state and releases the lock before the verb answers 130.
//! @see ../🧬️schema/🔣️.json `Exit`

use super::{declared, locate, notice_languages, parse, Context, Voice};
use semio_framework_replica_daemon::{run as start_daemon, Exit, Options};
use serde_json::Value;

#[path = "🛑️stop/🦀️.rs"]
mod stop;

type Start<'a> = &'a dyn Fn(&Options, &dyn Fn() -> bool, &mut dyn FnMut(Value)) -> Result<Exit, String>;

/// 🧭️ The options of the daemon from the arguments of the verb.
pub fn plan(context: &Context<'_>, args: &[String]) -> Result<Options, String> {
    let parsed = parse("run", args)?;
    let walk = parsed.values.get("--walk").map(|text| text.parse::<u64>().ok().filter(|seconds| *seconds > 0).ok_or_else(|| super::both("error.value", &[("option", "--walk".to_owned())]))).transpose()?;
    Ok(Options { worktree: locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str)), store: parsed.values.get("--store").map(|given| locate(&context.root, given)), handover: parsed.flags.contains("--handover"), walk_seconds: walk, exit_after_walk: false, sealed_only: true })
}

/// ▶️ Runs the verb with a starter, so tests run without a real daemon.
pub fn run_with(context: &mut Context<'_>, args: &[String], start: Start<'_>) -> Result<i32, String> {
    let parsed = parse("run", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let options = plan(context, args)?;
    let (write, notice, cancelled) = (&mut *context.write, &mut *context.notice, context.cancelled);
    let mut emit = |event: Value| {
        write(&event.to_string());
        if matches!(event["event"].as_str(), Some("error" | "blocked")) { for language in &voice.languages { if let Some(text) = event[*language].as_str() { notice(text); } } }
    };
    let exit = declared("Exit");
    match start(&options, cancelled, &mut emit)? {
        Exit::Stopped => Ok(exit["ok"].as_i64().unwrap_or(0) as i32),
        Exit::Cancelled => Ok(exit["cancelled"].as_i64().unwrap_or(130) as i32),
        Exit::Refused => Ok(exit["failure"].as_i64().unwrap_or(1) as i32),
        Exit::Busy => Ok(exit["busy"].as_i64().unwrap_or(75) as i32),
        Exit::Restart => Ok(exit["restart"].as_i64().unwrap_or(75) as i32),
    }
}

/// ▶️ Runs the verb: the daemon loop of this process; the loop ends when the cancellation arrives and the answer is 130.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    stop::install();
    let asked = context.cancelled;
    let either = || asked() || stop::requested();
    let code = run_with(&mut Context { root: context.root.clone(), environment: context.environment, cancelled: &either, write: &mut *context.write, notice: &mut *context.notice }, args, &|options, cancelled, emit| start_daemon(options, cancelled, emit))?;
    Ok(if code == 0 && either() { declared("Exit")["cancelled"].as_i64().unwrap_or(130) as i32 } else { code })
}
