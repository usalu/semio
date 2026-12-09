//! ⌨️ Runs the authored latency benchmark against the public repository command.
use semio_framework_repo_bench_comparison::latency as model;

use super::{host_profile, owned_child, version};
use model::{array, integer, number, policy, text, BUDGETS};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static LANGUAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(semio_framework_runtime_language::PROTOCOL).expect("language policy"));
static LANGUAGES: LazyLock<Value> = LazyLock::new(|| json!(["en", "de"]));
static HOST_POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json")).expect("host capacity policy"));
static SPEED: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🐢️speed/🧬️schema/🔣️.json")).expect("speed factor policy"));

static DOOR: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🚪️door/🔣️.json")).expect("door liveness policy"));

struct Options<'a> {
    root: Option<&'a str>,
    file: Option<&'a str>,
    commands: Vec<&'static Value>,
    runs: u64,
    strict: bool,
    json: bool,
}

fn bilingual(en: String, de: String) -> String { format!("{en}\n{de}") }

fn parse<'a>(args: Vec<&'a str>) -> Result<Options<'a>, String> {
    let mut values = BTreeMap::new();
    let mut flags = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let options = &policy()["options"];
    let listed = |list, name| array(&options[list]).iter().any(|flag| flag == name);
    let mut args = args.into_iter();
    while let Some(argument) = args.next() {
        let (name, value) = argument.split_once('=').map_or((argument, None), |(name, value)| (name, Some(value)));
        if !seen.insert(name) { return Err(bilingual(format!("Repeated option: {name}"), format!("Wiederholte Option: {name}"))); }
        if listed("valued", name) || (listed("shared", name) && name != "--json") {
            let value = value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with("--"))
                .ok_or_else(|| bilingual(format!("Option {name} needs a value"), format!("Option {name} braucht einen Wert")))?;
            values.insert(name, value);
        } else if (listed("plain", name) || name == "--json") && value.is_none() {
            flags.insert(name);
        } else {
            return Err(bilingual(format!("Unknown bench latency option: {argument}"), format!("Unbekannte Option für bench latency: {argument}")));
        }
    }
    let value = |key| values.get(key).copied();
    if let Some(language) = value("--language").filter(|language| !matches!(*language, "en" | "de")) {
        return Err(bilingual(format!("Unknown language: {language} (en|de)"), format!("Unbekannte Sprache: {language} (en|de)")));
    }
    let max = integer(&policy()["maximumRuns"]);
    let runs = match value("--runs") {
        None => 3,
        Some(value) => declaration(value, 1, usize::MAX).filter(|runs| *runs <= max).ok_or_else(|| bilingual(
            format!("Runs must be a whole number from 1 to {max}"), format!("Läufe müssen eine ganze Zahl von 1 bis {max} sein")))?,
    };
    let commands = array(&BUDGETS["commands"]);
    let ids: Vec<_> = commands.iter().map(|row| text(&row["id"])).collect();
    let commands = if let Some(value) = value("--commands") {
        let selected: Vec<_> = value.split(',').filter(|id| !id.is_empty()).collect();
        if selected.contains(&"all") { commands.iter().collect() } else {
            let unknown = selected.iter().copied().filter(|id| !ids.contains(id)).collect::<Vec<_>>().join(", ");
            if !unknown.is_empty() {
                let known = ids.join("|");
                return Err(bilingual(format!("Unknown command: {unknown} ({known}|all)"), format!("Unbekannter Befehl: {unknown} ({known}|all)")));
            }
            commands.iter().filter(|row| selected.contains(&text(&row["id"]))).collect()
        }
    } else { commands.iter().collect() };
    Ok(Options { commands, runs, root:value("--root"), file:value("--file"), strict:flags.contains("--strict"), json:flags.contains("--json") })
}

fn declaration(value: &str, minimum: usize, maximum: usize) -> Option<u64> {
    ((minimum..=maximum).contains(&value.len()) && !value.starts_with('0') && value.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| value.parse().ok()).flatten()
}

