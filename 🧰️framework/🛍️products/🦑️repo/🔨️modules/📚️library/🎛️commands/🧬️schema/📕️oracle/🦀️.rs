//! 📕️ `schema oracle`: runs the declared draft-07 oracle specs of the schema module through the repository Vitest policy. The policy, the worker plan and the command line are
//! pure functions twinned with the TypeScript owner and proven against vectors recorded from it; the child runs through the `Spawner` interface under the budget of the policy.
//! @see ../🟦️.ts (`SchemaScript.oracle`)
//! @see ../../../🏃️process/📋️context/🔣️policy/🟦️.ts (`repositoryVitestPolicyV1`)
//! @see ../../../../../../../🔨️modules/🏃️process/🧪️testing/🧪️vitest/🟦️.ts (`vitestArgumentsV1`)
//! @see ../../../../../../../🔨️modules/🏃️process/🧪️testing/👷️workers/🔣️.json (the worker policy table)

use crate::child::{js_number, End, Job, Program, Spawner};
use crate::Text;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::Context;
use std::io::Write;
use std::path::{Path, PathBuf};

/// 🧪️ The tracked vitest project of `framework.schema`, which declares the module's own third-party oracle specs.
pub const CONFIG: &str = "🧰️framework/🔨️modules/🧬️schema/🧪️tests/🎚️config/🟦️.ts";

const WORKER_TABLE: &str = include_str!("../../../../../../../🔨️modules/🏃️process/🧪️testing/👷️workers/🔣️.json");
const LEVELS: [(&str, u64); 4] = [("fundamental", 15_000), ("quick", 300_000), ("long", 900_000), ("exhaustive", 1_800_000)];
const MAXIMUM_BUDGET: f64 = 9_007_199_254_740_991.0;

/// 📜️ The closed process policy of one Vitest run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub cwd: String,
    pub tool_path: String,
    pub cache_root: String,
    pub coverage_directory: String,
    pub budget_ms: u64,
    pub max_workers: u64,
}

impl Policy {
    /// 🧾️ The `SEMIO_VITEST_POLICY` document in the key order of the TypeScript owner.
    pub fn json(&self) -> Json {
        Json::obj().with("version", Json::int(1)).with("cwd", self.cwd.as_str().into()).with("toolPath", self.tool_path.as_str().into()).with("runtime", "node".into()).with("coverageRuntime", "node".into())
            .with("cacheRoot", self.cache_root.as_str().into()).with("coverageDirectory", self.coverage_directory.as_str().into()).with("budgetMs", Json::from(self.budget_ms)).with("maxWorkers", Json::from(self.max_workers))
    }
}

/// 🔤️ `coverageSlug`: every run of characters outside `[a-zA-Z0-9_-]` becomes one underscore.
pub fn coverage_slug(owner: &str) -> String {
    let mut slug = String::new();
    let mut gap = false;
    for character in owner.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '_' | '-') { slug.push(character); gap = false; } else if !gap { slug.push('_'); gap = true; }
    }
    slug
}

fn slash(path: &Path) -> String { path.to_string_lossy().into_owned() }

/// 🧮️ The wall-clock budget of the run: `SEMIO_TEST_BUDGET_MS`, else the budget of the active test level (`fundamental` when it names none).
pub fn budget_ms(environment: &dyn Fn(&str) -> Option<String>) -> Result<u64, Text> {
    let invalid = || Text { en: "Invalid Vitest owner policy".to_owned(), de: "Ungültige Vitest-Eigentümerrichtlinie".to_owned() };
    let level = environment("SEMIO_TEST_LEVEL").and_then(|level| LEVELS.iter().find(|(name, _)| *name == level).map(|(_, budget)| *budget)).unwrap_or(LEVELS[0].1);
    match environment("SEMIO_TEST_BUDGET_MS") {
        None => Ok(level),
        Some(text) => js_number(&text).filter(|value| value.is_finite() && value.fract() == 0.0 && (0.0..=MAXIMUM_BUDGET).contains(value)).map(|value| value as u64).ok_or_else(invalid),
    }
}

