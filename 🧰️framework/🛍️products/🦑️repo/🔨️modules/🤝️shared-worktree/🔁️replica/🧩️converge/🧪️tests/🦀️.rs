//! 🧪️ Plays the language-agnostic fixture of the convergence and the sequences of the tend loop of the TypeScript test against the Rust twin.

use super::*;
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

const NOW: u64 = 1_000_000_000_000;

fn fixture() -> Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }
fn strings(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }

#[derive(Default)]
struct Shared { now: u64, said: Vec<Event>, published: Vec<Record>, queue: VecDeque<Result<Option<Cleared>, String>>, fail_publish: bool }

struct Fake(Rc<RefCell<Shared>>);

impl Ports for Fake {
    fn origin(&self) -> String { "g1-m06".into() }
    fn now(&self) -> u64 { self.0.borrow().now }
    fn clear(&mut self) -> Result<Option<Cleared>, String> { self.0.borrow_mut().queue.pop_front().unwrap_or(Ok(None)) }
    fn publish(&mut self, record: &Record) -> Result<(), String> { let mut shared = self.0.borrow_mut(); if shared.fail_publish { return Err("store down".into()); } shared.published.push(record.clone()); Ok(()) }
    fn say(&mut self, event: Event) { self.0.borrow_mut().said.push(event); }
}

fn harness() -> (Converge<Fake>, Rc<RefCell<Shared>>) {
    let shared = Rc::new(RefCell::new(Shared { now: NOW, ..Shared::default() }));
    (Converge::new(Fake(shared.clone())), shared)
}

fn rules() -> Cleared { Cleared { rules: vec!["*.log".into(), "node_modules/".into(), "/tmp-m06".into()], kept: ".cache/f/lost/0001-info-exclude".into() } }
fn judged(fields: &[&str]) -> Judgement { Judgement { fields: fields.iter().map(|field| (*field).to_owned()).collect(), refused: None } }

