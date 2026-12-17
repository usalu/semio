use crate::child::{budget_ms, js_number, End, Job, Program, Spawner};
use crate::oracle::{self, Facts, Host};
use crate::{compile, mode, runtime_graph, test_gate, Text};
use semio_framework_repo_command_context::Context;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const VECTORS: &str = include_str!("../🧫️fixtures/🛠️gates/🔣️.json");
const OWNED_ROUTES: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧱️owned-script-routes/🔣️.json");

fn vectors() -> Value { serde_json::from_str(VECTORS).unwrap() }

fn text_map(value: &Value) -> BTreeMap<String, String> { value.as_object().unwrap().iter().map(|(key, item)| (key.clone(), item.as_str().unwrap().to_owned())).collect() }

fn lookup(map: &BTreeMap<String, String>) -> impl Fn(&str) -> Option<String> + '_ { move |name| map.get(name).cloned() }

fn checkout() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(9).unwrap().to_path_buf() }

fn scratch(label: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let directory = std::env::temp_dir().join(format!("semio-gates-{label}-{}-{nonce:x}", std::process::id()));
    std::fs::create_dir_all(directory.join(".cache/b/o/m")).unwrap();
    directory
}

struct Fake { jobs: RefCell<Vec<Job>>, ends: RefCell<Vec<End>>, effect: Box<dyn Fn(&Job)> }

impl Fake {
    fn new(ends: Vec<End>) -> Self { Self { jobs: RefCell::new(Vec::new()), ends: RefCell::new(ends), effect: Box::new(|_| {}) } }
    fn with(mut self, effect: impl Fn(&Job) + 'static) -> Self { self.effect = Box::new(effect); self }
}

impl Spawner for Fake {
    fn run(&self, job: &Job, _: &dyn Fn() -> bool) -> Result<End, Text> {
        (self.effect)(job);
        self.jobs.borrow_mut().push(job.clone());
        let mut ends = self.ends.borrow_mut();
        Ok(if ends.len() > 1 { ends.remove(0) } else { ends[0] })
    }
}

struct Machine { cores: u64, megabytes: Option<u64> }

impl Host for Machine {
    fn cores(&self) -> u64 { self.cores }
    fn memory_megabytes(&self) -> Option<u64> { self.megabytes }
}

fn variable<'a>(job: &'a Job, name: &str) -> Option<&'a str> { job.environment.iter().find(|(key, _)| key == name).and_then(|(_, value)| value.as_deref()) }

fn lines(buffer: Vec<u8>) -> String { String::from_utf8(buffer).unwrap() }

