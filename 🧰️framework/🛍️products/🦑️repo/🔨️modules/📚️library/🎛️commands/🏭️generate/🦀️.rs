//! 🏭️ Native `generate` command family: derived config, taxonomy census, plugin glue inventory and the scale fixture. Every subcommand
//! is answered in process; config reports each rewritten path, taxonomy streams scan progress and every walk stops on interrupt.
//! @see ../⚡️caching/📦️artifacts/📝️derived-config/🦀️.rs

use semio_framework_repo_command_context::Context;
use std::io::Write;

#[path = "../../⚡️caching/📦️artifacts/📝️derived-config/🦀️.rs"]
pub(crate) mod derived_config;
#[path = "🧬️plugin-glue/🦀️.rs"]
pub(crate) mod plugin_glue;

fn config(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let changed = if args.iter().any(|word| word == "--check") { Ok(Vec::new()) } else { derived_config::write(context.root, context) };
    let changed = match changed { Ok(changed) => changed, Err(text) if text == "cancelled" => return context.cancel(err, "generate config"), Err(text) => { let _ = writeln!(err, "[generate config] {text}"); return 1 } };
    for path in changed { let _ = writeln!(out, "{}", context.say(format!("[generate config] wrote {path}"), format!("[generate config] geschrieben: {path}"))); }
    match derived_config::check(context.root, context) {
        Err(text) => { let _ = writeln!(err, "[generate config] {text}"); 1 }
        Ok(problems) if !problems.is_empty() => { for problem in problems { let _ = writeln!(err, "[generate config] {problem}"); } 1 }
        Ok(_) => { let _ = writeln!(out, "{}", context.say("[generate config] derived configuration is current", "[generate config] abgeleitete Konfiguration ist aktuell")); 0 }
    }
}

/// ▶️ Runs `generate <config [--check]|taxonomy|plugin-glue|scale-fixture>` and returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("config") => config(context, rest, out, err),
        Some("taxonomy") => semio_framework_repo_semantic_census::run(context, rest, out, err),
        Some("plugin-glue") => plugin_glue::run(context, rest, out, err),
        Some("scale-fixture") => semio_framework_repo_command_scale_fixture::generate(context, rest, out, err),
        _ => { let _ = writeln!(err, "{}", context.say("[generate] usage: repo generate <config [--check]|taxonomy|plugin-glue|scale-fixture>", "[generate] Verwendung: repo generate <config [--check]|taxonomy|plugin-glue|scale-fixture>")); 1 }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
