//! 🎚️ The test policy of `repo cargo test` and `repo cargo lint`: levels, budgets, workers, nextest filter partition, step plan and authored policy, schema-first from `🧬️schema/testPolicy.json`.
//! The TypeScript twin (`runAdmittedCargoTestsV1`, `readCargoTestPolicyV1`, `resolveTestLevel`) is the oracle of the vectors in `🧪️tests/🧫️fixtures/🔣️.json`.
//! @see ./🧬️schema/testPolicy.json

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

/// 🌿 The text environment a request is resolved against; an absent variable is an absent key.
pub type Environment = BTreeMap<String, String>;
/// 🛑 A refusal worded `English / Deutsch`.
pub type Refusal = String;

#[path = "🖥️os/🦀️.rs"]
pub mod os;
#[path = "🎛️profile/🦀️.rs"]
pub mod profile;
#[path = "🕳️zero-tests/🦀️.rs"]
pub mod zero_tests;

const SAFE_MAXIMUM: f64 = 9_007_199_254_740_991.0;
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/testPolicy.json")).expect("test policy schema"));
static VALIDATORS: LazyLock<BTreeMap<&'static str, OwnedJsonSchemaValidator>> = LazyLock::new(|| {
    ["Policy", "Request", "Resolution", "Step"].into_iter()
        .map(|name| (name, OwnedJsonSchemaValidator::compile(&json!({"definitions": SCHEMA["definitions"], "$ref": format!("#/definitions/{name}")}).to_string()).expect("test policy validator")))
        .collect()
});

fn constant(name: &str) -> &'static Value { &SCHEMA["definitions"][name]["const"] }
fn variable(key: &str) -> &'static str { constant("Defaults")["environment"][key].as_str().expect("environment name") }
fn words(value: &Value) -> Vec<&str> { value.as_array().map(|list| list.iter().filter_map(Value::as_str).collect()).unwrap_or_default() }

/// 🗣️ A message of the schema in English and German, values filled in, joined as every repository diagnostic is.
pub fn refuse(name: &str, values: &[(&str, String)]) -> Refusal {
    let say = |language: &str| values.iter().fold(constant("Messages")[language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    format!("{} / {}", say("en"), say("de"))
}

/// 🛂 Admits a value against one definition of the schema, refusing with the first finding.
pub fn admit(definition: &str, value: &Value, refusal: &str) -> Result<(), Refusal> {
    VALIDATORS[definition].validate_json(&value.to_string()).map(|_| ()).map_err(|error| refuse(refusal, &[("detail", error.to_string())]))
}

/// 🪜 The ordered test levels.
pub fn levels() -> Vec<&'static str> { words(&constant("Levels")["names"]) }
/// 🏷️ Whether the text names a test level.
pub fn is_level(value: &str) -> bool { levels().contains(&value) }
/// 🔢 Rank of a level, 0 for fundamental; text that is no level ranks 0.
pub fn rank(level: &str) -> usize { levels().iter().position(|name| *name == level).unwrap_or(0) }
fn default_level() -> &'static str { constant("Levels")["default"].as_str().expect("default level") }

/// 🧾 The level a segment list and an environment select, the segments left over and the variables the TypeScript `resolveTestLevel` sets for every child.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved { pub level: String, pub rest: Vec<String>, pub environment: Environment }

/// 🎚️ Resolves the level from `segments[0]` (when it names a level) or `SEMIO_TEST_LEVEL`, else fundamental, raised to `minimum`; coverage switches on only when `exhaustive` is requested and `SEMIO_COVERAGE` is unset.
pub fn resolve_level(segments: &[String], minimum: &str, environment: &Environment) -> Resolved {
    let active = environment.get(variable("level")).map(String::as_str).filter(|value| is_level(value)).unwrap_or_else(|| default_level());
    let (requested, rest) = match segments.first().filter(|first| is_level(first)) {
        Some(first) => (first.as_str(), segments[1..].to_vec()),
        None => (active, segments.to_vec()),
    };
    let level = if rank(requested) >= rank(minimum) { requested } else { minimum };
    let mut set = Environment::from([(variable("level").to_owned(), level.to_owned())]);
    if requested == constant("Levels")["exhaustiveCoverage"] && !environment.contains_key(variable("coverage")) { set.insert(variable("coverage").to_owned(), "1".to_owned()); }
    Resolved { level: level.to_owned(), rest, environment: set }
}

/// 🔢 JavaScript `Number(text)`: blank is zero, radix prefixes, decimals and exponents are numbers, anything else is NaN.
pub fn js_number(text: &str) -> f64 {
    let text = text.trim();
    if text.is_empty() { return 0.0; }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(digits) = text.strip_prefix(prefix) { return u64::from_str_radix(digits, radix).map_or(f64::NAN, |value| value as f64); }
    }
    if matches!(text.to_ascii_lowercase().trim_start_matches(['+', '-']), "inf" | "nan" | "infinity") { return f64::NAN; }
    text.parse::<f64>().unwrap_or(f64::NAN)
}

fn admitted_milliseconds(value: f64, name: &str) -> Result<u64, Refusal> {
    if value.is_finite() && value.fract() == 0.0 && (0.0..=SAFE_MAXIMUM).contains(&value) { Ok(value as u64) } else { Err(refuse("invalidBudget", &[("name", name.to_owned())])) }
}

/// ⏱️ The assertion budget of a level for named packages: `SEMIO_TEST_BUDGET_MS` when set, else the level budget raised to every package floor.
pub fn package_budget_ms(packages: &[String], level: &str, environment: &Environment) -> Result<u64, Refusal> {
    let name = variable("testBudget");
    if let Some(text) = environment.get(name) { return admitted_milliseconds(js_number(text), name); }
    let mut budget = constant("Levels")["budgetsMs"][level].as_u64().unwrap_or(0);
    for package in packages { if let Some(floor) = constant("PackageFloors")[package.as_str()][level].as_u64() { budget = budget.max(floor); } }
    Ok(budget)
}

/// 🏗️ The build budget: `SEMIO_BUILD_BUDGET_MS` when set, else zero (unbounded).
pub fn build_budget_ms(environment: &Environment) -> Result<u64, Refusal> {
    let name = variable("buildBudget");
    admitted_milliseconds(environment.get(name).map_or(constant("Defaults")["buildBudgetMs"].as_f64().unwrap_or(0.0), |text| js_number(text)), name)
}

/// 🌡️ What the test threads may count on: the cores and megabytes of the share of the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts { pub cores: u64, pub host_cores: u64, pub memory_megabytes: u64 }

fn declared(text: Option<&String>, minimum_digits: usize) -> Option<u64> {
    let text = text?;
    let valid = (minimum_digits..=9).contains(&text.len()) && !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit());
    valid.then(|| text.parse().ok()).flatten()
}

