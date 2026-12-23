//! 🧪️ Runs the language-agnostic fixtures of the git module (`🧫️fixtures`, `🧽️view-scratch`, `🧯️daemons/🧪️tests`) against the Rust twin, with the real git and the Python oracle where they exist.

use super::*;
use crate::{committed, daemons, fsmonitor, linearize, plumbing, runner::{self, Outcome, Process, Run, Runner}, sweep, view};
use serde_json::Value;
use std::{cell::RefCell, collections::BTreeMap, fs, path::{Path, PathBuf}, process::{Command, Stdio}};

fn json(text: &str) -> Value { serde_json::from_str(text).expect("fixture json") }

pub(crate) fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("replica-git-{name}-{}-{}", std::process::id(), runner::token()));
    fs::create_dir_all(&root).unwrap();
    root
}

pub(crate) fn no() -> bool { false }

fn strings(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }

pub(crate) fn cli(root: &Path, args: &[&str], input: Option<&str>, extra: &[(&str, &str)]) -> String {
    let mut command = Command::new("git");
    command.args(args).current_dir(root).env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@example.test").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@example.test").env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (key, value) in extra { command.env(key, value); }
    let mut child = command.spawn().unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), input.unwrap_or("").as_bytes()).unwrap();
    let done = child.wait_with_output().unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&done.stdout).into_owned()
}

pub(crate) fn repository(label: &str) -> PathBuf {
    let root = scratch(label);
    cli(&root, &["init", "-q", "-b", "main"], None, &[]);
    root
}

pub(crate) fn has_git() -> bool { runner::resolve_git().is_some() }

#[test]
fn the_pure_fixture_agrees_with_the_typescript_twin() {
    let fixture = json(include_str!("🧫️fixtures/🧭️pure.json"));
    for row in fixture["realm"].as_array().unwrap() { assert_eq!(index_realm(row["path"].as_str().unwrap()), row["expect"].as_bool().unwrap(), "{row}"); }
    for row in fixture["checkout"].as_array().unwrap() { assert_eq!(checkout_path(row["path"].as_str().unwrap()), row["expect"].as_bool().unwrap(), "{row}"); }
    for row in fixture["branches"].as_array().unwrap() { assert_eq!(branch_ref(row["path"].as_str().unwrap()), row["expect"].as_bool().unwrap(), "{row}"); }
    for row in fixture["retries"].as_array().unwrap() { assert_eq!(stage_retry_delay(row["attempts"].as_u64().unwrap()), row["expect"].as_u64().unwrap(), "{row}"); }
    for row in fixture["candidates"].as_array().unwrap() {
        let environment: BTreeMap<String, String> = row["environment"].as_object().unwrap().iter().map(|(key, value)| (key.clone(), value.as_str().unwrap().to_owned())).collect();
        assert_eq!(candidates(&environment, row["platform"].as_str().unwrap()), strings(&row["expect"]), "{}", row["id"]);
    }
    assert_eq!(pins_hash(), fixture["pinsHash"].as_str().unwrap());
    assert_eq!(view_pins().len(), 3);
    assert!(pins().iter().any(|(key, value)| key == "core.quotepath" && value == "false"));
}

