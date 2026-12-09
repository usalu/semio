//! 🧪️ Command-level tests of `repo doctor` with stated probes and repairs; the TypeScript tests of the same scenarios are the oracle.
//! @see ../🟦️.ts

use super::*;
use super::probes::{Repair, RepairRun};
use semio_framework_repo_doctor::arguments::Arguments;
use std::sync::atomic::AtomicBool;

fn context(cancelled: Arc<dyn Fn() -> bool + Send + Sync>, lines: Arc<Mutex<Vec<String>>>) -> Arc<Ctx> {
    Arc::new(Ctx { root: std::env::temp_dir(), cancelled, progress: Arc::new(move |line| lines.lock().unwrap().push(line.to_owned())), images: Arc::new(Hdiutil) })
}

fn quiet() -> Arc<Ctx> { context(Arc::new(|| false), Arc::default()) }

fn host() -> Json { Json::obj().with("cores", Json::Int(10)).with("totalMegabytes", Json::Int(32768)).with("availableMegabytes", Json::Int(20000)).with("floorMegabytes", Json::Int(6553)).with("pressure", Json::str("normal")).with("swapUsedMegabytes", Json::Int(0)).with("swapOutMegabytesPerSecond", Json::Int(0)).with("load", Json::Int(1)).with("openFiles", Json::Int(1)).with("openFilesMaximum", Json::Int(1000)).with("attachedImages", Json::Int(1)).with("governor", Json::str("on")) }

fn healthy(_: &Ctx, _: &Input) -> Result<Outcome, String> { Ok(Outcome::Sections(vec![("host", host()), ("capacity", Json::obj().with("headroomMegabytes", Json::Int(1)).with("grants", Json::arr([])).with("waiters", Json::arr([])))])) }

fn sessions(live: i64, gone: i64) -> Json { Json::obj().with("live", Json::Int(live)).with("idle", Json::Int(0)).with("gone", Json::Int(gone)).with("damaged", Json::Int(0)) }

fn noted(_: &Ctx, _: &Input) -> Result<Outcome, String> { Ok(Outcome::Sections(vec![("sessions", sessions(1, 3))])) }

fn warned(_: &Ctx, _: &Input) -> Result<Outcome, String> { Ok(Outcome::Sections(vec![("sessions", sessions(9, 0))])) }

fn deadlock(_: &Ctx, _: &Input) -> Result<Outcome, String> {
    let cycle = Json::obj().with("members", Json::arr([Json::str("1/0"), Json::str("2/0")])).with("victim", Json::str("2/0"));
    let registry = Json::obj().with("folders", Json::Int(0)).with("orphanFolders", Json::Int(0)).with("deadEntries", Json::Int(0)).with("liveEntries", Json::Int(0));
    Ok(Outcome::Sections(vec![("leases", Json::obj().with("holders", Json::arr([])).with("waiters", Json::arr([])).with("cycles", Json::arr([cycle])).with("violations", Json::arr([])).with("registry", registry).with("deadTickets", Json::Int(0)).with("deadHolders", Json::arr([])))]))
}

fn nothing(_: &Ctx, _: &Input) -> Result<Outcome, String> { Ok(Outcome::Sections(Vec::new())) }

fn stalled(_: &Ctx, _: &Input) -> Result<Outcome, String> { std::thread::sleep(Duration::from_secs(5)); Ok(Outcome::Sections(Vec::new())) }