/// 🧬️ `repositoryVitestPolicyV1(root, environment, workers)`.
pub fn policy(root: &Path, environment: &dyn Fn(&str) -> Option<String>, workers: u64) -> Result<Policy, Text> {
    let meta = semio_framework_repo_workspace::repo_meta_dir_for_root(root);
    let coverage = meta.join("📊️metrics").join("coverage").join("js").join(coverage_slug(&slash(root)));
    Ok(Policy { cwd: slash(root), tool_path: slash(&root.join("node_modules").join("vitest").join("vitest.mjs")), cache_root: slash(&meta.join("⚡️cache").join("vite")), coverage_directory: slash(&coverage), budget_ms: budget_ms(environment)?, max_workers: workers })
}

/// 📋️ `vitestArgumentsV1(policy, [], config, coverage)`.
pub fn arguments(policy: &Policy, config: &Path, coverage: bool) -> Vec<String> {
    let ms = policy.budget_ms.to_string();
    let mut words: Vec<String> = [policy.tool_path.as_str(), "run", "--config"].map(str::to_owned).to_vec();
    words.push(slash(&Path::new(&policy.cwd).join(config)));
    words.extend(["--configLoader", "native", "--testTimeout"].map(str::to_owned));
    words.extend([ms.clone(), "--hookTimeout".to_owned(), ms.clone(), "--teardownTimeout".to_owned(), ms, format!("--maxWorkers={}", policy.max_workers)]);
    if coverage { words.extend(["--coverage.enabled", "--coverage.provider=v8", "--coverage.reporter=lcovonly"].map(str::to_owned)); words.push(format!("--coverage.reportsDirectory={}", policy.coverage_directory)); }
    words
}

/// 🌡️ What the run may count on: cores and megabytes of its share of the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts { pub cores: u64, pub host_cores: u64, pub memory_megabytes: u64 }

/// 🔎️ The host the worker plan reads; tests replace it.
pub trait Host {
    fn cores(&self) -> u64;
    fn memory_megabytes(&self) -> Option<u64>;
}

/// 🖥️ The machine this process runs on; unknown memory leaves the memory bound out.
pub struct ThisHost;

impl Host for ThisHost {
    fn cores(&self) -> u64 { std::thread::available_parallelism().map_or(1, |count| count.get() as u64) }

    fn memory_megabytes(&self) -> Option<u64> {
        #[cfg(target_os = "linux")]
        { std::fs::read_to_string("/proc/meminfo").ok()?.lines().find_map(|line| line.strip_prefix("MemTotal:")?.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()).map(|kilobytes| kilobytes / 1024) }
        #[cfg(target_os = "macos")]
        { std::process::Command::new("sysctl").args(["-n", "hw.memsize"]).output().ok().and_then(|output| String::from_utf8_lossy(&output.stdout).trim().parse::<u64>().ok()).map(|bytes| bytes / 1_048_576) }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        { None }
    }
}

/// 🧮️ One row of the worker plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan { pub workers: u64, pub wanted: u64, pub bound: &'static str, pub worker_megabytes: u64, pub declared_megabytes: u64 }

fn runner() -> Json { Json::parse(WORKER_TABLE).and_then(|table| table.get("runners").map(|rows| rows.as_array().iter().find(|row| row.get("id").and_then(Json::as_str) == Some("vitest")).cloned())).flatten().expect("worker policy table declares the vitest runner") }

fn share() -> u64 { Json::parse(WORKER_TABLE).and_then(|table| table.get("hostShareBasisPoints").and_then(Json::as_f64)).map_or(5000, |points| points as u64) }

fn field(row: &Json, key: &str) -> u64 { row.get(key).and_then(Json::as_f64).map_or(0, |value| value as u64) }

/// 🛠️ The environment variable that overrides the worker count.
pub fn override_variable() -> String { runner().get("override").and_then(Json::as_str).unwrap_or("SEMIO_VITEST_WORKERS").to_owned() }