fn language(args: &[String]) -> Result<bool, String> {
    version::language(&LANGUAGE, array(&LANGUAGES), args, &|key| std::env::var(key).ok(), version::system_languages).map(|locale| locale == "de")
}

fn root(argument: Option<&str>) -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    let selected = argument.map(PathBuf::from).or_else(|| super::version::selected_repository().map(Path::to_path_buf))
        .or_else(|| ["SEMIO_WORKSPACE_ROOT", "REPO_ROOT"].into_iter().find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from)));
    semio_framework_repo_workspace::select_repo_root(&cwd, selected.as_deref())
}

fn child(root: &Path, executable: &OsStr, command: &Value) -> Command {
    let commands = array(&command["args"]).iter().map(|arg| {
        let argument = text(arg);
        ["project", "file"].into_iter().fold(argument.to_owned(), |expanded, name| expanded.replace(&format!("{{{name}}}"), text(&BUDGETS["targets"][name])))
    });
    let allowed = &policy()["environment"];
    let env = std::env::vars_os().filter(|(key, _)| {
        let key = key.to_string_lossy();
        key == "SEMIO_LANGUAGE" || (!key.starts_with("SEMIO_") && !key.starts_with("NX_"))
            || array(&allowed["keep"]).iter().any(|name| text(name) == key)
            || array(&allowed["prefixes"]).iter().any(|prefix| key.starts_with(text(prefix)))
    });
    let mut child = Command::new(executable);
    child.args(commands).current_dir(root).env_clear().envs(env)
        .env("BUN_RUNTIME_TRANSPILER_CACHE_PATH", "0").env(text(&policy()["profileVariable"]), text(&policy()["profileValue"]));
    child
}

fn speed_factor(cores: u64, memory: u64) -> f64 {
    let policy = &SPEED["definitions"]["Policy"]["const"];
    let memory = if memory == 0 { number(&policy["referenceMegabytes"]) } else { memory as f64 };
    let cpu_factor = (number(&policy["referenceCores"]) / cores.max(1) as f64).max(1.0);
    let memory_factor = (number(&policy["referenceMegabytes"]) / memory).max(1.0).powf(number(&policy["memoryExponent"]));
    number(&policy["maximumFactor"]).min((cpu_factor * memory_factor * 100.0 - 1e-9).ceil() / 100.0)
}

fn host() -> Value {
    let available = std::thread::available_parallelism().map_or(1, |count| count.get() as u64);
    let cpus = host_profile::cpu_count().unwrap_or(available);
    let bytes = host_profile::memory().map_or(0, |memory| memory.0);
    let protocol = &HOST_POLICY["definitions"]["Protocol"]["const"];
    let clamp = |fallback: u64, key, min| std::env::var(text(&protocol[key])).ok().and_then(|value| declaration(&value, min, 9)).map_or(fallback, |value| value.min(fallback));
    let factor = speed_factor(clamp(available, "coresEnvironment", 1), clamp(bytes >> 20, "totalEnvironment", 4));
    json!({"cpus":cpus, "memoryMb":(bytes + (1 << 19)) >> 20, "loadPerCore": host_profile::load().map(|load| model::round(load / cpus as f64, 100.0)), "speedFactor": model::numeric(factor)})
}

fn now() -> Duration { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default() }

fn timestamp() -> String {
    let now = now();
    let date = semio_framework_repo_metrics::format_rfc3339_utc(now.as_secs() as i64);
    format!("{}.{:03}Z", date.trim_end_matches('Z'), now.subsec_millis())
}

pub(super) fn timeout_budget() -> Option<Instant> {
    let raw = std::env::var("SEMIO_SCRIPT_PROCESS_INVOCATION").ok()?;
    let context = serde_json::from_str::<Value>(&raw).ok()?;
    let deadline = context["deadlineEpochMilliseconds"].as_u64()?;
    let left = deadline.saturating_sub(now().as_millis() as u64);
    Instant::now().checked_add(Duration::from_millis(left))
}