/// 🖥️ The facts of the host: a declared smaller machine only ever shrinks the real one; the share of the memory is the policy share.
pub fn host_facts(environment: &Environment, real_cores: u64, real_megabytes: u64) -> Facts {
    let workers = constant("Workers");
    let total = declared(environment.get(workers["declarations"]["totalEnvironment"].as_str().unwrap_or_default()), 4).map_or(real_megabytes, |value| value.min(real_megabytes));
    let cores = declared(environment.get(workers["declarations"]["coresEnvironment"].as_str().unwrap_or_default()), 1).map_or(real_cores, |value| value.min(real_cores)).max(1);
    Facts { cores, host_cores: cores, memory_megabytes: total * workers["hostShareBasisPoints"].as_u64().unwrap_or(0) / 10_000 }
}

/// 🧮 How many test threads start and what bound them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerPlan { pub workers: u64, pub wanted: u64, pub bound: &'static str, pub worker_megabytes: u64, pub declared_megabytes: u64 }

/// 👷 Plans the `cargo-test` threads: one per core of the host, bounded by the memory of the share, the cores times the oversubscription and the maximum; `SEMIO_CARGO_TEST_THREADS` forces a count within those cores.
pub fn plan_workers(facts: &Facts, environment: &Environment) -> Result<WorkerPlan, Refusal> {
    let row = &constant("Workers")["runner"];
    let number = |key: &str| row[key].as_u64().unwrap_or(0);
    let (base, each, maximum, oversubscription, variable_name) = (number("baseMegabytes"), number("workerMegabytes").max(1), number("maximum"), number("oversubscription"), row["override"].as_str().unwrap_or_default());
    let forced = match environment.get(variable_name) {
        None => None,
        Some(text) => {
            let count = if (1..=3).contains(&text.len()) && !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit()) { text.parse::<u64>().unwrap_or(0) } else { 0 };
            if count < 1 || count > maximum { return Err(refuse("invalidWorkerOverride", &[("variable", variable_name.to_owned()), ("maximum", maximum.to_string()), ("value", text.clone())])); }
            Some(count)
        }
    };
    let asked = facts.host_cores;
    let wanted = asked.min(maximum).max(1);
    let clipped = if asked > maximum { "maximum" } else { "wanted" };
    let memory_cap = if facts.memory_megabytes >= base + each { (facts.memory_megabytes - base) / each } else { 0 };
    let core_cap = facts.cores * oversubscription;
    let workers = forced.map_or_else(|| wanted.min(memory_cap).min(core_cap).max(1), |count| count.min(maximum).min(core_cap).max(1));
    let bound = match forced {
        Some(count) => if workers == count { "override" } else { "cores" },
        None if memory_cap < wanted && memory_cap <= core_cap => "memory",
        None if core_cap < wanted => "cores",
        None => clipped,
    };
    Ok(WorkerPlan { workers, wanted, bound, worker_megabytes: each, declared_megabytes: base + workers * number("workerMegabytes") })
}

/// 🧪 The arguments of a nextest invocation split into build selection, runtime filters and libtest arguments.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Partition { pub build_args: Vec<String>, pub execution_args: Vec<String>, pub libtest_args: Vec<String> }