/// 👷️ `planTestWorkersV1` for the vitest runner at the learned ratio of 10000 basis points: what it wants, bounded by memory, cores and its maximum; an override is an integer from 1 to the maximum.
pub fn plan_workers(facts: &Facts, override_value: Option<&str>) -> Result<Plan, Text> {
    let row = runner();
    let (base, each, maximum, oversubscription) = (field(&row, "baseMegabytes"), field(&row, "workerMegabytes").max(1), field(&row, "maximum"), field(&row, "oversubscription"));
    let asked = match row.get("wanted") { Some(Json::Str(_)) => facts.host_cores, Some(wanted) => wanted.as_f64().map_or(1, |value| value as u64), None => 1 };
    let wanted = asked.min(maximum).max(1);
    let clipped = if asked > maximum { "maximum" } else { "wanted" };
    let memory_cap = if facts.memory_megabytes >= base + each { (facts.memory_megabytes - base) / each } else { 0 };
    let core_cap = facts.cores * oversubscription;
    let forced = match override_value {
        None => None,
        Some(text) => {
            let valid = !text.is_empty() && text.len() <= 3 && text.bytes().all(|byte| byte.is_ascii_digit()) && !text.starts_with('0');
            let count = if valid { text.parse::<u64>().unwrap_or(0) } else { 0 };
            if count < 1 || count > maximum { let variable = override_variable(); return Err(Text { en: format!("{variable} must be an integer from 1 to {maximum}, not '{text}'"), de: format!("{variable} muss eine ganze Zahl von 1 bis {maximum} sein, nicht '{text}'") }); }
            Some(count)
        }
    };
    let workers = match forced { Some(count) => count.min(maximum).min(core_cap).max(1), None => wanted.min(memory_cap).min(core_cap).max(1) };
    let bound = match forced { Some(count) => if workers == count { "override" } else { "cores" }, None => if memory_cap < wanted && memory_cap <= core_cap { "memory" } else if core_cap < wanted { "cores" } else { clipped } };
    Ok(Plan { workers, wanted, bound, worker_megabytes: each, declared_megabytes: base + workers * field(&row, "workerMegabytes") })
}

/// 🌡️ The facts of the host share: all cores and the share of the total memory the policy grants an unadmitted run.
pub fn host_facts(host: &dyn Host) -> Facts {
    let cores = host.cores();
    Facts { cores, host_cores: cores, memory_megabytes: host.memory_megabytes().map_or(u64::MAX / 2, |megabytes| megabytes * share() / 10_000) }
}

/// 🌿️ `devToolingEnv` and the policy of one run as the child environment: no inspector options, quiet build defaults, the policy and the shared Go cache.
pub fn environment(policy: &Policy, root: &Path, environment: &dyn Fn(&str) -> Option<String>, parallel: u64) -> Vec<(String, Option<String>)> {
    let default = |name: &str, value: String| (name.to_owned(), Some(environment(name).unwrap_or(value)));
    vec![
        ("NODE_OPTIONS".to_owned(), None), ("VSCODE_INSPECTOR_OPTIONS".to_owned(), None),
        default("SEMIO_BUILD_TERMINAL", "false".to_owned()), default("SEMIO_BUILD_DYNAMIC_OUTPUT", "false".to_owned()), default("SEMIO_BUILD_VERBOSE", "false".to_owned()), default("SEMIO_BUILD_PARALLEL", parallel.to_string()),
        ("SEMIO_VITEST_POLICY".to_owned(), Some(policy.json().compact())),
        default("GOCACHE", slash(&semio_framework_repo_workspace::repo_meta_dir_for_root(root).join("⚡️cache").join("go"))),
    ]
}

/// 🧵️ `semioBuildParallel`: a positive `SEMIO_BUILD_PARALLEL` (its leading digits), else the cores of the host.
pub fn build_parallel(environment: &dyn Fn(&str) -> Option<String>, host: &dyn Host) -> u64 {
    let leading = |text: &str| { let trimmed = text.trim(); let digits: String = trimmed.strip_prefix('+').unwrap_or(trimmed).chars().take_while(char::is_ascii_digit).collect(); digits.parse::<u64>().ok() };
    environment("SEMIO_BUILD_PARALLEL").and_then(|text| leading(&text)).filter(|count| *count > 0).unwrap_or_else(|| host.cores().max(1))
}

