//! 🩺️ Runs `repo doctor` natively: bounded parallel probes under one deadline, the analysis, the safe repairs and the report in the requested languages.
//! @see ../⌨️command/🟦️.ts

#[path = "../🔌️ports/🦀️.rs"]
pub mod ports;
#[path = "../🔎️probes/🦀️.rs"]
pub mod probes;

use crate::repo_cli::{script_runtime, version::{self, build_operation_index}};
use ports::Hdiutil;
use probes::{Ctx, Input, Outcome, Probe};
use semio_framework_repo_doctor::{analysis, arguments, areas, report, text, Json, Q, POLICY};
use std::{collections::HashSet, path::Path, sync::{mpsc, Arc, Mutex, atomic::{AtomicUsize, Ordering}}, time::Duration};

const SUPPORT: [(&str, &[&str]); 2] = [("processes", &["leases", "capacity"]), ("host", &["capacity"])];

/// ✋️ Marks a run the person or the host cancelled.
struct Cancelled;

fn first_line(error: &str) -> String { error.lines().next().unwrap_or("").chars().take(300).collect() }

fn select(all: Vec<Probe>, only: Option<&Vec<String>>) -> Vec<Probe> {
    let Some(only) = only else { return all };
    let mut wanted: HashSet<&str> = only.iter().map(String::as_str).collect();
    for (area, support) in SUPPORT { if only.iter().any(|row| row == area) { wanted.extend(support.iter().copied()); } }
    all.into_iter().filter(|probe| wanted.contains(probe.area)).collect()
}

fn progress_probe(ctx: &Ctx, language: &str, area: &str, done: usize, total: usize) { (ctx.progress)(&text(language, "progressProbe", &[("area", area.to_owned()), ("done", done.to_string()), ("total", total.to_string())])); }

fn run_probe(ctx: &Arc<Ctx>, probe: &Probe, known: &[u64], requested: &Option<Vec<String>>) -> Result<(Json, Option<Vec<(&'static str, Json)>>), Cancelled> {
    let budget = POLICY.g("probe").g("timeoutOverrides").g(probe.area).on().unwrap_or_else(|| POLICY.g("probe").g("timeoutMilliseconds").n()) as u64;
    let started = ports::now();
    if (ctx.cancelled)() { return Err(Cancelled); }
    let (sender, receiver) = mpsc::channel();
    let (worker, read) = (ctx.clone(), probe.read);
    let input = Input { known: known.to_vec(), deadline_ms: started + budget * 8 / 10, requested: requested.clone() };
    let area = probe.area;
    std::thread::spawn(move || { let _span = semio_framework_repo_profile::enter("doctor.probe", Some(area)); let _ = sender.send(read(&worker, &input)); });
    let row = |status: &str, reason: Option<String>| Json::obj().with("area", Json::str(probe.area)).with("status", Json::str(status)).with("durationMs", Json::Int(ports::now().saturating_sub(started) as i64)).with_some("reason", reason.map(Json::Str));
    let waited = loop {
        if (ctx.cancelled)() { return Err(Cancelled); }
        let left = (started + budget).saturating_sub(ports::now());
        if left == 0 { break Err(mpsc::RecvTimeoutError::Timeout); }
        match receiver.recv_timeout(Duration::from_millis(left.min(25))) { Err(mpsc::RecvTimeoutError::Timeout) => continue, other => break other }
    };
    Ok(match waited {
        Err(mpsc::RecvTimeoutError::Timeout) => (row("timeout", None), None),
        Err(mpsc::RecvTimeoutError::Disconnected) => (row("failed", Some("The probe stopped unexpectedly".into())), None),
        Ok(Err(error)) => (row("failed", Some(first_line(&error))), None),
        Ok(Ok(Outcome::Unavailable(reason))) => (row("unavailable", Some(reason.chars().take(300).collect())), None),
        Ok(Ok(Outcome::Sections(sections))) => (row("ok", None), Some(sections)),
    })
}

fn phase(ctx: &Arc<Ctx>, group: Vec<&Probe>, known: &[u64], requested: &Option<Vec<String>>, language: &str, total: usize, started: &AtomicUsize, rows: &Mutex<Vec<Json>>, sections: &Mutex<Vec<(&'static str, Vec<(&'static str, Json)>)>>) -> Result<(), Cancelled> {
    let next = AtomicUsize::new(0);
    let workers = (POLICY.g("probe").g("parallelism").n() as usize).max(1).min(group.len());
    let failure: Mutex<bool> = Mutex::new(false);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let Some(probe) = group.get(next.fetch_add(1, Ordering::SeqCst)) else { return };
                if *failure.lock().expect("flag") { return; }
                progress_probe(ctx, language, probe.area, started.fetch_add(1, Ordering::SeqCst) + 1, total);
                match run_probe(ctx, probe, known, requested) {
                    Ok((row, found)) => { rows.lock().expect("rows").push(row); if let Some(found) = found { sections.lock().expect("sections").push((probe.area, found)); } }
                    Err(Cancelled) => { *failure.lock().expect("flag") = true; return; }
                }
            });
        }
    });
    if failure.into_inner().expect("flag") { Err(Cancelled) } else { Ok(()) }
}