fn progress(command: &str, run: u64, runs: u64, deutsch: bool, elapsed: Option<u64>) {
    let machine = std::env::var("SEMIO_SCRIPT_PROGRESS").ok();
    if machine.as_deref() == Some("machine") || (machine.as_deref() != Some("human") && !io::stderr().is_terminal()) {
        let mut row = json!({"owner":"repository:build", "command":format!("bench:latency:{command}:{run}/{runs}"), "stage":"running"});
        if let Some(seconds) = elapsed { row["activity"] = json!({"resource":format!("bench:latency:{command}"), "mode":"shared", "elapsedMs":seconds * 1000}); }
        eprintln!("[script] {row}");
    } else if let Some(seconds) = elapsed {
        if deutsch { eprintln!("Latenzmessung für {command}, Lauf {run}/{runs} läuft seit {seconds} s"); }
        else { eprintln!("Measuring {command} latency, run {run}/{runs} still running after {seconds} s"); }
    } else if deutsch { eprintln!("Latenzmessung für {command}, Lauf {run}/{runs}"); }
    else { eprintln!("Measuring {command} latency, run {run}/{runs}"); }
}

fn failure(exit: Option<i32>, stderr: &[u8]) -> String {
    let output = String::from_utf8_lossy(stderr);
    let mut lines: Vec<_> = output.lines().rev().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('{') && !line.starts_with("[script]")).take(2).collect();
    lines.reverse();
    let tail: String = lines.join(" | ").chars().take(300).collect();
    let status = exit.map_or_else(|| "null".into(), |code| code.to_string());
    if tail.is_empty() { format!("exit {status}") } else { format!("exit {status}: {tail}") }
}

fn measure(options: &Options<'_>, root: &Path, deutsch: bool) -> (Value, Option<i32>) {
    let timestamp = timestamp();
    let host = host();
    let factor = number(&host["speedFactor"]);
    let executable = std::env::var_os("SEMIO_REPO_BINARY").or_else(|| std::env::current_exe().ok().map(PathBuf::into_os_string)).unwrap_or_else(|| "repo".into());
    let deadline = timeout_budget();
    let maximum_bytes = integer(&policy()["maximumOutputBytes"]) as usize;
    let mut results = Vec::new();
    let mut interruption = None;
    for command in &options.commands {
        let required = &command["requiredProfile"];
        let limit = Duration::from_millis(required["timeoutMilliseconds"].as_u64().unwrap_or_else(|| integer(&policy()["timeoutMilliseconds"])));
        let mut samples = Vec::new();
        let mut reason = None;
        for run in 1..=options.runs {
            let remaining = deadline.map_or(limit, |deadline| deadline.saturating_duration_since(Instant::now()).min(limit));
            if remaining.is_zero() { interruption = Some(15); break; }
            let id = text(&command["id"]);
            let runs = options.runs;
            progress(id, run, runs, deutsch, None);
            let process = child(root, &executable, command);
            let began = Instant::now();
            let liveness = &DOOR["liveness"];
            let mut delays = array(&liveness["delaysSeconds"]).iter().map(integer);
            let repeat = integer(&liveness["repeatSeconds"]);
            let mut next = delays.next().expect("first liveness delay");
            match owned_child::capture(process, remaining, maximum_bytes, || {
                let elapsed = began.elapsed().as_secs();
                if elapsed >= next {
                    progress(id, run, runs, deutsch, Some(elapsed));
                    next = delays.next().unwrap_or(next + repeat);
                }
            }) {
                Ok(result) => {
                    let wall = began.elapsed().as_secs_f64() * 1000.0;
                    let observation = model::observe(&result.stderr, wall, required["phase"].as_str());
                    let incomplete = model::profile_failure(command, &observation);
                    samples.push(json!({"run":run,"exit":result.exit,"observation":observation}));
                    interruption = result.interruption.or_else(|| deadline.filter(|deadline| result.exit.is_none() && Instant::now() >= *deadline).map(|_| 15));
                    if result.exit.map(i64::from) != Some(model::expected_exit(command)) { reason = Some(failure(result.exit, &result.stderr)); break; }
                    if incomplete.is_some() { reason = incomplete; break; }
                }
                Err(error) => { reason = Some(error.to_string()); break; }
            }
        }
        if !samples.is_empty() || reason.is_some() { results.push(model::result(command, samples, reason, factor)); }
        if interruption.is_some() { break; }
    }
    (json!({"version":1,"started":timestamp,"host":host,"results":results}), interruption)
}