const REPORTERS: [&str; 2] = ["--status-level", "--final-status-level"];
const VALUED_FILTERS: [&str; 5] = ["-E", "--filter-expr", "--partition", "--run-ignored", "--test-threads"];
const OUTPUT_FILTERS: [&str; 2] = ["--success-output", "--failure-output"];
const REQUIRED_BUILD: &[&str] = &["-p", "--package", "--exclude", "--manifest-path", "--target", "--target-dir", "--features", "-F", "--jobs", "-j", "--build-jobs", "--cargo-profile", "--cargo-message-format", "--config", "-Z", "--color", "--profile", "-P", "--test", "--bin", "--bench", "--example", "--message-format", "-T", "--list-type", "--archive-file", "--archive-format", "--extract-to", "--cargo-metadata", "--workspace-remap", "--binaries-metadata", "--target-dir-remap", "--build-dir-remap", "--config-file", "--user-config-file", "--tool-config-file"];
const JOINED_BUILD: [&str; 6] = ["-p", "-F", "-j", "-Z", "-P", "-T"];

/// 🧭 Preserves build selection on compilation and runtime filters on metadata execution.
pub fn partition_nextest_filters(args: &[String]) -> Result<Partition, Refusal> {
    let mut seen = Vec::new();
    let (cargo_args, libtest_args) = match args.iter().position(|word| word == "--") { Some(at) => (&args[..at], args[at + 1..].to_vec()), None => (args, Vec::new()) };
    let (mut build_args, mut execution_args) = (Vec::new(), Vec::new());
    let mut index = 0;
    while index < cargo_args.len() {
        let arg = cargo_args[index].as_str();
        let key = arg.split('=').next().unwrap_or(arg);
        let option = |name: &str| ("option", name.to_owned());
        if REPORTERS.contains(&key) {
            if seen.contains(&key) { return Err(refuse("nextestReporterRepeated", &[option(key)])); }
            seen.push(key);
        }
        let valued = VALUED_FILTERS.contains(&key) || OUTPUT_FILTERS.contains(&key) || REPORTERS.contains(&key);
        if matches!(arg, "--ignore-default-filter" | "--no-fail-fast" | "--nocapture" | "--no-capture") || (arg.starts_with("-E") && arg.len() > 2) {
            execution_args.push(arg.to_owned());
        } else if valued {
            if arg.contains('=') {
                if arg.ends_with('=') { return Err(refuse("nextestFilterValue", &[option(key)])); }
                execution_args.push(arg.to_owned());
            } else {
                match cargo_args.get(index + 1).filter(|value| !value.is_empty() && !value.starts_with('-')) {
                    Some(value) => { execution_args.extend([arg.to_owned(), value.clone()]); index += 1; }
                    None => return Err(refuse("nextestFilterValue", &[option(key)])),
                }
            }
        } else if !arg.starts_with('-') {
            execution_args.push(arg.to_owned());
        } else {
            build_args.push(arg.to_owned());
            let inline = arg.contains('=') || JOINED_BUILD.iter().any(|name| arg.starts_with(name) && arg.len() > name.len());
            let requires = REQUIRED_BUILD.contains(&key);
            let allows = key == "--timings";
            if (requires || allows) && arg.ends_with('=') { return Err(refuse("nextestBuildValueNonEmpty", &[option(key)])); }
            if !inline && requires {
                match cargo_args.get(index + 1).filter(|value| !value.is_empty() && !value.starts_with('-')) {
                    Some(value) => { build_args.push(value.clone()); index += 1; }
                    None => return Err(refuse("nextestBuildValue", &[option(key)])),
                }
            }
        }
        index += 1;
    }
    Ok(Partition { build_args, execution_args, libtest_args })
}

/// 📋 The exact manifest, packages, working directory and extra arguments of one Cargo test or lint.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection { pub manifest_path: String, pub packages: Vec<String>, pub cwd: String, #[serde(default)] pub extra_args: Vec<String> }

/// 🔐 The caller-owned execution policy of one manifest, field for field the TypeScript `CargoTestPolicyV1`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    pub version: u32, pub mode: String, pub manifest_path: String, pub target_directory: String, pub build_directory: String, pub lease_directory: String,
    pub nextest: bool, pub config_path: String, pub level: String, pub assertion_budgets: BTreeMap<String, u64>, pub build_budget_ms: u64, pub assertion_threads: u64,
    pub artifact_directory: String, pub retain_artifacts: bool, pub coverage_enabled: bool, pub coverage_path: Option<String>, pub rust_min_stack: String,
}

/// 🎬 One compiler, assertion or report invocation under an explicit budget.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step { pub phase: String, pub args: Vec<String>, pub budget_ms: u64, pub capture: bool }

/// 🔐 Refuses a policy that breaks the schema before any compiler starts.
pub fn admit_policy(policy: &Policy) -> Result<(), Refusal> { admit("Policy", &serde_json::to_value(policy).map_err(|error| refuse("invalidPolicy", &[("detail", error.to_string())]))?, "invalidPolicy") }

/// 📖 Applies the environment on top of an authored policy: a valid `SEMIO_TEST_LEVEL` wins over the level, `SEMIO_COVERAGE` (`1` or not) over coverage.
pub fn read_policy(policy: &Policy, environment: &Environment) -> Result<Policy, Refusal> {
    admit_policy(policy)?;
    let level = environment.get(variable("level")).filter(|value| is_level(value)).cloned().unwrap_or_else(|| policy.level.clone());
    let coverage_enabled = environment.get(variable("coverage")).map_or(policy.coverage_enabled, |value| value == "1");
    Ok(Policy { level, coverage_enabled, ..policy.clone() })
}

