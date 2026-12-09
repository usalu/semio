//! 🧬️ Native `schema <subcommand>`: the closed subcommand router of the schema contracts. Every subcommand runs natively: the catalogue
//! (generate, check, docs, audit, verify, entries), the twin and parser projections, the module compilation, the draft-07 oracle, the gate and
//! the runtime graph; external tools run as owned child processes with progress and cancellation.
//! @see 🧪️tests/🧫️fixtures/🛣️subcommand-router/🔣️.json (vectors recorded from the retired TypeScript router)

use std::path::PathBuf;

#[path = "⏱️child-process/🦀️.rs"]
pub mod child;
#[path = "🎚️mode/🦀️.rs"]
pub mod mode;
#[path = "🏗️compile/🦀️.rs"]
pub mod compile;
#[path = "📕️oracle/🦀️.rs"]
pub mod oracle;
#[path = "🛂️test-gate/🦀️.rs"]
pub mod test_gate;
#[path = "🕸️runtime-graph/🦀️.rs"]
pub mod runtime_graph;

/// 🧾️ Every subcommand the router admits.
pub const SUBCOMMANDS: [&str; 12] = ["generate", "check", "runtime-graph", "verify", "audit", "docs", "oracle", "parsers", "twins", "compile", "entries", "test"];

/// 🗣️ One message in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text { pub en: String, pub de: String }

impl Text {
    /// 🖨️ Renders one language, or both when none was selected.
    pub fn render(&self, language: Option<&str>) -> String {
        match language { Some("en") => self.en.clone(), Some("de") => self.de.clone(), _ => format!("{} / {}", self.en, self.de) }
    }
}

/// ✅ Admits the segments after `schema`: the subcommand, or the bilingual refusal.
pub fn plan(segments: &[String]) -> Result<&str, Text> {
    match segments.first() {
        Some(sub) if SUBCOMMANDS.contains(&sub.as_str()) => Ok(sub),
        other => {
            let shown = other.map_or_else(|| "undefined".to_owned(), |word| format!("{word:?}"));
            let expected = "audit | check | compile | docs | entries | generate | oracle | parsers | test | twins | verify";
            Err(Text { en: format!("unknown schema subcommand: {shown} (expected {expected})."), de: format!("unbekannter Schema-Unterbefehl: {shown} (erwartet {expected}).") })
        }
    }
}

/// ▶️ Runs `schema` and returns the process exit code.
pub fn dispatch(context: &semio_framework_repo_command_context::Context<'_>, segments: &[String], out: &mut dyn std::io::Write, err: &mut dyn std::io::Write) -> i32 {
    match plan(segments) {
        Err(refusal) => { let _ = writeln!(err, "[schema] {}", refusal.render(Some(context.language))); 1 }
        Ok("twins") => semio_framework_repo_schema_twins::run(context, segments, out, err),
        Ok("parsers") => semio_framework_repo_schema_parsers::run(context, segments, out, err),
        Ok("compile" | "oracle" | "test" | "runtime-graph") => gates(context, segments, out, err),
        Ok(_) => semio_framework_repo_schema_catalog::run(context, segments, out, err),
    }
}

/// 🛠️ Runs `compile`, `oracle`, `test` and `runtime-graph` natively: external tools run as owned child processes of this executable and the registered tools.
fn gates(context: &semio_framework_repo_command_context::Context<'_>, segments: &[String], out: &mut dyn std::io::Write, err: &mut dyn std::io::Write) -> i32 {
    let spawner = child::Native { executable: std::env::current_exe().unwrap_or_else(|_| PathBuf::from("repo")) };
    let environment = |name: &str| std::env::var(name).ok();
    let rest = segments.get(1..).unwrap_or_default();
    match segments.first().map(String::as_str) {
        Some("compile") => compile::run(context, rest, &spawner, &environment, out, err),
        Some("oracle") => oracle::run(context, &spawner, &oracle::ThisHost, &environment, err),
        Some("test") => test_gate::run(context, segments, &spawner, &oracle::ThisHost, &environment, test_gate::TORN_READ_PAUSE, out, err),
        _ => runtime_graph::run(context, rest, &spawner, err),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