fn probe(area: &'static str, read: fn(&Ctx, &Input) -> Result<Outcome, String>) -> Probe { Probe { area, phase: 1, read } }

fn report_of(args: &[&str], probes: &[Probe]) -> (Json, Json) {
    let parsed = arguments::parse(&args.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>()).unwrap();
    execute_with(&quiet(), &parsed, "en", probes, &[]).ok().expect("not cancelled")
}

#[test]
fn exit_status_is_zero_for_a_healthy_machine_and_notes_one_for_an_error_and_one_for_a_warning_only_under_strict() {
    let code = |strict: bool, probes: &[Probe]| exit_code(&report_of(&[], probes).1, strict);
    assert_eq!(code(false, &[probe("capacity", healthy)]), 0);
    assert_eq!(code(false, &[probe("sessions", noted)]), 0);
    assert_eq!(code(false, &[probe("sessions", warned)]), 0);
    assert_eq!(code(true, &[probe("sessions", warned)]), 1);
    assert_eq!(code(true, &[probe("sessions", noted)]), 0);
    assert_eq!(code(false, &[probe("leases", deadlock)]), 1);
}

#[test]
fn facts_and_report_hold_the_probes_in_area_order_and_the_one_finding() {
    let (facts, document) = report_of(&[], &[probe("capacity", healthy), probe("leases", deadlock)]);
    let areas: Vec<&str> = facts.g("probes").as_array().iter().map(|row| row.g("area").s()).collect();
    assert_eq!(areas, ["leases", "capacity"]);
    assert_eq!(document.g("verdict").s(), "blocked");
    assert_eq!(document.g("findings").as_array().iter().map(|row| row.g("id").s()).collect::<Vec<_>>(), ["leases.cycle"]);
    assert!(facts.get("host").is_some() && facts.get("capacity").is_some() && facts.get("leases").is_some());
}

#[test]
fn the_human_report_reads_in_the_requested_language_or_in_both() {
    let (_, document) = report_of(&[], &[probe("leases", deadlock)]);
    let (en, de) = (report::format_in("en", &document).join("\n"), report::format_in("de", &document).join("\n"));
    assert!(en.contains("repo doctor: blocked: something stops or stalls work") && en.contains("Deadlock between 1/0, 2/0") && en.contains("repo leases status"));
    assert!(de.contains("repo doctor: blockiert: etwas hält die Arbeit an oder lässt sie stocken") && de.contains("Verklemmung zwischen 1/0, 2/0"));
    let both = report::format(&document, &["en", "de"]);
    assert_eq!(both.len(), report::format_in("en", &document).len() + report::format_in("de", &document).len() + 2);
    assert_eq!(arguments::languages(Some("de"), Some("en")).unwrap(), vec!["de"]);
    assert_eq!(arguments::languages(None, None).unwrap(), vec!["en", "de"]);
}

#[test]
fn progress_names_each_probe_on_its_own_line_in_the_first_language() {
    let probes = [probe("tools", nothing), probe("storage", nothing), probe("graph", nothing)];
    let run = |language: &str| {
        let lines: Arc<Mutex<Vec<String>>> = Arc::default();
        execute_with(&context(Arc::new(|| false), lines.clone()), &Arguments::default(), language, &probes, &[]).ok().expect("not cancelled");
        let seen = lines.lock().unwrap().clone();
        seen
    };
    let (english, german) = (run("en"), run("de"));
    assert_eq!(english.iter().filter(|line| line.starts_with("doctor: reading")).count(), 3);
    assert!(english.iter().any(|line| line.contains("(1/3)")) && english.iter().any(|line| line.contains("reading tools")));
    assert!(german.iter().any(|line| line.contains("lese tools")));
}

#[test]
fn a_cancelled_run_stops_without_a_report() {
    let flag = Arc::new(AtomicBool::new(false));
    let signal = flag.clone();
    std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(20)); signal.store(true, Ordering::SeqCst); });
    let ctx = context(Arc::new(move || flag.load(Ordering::SeqCst)), Arc::default());
    assert!(execute_with(&ctx, &Arguments::default(), "de", &[probe("tools", stalled)], &[]).is_err());
}

fn mend(_: &Ctx, dry: bool) -> Result<RepairRun, String> { Ok(RepairRun { removed: if dry { 2 } else { 1 }, bytes: 0, status: None, reason: None }) }

#[test]
fn fix_with_dry_run_lists_the_repairs_and_fix_without_findings_repairs_nothing() {
    let table = [Repair { id: "agent-sessions", area: "sessions", run: mend }];
    fn gone_probe(_: &Ctx, _: &Input) -> Result<Outcome, String> { Ok(Outcome::Sections(vec![("sessions", sessions(0, 2))])) }
    let arguments = Arguments { fix: true, dry_run: true, json: true, ..Arguments::default() };
    let document = execute_with(&quiet(), &arguments, "en", &[probe("sessions", gone_probe)], &table).ok().expect("not cancelled").1;
    let repairs = document.g("repairs").as_array();
    assert_eq!(repairs.len(), 1);
    assert_eq!((repairs[0].g("id").s(), repairs[0].g("area").s(), repairs[0].g("dryRun").as_bool(), repairs[0].g("status").s(), repairs[0].g("removed").n(), repairs[0].g("bytes").n()), ("agent-sessions", "sessions", Some(true), "done", 2.0, 0.0));
    let none = execute_with(&quiet(), &Arguments { fix: true, ..Arguments::default() }, "en", &[probe("capacity", healthy)], &table).ok().expect("not cancelled").1;
    assert_eq!((none.g("repairs").as_array().len(), exit_code(&none, false)), (0, 0));
}