/// 🧭 Whether the text is an absolute path of any supported platform.
pub fn is_absolute(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/') || path.starts_with('\\') || (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'/' | b'\\'))
}

fn join_text(directory: &str, name: &str) -> String {
    let separator = if directory.contains('\\') && !directory.contains('/') { '\\' } else { '/' };
    format!("{}{separator}{name}", directory.trim_end_matches(['/', '\\']))
}

fn original_compiler_arguments(args: &[String]) -> Result<(), Refusal> {
    let compiler = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    if compiler.iter().any(|arg| matches!(arg.as_str(), "-r" | "--release" | "--profile" | "--cargo-profile") || arg.starts_with("--profile=") || arg.starts_with("--cargo-profile=") || arg.starts_with("-P")) { return Err(refuse("compilerProfileOriginal", &[])); }
    if compiler.iter().any(|arg| arg == "--target-dir" || arg.starts_with("--target-dir=")) { return Err(refuse("compilerTargetOriginal", &[])); }
    Ok(())
}

fn flag_options(split: &Partition, options: &[&str]) -> Vec<String> {
    options.iter().filter(|option| !split.execution_args.iter().any(|arg| arg.split('=').next() == Some(**option))).flat_map(|option| [(*option).to_owned(), "fail".to_owned()]).collect()
}

fn strings<const N: usize>(words: [&str; N]) -> Vec<String> { words.into_iter().map(str::to_owned).collect() }

/// 🧭 Projects one exact Cargo request into the bounded build, assertion and coverage steps of the policy.
/// @see https://nexte.st/docs/ci-features/reusing-builds/
pub fn plan(selection: &Selection, policy: &Policy, metadata_path: &str, cargo_metadata_path: Option<&str>, metadata_manifest: Option<&str>) -> Result<Vec<Step>, Refusal> {
    admit_policy(policy)?;
    let absolute = |path: &str| is_absolute(path);
    if selection.manifest_path != policy.manifest_path || !absolute(&policy.config_path) || policy.coverage_path.as_deref().is_some_and(|path| !absolute(path)) || !absolute(&selection.manifest_path) || !absolute(&selection.cwd) || !absolute(metadata_path)
        || cargo_metadata_path.is_some_and(|path| !absolute(path)) || metadata_manifest.is_some_and(|path| !absolute(path)) || selection.packages.iter().any(|name| name.is_empty() || name.starts_with('-')) {
        return Err(refuse("absolutePathsRequired", &[]));
    }
    original_compiler_arguments(&selection.extra_args)?;
    let profile = policy.mode.clone();
    let compiler = vec![if policy.nextest { "--cargo-profile" } else { "--profile" }.to_owned(), profile.clone()];
    let package_flags = || selection.packages.iter().flat_map(|name| ["-p".to_owned(), name.clone()]).collect::<Vec<_>>();
    let packages = [strings(["--manifest-path"]), vec![selection.manifest_path.clone()], package_flags()].concat();
    let split = partition_nextest_filters(&selection.extra_args)?;
    let all = levels();
    let skip = all[all.iter().position(|name| *name == policy.level).map_or(0, |at| at + 1)..].iter().flat_map(|name| ["--skip".to_owned(), format!("{name}::")]).collect::<Vec<_>>();
    let profile_flags = vec!["--config-file".to_owned(), policy.config_path.clone(), "--profile".to_owned(), policy.level.clone()];
    let has_threads = split.execution_args.iter().any(|arg| arg.split('=').next() == Some("--test-threads"));
    let threads = if has_threads { Vec::new() } else { vec!["--test-threads".to_owned(), policy.assertion_threads.to_string()] };
    let libtest = if split.libtest_args.iter().any(|arg| arg == "--test-threads" || arg.starts_with("--test-threads=")) { Vec::new() } else { vec![format!("--test-threads={}", policy.assertion_threads)] };
    let step = |phase: &str, args: Vec<String>, capture: bool| Step { phase: phase.to_owned(), args, budget_ms: if phase == "assert" { policy.assertion_budgets.get(&policy.level).copied().unwrap_or(0) } else { policy.build_budget_ms }, capture };
    let separator = || strings(["--"]);
    if policy.coverage_enabled {
        let report_path = policy.coverage_path.clone().ok_or_else(|| refuse("coverageReportPath", &[]))?;
        let report = step("report", [strings(["llvm-cov", "report", "--profile"]), vec![profile.clone()], strings(["--lcov"]), packages.clone(), strings(["--output-path"]), vec![report_path]].concat(), false);
        if policy.nextest {
            let archive = format!("{metadata_path}.tar.zst");
            let reporters = flag_options(&split, &REPORTERS);
            let build = [strings(["llvm-cov", "nextest-archive"]), compiler.clone(), profile_flags.clone(), packages.clone(), split.build_args.clone(), strings(["--archive-file"]), vec![archive.clone()]].concat();
            let assert = [strings(["llvm-cov", "nextest"]), compiler.clone(), strings(["--no-report", "--archive-file"]), vec![archive], strings(["--extract-overwrite", "--no-tests", "fail"]), reporters, threads, profile_flags.clone(), strings(["--manifest-path"]), vec![selection.manifest_path.clone()], split.execution_args.clone(), separator(), split.libtest_args.clone(), skip].concat();
            return Ok(vec![step("build", build, false), step("assert", assert, false), report]);
        }
        let build = [strings(["llvm-cov", "test"]), compiler.clone(), strings(["--no-report"]), packages.clone(), split.build_args.clone(), strings(["--", "--list"])].concat();
        let assert = [strings(["llvm-cov", "test"]), compiler, strings(["--no-report"]), packages, split.build_args.clone(), split.execution_args.clone(), separator(), libtest, split.libtest_args.clone(), skip].concat();
        return Ok(vec![step("build", build, false), step("assert", assert, false), report]);
    }
    if policy.nextest {
        let planned = match cargo_metadata_path.filter(|_| metadata_manifest == Some(selection.manifest_path.as_str())) {
            Some(path) => [strings(["--cargo-metadata"]), vec![path.to_owned()], package_flags()].concat(),
            None => packages,
        };
        let source = match cargo_metadata_path { None => [strings(["--manifest-path"]), vec![selection.manifest_path.clone()]].concat(), Some(path) => [strings(["--cargo-metadata"]), vec![path.to_owned()]].concat() };
        let build = [strings(["nextest", "list"]), compiler, strings(["--list-type", "binaries-only", "--message-format", "json"]), profile_flags.clone(), planned, split.build_args.clone()].concat();
        let assert = [strings(["nextest", "run", "--binaries-metadata"]), vec![metadata_path.to_owned()], strings(["--no-tests", "fail"]), flag_options(&split, &REPORTERS), threads, profile_flags, source, split.execution_args.clone(), separator(), split.libtest_args.clone(), skip].concat();
        return Ok(vec![step("build", build, true), step("assert", assert, false)]);
    }
    let build = [strings(["test", "--no-run"]), compiler.clone(), packages.clone(), split.build_args.clone()].concat();
    let assert = [strings(["test"]), compiler, packages, split.build_args, split.execution_args, separator(), libtest, split.libtest_args, skip].concat();
    Ok(vec![step("build", build, false), step("assert", assert, false)])
}