pub(super) fn persist(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let path = std::path::absolute(path)?;
    if path.to_string_lossy().encode_utf16().count() > 256 { return Err(io::Error::other("Report path exceeds 256 units / Berichtspfad überschreitet 256 Einheiten")); }
    let directory = path.parent().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(directory)?;
    let nonce = RandomState::new().hash_one(std::process::id());
    let available = 255usize.saturating_sub(directory.to_string_lossy().encode_utf16().count());
    if available < 2 { return Err(io::Error::other("Report directory path exceeds staging bound / Pfad des Berichtsverzeichnisses ist zu lang")); }
    let temporary = format!(".{nonce:016x}");
    let temporary = directory.join(&temporary[..temporary.len().min(available)]);
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(&temporary, &path));
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result?;
    #[cfg(unix)]
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

fn write_output(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(text.as_bytes()) {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn report(options: Options<'_>, args: &[String]) -> Result<i32, String> {
    let deutsch = language(args)?;
    let root = root(options.root)?;
    let (report, interruption) = measure(&options, &root, deutsch);
    let json = serde_json::to_string_pretty(&report).expect("benchmark report") + "\n";
    if let Some(file) = options.file { persist(Path::new(file), json.as_bytes()).map_err(|error| error.to_string())?; }
    let exceeded = model::exceeded(&report);
    let metrics = exceeded.join(", ");
    let failed = model::failed_required(&report);
    let output = if options.json { json } else {
        let summary = if !failed.is_empty() { model::failed_required_text(&failed) }
        else if exceeded.is_empty() { "Every measured metric is within its budget.\nJede gemessene Größe liegt innerhalb ihres Budgets.".into() }
        else { bilingual(format!("Over budget ({}): {metrics}", exceeded.len()), format!("Über Budget ({}): {metrics}", exceeded.len())) };
        format!("{}\n{summary}\n", model::render(&report, deutsch))
    };
    write_output(&output).map_err(|error| error.to_string())?;
    if let Some(signal) = interruption { return Ok(128 + signal); }
    if options.strict && !failed.is_empty() { return Err(model::failed_required_text(&failed)); }
    if options.strict && !exceeded.is_empty() {
        return Err(bilingual(format!("Latency budget exceeded: {metrics}"), format!("Latenzbudget überschritten: {metrics}")));
    }
    Ok(0)
}

/// 🚀️ Runs the native latency benchmark before starting a build backend.
pub fn try_run(args: &[String]) -> Option<i32> {
    if !args.iter().any(|word| word == "bench") { return None; }
    let remaining = super::build_queries::build_arguments(args, |name| std::env::var(name).ok())?;
    let mut words = remaining.into_iter().peekable();
    let mut options = Vec::new();
    for name in ["bench", text(&policy()["operation"])] {
        while words.peek().is_some_and(|word| *word == "--language" || word.starts_with("--language=")) {
            let word = words.next().unwrap();
            options.push(word);
            if word == "--language" { options.push(words.next()?); }
        }
        if words.next() != Some(name) { return None; }
    }
    options.extend(words);
    Some(match parse(options).and_then(|options| report(options, args)) {
        Ok(status) => status,
        Err(error) => { eprintln!("{error}"); 1 }
    })
}