#[test]
fn the_view_fixture_agrees_with_the_typescript_twin() {
    for case in json(include_str!("🧫️fixtures/🪟️view.json"))["cases"].as_array().unwrap() {
        let extra = &case["extra"];
        let list = |key: &str| extra.get(key).map(strings).unwrap_or_default();
        let found = view::parse_git_view(case["porcelain"].as_str().unwrap(), &list("deleted"), &list("untracked"));
        let expect = &case["expect"];
        assert_eq!(found.lines, strings(&expect["lines"]), "{}", case["id"]);
        assert_eq!(found.stage, strings(&expect["stage"]), "{}", case["id"]);
        assert_eq!([found.staged, found.modified, found.deleted, found.untracked], ["staged", "modified", "deleted", "untracked"].map(|key| expect[key].as_u64().unwrap() as usize), "{}", case["id"]);
        assert_eq!(found.digest, expect["digest"].as_str().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn the_scratch_fixture_leaves_the_proof_overlays_out_of_the_view() {
    let fixture = json(include_str!("🧽️view-scratch/🔣️.json"));
    for row in fixture["cases"].as_array().unwrap() { assert_eq!(view::view_scratch(row["path"].as_str().unwrap()), row["scratch"].as_bool().unwrap(), "{row}"); }
    let (with, without) = (view::assemble_view(&strings(&fixture["lines"]), &[]), view::assemble_view(&strings(&fixture["without"]["lines"]), &[]));
    assert_eq!(with.lines, strings(&fixture["view"]["lines"]));
    assert_eq!(with.digest, fixture["view"]["digest"].as_str().unwrap());
    assert_eq!(without.digest, with.digest);
    assert_eq!(without.digest, fixture["without"]["digest"].as_str().unwrap());
}

struct Fake { daemons: Vec<(u64, Option<PathBuf>)>, bytes: BTreeMap<u64, u64>, stopped: RefCell<Vec<PathBuf>> }

impl fsmonitor::Ports for Fake {
    fn daemons(&self, _: &Path) -> Result<Vec<(u64, Option<PathBuf>)>, String> { Ok(self.daemons.clone()) }
    fn bytes(&self, pid: u64) -> Option<u64> { self.bytes.get(&pid).copied() }
    fn stop(&self, worktree: &Path) -> bool { self.stopped.borrow_mut().push(worktree.to_owned()); true }
}

#[test]
fn the_fsmonitor_fixture_agrees_with_the_typescript_twin_and_the_python_oracle() {
    let fixture = json(include_str!("🧫️fixtures/🧯️fsmonitor.json"));
    for row in fixture["listings"].as_array().unwrap() { assert_eq!(fsmonitor::pids(row["text"].as_str().unwrap()), row["pids"].as_array().unwrap().iter().map(|pid| pid.as_u64().unwrap()).collect::<Vec<_>>(), "{}", row["id"]); }
    for row in fixture["sockets"].as_array().unwrap() { assert_eq!(fsmonitor::worktree_of(row["text"].as_str().unwrap()), row["worktree"].as_str().map(str::to_owned), "{}", row["id"]); }
    for row in fixture["dirs"].as_array().unwrap() { assert_eq!(fsmonitor::worktree_of_dirs(row["text"].as_str().unwrap()), row["worktree"].as_str().map(str::to_owned), "{}", row["id"]); }
    for row in fixture["bounds"].as_array().unwrap() {
        let ports = Fake { daemons: row["daemons"].as_array().unwrap().iter().map(|daemon| (daemon["pid"].as_u64().unwrap(), daemon["worktree"].as_str().map(PathBuf::from))).collect(), bytes: row["bytes"].as_object().unwrap().iter().map(|(pid, bytes)| (pid.parse().unwrap(), bytes.as_u64().unwrap())).collect(), stopped: RefCell::new(Vec::new()) };
        let found = fsmonitor::bound(Path::new(row["worktree"].as_str().unwrap()), row["maximum"].as_u64().unwrap(), &ports);
        let expected = &row["expected"];
        assert_eq!(found.as_ref().map(|bound| (bound.pid, bound.bytes, bound.stopped)), expected.as_object().map(|item| (item["pid"].as_u64().unwrap(), item["bytes"].as_u64().unwrap(), item["stopped"].as_bool().unwrap())), "{}", row["id"]);
        let stopped = expected.get("stopped").and_then(Value::as_bool) == Some(true);
        assert_eq!(ports.stopped.borrow().len(), usize::from(stopped), "{}", row["id"]);
    }
}

fn sample_of(value: &Value) -> daemons::Sample {
    daemons::Sample { clients: value["clients"].as_u64(), activity: value["activity"].as_object().map(|item| daemons::Activity { sleeping: item["sleeping"].as_bool().unwrap(), cpu_milliseconds: item["cpuMilliseconds"].as_u64().unwrap() }) }
}

#[test]
fn the_daemon_fixture_vectors_agree_with_the_typescript_twin() {
    let fixture = json(include_str!("../🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json"));
    for row in fixture["clients"].as_array().unwrap() { assert_eq!(daemons::clients(row["text"].as_str().unwrap()), row["expect"].as_u64(), "{}", row["id"]); }
    for row in fixture["activity"].as_array().unwrap() {
        let found = daemons::activity(row["text"].as_str().unwrap());
        assert_eq!(found.map(|item| (item.sleeping, item.cpu_milliseconds)), row["expect"].as_object().map(|item| (item["sleeping"].as_bool().unwrap(), item["cpuMilliseconds"].as_u64().unwrap())), "{}", row["id"]);
    }
    for row in fixture["verdicts"].as_array().unwrap() {
        let verdict = daemons::idle_verdict(sample_of(&row["before"]), sample_of(&row["after"])).map_or("idle", daemons::Keep::name);
        assert_eq!(verdict, row["expect"].as_str().unwrap(), "{}", row["id"]);
    }
    for row in fixture["memory"].as_array().unwrap() { assert_eq!(daemons::memory_text(row["bytes"].as_u64().unwrap()), row["expect"].as_str().unwrap()); }
    for row in fixture["retirements"].as_array().unwrap() {
        let rows: Vec<Value> = row["text"].as_str().unwrap().lines().filter_map(|line| daemons::retirement_of(&serde_json::from_str(line).ok()?)).map(|item| item.to_value()).collect();
        assert_eq!(Value::Array(rows), row["expect"], "{}", row["id"]);
    }
    for row in fixture["lines"].as_array().unwrap() {
        let language = if row["language"] == "en" { daemons::Language::En } else { daemons::Language::De };
        let text = if let Some(item) = row.get("daemon") {
            daemons::format_daemon(language, &daemons::Daemon { pid: item["pid"].as_u64().unwrap(), repo: item["repo"].as_str().map(str::to_owned), bytes: item["bytes"].as_u64() })
        } else {
            daemons::format_retirement(language, &daemons::retirement_of(&row["retirement"]).unwrap())
        };
        assert_eq!(text, row["expect"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn the_windows_collector_table_agrees_with_the_typescript_twin() {
    for row in json(include_str!("../🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json"))["windows"].as_array().unwrap() {
        let text = row.get("text").and_then(Value::as_str).map_or_else(|| row["listing"].to_string(), str::to_owned);
        let (found, samples) = daemons::windows_table(&text);
        let daemons_value: Vec<Value> = found.iter().map(|daemon| serde_json::json!({"pid": daemon.pid, "repo": daemon.repo, "bytes": daemon.bytes})).collect();
        let samples_value: serde_json::Map<String, Value> = samples.iter().map(|(pid, sample)| (pid.to_string(), serde_json::json!({"clients": sample.clients, "activity": sample.activity.map(|item| serde_json::json!({"sleeping": item.sleeping, "cpuMilliseconds": item.cpu_milliseconds}))}))).collect();
        assert_eq!(serde_json::json!({"daemons": daemons_value, "samples": samples_value}), row["expect"], "{}", row["id"]);
    }
}

#[test]
fn the_reaping_plans_and_ages_agree_with_the_fixture() {
    let fixture = json(include_str!("../🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json"));
    assert_eq!(daemons::reaping_milliseconds("settleMilliseconds"), fixture["reaping"]["settleMilliseconds"].as_u64().unwrap());
    for row in fixture["ages"].as_array().unwrap() { assert_eq!(daemons::age(row["text"].as_str().unwrap()), row["expect"].as_u64(), "{}", row["id"]); }
    for row in fixture["reaping"]["plans"].as_array().unwrap() {
        let group = &row["group"];
        let list: Vec<(u64, Option<u64>)> = group["daemons"].as_array().unwrap().iter().map(|item| (item["pid"].as_u64().unwrap(), item["ageMs"].as_u64())).collect();
        let plan = daemons::reap_plan(group["runs"].as_bool(), &list, fixture["reaping"]["settleMilliseconds"].as_u64().unwrap());
        let mut shown = serde_json::json!({"repo": group["repo"], "keep": plan.keep, "reap": plan.reap.iter().map(|(pid, why)| serde_json::json!({"pid": pid, "reason": why.name()})).collect::<Vec<_>>()});
        if let Some(defer) = plan.defer { shown["defer"] = defer.name().into(); }
        assert_eq!(shown, row["expect"], "{}", row["id"]);
    }
}

struct ReapMachine { groups: Vec<(&'static str, Vec<(u64, Option<u64>)>, Vec<Option<bool>>)>, reads: RefCell<BTreeMap<String, usize>>, ended: RefCell<Vec<u64>>, slept: RefCell<Vec<u64>>, fail: Vec<u64> }

impl daemons::ReapPorts for ReapMachine {
    fn daemons(&self) -> Result<Vec<daemons::Daemon>, String> {
        let mut found: Vec<daemons::Daemon> = self.groups.iter().flat_map(|group| group.1.iter().map(|(pid, _)| daemons::Daemon { pid: *pid, repo: Some(group.0.to_owned()), bytes: None })).collect();
        found.push(daemons::Daemon { pid: 900, repo: None, bytes: None });
        Ok(found)
    }
    fn runs(&self, repo: &str) -> Option<bool> {
        let mut reads = self.reads.borrow_mut();
        let at = reads.entry(repo.to_owned()).or_insert(0);
        let list = &self.groups.iter().find(|group| group.0 == repo).unwrap().2;
        let value = list[(*at).min(list.len() - 1)];
        *at += 1;
        value
    }
    fn age(&self, pid: u64) -> Option<u64> { self.groups.iter().flat_map(|group| group.1.iter()).find(|row| row.0 == pid).and_then(|row| row.1) }
    fn terminate(&self, pid: u64, _: u64, _: u64) -> bool { self.ended.borrow_mut().push(pid); !self.fail.contains(&pid) }
    fn sleep(&self, milliseconds: u64, _: &dyn Fn() -> bool) { self.slept.borrow_mut().push(milliseconds); }
}

#[test]
fn the_reaping_ends_superseded_and_orphaned_daemons_and_leaves_the_rest() {
    let machine = ReapMachine {
        groups: vec![
            ("/dup", vec![(10, Some(600_000)), (11, Some(300_000)), (12, Some(100_000))], vec![Some(true)]),
            ("/gone", vec![(40, Some(900_000))], vec![Some(false)]),
            ("/slow", vec![(50, Some(900_000)), (51, Some(300_000))], vec![Some(false), Some(true)]),
            ("/young", vec![(20, Some(600_000)), (21, Some(1_000))], vec![Some(true)]),
            ("/blind", vec![(30, Some(600_000)), (31, None)], vec![Some(true)]),
            ("/one", vec![(60, Some(600_000))], vec![Some(true)]),
        ],
        reads: RefCell::new(BTreeMap::new()), ended: RefCell::new(Vec::new()), slept: RefCell::new(Vec::new()), fail: vec![11],
    };
    let pass = daemons::reap(&machine, 30_000, 5_000, 5_000, &|| false);
    assert_eq!(machine.ended.borrow().clone(), vec![10, 11, 40, 50]);
    assert_eq!(pass.reaped.iter().map(|row| (row.1, row.2.name())).collect::<Vec<_>>(), vec![(10, "superseded"), (40, "orphan"), (50, "superseded")]);
    assert_eq!(pass.failed, vec![("/dup".to_owned(), 11)]);
    assert_eq!(pass.deferred, vec![("/blind".to_owned(), daemons::Defer::Unverified), ("/one".to_owned(), daemons::Defer::Single), ("/young".to_owned(), daemons::Defer::Settling)]);
    assert_eq!(machine.slept.borrow().clone(), vec![5_000, 5_000]);
}

struct Machine { daemons: Vec<daemons::Daemon>, samples: RefCell<BTreeMap<u64, usize>>, texts: BTreeMap<u64, (Vec<String>, Vec<String>)>, runs: BTreeMap<String, bool>, stops: BTreeMap<String, bool>, stopped: RefCell<Vec<String>> }

impl daemons::Ports for Machine {
    fn daemons(&self) -> Result<Vec<daemons::Daemon>, String> { Ok(self.daemons.clone()) }
    fn sample(&self, pid: u64, _: &str) -> Result<daemons::Sample, String> {
        let at = { let mut seen = self.samples.borrow_mut(); let at = *seen.get(&pid).unwrap_or(&0); seen.insert(pid, at + 1); at };
        let (sockets, activity) = &self.texts[&pid];
        Ok(daemons::sample_from_texts(Some(&sockets[at.min(sockets.len() - 1)]), Some(&activity[at.min(activity.len() - 1)])))
    }
    fn runs(&self, repo: &str) -> bool { self.runs[repo] }
    fn stop(&self, repo: &str) -> Result<bool, String> { self.stopped.borrow_mut().push(repo.to_owned()); Ok(self.stops[repo]) }
    fn now(&self) -> u64 { 1_700_000_000_000 }
    fn sleep(&self, _: u64, _: &dyn Fn() -> bool) {}
}

#[test]
fn the_scenarios_retire_idle_daemons_and_keep_the_others() {
    for row in json(include_str!("../🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json"))["scenarios"].as_array().unwrap() {
        let list = row["daemons"].as_array().unwrap();
        let machine = Machine {
            daemons: list.iter().map(|item| daemons::Daemon { pid: item["pid"].as_u64().unwrap(), repo: item["repo"].as_str().map(str::to_owned), bytes: item["bytes"].as_u64() }).collect(),
            samples: RefCell::new(BTreeMap::new()),
            texts: list.iter().map(|item| (item["pid"].as_u64().unwrap(), (strings(&item["sockets"]), strings(&item["activity"])))).collect(),
            runs: list.iter().filter_map(|item| Some((item["repo"].as_str()?.to_owned(), item["runs"].as_bool()?))).collect(),
            stops: list.iter().filter_map(|item| Some((item["repo"].as_str()?.to_owned(), item["stop"].as_bool()?))).collect(),
            stopped: RefCell::new(Vec::new()),
        };
        let records = RefCell::new(Vec::new());
        let pass = daemons::retire_idle(row["maximumBytes"].as_u64().unwrap(), row["windowMilliseconds"].as_u64().unwrap(), &machine, &|item| { records.borrow_mut().push(item.clone()); Ok(()) }, &no);
        let retired: Vec<u64> = pass.retired.iter().map(|item| item.pid).collect();
        let kept: BTreeMap<String, String> = pass.kept.iter().map(|(pid, _, why)| (pid.to_string(), why.name().to_owned())).collect();
        assert_eq!(retired, row["expect"]["retired"].as_array().unwrap().iter().map(|pid| pid.as_u64().unwrap()).collect::<Vec<_>>(), "{}", row["id"]);
        assert_eq!(serde_json::to_value(kept).unwrap(), row["expect"]["kept"], "{}", row["id"]);
        let refused = row["id"] == "stop-refused";
        assert_eq!(machine.stopped.borrow().len(), retired.len() + usize::from(refused), "{}", row["id"]);
        for item in records.borrow().iter() { assert_eq!(item.reason, if refused { "stop-refused" } else { "idle-above-bound" }); assert_eq!(item.at_ms, 1_700_000_000_000); }
    }
}

#[test]
fn a_cancelled_pass_stops_nothing_and_records_nothing() {
    let row = json(include_str!("../🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json"));
    let item = &row["scenarios"][0]["daemons"][0];
    let pid = item["pid"].as_u64().unwrap();
    let repo = item["repo"].as_str().unwrap().to_owned();
    let machine = Machine { daemons: vec![daemons::Daemon { pid, repo: Some(repo.clone()), bytes: item["bytes"].as_u64() }], samples: RefCell::new(BTreeMap::new()), texts: BTreeMap::from([(pid, (strings(&item["sockets"]), strings(&item["activity"])))]), runs: BTreeMap::from([(repo.clone(), true)]), stops: BTreeMap::from([(repo, true)]), stopped: RefCell::new(Vec::new()) };
    let records = RefCell::new(0);
    let pass = daemons::retire_idle(268_435_456, 10_000, &machine, &|_| { *records.borrow_mut() += 1; Ok(()) }, &|| true);
    assert_eq!((pass.retired.len(), pass.kept.len(), machine.stopped.borrow().len(), *records.borrow()), (0, 0, 0, 0));
}

#[test]
fn a_retirement_is_recorded_read_back_in_order_and_bounded() {
    let directory = scratch("record");
    assert!(daemons::read_retirements(&directory).is_empty());
    let row = |pid: u64| daemons::Retirement { at_ms: 1000 + pid, repo: "/Users/u/semio".to_owned(), pid, bytes: 2 * 1_073_741_824, bound_bytes: 256 * 1_048_576, idle_ms: 10_000, reason: "idle-above-bound".to_owned() };
    for pid in 2..2 + 205 { daemons::record_retirement(&directory, &row(pid)).unwrap(); }
    let rows = daemons::read_retirements(&directory);
    assert_eq!((rows.len(), rows[0].pid, rows.last().unwrap().pid), (200, 7, 206));
    assert_eq!(rows.last().unwrap(), &row(206));
    assert_eq!(daemons::format_retirement(daemons::Language::En, &row(9)), "helper git fsmonitor retired (repo /Users/u/semio): 2.0 GB above the bound of 256 MB, idle 10 s, reason idle above the memory bound");
    let _ = fs::remove_dir_all(directory);
}

struct Recording { calls: RefCell<Vec<(Vec<String>, Vec<u8>)>>, answers: RefCell<Vec<Outcome>> }

impl Runner for Recording {
    fn run(&self, _: &Path, args: &[&str], options: &Run<'_>, _: &dyn Fn() -> bool) -> Option<Outcome> {
        self.calls.borrow_mut().push((args.iter().map(|arg| (*arg).to_owned()).collect(), options.stdin.map(<[u8]>::to_vec).unwrap_or_default()));
        Some(self.answers.borrow_mut().remove(0))
    }
}

fn answer(code: i32, out: &str) -> Outcome { Outcome { code, out: out.as_bytes().to_vec(), err: String::new() } }

#[test]
fn the_plumbing_speaks_git_through_an_injected_runner() {
    let tree = "a".repeat(40);
    let fake = Recording { calls: RefCell::new(Vec::new()), answers: RefCell::new(vec![answer(0, &format!("{tree}\n")), answer(0, ""), answer(1, ""), answer(0, "x missing\n"), answer(0, ":100644 000000 aaa bbb D\0old\0:000000 100755 000 ccc A\0new dir/f\0")]) };
    let root = Path::new("/nowhere");
    assert_eq!(plumbing::write_tree(&fake, root, &Run::default(), &no), Some(tree.clone()));
    let changes = [plumbing::Change { path: "a".into(), mode: "100644".into(), oid: "b".repeat(40) }, plumbing::Change { path: "gone".into(), mode: "000000".into(), oid: String::new() }];
    assert!(plumbing::update_index(&fake, root, &changes, &Run::default(), &no));
    assert!(!plumbing::read_tree(&fake, root, &tree, &Run::default(), &no));
    assert_eq!(plumbing::missing_objects(&fake, root, &["x".into()], &no), Some(vec!["x".to_owned()]));
    assert_eq!(plumbing::diff_tree(&fake, root, Some(&tree), &tree, &no), Some(vec![plumbing::Change { path: "old".into(), mode: "000000".into(), oid: "000".into() }, plumbing::Change { path: "new dir/f".into(), mode: "100755".into(), oid: "ccc".into() }]));
    let calls = fake.calls.borrow();
    assert_eq!(calls[1].0, ["update-index", "-z", "--replace", "--index-info"]);
    assert_eq!(String::from_utf8(calls[1].1.clone()).unwrap(), format!("0 {}\tgone\0100644 {} \ta\0", "0".repeat(40), "b".repeat(40)).replace(" \ta", "\ta"));
}

#[test]
fn the_fold_fixture_equals_the_python_oracle_and_the_listing() {
    if !has_git() { return; }
    let fixture = json(include_str!("🧫️fixtures/🔣️.json"));
    let oracle = Command::new("python3").args(["-I", &format!("{}/🧪️tests/🐍️.py", env!("CARGO_MANIFEST_DIR").rsplit_once("/📦️packages").unwrap().0)]).output().ok().filter(|done| done.status.success()).map(|done| json(&String::from_utf8_lossy(&done.stdout)));
    for (index, fold) in fixture["folds"].as_array().unwrap().iter().enumerate() {
        let root = repository("fold");
        let blobs: BTreeMap<String, String> = fold["files"].as_array().unwrap().iter().map(|file| (file["name"].as_str().unwrap().to_owned(), cli(&root, &["hash-object", "-w", "--stdin"], file["content"].as_str(), &[]).trim().to_owned())).collect();
        let base_index = root.join(".git").join("base-index");
        for entry in fold["base"].as_array().unwrap() { cli(&root, &["update-index", "--add", "--cacheinfo", &format!("{},{},{}", entry["mode"].as_str().unwrap(), blobs[entry["file"].as_str().unwrap()], entry["path"].as_str().unwrap())], None, &[("GIT_INDEX_FILE", base_index.to_str().unwrap())]); }
        let base_tree = cli(&root, &["write-tree"], None, &[("GIT_INDEX_FILE", base_index.to_str().unwrap())]).trim().to_owned();
        let registers: Vec<(String, plumbing::Register)> = fold["registers"].as_array().unwrap().iter().map(|register| {
            let operation = if register.get("remove").is_some() { plumbing::Operation::Delete } else { plumbing::Operation::Link(format!("{} {}", register["mode"].as_str().unwrap(), blobs[register["file"].as_str().unwrap()])) };
            (format!("{INDEX_PREFIX}{}", register["path"].as_str().unwrap()), plumbing::Register { hlc: register["hlc"].as_str().unwrap().to_owned(), operation })
        }).collect();
        let base = plumbing::Register { hlc: fold["baseHlc"].as_str().unwrap().to_owned(), operation: plumbing::Operation::Link(format!("tree {base_tree}")) };
        let tree = plumbing::fold_registers(&Process, &root, &base, &registers, plumbing::Observer::Write, &no).expect("fold tree");
        if let Some(oracle) = &oracle { assert_eq!(tree, oracle["trees"][index].as_str().unwrap(), "{}", fold["name"]); }
        let listed: Vec<String> = plumbing::diff_tree(&Process, &root, None, &tree, &no).unwrap().iter().map(|change| format!("{} {} {}", change.mode, change.oid, change.path)).collect();
        let wanted: Vec<String> = fold["expect"].as_array().unwrap().iter().map(|entry| format!("{} {} {}", entry["mode"].as_str().unwrap(), blobs[entry["file"].as_str().unwrap()], entry["path"].as_str().unwrap())).collect();
        assert_eq!(listed, wanted, "{}", fold["name"]);
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn diff_tree_update_index_read_tree_and_cat_file_agree_with_git_ls_tree() {
    if !has_git() { return; }
    let root = repository("plumbing");
    let one = cli(&root, &["hash-object", "-w", "--stdin"], Some("one\n"), &[]).trim().to_owned();
    let two = cli(&root, &["hash-object", "-w", "--stdin"], Some("two\n"), &[]).trim().to_owned();
    let change = |path: &str, mode: &str, oid: &str| plumbing::Change { path: path.into(), mode: mode.into(), oid: oid.into() };
    assert!(plumbing::update_index(&Process, &root, &[change("d/x", "100644", &one), change("y y", "100755", &two)], &Run::default(), &no));
    let first = plumbing::write_tree(&Process, &root, &Run::default(), &no).unwrap();
    assert_eq!(first, cli(&root, &["write-tree"], None, &[]).trim());
    assert!(plumbing::update_index(&Process, &root, &[change("d/x", "000000", ""), change("d", "100644", &two)], &Run::default(), &no));
    let second = plumbing::write_tree(&Process, &root, &Run::default(), &no).unwrap();
    let mut names: Vec<String> = plumbing::diff_tree(&Process, &root, Some(&first), &second, &no).unwrap().iter().map(|item| format!("{} {}", item.mode, item.path)).collect();
    names.sort();
    assert_eq!(names, ["000000 d/x", "100644 d"]);
    let listed: Vec<String> = cli(&root, &["ls-tree", "-r", "-z", &second], None, &[]).split('\0').filter(|line| !line.is_empty()).map(|line| { let (head, path) = line.split_once('\t').unwrap(); format!("{} {path}", head.split(' ').next().unwrap()) }).collect();
    assert_eq!(listed, ["100644 d", "100755 y y"]);
    assert_eq!(plumbing::diff_tree(&Process, &root, None, &second, &no).unwrap().iter().map(|item| item.path.clone()).collect::<Vec<_>>(), ["d", "y y"]);
    assert!(plumbing::read_tree(&Process, &root, &first, &Run::default(), &no));
    assert_eq!(plumbing::write_tree(&Process, &root, &Run::default(), &no), Some(first));
    assert_eq!(plumbing::empty_tree(&Process, &root, &no), cli(&root, &["hash-object", "-t", "tree", "--stdin"], Some(""), &[]).trim());
    assert_eq!(plumbing::missing_objects(&Process, &root, &[one, "2".repeat(40)], &no), Some(vec!["2".repeat(40)]));
    assert!(plumbing::update_index(&Process, &root, &[change("gone", "000000", "")], &Run::default(), &no));
    let observed = plumbing::observe_tree(&Process, &root, &Run::default(), &no);
    assert_eq!(observed, plumbing::write_tree(&Process, &root, &Run::default(), &no));
    assert_eq!(plumbing::observe_tree(&Process, &scratch("observe-empty"), &Run::default(), &no), None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn dead_temporary_files_are_swept_after_an_hour_of_silence_and_live_or_foreign_files_stay() {
    let root = scratch("sweep");
    let directory = root.join(".git").join("objects").join("pack");
    fs::create_dir_all(&directory).unwrap();
    for name in ["tmp_pack_7JgB2y", ".tmp-123-pack-abc.pack", "pack-1.pack", "pack-1.idx", "tmp_idx_Zz"] { fs::write(directory.join(name), vec![0u8; 1000]).unwrap(); }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0;
    assert_eq!(sweep::sweep_git_garbage(&root, None, Some(now + 1_800_000.0)), (0, 0));
    assert_eq!(sweep::sweep_git_garbage(&root, None, Some(now + 7_200_000.0)), (3, 3000));
    let mut left: Vec<String> = fs::read_dir(&directory).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, ["pack-1.idx", "pack-1.pack"]);
    assert_eq!(sweep::sweep_git_garbage(&root.join("missing"), None, None), (0, 0));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_multi_pack_index_that_names_a_retired_pack_is_swept_and_git_still_reads_its_objects() {
    if !has_git() { return; }
    let fixture = json(include_str!("🧫️fixtures/📚️multi-pack-index.json"));
    let root = scratch("midx");
    let directory = root.join(".git").join("objects").join("pack");
    cli(&root, &["init", "-q"], None, &[]);
    let objects: Vec<String> = fixture["blobs"].as_array().unwrap().iter().map(|blob| cli(&root, &["hash-object", "-w", "--stdin"], blob.as_str(), &[]).trim().to_owned()).collect();
    let stems: Vec<String> = fixture["packs"].as_array().unwrap().iter().map(|indices| format!("pack-{}", cli(&root, &["pack-objects", directory.join("pack").to_str().unwrap()], Some(&(indices.as_array().unwrap().iter().map(|index| objects[index.as_u64().unwrap() as usize].clone()).collect::<Vec<_>>().join("\n") + "\n")), &[]).trim())).collect();
    cli(&root, &["multi-pack-index", "write", &format!("--preferred-pack={}.pack", stems[0])], None, &[]);
    cli(&root, &["multi-pack-index", "verify"], None, &[]);
    let index = directory.join("multi-pack-index");
    let bytes = fs::metadata(&index).unwrap().len();
    assert_eq!(sweep::sweep_git_garbage(&root, None, None), (0, 0));
    for extension in ["pack", "idx"] { fs::remove_file(directory.join(format!("{}.{extension}", stems[0]))).unwrap(); }
    for oid in &objects { let _ = fs::remove_file(root.join(".git").join("objects").join(&oid[..2]).join(&oid[2..])); }
    assert_eq!(sweep::sweep_git_garbage(&root, None, None), (fixture["removedFiles"].as_u64().unwrap(), bytes));
    assert!(!index.exists());
    assert_eq!(cli(&root, &["cat-file", "-t", &objects[0]], None, &[]).trim(), "blob");
    let _ = fs::remove_dir_all(root);
}

fn commit(root: &Path, file: &str, text: &str, message: &str, date: &str) -> String {
    fs::write(root.join(file), text).unwrap();
    cli(root, &["add", "-A"], None, &[]);
    cli(root, &["commit", "-q", "-m", message], None, &[("GIT_AUTHOR_DATE", date), ("GIT_COMMITTER_DATE", date)]);
    cli(root, &["rev-parse", "HEAD"], None, &[]).trim().to_owned()
}

#[test]
fn concurrent_commits_are_linearised_on_top_of_the_incoming_one() {
    if !has_git() { return; }
    let root = repository("linearize");
    let base = commit(&root, "base.txt", "base\n", "base", "1700000000 +0000");
    let incoming = commit(&root, "theirs.txt", "theirs\n", "theirs", "1700000100 +0000");
    cli(&root, &["reset", "-q", "--hard", &base], None, &[]);
    let local = commit(&root, "mine.txt", "mine\n", "mine", "1700000200 +0000");
    let fast = linearize::linearize_ref(&Process, &root, "refs/heads/main", &base, &incoming, &no);
    assert_eq!(fast, linearize::RefLinear::Linear);
    let ahead = linearize::linearize_ref(&Process, &root, "refs/heads/main", &local, &base, &no);
    assert_eq!(ahead, linearize::RefLinear::Ahead);
    let result = linearize::linearize_ref(&Process, &root, "refs/heads/main", &local, &incoming, &no);
    let linearize::RefLinear::Rewritten { result: tip, winner, loser, conflicts } = result else { panic!("expected a rewrite, got {result:?}") };
    assert_eq!((winner, loser, conflicts), (incoming.clone(), local, Vec::new()));
    assert_eq!(cli(&root, &["rev-parse", "refs/heads/main"], None, &[]).trim(), tip);
    assert_eq!(cli(&root, &["rev-parse", &format!("{tip}^")], None, &[]).trim(), incoming);
    assert_eq!(cli(&root, &["log", "-1", "--format=%an %s %ad", "--date=raw", &tip], None, &[]).trim(), "t mine 1700000200 +0000");
    let files = cli(&root, &["ls-tree", "-r", "--name-only", &tip], None, &[]);
    assert_eq!(files.lines().collect::<Vec<_>>(), ["base.txt", "mine.txt", "theirs.txt"]);
    assert_eq!(linearize::linearize_ref(&Process, &root, "refs/heads/main", &"1".repeat(40), &incoming, &no), linearize::RefLinear::Retry { waited_ms: 0 });
    let _ = fs::remove_dir_all(root);
}

fn lose_tree(root: &Path, revision: &str) {
    let id = cli(root, &["rev-parse", revision], None, &[]).trim().to_owned();
    fs::remove_file(root.join(".git").join("objects").join(&id[..2]).join(&id[2..])).unwrap();
}

#[test]
fn the_committed_paths_fixture_agrees_with_git_and_the_typescript_twin() {
    if !has_git() { return; }
    let fixture = json(include_str!("🧫️fixtures/📚️committed-paths.json"));
    for case in fixture["cases"].as_array().unwrap() {
        let root = repository("committed-paths");
        let mut commits = Vec::new();
        for files in fixture["commits"].as_array().unwrap() {
            for (path, text) in files.as_object().unwrap() {
                fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
                fs::write(root.join(path), text.as_str().unwrap()).unwrap();
            }
            cli(&root, &["add", "-A"], None, &[]);
            cli(&root, &["commit", "-q", "-m", "step"], None, &[]);
            commits.push(cli(&root, &["rev-parse", "HEAD"], None, &[]).trim().to_owned());
        }
        let oracle = cli(&root, &["-c", "core.quotepath=false", "log", "--format=", "--name-only", "--no-renames", "HEAD"], None, &[]);
        if let Some(lost) = case["lost"].as_object() { lose_tree(&root, &format!("{}:{}", commits[lost["commit"].as_u64().unwrap() as usize], lost["directory"].as_str().unwrap())); }
        let answer = committed::committed_paths(&Process, &root, &["HEAD".to_owned()], &strings(&case["ask"]), std::time::Duration::from_secs(30), &no);
        match case["touched"].as_str() {
            Some(_) => assert_eq!(answer, Err(committed::Committed::Error), "{}", case["name"]),
            None => {
                let expected: std::collections::HashSet<String> = strings(&case["touched"]).into_iter().collect();
                assert_eq!(answer, Ok(committed::Touched { paths: expected.clone(), complete: case["complete"].as_bool().unwrap() }), "{}", case["name"]);
                if case["complete"] == true { assert_eq!(strings(&case["ask"]).into_iter().filter(|path| oracle.lines().any(|line| line == path)).collect::<std::collections::HashSet<_>>(), expected, "git itself: {}", case["name"]); }
            }
        }
        fs::remove_dir_all(&root).unwrap();
    }
}

#[test]
fn committed_paths_asks_more_paths_than_one_command_line_holds() {
    if !has_git() { return; }
    let root = repository("committed-batches");
    let asked: Vec<String> = (0..400).map(|index| format!("deep/{}/{index}.txt", "segment-".repeat(16))).collect();
    fs::create_dir_all(root.join(&asked[0]).parent().unwrap()).unwrap();
    for index in [0, 399] { fs::write(root.join(&asked[index]), "x\n").unwrap(); }
    cli(&root, &["add", "-A"], None, &[]);
    cli(&root, &["commit", "-q", "-m", "one"], None, &[]);
    let answer = committed::committed_paths(&Process, &root, &["HEAD".to_owned()], &asked, std::time::Duration::from_secs(30), &no);
    assert_eq!(answer, Ok(committed::Touched { paths: [asked[0].clone(), asked[399].clone()].into_iter().collect(), complete: true }));
    fs::remove_dir_all(&root).unwrap();
}