/// 🧹 Projects exact Clippy selection while keeping warning policy out of compiler flags.
pub fn lint_plan(selection: &Selection, policy: &Policy) -> Result<Step, Refusal> {
    admit_policy(policy)?;
    original_compiler_arguments(&selection.extra_args)?;
    plan(&Selection { extra_args: Vec::new(), ..selection.clone() }, policy, &join_text(&policy.artifact_directory, "lint-metadata.json"), None, None)?;
    let args = [strings(["clippy", "--profile"]), vec![policy.mode.clone(), "--manifest-path".to_owned(), selection.manifest_path.clone()], selection.packages.iter().flat_map(|name| ["-p".to_owned(), name.clone()]).collect(), strings(["--all-targets"]), selection.extra_args.clone(), strings(["--", "-D", "warnings"])].concat();
    Ok(Step { phase: "build".to_owned(), args, budget_ms: policy.build_budget_ms, capture: false })
}

/// 🏗️ Whether a step starts the compiler: every build step and a test assertion that builds its own binaries.
pub fn compiles(step: &Step) -> bool {
    let args = &step.args;
    step.phase == "build" || (step.phase == "assert" && (args.first().map(String::as_str) == Some("test") || (args.first().map(String::as_str) == Some("llvm-cov") && args.get(1).map(String::as_str) == Some("test"))))
}

/// 🎛️ The words one step runs with: {@link execution_arguments}, and on a compiling step the profile `selectors` as `--config` pairs before the libtest separator, where Cargo and nextest both read them.
pub fn invocation_arguments(step: &Step, selectors: &[String]) -> Vec<String> {
    let args = execution_arguments(step);
    if !compiles(step) || selectors.is_empty() { return args; }
    let at = args.iter().position(|word| word == "--").unwrap_or(args.len());
    args[..at].iter().cloned().chain(selectors.iter().flat_map(|selector| ["--config".to_owned(), selector.clone()])).chain(args[at..].iter().cloned()).collect()
}

/// 🔐 Holds dependency identity fixed on every compiling step: `--locked --offline` before the libtest separator unless the caller passed them.
pub fn execution_arguments(step: &Step) -> Vec<String> {
    let args = &step.args;
    if !compiles(step) { return args.clone(); }
    let separator = args.iter().position(|word| word == "--");
    let head = &args[..separator.unwrap_or(args.len())];
    let flags = words(&constant("Defaults")["lockedFlags"]).into_iter().filter(|flag| !head.iter().any(|word| word == flag)).map(str::to_owned);
    head.iter().cloned().chain(flags).chain(separator.map_or_else(Vec::new, |at| args[at..].to_vec())).collect()
}

