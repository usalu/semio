//! 🗄️ Native `stdio` command family: the stdio artifact ledger and its structural gates. Gates beyond `quick` hand the heavy test lanes to
//! `repo run-many`; unknown gates fall through to the workspace commands that packages declare under `metadata.semio.workspaceCommand`.
//! @see ../../🗄️stdio-ledger/🦀️.rs

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::repository_scan::discover_packages;
use semio_framework_repo_discovery::taxonomy::Taxonomy;
use semio_framework_repo_discovery::Stop;
use std::io::Write;
use std::process::Command;

#[path = "../../🗄️stdio-ledger/🦀️.rs"]
mod ledger;
pub use ledger::{artifact_ledger, counted, definition_catalog, require_closed, run_structural_gate};

const STRUCTURAL: [&str; 6] = ["quick", "schema-parity", "standards-coverage", "codec", "mutation-law", "inference"];
const GATES: &str = "ledger|quick|long|exhaustive|schema-parity|standards-coverage|codec|mutation-law|inference|runtime|fuzz|cross-platform";

enum Halt { Cancelled, Failed(String) }

impl From<String> for Halt {
    fn from(text: String) -> Self { if text == "cancelled" { Self::Cancelled } else { Self::Failed(text) } }
}

fn spawn(context: &Context<'_>, arguments: &[String]) -> Result<(), Halt> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut child = Command::new(executable).args(arguments).current_dir(context.root).spawn().map_err(|error| format!("[stdio] {error}"))?;
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return if status.success() { Ok(()) } else { Err(Halt::Failed(format!("[stdio] repo {} {}", arguments.join(" "), context.say(format!("exited with status {}", status.code().unwrap_or(1)), format!("endete mit Status {}", status.code().unwrap_or(1)))))) };
        }
        if context.stopped() { let _ = child.kill(); let _ = child.wait(); return Err(Halt::Cancelled); }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

fn parallel() -> String {
    std::env::var("SEMIO_BUILD_PARALLEL").ok().and_then(|text| text.trim().parse::<usize>().ok()).filter(|count| *count > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from)).to_string()
}

fn run_many(context: &Context<'_>, lane: &str) -> Result<(), Halt> {
    let words = ["run-many", "-t", "test", "-p", "@semio-tech/stdio-plugin", "@semio-tech/stdio-js", "--parallel"];
    let mut arguments: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    arguments.extend([parallel(), "--".to_owned(), lane.to_owned()]);
    spawn(context, &arguments)
}

fn route(value: &Json, path: &str, target: &str) -> Result<Option<Vec<String>>, String> {
    let Some(declaration) = value.get("metadata").and_then(|m| m.get("semio")).and_then(|m| m.get("workspaceCommand")) else { return Ok(None) };
    let words: Vec<String> = declaration.as_array().iter().filter_map(|word| word.as_str().filter(|text| !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).map(str::to_owned)).collect();
    if words.len() != declaration.as_array().len() || words.len() < 2 { return Err(format!("Invalid owned command {path}:{target}")); }
    Ok(Some(words))
}

fn owned_route(context: &Context<'_>, segments: &[String]) -> Result<Option<Vec<String>>, Halt> {
    let taxonomy = Taxonomy::load(context.root)?;
    let progress = |visited: usize| { if visited % 2000 == 0 { let _ = writeln!(std::io::stderr(), "{}", context.say(format!("[stdio] scanning packages: {visited} directories"), format!("[stdio] Pakete werden gesucht: {visited} Verzeichnisse"))); } };
    let packages = discover_packages(context.root, &taxonomy, context.cancelled, &progress).map_err(|stop| match stop { Stop::Cancelled => Halt::Cancelled, Stop::Failed(text) => Halt::Failed(text) })?;
    let (mut routes, mut keys): (Vec<(Vec<String>, String)>, Vec<String>) = (Vec::new(), Vec::new());
    for package in packages {
        let path = context.root.join(&package.package_rel).join("📋️project.json");
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let project = Json::parse(&text).ok_or_else(|| format!("{} is not valid JSON.", path.display()))?;
        for (target, raw) in project.get("targets").map_or(&[][..], Json::entries) {
            let Some(command) = route(raw, &path.display().to_string(), target)? else { continue };
            let name = project.get("name").and_then(Json::as_str).filter(|name| !name.is_empty()).ok_or_else(|| format!("Invalid owned command identity {}:{target}", path.display()))?;
            let key = command.join(" ");
            if keys.contains(&key) { return Err(Halt::Failed(format!("Duplicate owned command {key}"))); }
            keys.push(key);
            routes.push((command, format!("{name}:{target}")));
        }
    }
    let mut words = vec!["stdio".to_owned()];
    words.extend(segments.iter().cloned());
    let mut matches: Vec<&(Vec<String>, String)> = routes.iter().filter(|(command, _)| command.iter().enumerate().all(|(index, word)| words.get(index) == Some(word))).collect();
    matches.sort_by_key(|(command, _)| std::cmp::Reverse(command.len()));
    let Some(best) = matches.first() else { return Ok(None) };
    if matches.get(1).is_some_and(|other| other.0.len() == best.0.len()) { return Err(Halt::Failed(format!("Ambiguous owned command {}", words.join(" ")))); }
    let mut arguments = vec!["run".to_owned(), best.1.clone()];
    if words.len() > best.0.len() { arguments.push("--".to_owned()); arguments.extend(words[best.0.len()..].iter().cloned()); }
    Ok(Some(arguments))
}

fn dispatch(context: &Context<'_>, segments: &[String], out: &mut dyn Write) -> Result<(), Halt> {
    let gate = segments.first().map_or("quick", String::as_str);
    let gate_line = |ledger: &Json| format!("[stdio] {gate} passed ({} artifacts, {} dialects, {} codecs).", counted(ledger, "artifacts"), counted(ledger, "dialects"), counted(ledger, "codecs"));
    match gate {
        "ledger" => { let _ = writeln!(out, "{}", artifact_ledger(context.root, context.cancelled)?.pretty()); Ok(()) }
        _ if STRUCTURAL.contains(&gate) => { let ledger = run_structural_gate(context.root, gate, context.cancelled)?; let _ = writeln!(out, "{}", gate_line(&ledger)); Ok(()) }
        "long" | "exhaustive" => {
            for structural in STRUCTURAL { run_structural_gate(context.root, structural, context.cancelled)?; }
            run_many(context, "long")?;
            if gate == "exhaustive" { run_many(context, "exhaustive")?; }
            Ok(())
        }
        "runtime" | "fuzz" | "cross-platform" => { let ledger = run_structural_gate(context.root, "quick", context.cancelled)?; Err(Halt::Failed(require_closed(&ledger, gate).err().unwrap_or_default())) }
        _ => match owned_route(context, segments)? {
            Some(arguments) => spawn(context, &arguments),
            None => Err(Halt::Failed(format!("[stdio] expected {}, got {}.", GATES, Json::str(gate).compact()))),
        },
    }
}

/// ▶️ Runs `stdio [gate]` and returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match dispatch(context, args, out) {
        Ok(()) => 0,
        Err(Halt::Cancelled) => context.cancel(err, "stdio"),
        Err(Halt::Failed(text)) => { let _ = writeln!(err, "{text}"); 1 }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