fn failure(err: &mut dyn Write, context: &Context<'_>, tag: &str, text: &Text) { let _ = writeln!(err, "[{tag}] {}", text.render(Some(context.language))); }

/// ▶️ Runs the oracle for `tag` (`schema oracle` or `schema test`) and returns the process exit code: 0, 1 when it fails, 130 when cancelled.
pub fn run_as(context: &Context<'_>, tag: &str, spawner: &dyn Spawner, host: &dyn Host, environment_of: &dyn Fn(&str) -> Option<String>, err: &mut dyn Write) -> i32 {
    let planned = plan_workers(&host_facts(host), environment_of(&override_variable()).as_deref()).and_then(|plan| policy(context.root, environment_of, plan.workers).map(|policy| (plan, policy)));
    let (plan, policy) = match planned { Ok(planned) => planned, Err(text) => { failure(err, context, tag, &text); return 1; } };
    if plan.workers < plan.wanted {
        let (workers, wanted, bound) = (plan.workers, plan.wanted, plan.bound);
        let _ = writeln!(err, "[{tag}] {}", context.say(format!("Vitest gets {workers} of {wanted} workers (bound by {bound})."), format!("Vitest bekommt {workers} von {wanted} Workern (begrenzt durch {bound}).")));
    }
    if let Err(error) = std::fs::create_dir_all(Path::new(&policy.coverage_directory).parent().unwrap_or(context.root)) { failure(err, context, tag, &Text { en: format!("Cannot create the coverage directory: {error}"), de: format!("Das Abdeckungsverzeichnis konnte nicht angelegt werden: {error}") }); return 1; }
    let coverage = environment_of("SEMIO_COVERAGE").as_deref() == Some("1");
    let job = Job { program: Program::Tool("node".to_owned()), arguments: arguments(&policy, Path::new(CONFIG), coverage), directory: PathBuf::from(&policy.cwd), environment: environment(&policy, context.root, environment_of, build_parallel(environment_of, host)), budget_ms: policy.budget_ms };
    let _ = writeln!(err, "[{tag}] {}", context.say(format!("running the draft-07 oracle with {} workers (Ctrl+C)", policy.max_workers), format!("das Draft-07-Orakel läuft mit {} Workern (Strg+C)", policy.max_workers)));
    match spawner.run(&job, context.cancelled) {
        Err(text) => { failure(err, context, tag, &text); 1 }
        Ok(End::Cancelled) => context.cancel(err, tag),
        Ok(End::Expired) => {
            let (budget, words) = (policy.budget_ms, job.arguments.join(" "));
            let _ = writeln!(err, "[budget] node {words} {}", context.say(format!("exceeded {budget}ms — killed. Trim it, or assign it to a higher level (quick/long/exhaustive)."), format!("hat {budget}ms überschritten — beendet. Kürzen oder einer höheren Stufe (quick/long/exhaustive) zuweisen.")));
            failure(err, context, tag, &Text { en: format!("node exceeded its {budget}ms budget"), de: format!("node hat sein Budget von {budget}ms überschritten") });
            1
        }
        Ok(End::Signalled(signal)) => { failure(err, context, tag, &Text { en: format!("node was killed by signal {signal}"), de: format!("node wurde durch Signal {signal} beendet") }); 1 }
        Ok(End::Exited(0)) => 0,
        Ok(End::Exited(status)) => { failure(err, context, tag, &Text { en: format!("node exited with status {status}"), de: format!("node endete mit Status {status}") }); 1 }
    }
}

/// ▶️ Runs `schema oracle` and returns the process exit code.
pub fn run(context: &Context<'_>, spawner: &dyn Spawner, host: &dyn Host, environment_of: &dyn Fn(&str) -> Option<String>, err: &mut dyn Write) -> i32 { run_as(context, "schema oracle", spawner, host, environment_of, err) }