/// 🔌 Whether the executable `cargo-nextest` lies in one directory of `PATH` (`cargo-nextest.exe` and `Path` in any case on Windows); the executable probe is a port.
pub fn nextest_available(environment: &Environment, windows: bool, executable: &dyn Fn(&str) -> bool) -> bool {
    let (name, separator, delimiter) = if windows { ("cargo-nextest.exe", '\\', ';') } else { ("cargo-nextest", '/', ':') };
    let path = if windows { environment.iter().find(|(key, _)| key.eq_ignore_ascii_case("PATH")).map(|(_, value)| value) } else { environment.get("PATH") };
    path.map_or("", String::as_str).split(delimiter).filter(|directory| !directory.is_empty()).any(|directory| executable(&format!("{}{separator}{name}", directory.trim_end_matches(separator))))
}

fn manifest_error(path: &Path) -> Refusal { refuse("manifestMissing", &[("path", path.display().to_string())]) }

fn normalized(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut result, part| { match part { Component::ParentDir => { result.pop(); } Component::CurDir => {} other => result.push(other.as_os_str()) } result })
}

/// 📦 The package name a manifest declares, if it declares a package.
pub fn package_name(manifest: &Path) -> Result<Option<String>, Refusal> {
    let text = std::fs::read_to_string(manifest).map_err(|_| manifest_error(manifest))?;
    Ok(semio_framework_toml_syntax::string_field(&text, "package", "name"))
}

/// 🧭 The nearest Cargo workspace directory of a manifest: the `workspace` key of its package, else its own directory, then every ancestor up to the root.
pub fn workspace_directory(root: &Path, manifest: &Path) -> Result<PathBuf, Refusal> {
    let read = |path: &Path| -> Result<semio_framework_toml_syntax::Value, Refusal> {
        let text = std::fs::read_to_string(path).map_err(|_| manifest_error(path))?;
        semio_framework_toml_syntax::parse(&text, &|| false).map_err(|_| manifest_error(path))
    };
    let own = manifest.parent().unwrap_or(root);
    let mut directory = read(manifest)?.get("package").get("workspace").text().map_or_else(|| own.to_path_buf(), |relative| normalized(&own.join(relative)));
    loop {
        if !directory.starts_with(root) { return Err(refuse("manifestMissing", &[("path", directory.display().to_string())])); }
        let path = directory.join("Cargo.toml");
        if path.is_file() && !read(&path)?.get("workspace").absent() { return Ok(directory); }
        if directory == root { return Err(refuse("manifestMissing", &[("path", path.display().to_string())])); }
        directory = directory.parent().map(Path::to_path_buf).ok_or_else(|| manifest_error(&path))?;
    }
}

/// 🏎️ The nextest configuration of the workspace owning a manifest, else the repository wide one.
pub fn nextest_configuration(root: &Path, manifest: &Path) -> Result<PathBuf, Refusal> {
    let relative = words(&constant("Defaults")["nextestConfiguration"]).join("/");
    let local = workspace_directory(root, manifest)?.join(&relative);
    let path = if local.is_file() { local } else { root.join(&relative) };
    if path.is_file() { Ok(path) } else { Err(refuse("configurationMissing", &[("path", path.display().to_string())])) }
}

/// 🧾 The file name of a coverage report: the owner slug and the first sixteen hex digits of the digest of the repository relative manifest.
pub fn coverage_file_name(package: &str, relative_manifest: &str) -> String {
    let mut slug = String::new();
    let mut replaced = false;
    for character in package.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '_' | '-') { slug.push(character); replaced = false; } else if !replaced { slug.push('_'); replaced = true; }
    }
    format!("{slug}-{}.lcov", &semio_framework_hash::sha256_hex(relative_manifest.as_bytes())[..16])
}

/// 📋 What the authored policy of one manifest is composed from: repository, lane directories, host facts and runner availability.
pub struct Authoring<'a> {
    pub root: &'a Path, pub manifest: &'a Path, pub cwd: &'a Path, pub packages: &'a [String], pub environment: &'a Environment,
    pub target_directory: &'a Path, pub build_directory: &'a Path, pub artifact_directory: &'a Path, pub host: Facts, pub nextest: bool,
}

