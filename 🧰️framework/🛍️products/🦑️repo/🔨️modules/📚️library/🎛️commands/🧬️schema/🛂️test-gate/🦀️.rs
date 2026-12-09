//! 🛂️ `schema test`: the whole schema gate. The harness invariants over the tracked catalog (`bun <test domain>/📜️script.ts test schema`) and the draft-07 oracle both always run,
//! a failing harness never hides a failing oracle, and the exit code is their union.
//! @see ../🟦️.ts (`SchemaScript.test`)
//! @see ../📕️oracle/🦀️.rs (the oracle half)

use crate::child::{shown, End, Job, Program, Spawner};
use crate::oracle::{self, Host};
use crate::Text;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::{Context, CANCELLED};
use semio_framework_repo_schema_catalog::taxonomy::Taxonomy;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// 🔁️ How long a torn catalog read waits before the single re-read.
pub const TORN_READ_PAUSE: Duration = Duration::from_millis(2000);

/// 📖️ Reads the tracked catalog once and tolerates exactly one torn read: a catalog being rewritten by a concurrent `schema generate` parses as garbage, and re-reading it after a short pause is the difference between one honest finding and hundreds of spurious ones. Answers whether it is a JSON object.
pub fn catalog_is_readable(path: &Path, pause: Duration, stopped: &dyn Fn() -> bool) -> bool {
    for attempt in 0..2 {
        let Ok(text) = std::fs::read_to_string(path) else { return false };
        if matches!(Json::parse(&text), Some(Json::Obj(_))) { return true; }
        if attempt > 0 || stopped() { return false; }
        let started = std::time::Instant::now();
        while started.elapsed() < pause && !stopped() { std::thread::sleep(Duration::from_millis(25).min(pause)); }
    }
    false
}

/// 🧭️ The arguments of the harness: the script of the test domain, `test schema` and the rest of the command line.
pub fn harness_arguments(test_domain: &str, rest: &[String]) -> Vec<String> {
    [format!("{test_domain}/📜️script.ts"), "test".to_owned(), "schema".to_owned()].into_iter().chain(rest.iter().cloned()).collect()
}

/// ▶️ Runs `schema test` and returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], spawner: &dyn Spawner, host: &dyn Host, environment: &dyn Fn(&str) -> Option<String>, pause: Duration, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let rest = args.get(1..).unwrap_or_default();
    let taxonomy = match Taxonomy::load(context.root) { Ok(taxonomy) => taxonomy, Err(message) => { let _ = writeln!(err, "{message}"); return 1; } };
    let catalog = taxonomy.resolution.catalog_path.as_str();
    if !catalog_is_readable(&context.root.join(catalog), pause, context.cancelled) {
        if context.stopped() { return context.cancel(err, "schema test"); }
        let _ = writeln!(err, "[schema test] {}", context.say(format!("{catalog} is absent or unreadable after a re-read. Run repo schema generate before the gate; running the harness against a torn catalog reports every scope as malformed."), format!("{catalog} fehlt oder ist nach erneutem Lesen unlesbar. Vor dem Gate repo schema generate ausführen; das Harness gegen einen zerrissenen Katalog meldet jeden Scope als fehlerhaft.")));
        return 1;
    }
    let _ = writeln!(err, "[schema test] {}", context.say("running the harness invariants (Ctrl+C)", "Die Harness-Invarianten laufen (Strg+C)"));
    let harness = match taxonomy.test_domain_path.as_deref() {
        None => { let _ = writeln!(err, "[schema test] {}", context.say("the taxonomy declares no testDomainPath.", "die Taxonomie deklariert keinen testDomainPath.")); 1 }
        Some(domain) => {
            let budget = match crate::child::budget_ms("SEMIO_CMD_BUDGET_MS", environment) { Ok(budget) => budget, Err(text) => { let _ = writeln!(err, "[schema test] {}", text.render(Some(context.language))); return 1; } };
            let job = Job { program: Program::Tool("bun".to_owned()), arguments: harness_arguments(domain, rest), directory: context.root.to_path_buf(), environment: vec![("SEMIO_LANGUAGE".to_owned(), Some(context.language.to_owned()))], budget_ms: budget };
            match spawner.run(&job, context.cancelled) {
                Ok(End::Exited(code)) => code,
                Ok(End::Cancelled) => return context.cancel(err, "schema test"),
                Ok(End::Expired) => { let _ = writeln!(err, "[schema test] {}", context.say(format!("the harness exceeded its {budget}ms budget in {}", shown(context.root)), format!("das Harness hat sein Budget von {budget}ms in {} überschritten", shown(context.root)))); 1 }
                Ok(End::Signalled(signal)) => { let _ = writeln!(err, "[schema test] {}", context.say(format!("the harness was killed by signal {signal}"), format!("das Harness wurde durch Signal {signal} beendet"))); 1 }
                Err(Text { en, de }) => { let _ = writeln!(err, "[schema test] {}", context.say(en, de)); 1 }
            }
        }
    };
    let oracle = match oracle::run_as(context, "schema test", spawner, host, environment, err) {
        CANCELLED => return context.cancel(err, "schema test"),
        0 => 0,
        _ => 1,
    };
    let _ = writeln!(out, "[schema test] {}", context.say(format!("harness exit={harness}, draft-07 oracle exit={oracle}"), format!("Harness-Exit={harness}, Draft-07-Orakel-Exit={oracle}")));
    i32::from(harness != 0 || oracle != 0)
}