#[test]
fn every_case_maps_the_differing_fields_to_the_remedies_the_rows_and_the_status_of_the_fixture() {
    for row in fixture()["plans"].as_array().unwrap() {
        let rows = plan(&strings(&row["differs"]), row["exclude"] == "present", row["pending"] == "refused");
        let expected: Vec<PlanRow> = row["remedies"].as_array().unwrap().iter().map(|item| PlanRow { remedy: item["remedy"].as_str().unwrap().into(), auto: item["auto"] == true, fields: strings(&item["fields"]) }).collect();
        assert_eq!(rows, expected, "{}", row["id"]);
        assert_eq!(status(&rows, row["healed"] == true), row["status"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn every_remedy_has_a_detail_text_in_both_languages() {
    for remedy in remedies() { assert!(text(&format!("detail.{remedy}"), &[]).split(" / ").count() >= 2, "{remedy}"); }
    assert!(text("notice.converged", &[]).contains(" / "));
}

#[test]
fn private_exclude_rules_are_cleared_once_named_and_the_machine_reports_converged_when_the_fleet_agrees() {
    let (mut converge, shared) = harness();
    shared.borrow_mut().queue.push_back(Ok(Some(rules())));
    let first = converge.judge(judged(&["guards.infoExclude", "guards.trackedIgnored"]));
    assert_eq!(first.status, "healing");
    assert_eq!(first.items.len(), 1);
    assert_eq!((first.items[0].remedy.as_str(), first.items[0].auto, first.items[0].healed, first.items[0].paths.clone()), ("clear-exclude", true, true, rules().rules));
    assert!(first.items[0].detail.contains("*.log"));
    assert_eq!(shared.borrow().said.len(), 1);
    let said = shared.borrow().said[0].clone();
    assert_eq!((said.reason.as_str(), said.path.as_str(), said.count), ("clear-exclude", rules().kept.as_str(), 3));
    assert!(said.message.contains("*.log") && said.message.contains(" / "));
    shared.borrow_mut().now += 30_000;
    assert_eq!(converge.judge(judged(&["guards.infoExclude", "guards.trackedIgnored"])).status, "healing");
    assert_eq!(shared.borrow().published.len(), 1);
    shared.borrow_mut().now += 30_000;
    let done = converge.judge(judged(&[]));
    assert!(done.status == "converged" && done.items.is_empty());
    assert_eq!(shared.borrow().published.len(), 2);
    assert_eq!(shared.borrow().said.iter().map(|event| event.reason.clone()).collect::<Vec<_>>(), vec!["clear-exclude", "converged"]);
}

#[test]
fn rules_that_appear_later_are_cleared_by_the_tend_and_an_unchanged_record_is_only_repeated_by_the_heartbeat() {
    let (mut converge, shared) = harness();
    converge.tend(false);
    assert_eq!(shared.borrow().published.len(), 0);
    shared.borrow_mut().now += limit("tendMilliseconds") - 1;
    shared.borrow_mut().queue.push_back(Ok(Some(rules())));
    converge.tend(false);
    assert_eq!(shared.borrow().queue.len(), 1);
    shared.borrow_mut().now += 1;
    converge.tend(false);
    assert_eq!((shared.borrow().queue.len(), shared.borrow().published.len()), (0, 1));
    assert!(shared.borrow().published[0].items[0].healed);
    shared.borrow_mut().now += limit("tendMilliseconds");
    shared.borrow_mut().queue.push_back(Ok(None));
    converge.tend(false);
    assert_eq!(converge.judge(judged(&["guards.infoExclude"])).status, "healing");
    assert_eq!(shared.borrow().published.len(), 1);
    shared.borrow_mut().now += limit("heartbeatMilliseconds");
    converge.judge(judged(&["guards.infoExclude"]));
    assert_eq!(shared.borrow().published.len(), 2);
}

#[test]
fn tracked_files_under_an_ignore_rule_without_private_rules_are_blocked_and_said_once() {
    let (mut converge, shared) = harness();
    let record = converge.judge(judged(&["guards.trackedIgnored"]));
    assert_eq!(record.status, "blocked");
    assert_eq!((record.items[0].remedy.as_str(), record.items[0].auto, record.items[0].healed, record.items[0].paths.len()), ("report-tracked-ignored", false, false, 0));
    assert_eq!(shared.borrow().said.len(), 1);
    assert_eq!(shared.borrow().said[0].reason, "report-tracked-ignored");
    converge.judge(judged(&["guards.trackedIgnored"]));
    assert_eq!(shared.borrow().said.len(), 1);
}

#[test]
fn a_refused_code_verdict_is_named_with_the_digest_and_the_reason_blocked_and_said_once() {
    let (mut converge, shared) = harness();
    let code = "3b3ffd7fccb1b5204f8f984449e685c45e81547c981d208a8c9882b0426694a7";
    let judgement = Judgement { fields: vec!["code".into()], refused: Some((code.into(), "self-check exited with 1: SyntaxError".into())) };
    let record = converge.judge(judgement.clone());
    assert_eq!((record.status, record.items[0].remedy.as_str(), record.items[0].auto), ("blocked", "code-refused", false));
    assert!(record.items[0].detail.contains("3b3ffd7fccb1") && record.items[0].detail.contains("SyntaxError"));
    converge.judge(judgement);
    assert_eq!(shared.borrow().said.len(), 1);
}

#[test]
fn a_port_that_fails_never_stops_the_loop() {
    let (mut converge, shared) = harness();
    shared.borrow_mut().queue.push_back(Err("EACCES".into()));
    let record = converge.judge(judged(&["guards.infoExclude"]));
    assert_eq!((record.status, record.items[0].remedy.as_str(), record.items[0].healed), ("waiting", "clear-exclude", false));
    let (mut converge, shared) = harness();
    shared.borrow_mut().fail_publish = true;
    converge.judge(judged(&["manifest"]));
    shared.borrow_mut().fail_publish = false;
    converge.judge(judged(&["manifest"]));
    assert_eq!(shared.borrow().published.len(), 1);
}

#[test]
fn the_verdict_of_the_fleet_is_read_as_the_fields_of_a_diverged_row() {
    let row = |verdict: &str, differs: &[&str]| json!({"originId": "g1-m06", "verdict": verdict, "differs": differs});
    let report = |rows: Vec<Value>| json!({"version": 1, "ok": false, "freshSeconds": 60, "rows": rows, "differing": [], "warnings": []});
    assert_eq!(judgement_of(&report(vec![row("diverged", &["code"])]), "g1-m06", None), Judgement { fields: vec!["code".into()], refused: None });
    assert!(judgement_of(&report(vec![row("lagging", &[])]), "g1-m06", None).fields.is_empty());
    assert!(judgement_of(&report(vec![row("diverged", &["code"])]), "g1-m07", None).fields.is_empty());
    assert_eq!(judgement_of(&report(vec![]), "g1-m06", Some(("a".repeat(64), "x".into()))).refused, Some(("a".repeat(64), "x".into())));
    assert_eq!(record("g1-m06", NOW, &Judgement::default(), None).status, "converged");
}

#[test]
fn the_record_is_stated_in_the_store_and_the_worktree_and_read_back() {
    let base = std::env::temp_dir().join(format!("converge-{}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    let (store, tree) = (base.join("store"), base.join("tree"));
    fs::create_dir_all(&store).unwrap();
    fs::create_dir_all(&tree).unwrap();
    let made = record("g1-m06", NOW, &judged(&["guards.infoExclude"]), Some(&rules()));
    write(&store, &tree, &made).unwrap();
    assert_eq!(read(&store, "g1-m06").unwrap(), made.to_value());
    let local: Value = serde_json::from_str(&fs::read_to_string(tree.join(".cache").join("f").join("converge.json")).unwrap()).unwrap();
    assert_eq!(local["status"], "healing");
    assert!(read(&store, "g1-m07").is_none());
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn private_exclude_rules_are_moved_into_lost_and_replaced_by_a_comment() {
    let tree = std::env::temp_dir().join(format!("converge-exclude-{}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(), { static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) }));
    let file = tree.join(".git").join("info").join("exclude");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "# comment\n\n*.log\n  node_modules/  \n").unwrap();
    let cleared = clear_info_exclude(&tree).unwrap();
    assert_eq!(cleared.rules, vec!["*.log", "node_modules/"]);
    assert!(fs::read_to_string(&cleared.kept).unwrap().contains("*.log"));
    assert!(fs::read_to_string(&file).unwrap().lines().all(|line| line.is_empty() || line.starts_with('#')));
    assert!(clear_info_exclude(&tree).is_none());
    fs::remove_file(&file).unwrap();
    assert!(clear_info_exclude(&tree).is_none() && !file.exists());
    let _ = fs::remove_dir_all(&tree);
}