fn pids(facts: &Json) -> Vec<u64> {
    let mut known: Vec<u64> = Vec::new();
    let mut add = |value: &Json| { let pid = value.n() as u64; if pid > 0 && !known.contains(&pid) { known.push(pid); } };
    for row in facts.g("leases").g("holders").as_array() { add(row.g("pid")); }
    for row in facts.g("leases").g("waiters").as_array() { add(row.g("pid")); for blocker in row.g("blockers").as_array() { add(blocker); } }
    for row in facts.g("capacity").g("grants").as_array() { add(row.g("pid")); }
    for row in facts.g("capacity").g("waiters").as_array() { add(row.g("pid")); }
    known
}

fn collect(ctx: &Arc<Ctx>, only: &Option<Vec<String>>, language: &str, all: &[Probe]) -> Result<Json, Cancelled> {
    let chosen = select(all.to_vec(), only.as_ref());
    let (rows, sections, started) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()), AtomicUsize::new(0));
    let total = chosen.len();
    phase(ctx, chosen.iter().filter(|probe| probe.phase == 1).collect(), &[], only, language, total, &started, &rows, &sections)?;
    let mut facts = Json::obj();
    for (_, found) in sections.lock().expect("sections").iter() { for (key, value) in found { facts.set(key, value.clone()); } }
    let known = pids(&facts);
    phase(ctx, chosen.iter().filter(|probe| probe.phase == 2).collect(), &known, only, language, total, &started, &rows, &sections)?;
    let order = areas();
    let mut rows = rows.into_inner().expect("rows");
    rows.sort_by_key(|row| order.iter().position(|area| *area == row.g("area").s()).unwrap_or(usize::MAX));
    let mut result = Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(ports::now() as i64)).with("platform", Json::str(ports::platform())).with("probes", Json::Arr(rows));
    let mut found = sections.into_inner().expect("sections");
    found.sort_by_key(|(area, _)| order.iter().position(|row| row == area).unwrap_or(usize::MAX));
    for (_, rows) in found { for (key, value) in rows { result.set(key, value); } }
    Ok(result)
}

fn analyze(facts: &Json, only: &Option<Vec<String>>) -> analysis::Analysis {
    let mut found = analysis::analyze(facts);
    let Some(only) = only else { return found };
    let has = |area: &str| only.iter().any(|row| row == area);
    found.findings.retain(|row| has(&row.area) || row.area == "doctor");
    let kept: Vec<bool> = found.waits_kind.iter().map(|kind| has(if *kind == "lease" { "leases" } else { "capacity" })).collect();
    found.waits = found.waits.into_iter().zip(&kept).filter(|(_, keep)| **keep).map(|(row, _)| row).collect();
    found.waits_kind = found.waits_kind.into_iter().zip(&kept).filter(|(_, keep)| **keep).map(|(kind, _)| kind).collect();
    if !has("processes") { found.processes.clear(); }
    found
}

fn repair(ctx: &Arc<Ctx>, facts_analysis: &analysis::Analysis, dry: bool, language: &str, table: &[probes::Repair]) -> Vec<Json> {
    let mut ids: Vec<String> = Vec::new();
    for row in &facts_analysis.findings {
        let fix = row.json.g("fix");
        if fix.g("kind").s() == "automatic" { if let Some(id) = fix.g("repair").as_str() { if !ids.iter().any(|known| known == id) { ids.push(id.to_owned()); } } }
    }
    let mut results = Vec::new();
    for id in ids {
        let Some(row) = table.iter().find(|row| row.id == id) else { continue };
        (ctx.progress)(&text(language, "progressRepair", &[("id", id.clone())]));
        let result = |status: &str, removed: u64, bytes: u64, reason: Option<String>| Json::obj().with("id", Json::str(&id)).with("area", Json::str(row.area)).with("dryRun", Json::Bool(dry)).with("status", Json::str(status)).with("removed", Json::Int(removed as i64)).with("bytes", Json::Int(bytes as i64)).with_some("reason", reason.map(Json::Str));
        match (row.run)(ctx, dry) {
            Ok(done) => results.push(result(done.status.unwrap_or("done"), done.removed, done.bytes, done.reason)),
            Err(_) if (ctx.cancelled)() => { results.push(result("cancelled", 0, 0, None)); break; }
            Err(error) => results.push(result("failed", 0, 0, Some(first_line(&error)))),
        }
    }
    results
}

pub(crate) fn execute(ctx: &Arc<Ctx>, parsed: &arguments::Arguments, language: &str) -> Result<(Json, Json), Cancelled> { execute_with(ctx, parsed, language, &probes::probes(), &probes::repairs()) }