#[test]
fn the_compiler_environment_matches_the_typescript_owner() {
    for row in vectors()["mode"].as_array().unwrap() {
        let environment = text_map(&row["environment"]);
        let result = mode::compiler_environment(&environment, row["selected"].as_str());
        match (row.get("ok"), row.get("error")) {
            (Some(ok), None) => assert_eq!(result.unwrap(), text_map(ok), "{row}"),
            (None, Some(error)) => assert_eq!(result.unwrap_err().en, error.as_str().unwrap(), "{row}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn the_build_budget_matches_the_typescript_owner() {
    for row in vectors()["budget"].as_array().unwrap() {
        let environment = text_map(&row["environment"]);
        let result = budget_ms("SEMIO_BUILD_BUDGET_MS", &lookup(&environment));
        match (row.get("ok"), row.get("error")) {
            (Some(ok), None) => assert_eq!(result.unwrap(), ok.as_u64().unwrap(), "{row}"),
            (None, Some(error)) => assert_eq!(result.unwrap_err().en, error.as_str().unwrap().lines().next().unwrap(), "{row}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn javascript_number_reading_covers_the_forms_a_budget_may_take() {
    for (text, expected) in [("", Some(0.0)), ("  12 ", Some(12.0)), ("0x1F", Some(31.0)), ("1e3", Some(1000.0)), (".5", Some(0.5)), ("5.", Some(5.0)), ("-0", Some(0.0)), ("-0x10", None), ("1e", None), ("e5", None), ("1_0", None), ("+-5", None), ("abc", None), ("0x", None)] {
        assert_eq!(js_number(text), expected, "{text:?}");
    }
    assert_eq!(js_number("Infinity"), Some(f64::INFINITY));
    assert_eq!(js_number("-Infinity"), Some(f64::NEG_INFINITY));
}

#[test]
fn the_vitest_policy_and_command_line_match_the_typescript_owner() {
    let root = Path::new("/work/checkout");
    let slug = oracle::coverage_slug("/work/checkout");
    assert_eq!(slug, "_work_checkout");
    let restore = |value: &Value| value.to_string().replace("{root}", "/work/checkout").replace("{slug}", &slug);
    for row in vectors()["vitest"].as_array().unwrap() {
        let environment = text_map(&row["environment"]);
        let policy = oracle::policy(root, &lookup(&environment), row["workers"].as_u64().unwrap());
        match (row.get("ok"), row.get("error")) {
            (Some(ok), None) => {
                let policy = policy.unwrap();
                let expected: Value = serde_json::from_str(&restore(&ok["policy"])).unwrap();
                assert_eq!(serde_json::from_str::<Value>(&policy.json().compact()).unwrap(), expected, "{row}");
                let compact = policy.json().compact();
                let positions: Vec<usize> = ["version", "cwd", "toolPath", "runtime", "coverageRuntime", "cacheRoot", "coverageDirectory", "budgetMs", "maxWorkers"].iter().map(|key| compact.find(&format!("\"{key}\":")).unwrap()).collect();
                assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "key order of {compact}");
                let config = row["config"].as_str().unwrap();
                let expected_arguments: Value = serde_json::from_str(&restore(&ok["arguments"])).unwrap();
                assert_eq!(json!(oracle::arguments(&policy, Path::new(config), false)), expected_arguments, "{row}");
            }
            (None, Some(error)) => { policy.unwrap_err(); assert_eq!(error.as_str().unwrap(), "Invalid Vitest owner policy"); }
            _ => unreachable!(),
        }
    }
}

#[test]
fn the_coverage_arguments_follow_the_policy() {
    let policy = oracle::policy(Path::new("/work/checkout"), &|_| None, 2).unwrap();
    let words = oracle::arguments(&policy, Path::new("c.ts"), true);
    assert_eq!(words[words.len() - 4..], ["--coverage.enabled", "--coverage.provider=v8", "--coverage.reporter=lcovonly", &format!("--coverage.reportsDirectory={}", policy.coverage_directory)]);
}

#[test]
fn the_worker_plan_matches_the_typescript_owner() {
    for row in vectors()["workers"].as_array().unwrap() {
        let fact = &row["fact"];
        let facts = Facts { cores: fact["cores"].as_u64().unwrap(), host_cores: fact["hostCores"].as_u64().unwrap(), memory_megabytes: fact["memoryMegabytes"].as_u64().unwrap() };
        let result = oracle::plan_workers(&facts, row["override"].as_str());
        match (row.get("ok"), row.get("error")) {
            (Some(ok), None) => {
                let plan = result.unwrap();
                assert_eq!((plan.workers, plan.wanted, plan.bound, plan.worker_megabytes, plan.declared_megabytes), (ok["workers"].as_u64().unwrap(), ok["wanted"].as_u64().unwrap(), ok["bound"].as_str().unwrap(), ok["workerMegabytes"].as_u64().unwrap(), ok["declaredMegabytes"].as_u64().unwrap()), "{row}");
            }
            (None, Some(error)) => assert_eq!(result.unwrap_err().en, error.as_str().unwrap(), "{row}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn the_host_share_halves_the_memory_and_keeps_every_core() {
    let facts = oracle::host_facts(&Machine { cores: 6, megabytes: Some(16_000) });
    assert_eq!(facts, Facts { cores: 6, host_cores: 6, memory_megabytes: 8000 });
    assert!(oracle::host_facts(&Machine { cores: 2, megabytes: None }).memory_megabytes > 1_000_000_000);
    let parallel = |value: Option<&str>| oracle::build_parallel(&|name| (name == "SEMIO_BUILD_PARALLEL").then(|| value.map(str::to_owned)).flatten(), &Machine { cores: 6, megabytes: None });
    assert_eq!((parallel(None), parallel(Some("3")), parallel(Some(" 12px")), parallel(Some("0")), parallel(Some("-4")), parallel(Some("x"))), (6, 3, 12, 6, 6, 6));
}

fn context<'a>(root: &'a Path, language: &'a str, cancelled: &'a dyn Fn() -> bool) -> Context<'a> { Context { root, language, cancelled } }

#[test]
fn compile_runs_the_cargo_gate_and_publishes_the_report() {
    let root = scratch("compile");
    let observed = std::rc::Rc::new(RefCell::new(None::<PathBuf>));
    let seen = observed.clone();
    let fake = Fake::new(vec![End::Exited(0)]).with(move |job| {
        let path = PathBuf::from(variable(job, "SEMIO_SCHEMA_MODULE_COMPILE_OUT").unwrap());
        std::fs::write(&path, "{\"modules\": 2,\n \"draft07Failures\": [\n ]}\n").unwrap();
        *seen.borrow_mut() = Some(path);
    });
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let never = || false;
    let code = compile::run(&context(&root, "en", &never), &["--out".to_owned(), "mine.json".to_owned()], &fake, &|_| None, &mut out, &mut err);
    assert_eq!(code, 0, "{}", lines(err.clone()));
    let jobs = fake.jobs.borrow();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].program, Program::Repo);
    let manifest = root.join("🧰️framework/🔨️modules/🧬️schema/📦️packages/🦀️rust/Cargo.toml").display().to_string();
    assert_eq!(jobs[0].arguments, ["cargo", "--store=shared", "--configuration=prototype", "--", "test", "--locked", "--manifest-path", manifest.as_str(), "-p", "semio-framework-schema", "--test", "schema-module-compile"]);
    assert_eq!(variable(&jobs[0], "SEMIO_BUILD_MODE"), Some("prototype"));
    assert_eq!((jobs[0].budget_ms, jobs[0].directory.as_path()), (0, root.as_path()));
    let report = root.join(".cache/b/o/m/reports/mine.json");
    assert_eq!(std::fs::read_to_string(&report).unwrap(), "{\n  \"modules\": 2,\n  \"draft07Failures\": []\n}\n");
    assert_eq!(lines(out), format!("[schema compile] native module report: {}\n", report.display()));
    assert!(!observed.borrow().as_ref().unwrap().exists());
    assert_eq!(std::fs::read_dir(root.join(".cache/b/o/m/tmp")).unwrap().count(), 0);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn compile_selects_the_release_mode_budget_and_default_report_name() {
    let root = scratch("compile-release");
    let fake = Fake::new(vec![End::Exited(0)]).with(|job| std::fs::write(variable(job, "SEMIO_SCHEMA_MODULE_COMPILE_OUT").unwrap(), "{}").unwrap());
    let environment: BTreeMap<String, String> = [("SEMIO_BUILD_MODE", "release"), ("SEMIO_BUILD_BUDGET_MS", "1500")].into_iter().map(|(key, value)| (key.to_owned(), value.to_owned())).collect();
    let never = || false;
    let code = compile::run(&context(&root, "de", &never), &[], &fake, &lookup(&environment), &mut Vec::new(), &mut Vec::new());
    assert_eq!(code, 0);
    let jobs = fake.jobs.borrow();
    assert!(jobs[0].arguments.contains(&"--configuration=release".to_owned()));
    assert_eq!((variable(&jobs[0], "SEMIO_BUILD_MODE"), jobs[0].budget_ms, variable(&jobs[0], "SEMIO_LANGUAGE")), (Some("release"), 1500, Some("de")));
    assert!(root.join(".cache/b/o/m/reports/schema-module-compile.json").is_file());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn compile_refuses_before_it_starts_anything() {
    let root = scratch("compile-refuse");
    let never = || false;
    let attempts: [(&[&str], &[(&str, &str)]); 5] = [(&["--out"], &[]), (&["--out", ""], &[]), (&["--out", "../x.json"], &[]), (&[], &[("SEMIO_BUILD_MODE", "fast")]), (&[], &[("SEMIO_BUILD_BUDGET_MS", "soon")])];
    for (args, environment) in attempts {
        let fake = Fake::new(vec![End::Exited(0)]);
        let args: Vec<String> = args.iter().map(|word| (*word).to_owned()).collect();
        let environment: BTreeMap<String, String> = environment.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())).collect();
        let mut err = Vec::new();
        assert_eq!(compile::run(&context(&root, "en", &never), &args, &fake, &lookup(&environment), &mut Vec::new(), &mut err), 1, "{args:?}");
        assert!(fake.jobs.borrow().is_empty() && lines(err).starts_with("[schema compile] "), "{args:?}");
    }
    let bare = std::env::temp_dir().join(format!("semio-gates-bare-{}", std::process::id()));
    std::fs::create_dir_all(&bare).unwrap();
    let fake = Fake::new(vec![End::Exited(0)]);
    let mut err = Vec::new();
    assert_eq!(compile::run(&context(&bare, "de", &never), &[], &fake, &|_| None, &mut Vec::new(), &mut err), 1);
    assert!(fake.jobs.borrow().is_empty() && lines(err).contains("nicht eingerichtet"));
    std::fs::remove_dir_all(bare).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn compile_cancellation_skips_cargo_or_preserves_the_prior_report() {
    let root = scratch("compile-late-cancel");
    let store = root.join(".cache/b/o/m");
    std::fs::create_dir_all(store.join("reports")).unwrap();
    let prior = store.join("reports/schema-module-compile.json");
    std::fs::write(&prior, "prior").unwrap();
    let unused = Fake::new(vec![]);
    let status = compile::run(&context(&root, "en", &|| true), &[], &unused, &|_| None, &mut Vec::new(), &mut Vec::new());
    assert_eq!(status, 130);
    assert!(unused.jobs.borrow().is_empty() && !store.join("tmp").exists());
    let cancelled = std::rc::Rc::new(std::cell::Cell::new(false));
    let after_child = cancelled.clone();
    let gate = Fake::new(vec![End::Exited(0)]).with(move |job| {
        std::fs::write(variable(job, "SEMIO_SCHEMA_MODULE_COMPILE_OUT").unwrap(), "{}").unwrap();
        after_child.set(true);
    });
    let status = compile::run(&context(&root, "en", &|| cancelled.get()), &[], &gate, &|_| None, &mut Vec::new(), &mut Vec::new());
    assert_eq!(status, 130);
    assert_eq!(std::fs::read_to_string(prior).unwrap(), "prior");
    assert_eq!(std::fs::read_dir(store.join("tmp")).unwrap().count(), 0);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn compile_reports_how_the_gate_ended_and_publishes_nothing_on_failure() {
    let root = scratch("compile-ends");
    let never = || false;
    for (end, code, wanted) in [(End::Exited(101), 1, "repo cargo exited with status 101"), (End::Signalled(9), 1, "killed by signal 9"), (End::Expired, 1, "exceeded its 0ms budget"), (End::Cancelled, 130, "Cancelled.")] {
        let fake = Fake::new(vec![end]);
        let mut err = Vec::new();
        assert_eq!(compile::run(&context(&root, "en", &never), &[], &fake, &|_| None, &mut Vec::new(), &mut err), code, "{end:?}");
        assert!(lines(err).contains(wanted), "{end:?}");
        assert!(!root.join(".cache/b/o/m/reports/schema-module-compile.json").exists());
        assert_eq!(std::fs::read_dir(root.join(".cache/b/o/m/tmp")).unwrap().count(), 0);
    }
    let fake = Fake::new(vec![End::Exited(0)]);
    let mut err = Vec::new();
    assert_eq!(compile::run(&context(&root, "en", &never), &[], &fake, &|_| None, &mut Vec::new(), &mut err), 1);
    assert!(lines(err).contains("left no report"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_oracle_runs_vitest_under_the_policy_with_the_planned_workers() {
    let root = scratch("oracle");
    let fake = Fake::new(vec![End::Exited(0)]);
    let never = || false;
    let mut err = Vec::new();
    let code = oracle::run(&context(&root, "en", &never), &fake, &Machine { cores: 8, megabytes: Some(16_000) }, &|_| None, &mut err);
    assert_eq!(code, 0, "{}", lines(err.clone()));
    let jobs = fake.jobs.borrow();
    let policy = oracle::policy(&root, &|_| None, 4).unwrap();
    assert_eq!(jobs[0].program, Program::Tool("node".to_owned()));
    assert_eq!(jobs[0].arguments, oracle::arguments(&policy, Path::new(oracle::CONFIG), false));
    assert_eq!(variable(&jobs[0], "SEMIO_VITEST_POLICY"), Some(policy.json().compact().as_str()));
    assert_eq!((variable(&jobs[0], "NODE_OPTIONS"), variable(&jobs[0], "SEMIO_BUILD_TERMINAL"), variable(&jobs[0], "SEMIO_BUILD_PARALLEL")), (None, Some("false"), Some("8")));
    assert!(jobs[0].environment.iter().any(|(key, value)| key == "NODE_OPTIONS" && value.is_none()));
    assert_eq!((jobs[0].budget_ms, jobs[0].directory.as_path()), (15_000, root.as_path()));
    assert!(root.join(".🧬semio/🦑️repo/📊️metrics/coverage/js").is_dir());
    assert!(lines(err).contains("running the draft-07 oracle with 4 workers"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_oracle_reduces_workers_on_a_small_host_and_honours_the_overrides() {
    let root = scratch("oracle-small");
    let never = || false;
    let fake = Fake::new(vec![End::Exited(0)]);
    let mut err = Vec::new();
    assert_eq!(oracle::run(&context(&root, "de", &never), &fake, &Machine { cores: 8, megabytes: Some(2000) }, &|_| None, &mut err), 0);
    assert!(lines(err).contains("Vitest bekommt 1 von 4 Workern"));
    let environment: BTreeMap<String, String> = [("SEMIO_VITEST_WORKERS", "2"), ("SEMIO_COVERAGE", "1"), ("SEMIO_TEST_LEVEL", "quick")].into_iter().map(|(key, value)| (key.to_owned(), value.to_owned())).collect();
    let fake = Fake::new(vec![End::Exited(0)]);
    assert_eq!(oracle::run(&context(&root, "en", &never), &fake, &Machine { cores: 8, megabytes: Some(16_000) }, &lookup(&environment), &mut Vec::new()), 0);
    let jobs = fake.jobs.borrow();
    assert!(jobs[0].arguments.contains(&"--maxWorkers=2".to_owned()) && jobs[0].arguments.contains(&"--coverage.enabled".to_owned()) && jobs[0].budget_ms == 300_000);
    let broken: BTreeMap<String, String> = [("SEMIO_VITEST_WORKERS", "99")].into_iter().map(|(key, value)| (key.to_owned(), value.to_owned())).collect();
    let fake = Fake::new(vec![End::Exited(0)]);
    let mut err = Vec::new();
    assert_eq!(oracle::run(&context(&root, "en", &never), &fake, &Machine { cores: 8, megabytes: Some(16_000) }, &lookup(&broken), &mut err), 1);
    assert!(fake.jobs.borrow().is_empty() && lines(err).contains("SEMIO_VITEST_WORKERS must be an integer from 1 to 8"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_oracle_maps_every_ending_to_an_exit_code() {
    let root = scratch("oracle-ends");
    let never = || false;
    for (end, code, wanted) in [(End::Exited(1), 1, "node exited with status 1"), (End::Signalled(15), 1, "killed by signal 15"), (End::Expired, 1, "exceeded 15000ms"), (End::Cancelled, 130, "Cancelled.")] {
        let fake = Fake::new(vec![end]);
        let mut err = Vec::new();
        assert_eq!(oracle::run(&context(&root, "en", &never), &fake, &Machine { cores: 8, megabytes: Some(16_000) }, &|_| None, &mut err), code, "{end:?}");
        assert!(lines(err).contains(wanted), "{end:?}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_gate_runs_the_oracle_even_when_the_harness_fails() {
    let root = checkout();
    let never = || false;
    for (harness, oracle_exit, expected) in [(0, 0, 0), (3, 0, 1), (0, 1, 1), (3, 1, 1)] {
        let fake = Fake::new(vec![End::Exited(harness), End::Exited(oracle_exit)]);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let rest = ["test".to_owned(), "--extra".to_owned()];
        let code = test_gate::run(&context(&root, "en", &never), &rest, &fake, &Machine { cores: 8, megabytes: Some(16_000) }, &|_| None, std::time::Duration::ZERO, &mut out, &mut err);
        assert_eq!(code, expected, "{}", lines(err));
        assert_eq!(lines(out), format!("[schema test] harness exit={harness}, draft-07 oracle exit={}\n", i32::from(oracle_exit != 0)));
        let jobs = fake.jobs.borrow();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].program, Program::Tool("bun".to_owned()));
        assert_eq!(jobs[0].arguments, ["🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📜️script.ts", "test", "schema", "--extra"]);
        assert_eq!(jobs[1].program, Program::Tool("node".to_owned()));
    }
}

#[test]
fn the_gate_stops_when_cancelled_and_refuses_a_torn_catalog() {
    let root = checkout();
    let fake = Fake::new(vec![End::Cancelled]);
    let never = || false;
    let mut err = Vec::new();
    let code = test_gate::run(&context(&root, "en", &never), &["test".to_owned()], &fake, &Machine { cores: 1, megabytes: None }, &|_| None, std::time::Duration::ZERO, &mut Vec::new(), &mut err);
    assert_eq!((code, fake.jobs.borrow().len()), (130, 1));
    let directory = scratch("torn");
    let catalog = directory.join("catalog.json");
    let stopped = Cell::new(false);
    let halt = || stopped.get();
    assert!(!test_gate::catalog_is_readable(&catalog, std::time::Duration::ZERO, &halt));
    for text in ["[]", "null", "{\"a\":", ""] {
        std::fs::write(&catalog, text).unwrap();
        assert!(!test_gate::catalog_is_readable(&catalog, std::time::Duration::ZERO, &halt), "{text:?}");
    }
    std::fs::write(&catalog, "{\"scopes\":{}}").unwrap();
    assert!(test_gate::catalog_is_readable(&catalog, std::time::Duration::ZERO, &halt));
    std::fs::write(&catalog, "{\"scopes\":").unwrap();
    let writer = catalog.clone();
    let healer = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(150)); std::fs::write(writer, "{\"scopes\":{}}").unwrap(); });
    assert!(test_gate::catalog_is_readable(&catalog, std::time::Duration::from_secs(5), &halt));
    healer.join().unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn the_harness_command_line_names_the_test_domain_script() {
    assert_eq!(test_gate::harness_arguments("domain", &["--level".to_owned(), "quick".to_owned()]), ["domain/📜️script.ts", "test", "schema", "--level", "quick"]);
}

#[test]
fn owned_route_selection_matches_the_typescript_ownership_matrix() {
    let fixture: Value = serde_json::from_str(OWNED_ROUTES).unwrap();
    let all: Vec<(runtime_graph::Route, String)> = fixture["routes"].as_array().unwrap().iter().map(|row| (runtime_graph::Route { command: row["command"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect(), project: row["project"].as_str().unwrap().to_owned(), target: row["target"].as_str().unwrap().to_owned() }, row["project"].as_str().unwrap().to_owned())).collect();
    for row in fixture["cases"].as_array().unwrap() {
        let absent: Vec<&str> = row["absent"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        let routes: Vec<runtime_graph::Route> = all.iter().filter(|(_, project)| !absent.contains(&project.as_str())).map(|(route, _)| route.clone()).collect();
        let segments: Vec<String> = row["segments"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let selected = runtime_graph::resolve(&routes, &segments).unwrap();
        match &row["expected"] {
            Value::Null => assert!(selected.is_none(), "{row}"),
            expected => { let (route, args) = selected.unwrap(); assert_eq!((json!(route.target), json!(args)), (expected["target"].clone(), expected["args"].clone()), "{row}"); }
        }
    }
    let twice = vec![all[0].0.clone(), all[0].0.clone()];
    assert!(runtime_graph::resolve(&twice, &["verify".to_owned(), "sample".to_owned()]).unwrap_err().starts_with("Ambiguous"));
}

#[test]
fn a_contribution_declaration_admits_only_words_of_two_or_more() {
    let parse = |text: &str| semio_framework_io_ordered_json::Json::parse(text).unwrap();
    let target = |declaration: &str| parse(&format!("{{\"metadata\":{{\"semio\":{{\"workspaceCommand\":{declaration}}}}}}}"));
    assert_eq!(runtime_graph::declared(&target("[\"schema\",\"runtime-graph\"]"), "p", "t").unwrap(), Some(vec!["schema".to_owned(), "runtime-graph".to_owned()]));
    for bad in ["[\"schema\"]", "[]", "true", "\"a b\"", "[\"a\",\"b c\"]", "[\"a\",1]", "[\"a\",\"\"]"] { assert_eq!(runtime_graph::declared(&target(bad), "p.json", "t").unwrap_err(), "Invalid owned command p.json:t", "{bad}"); }
    assert_eq!(runtime_graph::declared(&parse("{\"options\":{}}"), "p", "t").unwrap(), None);
}

#[test]
fn a_selected_route_runs_as_a_repo_run_with_the_remaining_arguments() {
    let route = runtime_graph::Route { command: vec!["schema".to_owned(), "runtime-graph".to_owned()], project: "os-hub".to_owned(), target: "runtime-fixture-graph".to_owned() };
    assert_eq!(runtime_graph::run_arguments(&route, &["--report".to_owned(), "graph.json".to_owned()]), ["run", "os-hub:runtime-fixture-graph", "--", "--report", "graph.json"]);
    assert_eq!(runtime_graph::run_arguments(&route, &[]), ["run", "os-hub:runtime-fixture-graph"]);
}

#[test]
#[ignore = "walks the real checkout; writes every contribution to SEMIO_ROUTER_ROUTES_OUT for the comparison with the TypeScript registry"]
fn the_real_checkout_contributions_are_written_for_comparison() {
    let root = checkout();
    let never = || false;
    let routes = runtime_graph::collect(&context(&root, "en", &never)).unwrap_or_else(|_| panic!("scan failed"));
    let rows: Vec<Value> = routes.iter().map(|route| json!({ "command": route.command, "project": route.project, "target": route.target })).collect();
    if let Ok(path) = std::env::var("SEMIO_ROUTER_ROUTES_OUT") { std::fs::write(path, serde_json::to_string_pretty(&rows).unwrap()).unwrap(); }
    assert!(!routes.is_empty());
}

#[test]
fn the_mode_corpus_of_the_typescript_suite_holds() {
    let corpus: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let mut environment = text_map(&row["environment"]);
        environment.insert("ORIGINAL".to_owned(), "retained-original".to_owned());
        let selected = row.get("selected").and_then(Value::as_str);
        let result = mode::compiler_environment(&environment, selected);
        match row["expected"].as_str() {
            Some(expected) => { let mut wanted = environment.clone(); wanted.insert("SEMIO_BUILD_MODE".to_owned(), expected.to_owned()); assert_eq!(result.unwrap(), wanted, "{row}"); }
            None => assert_eq!(result.unwrap_err().en, "Build mode must be prototype or release", "{row}"),
        }
    }
}