/// 🔐 Authors the policy of one package manifest: level, assertion budgets of every level, build budget, test threads, coverage, nextest configuration and stores.
pub fn author_policy(authoring: &Authoring<'_>) -> Result<Policy, Refusal> {
    let environment = authoring.environment;
    let configurations = constant("Cli")["configurations"].clone();
    let mode = environment.get(variable("buildMode")).filter(|value| words(&configurations).contains(&value.as_str())).cloned()
        .ok_or_else(|| refuse("invalidConfiguration", &[("configurations", words(&configurations).join("|")), ("value", environment.get(variable("buildMode")).cloned().unwrap_or_default())]))?;
    let name = package_name(authoring.manifest)?.ok_or_else(|| refuse("packageManifestRequired", &[("path", authoring.manifest.display().to_string())]))?;
    let level = environment.get(variable("level")).filter(|value| is_level(value)).cloned().unwrap_or_else(|| default_level().to_owned());
    let budget_packages = if authoring.packages.is_empty() { vec![name.clone()] } else { authoring.packages.to_vec() };
    let mut assertion_budgets = BTreeMap::new();
    for value in levels() { assertion_budgets.insert(value.to_owned(), package_budget_ms(&budget_packages, value, environment)?); }
    let artifact = match environment.get(variable("artifactDirectory")) {
        Some(explicit) if explicit.trim().is_empty() => return Err(refuse("invalidRequest", &[("detail", variable("artifactDirectory").to_owned())])),
        Some(explicit) => normalized(&authoring.cwd.join(explicit.trim())),
        None => authoring.artifact_directory.to_path_buf(),
    };
    let relative = authoring.manifest.strip_prefix(authoring.root).map_err(|_| manifest_error(authoring.manifest))?.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
    let coverage_enabled = environment.get(variable("coverage")).is_some_and(|value| value == "1");
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let policy = Policy {
        version: 1, mode, manifest_path: text(authoring.manifest), target_directory: text(authoring.target_directory), build_directory: text(authoring.build_directory),
        lease_directory: text(&words(&constant("Defaults")["leaseDirectory"]).iter().fold(authoring.root.to_path_buf(), |path, part| path.join(part))),
        nextest: authoring.nextest, config_path: text(&nextest_configuration(authoring.root, authoring.manifest)?), level, assertion_budgets,
        build_budget_ms: build_budget_ms(environment)?, assertion_threads: plan_workers(&authoring.host, environment)?.workers, artifact_directory: text(&artifact), retain_artifacts: false,
        coverage_enabled, coverage_path: coverage_enabled.then(|| text(&artifact.join(coverage_file_name(&name, &relative)))),
        rust_min_stack: environment.get(variable("rustMinStack")).cloned().unwrap_or_else(|| constant("Defaults")["rustMinStack"].as_str().unwrap_or_default().to_owned()),
    };
    admit_policy(&policy)?;
    Ok(policy)
}

/// 📨 One resolved request of `repo cargo test` or `repo cargo lint`, field for field the `Request` definition of the schema.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub version: u32, pub verb: String, pub packages: Vec<String>, pub manifest_path: String, pub cwd: String,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub level: Option<String>,
    pub minimum_level: String, pub runner: String,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub configuration: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub test_budget_ms: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub deadline_ms: Option<String>,
    pub extra_args: Vec<String>, pub environment: Environment,
}

/// 🗂️ The environment variables a request is resolved against; the rest of the process environment never reaches the policy.
pub fn consumed_environment(ambient: &Environment) -> Environment {
    let names = words(&constant("Defaults")["consumed"]);
    ambient.iter().filter(|(key, _)| names.contains(&key.as_str())).map(|(key, value)| (key.clone(), value.clone())).collect()
}

/// ⌨️ Parses `test|lint [--packages a,b] [--manifest-path P] [--cwd D] [--level L] [--minimum-level L] [--budget-ms N] [--configuration C] [--runner R] [-- extra args]` into a request admitted by the schema.
pub fn parse_cli(args: &[String], ambient: &Environment, process_directory: &Path) -> Result<Request, Refusal> {
    let cli = constant("Cli");
    let verbs = words(&cli["verbs"]);
    let verb = args.first().ok_or_else(|| refuse("missingVerb", &[("verbs", verbs.join(", "))]))?;
    if !verbs.contains(&verb.as_str()) { return Err(refuse("unknownVerb", &[("verb", verb.clone()), ("verbs", verbs.join(", "))])); }
    let delimiter = cli["delimiter"].as_str().unwrap_or("--");
    let boundary = args.iter().position(|word| word == delimiter).unwrap_or(args.len());
    let (head, extra) = (&args[1..boundary], args.get(boundary + 1..).unwrap_or_default().to_vec());
    let mut values: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cursor = head.iter();
    while let Some(word) = cursor.next() {
        let (flag, inline) = word.split_once('=').map_or((word.as_str(), None), |(key, value)| (key, Some(value.to_owned())));
        let key = cli["options"].as_object().and_then(|table| table.iter().find(|(_, value)| value.as_str() == Some(flag)).map(|(key, _)| key.clone())).ok_or_else(|| refuse("unknownOption", &[("option", word.clone())]))?;
        let value = inline.or_else(|| cursor.next().cloned()).filter(|value| !value.is_empty() && !value.starts_with('-')).ok_or_else(|| refuse("missingValue", &[("option", flag.to_owned())]))?;
        if key != "packages" && values.contains_key(&key) { return Err(refuse("repeatedOption", &[("option", flag.to_owned())])); }
        values.entry(key).or_default().push(value);
    }
    let one = |key: &str| values.get(key).and_then(|list| list.first().cloned());
    let packages = values.get("packages").into_iter().flatten().flat_map(|list| list.split(',')).map(str::to_owned).collect::<Vec<_>>();
    if let Some(bad) = packages.iter().find(|name| name.is_empty() || name.starts_with('-')) { return Err(refuse("invalidPackage", &[("value", bad.clone())])); }
    let level_text = |key: &str| -> Result<Option<String>, Refusal> { one(key).map(|value| if is_level(&value) { Ok(value) } else { Err(refuse("invalidLevel", &[("levels", levels().join("|")), ("value", value)])) }).transpose() };
    let runner = one("runner").unwrap_or_else(|| words(&cli["runners"])[0].to_owned());
    if !words(&cli["runners"]).contains(&runner.as_str()) { return Err(refuse("invalidRunner", &[("runners", words(&cli["runners"]).join("|")), ("value", runner)])); }
    let cwd = one("cwd").map_or_else(|| process_directory.to_path_buf(), |value| normalized(&process_directory.join(value)));
    let manifest = one("manifestPath").map_or_else(|| cwd.join("Cargo.toml"), |value| normalized(&process_directory.join(value)));
    let request = Request {
        version: 1, verb: verb.clone(), packages, manifest_path: manifest.to_string_lossy().into_owned(), cwd: cwd.to_string_lossy().into_owned(), level: level_text("level")?,
        minimum_level: level_text("minimumLevel")?.unwrap_or_else(|| default_level().to_owned()), runner, configuration: one("configuration"), test_budget_ms: one("budgetMs"), deadline_ms: one("deadlineMs"),
        extra_args: extra, environment: consumed_environment(ambient),
    };
    admit("Request", &serde_json::to_value(&request).map_err(|error| refuse("invalidRequest", &[("detail", error.to_string())]))?, "invalidRequest")?;
    Ok(request)
}