/// 🧪️ Runs the probes and repairs it is given, so tests can state their own facts.
pub(crate) fn execute_with(ctx: &Arc<Ctx>, parsed: &arguments::Arguments, language: &str, all: &[Probe], table: &[probes::Repair]) -> Result<(Json, Json), Cancelled> {
    let only = &parsed.only;
    let mut facts = collect(ctx, only, language, all)?;
    let mut found = analyze(&facts, only);
    let mut results = Vec::new();
    if parsed.fix {
        results = repair(ctx, &found, parsed.dry_run, language, table);
        if (ctx.cancelled)() { return Err(Cancelled); }
        if !parsed.dry_run && results.iter().any(|row| row.g("status").s() == "done") { facts = collect(ctx, only, language, all)?; found = analyze(&facts, only); }
    }
    let document = analysis::build_report(&facts, &found, &results);
    Ok((facts, document))
}

/// 🚦️ The exit code of a report: 1 for an error, or for a warning under `--strict`.
pub(crate) fn exit_code(document: &Json, strict: bool) -> i32 { i32::from(document.g("counts").g("error").n() > 0.0 || (strict && document.g("counts").g("warn").n() > 0.0)) }

fn run(root: &Path, parsed: arguments::Arguments, languages: Vec<&'static str>) -> i32 {
    let cancellation = script_runtime::observe_cancellation();
    let cancelled: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || cancellation.as_ref().is_some_and(|check| check()));
    let quiet = parsed.json || parsed.facts;
    let say = !quiet || parsed.grow;
    let progress: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |line| if say { eprintln!("{line}"); });
    let ctx = Arc::new(Ctx { root: root.to_path_buf(), cancelled, progress, images: Arc::new(Hdiutil) });
    if parsed.grow { return grow(&ctx, &parsed, &languages); }
    match execute(&ctx, &parsed, languages[0]) {
        Err(Cancelled) => { eprintln!("{}", languages.iter().map(|language| text(language, "errorCancelled", &[])).collect::<Vec<_>>().join("\n")); 130 }
        Ok((facts, document)) => {
            if parsed.facts { println!("{}", facts.pretty()); }
            else if parsed.json { println!("{}", document.pretty()); }
            else { for line in report::format(&document, &languages) { println!("{line}"); } }
            exit_code(&document, parsed.strict)
        }
    }
}

/// 📈️ Runs the grow pass alone, for callers that heal the images before a stage: the rows go to standard output (`--json`: one array), the progress to standard error; 1 when a row failed, 130 when cancelled.
fn grow(ctx: &Arc<Ctx>, parsed: &arguments::Arguments, languages: &[&'static str]) -> i32 {
    let Ok(rows) = probes::grow::images(ctx, parsed.dry_run) else { eprintln!("{}", languages.iter().map(|language| text(language, "errorCancelled", &[])).collect::<Vec<_>>().join("\n")); return 130 };
    if parsed.json { println!("{}", probes::grow::json(&rows).pretty()); }
    else {
        for row in &rows {
            match row {
                probes::grow::Row::Grown { id, added_bytes } => println!("{}", languages.iter().map(|language| text(language, "growRow", &[("id", id.clone()), ("mib", (added_bytes / 1048576).to_string())])).collect::<Vec<_>>().join(" / ")),
                probes::grow::Row::Skipped { note, .. } | probes::grow::Row::Failed { note, .. } => println!("{note}"),
            }
        }
    }
    i32::from(rows.iter().any(|row| matches!(row, probes::grow::Row::Failed { .. })))
}

/// 🚪️ Serves `repo doctor` natively; the `--build-routes` query stays with the build query handler.
pub fn try_run(args: &[String]) -> Option<i32> {
    let mut at = build_operation_index(args)?;
    if args[at] == "build" { at += 1 + build_operation_index(&args[at + 1..])?; }
    if args[at] != "doctor" { return None; }
    let rest = &args[at + 1..];
    let parsed = match arguments::parse(rest) { Ok(parsed) => parsed, Err(error) => { eprintln!("{error}"); return Some(2); } };
    if parsed.build_routes { return None; }
    let env = |name: &str| std::env::var(name).ok();
    let setup = || -> Result<(std::path::PathBuf, Option<&'static str>), String> {
        let start = version::start_directory(&env).map_err(|error| error.to_string())?;
        let root = version::required_root(&start)?.to_path_buf();
        let detected = (|| {
            let registry = version::registry(&root).ok()?;
            let protocol = version::language_protocol(&root, &registry).ok()?;
            let offered = registry["languages"].as_array()?;
            match version::language(&protocol, offered, rest, &env, version::system_languages).ok()? { "de" => Some("de"), "en" => Some("en"), _ => None }
        })();
        Ok((root, detected))
    };
    let (root, detected) = match setup() { Ok(found) => found, Err(error) => { eprintln!("{error}"); return Some(2); } };
    let languages = match arguments::languages(parsed.language.as_deref(), detected) { Ok(languages) => languages, Err(error) => { eprintln!("{error}"); return Some(2); } };
    Some(run(&root, parsed, languages))
}

#[cfg(test)]
#[path = "../🧪️tests/⌨️command/🦀️.rs"]
mod tests;