/// 🌱 The environment of a request after the explicit options: the budget and the build mode (a mode that differs from `SEMIO_BUILD_MODE` is refused) and the level resolution.
pub fn effective_environment(request: &Request) -> Result<(Environment, Resolved), Refusal> {
    let mut environment = request.environment.clone();
    if let Some(budget) = &request.test_budget_ms { environment.insert(variable("testBudget").to_owned(), budget.clone()); }
    if let Some(mode) = &request.configuration {
        match environment.get(variable("buildMode")) {
            Some(existing) if existing != mode => return Err(refuse("conflictingConfiguration", &[("value", mode.clone()), ("mode", existing.clone())])),
            _ => { environment.insert(variable("buildMode").to_owned(), mode.clone()); }
        }
    }
    let segments = request.level.iter().cloned().collect::<Vec<_>>();
    let resolved = if request.level.is_some() || request.minimum_level != default_level() { resolve_level(&segments, &request.minimum_level, &environment) } else { Resolved { level: environment.get(variable("level")).filter(|value| is_level(value)).cloned().unwrap_or_else(|| default_level().to_owned()), rest: Vec::new(), environment: Environment::new() } };
    environment.extend(resolved.environment.clone());
    Ok((environment, resolved))
}

/// 🌿 The variables every child of the request gets: the stores, the minimum stack, the level, the build mode and the coverage switch when one was resolved.
pub fn child_environment(policy: &Policy, environment: &Environment) -> Environment {
    let mut set = Environment::from([
        (variable("targetDirectory").to_owned(), policy.target_directory.clone()), (variable("buildDirectory").to_owned(), policy.build_directory.clone()),
        (variable("rustMinStack").to_owned(), environment.get(variable("rustMinStack")).cloned().unwrap_or_else(|| policy.rust_min_stack.clone())),
        (variable("level").to_owned(), policy.level.clone()), (variable("buildMode").to_owned(), policy.mode.clone()),
    ]);
    if let Some(value) = environment.get(variable("coverage")) { set.insert(variable("coverage").to_owned(), value.clone()); }
    set
}

/// 📍 Where a request is resolved: repository, lane stores, the evidence directory of this run, host facts and runner availability.
pub struct Layout<'a> { pub root: &'a Path, pub target_directory: &'a Path, pub build_directory: &'a Path, pub artifact_directory: &'a Path, pub metadata_directory: &'a Path, pub host: Facts, pub nextest: bool }

/// 🧾 The complete answer: level, the child environment, the policy and the steps with their exact argument lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution { pub verb: String, pub level: String, pub environment: Environment, pub policy: Policy, pub steps: Vec<Step> }

/// 🎚️ Resolves a request into the exact policy, child environment and cargo argument lists the TypeScript runners produce.
pub fn resolve(request: &Request, layout: &Layout<'_>) -> Result<Resolution, Refusal> {
    let (environment, _) = effective_environment(request)?;
    let manifest = Path::new(&request.manifest_path);
    let authoring = Authoring { root: layout.root, manifest, cwd: Path::new(&request.cwd), packages: &request.packages, environment: &environment, target_directory: layout.target_directory, build_directory: layout.build_directory, artifact_directory: layout.artifact_directory, host: layout.host, nextest: request.runner == "nextest" && layout.nextest };
    if request.verb == "test" && request.runner == "nextest" && !layout.nextest { return Err(refuse("nextestRequired", &[])); }
    let policy = read_policy(&author_policy(&authoring)?, &environment)?;
    let selection = Selection { manifest_path: request.manifest_path.clone(), packages: request.packages.clone(), cwd: request.cwd.clone(), extra_args: request.extra_args.clone() };
    let steps = if request.verb == "lint" { vec![lint_plan(&selection, &policy)?] } else {
        let metadata = layout.metadata_directory.join("binaries-metadata.json").to_string_lossy().into_owned();
        plan(&selection, &policy, &metadata, None, None)?
    };
    let result = Resolution { verb: request.verb.clone(), level: policy.level.clone(), environment: child_environment(&policy, &environment), policy, steps };
    admit("Resolution", &json!({"version": 1, "verb": result.verb, "level": result.level, "environment": result.environment, "steps": result.steps}), "invalidRequest")?;
    Ok(result)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
