//! ⌨️ Runs native benchmark comparison against files or the host's bench history.

use super::{build_queries, entrypoint, host_profile, latency, machine_state, run_record::Run, script_runtime, version};
use semio_framework_repo_bench_comparison::{self as bench, ReportError, StoredReport};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Instant;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")).expect("repository cache partitions"));
static STORAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json")).expect("storage protocol"));
static LANGUAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(semio_framework_runtime_language::PROTOCOL).expect("language protocol"));
static LANGUAGES: LazyLock<Value> = LazyLock::new(|| serde_json::json!(["en", "de"]));

#[derive(Default)]
struct Options<'a> {
    files: Option<(&'a str, &'a str)>,
    history: Option<&'a str>,
    markdown: Option<&'a str>,
    json: bool,
}

fn both(en: impl AsRef<str>, de: impl AsRef<str>) -> String { format!("{}\n{}", en.as_ref(), de.as_ref()) }
fn environment(key: &str) -> Option<String> { std::env::var(key).ok() }

fn options(args: Vec<&str>) -> Result<Options<'_>, String> {
    if args.first().is_some_and(|word| !word.starts_with('-')) {
        return Err(both("Expected repo bench list|run|compare [options]", "Erwartet: repo bench list|run|compare [Optionen]"));
    }
    let mut values = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut args = args.into_iter();
    while let Some(argument) = args.next() {
        let (name, value) = argument.split_once('=').map_or((argument, None), |(name, value)| (name, Some(value)));
        if !seen.insert(name) { return Err(both(format!("Repeated option: {name}"), format!("Wiederholte Option: {name}"))); }
        let value = match name {
            "--slo" | "--runs" | "--baseline" | "--save-baseline" | "--current" | "--history" | "--markdown" | "--max-load" | "--implementations" | "--root" | "--file" | "--lang" =>
                value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with("--")).ok_or_else(|| {
                    both(format!("Option {name} needs a value"), format!("Option {name} braucht einen Wert"))
                })?,
            "--json" | "--prepare" if value.is_none() => "",
            _ => return Err(both(format!("Unknown bench option: {argument}"), format!("Unbekannte Option für bench: {argument}"))),
        };
        values.insert(name, value);
    }
    let value = |key| values.get(key).copied();
    if let Some(tool) = value("--implementations").and_then(|list| list.split(',').find(|tool| !matches!(*tool, "" | "nx" | "bazel"))) {
        return Err(both(format!("Unknown implementation: {tool} (nx|bazel)"), format!("Unbekannte Implementierung: {tool} (nx|bazel)")));
    }
    if let Some(language) = value("--lang").filter(|lang| !matches!(*lang, "en" | "de")) {
        return Err(both(format!("Unknown language: {language} (en|de)"), format!("Unbekannte Sprache: {language} (en|de)")));
    }
    let runs = bench::maximum_runs();
    if value("--runs").is_some_and(|value| value.starts_with('0') || !value.bytes().all(|byte| byte.is_ascii_digit())
        || value.parse::<usize>().map_or(true, |value| value > runs))
    {
        return Err(both(format!("Runs must be a whole number from 1 to {runs}"), format!("Läufe müssen eine ganze Zahl von 1 bis {runs} sein")));
    }
    if value("--max-load").is_some_and(|value| {
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        !value.split_once('.').map_or_else(|| digits(value), |(whole, fraction)| digits(whole) && digits(fraction))
            || value.parse::<f64>().map_or(true, |value| value <= 0.0)
    }) {
        return Err(both("The load limit must be a positive number (load per core)", "Die Lastgrenze muss eine positive Zahl sein (Last je Kern)"));
    }
    let current = value("--current");
    let baseline = value("--baseline");
    let history = value("--history");
    if current.is_some() != baseline.is_some() || history.is_some() && current.is_some() {
        return Err(both("bench compare needs --current=<report> and --baseline=<report>, or --history=<folder> alone, or nothing for the default history",
            "bench compare braucht --current=<Bericht> und --baseline=<Bericht>, oder allein --history=<Ordner>, oder nichts für den Standardverlauf"));
    }
    if ["--prepare", "--runs", "--max-load", "--save-baseline"].into_iter().any(|key| values.contains_key(key)) {
        return Err(both("--prepare, --runs, --max-load and --save-baseline belong to bench run",
            "--prepare, --runs, --max-load und --save-baseline gehören zu bench run"));
    }
    Ok(Options { files: current.zip(baseline), history, markdown: value("--markdown"), json: values.contains_key("--json") })
}

fn repository(cwd: &Path) -> Result<PathBuf, String> {
    let selected = entrypoint::selected_repository().map(Path::to_path_buf).or_else(|| {
        ["SEMIO_WORKSPACE_ROOT", "REPO_ROOT"].into_iter().find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from))
    });
    semio_framework_repo_workspace::select_repo_root(cwd, selected.as_deref())
}

fn history_default(root: &Path) -> Result<PathBuf, String> {
    let (partition, directory) = bench::history_location();
    let path = machine_state::path(root, [
        POLICY["partitions"][partition]["directory"].as_str().expect("benchmark cache partition"),
        STORAGE["definitions"]["ImageProtocol"]["const"]["mountDirectory"].as_str().expect("native storage mount"),
    ], &environment);
    if path.to_string_lossy().encode_utf16().count() > 256 {
        return Err(both(format!("The default bench history cannot be placed for {}: Finite mounted partition path required (pass --history=<folder>)", root.display()),
            format!("Der Standardverlauf des Bench kann für {} nicht angelegt werden: Finite mounted partition path required (--history=<Ordner> übergeben)", root.display())));
    }
    Ok(path.join(directory))
}

fn host_class() -> String {
    let os = match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other };
    let arch = match std::env::consts::ARCH { "x86_64" => "x64", "x86" => "ia32", "aarch64" => "arm64", other => other };
    let cpus = host_profile::cpu_count().unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |count| count.get() as u64));
    format!("{os}-{arch}-{cpus}")
}

fn history_from(folder: &Path, display: &Path, cancelled: &dyn Fn() -> bool) -> Result<(PathBuf, PathBuf), String> {
    let list = match fs::read_dir(folder) {
        Ok(read) => Some(read),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.to_string()),
    };
    let names = list.into_iter().flatten().map(|entry| {
        if cancelled() { return Err(io::Error::from(io::ErrorKind::Interrupted)); }
        entry.map(|entry| entry.file_name().to_string_lossy().into_owned())
    });
    bench::history_pair(names, &host_class()).map_err(|error| if cancelled() { cancellation() } else { error.to_string() })?
        .map(|(newest, oldest)| (display.join(newest), display.join(oldest))).ok_or_else(|| {
        both(format!("The history {} holds fewer than two reports of this host class", display.display()),
            format!("Der Verlauf {} enthält weniger als zwei Berichte dieser Rechnerklasse", display.display()))
    })
}

fn cancellation() -> String { both("Bench comparison cancelled.", "Bench-Vergleich abgebrochen.") }

fn read_report(cwd: &Path, path: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<StoredReport, String> {
    let error = |detail: String| both(format!("Cannot read the report {}: {detail}", path.display()),
        format!("Der Bericht {} ist nicht lesbar: {detail}", path.display()));
    let target = cwd.join(path);
    let metadata = fs::metadata(&target).map_err(|err| error(err.to_string()))?;
    if !metadata.is_file() { return Err(error("a stored report must be a regular file".into())); }
    let mut source = fs::File::open(&target).map_err(|err| error(err.to_string()))?;
    let mut content = Vec::new();
    let mut buffer = [0; 65536];
    loop {
        if cancelled() { return Err(cancellation()); }
        let size = source.read(&mut buffer).map_err(|err| error(err.to_string()))?;
        if size == 0 { break; }
        content.extend_from_slice(&buffer[..size]);
    }
    let content = std::str::from_utf8(&content).map_err(|err| error(err.to_string()))?;
    StoredReport::parse_cancellable(content, cancelled).map_err(|err| match err {
        ReportError::InvalidJson(detail) => error(detail),
        ReportError::InvalidShape => both("A closed bench report of this version is required as the baseline",
            "Als Referenz wird ein geschlossener Bench-Bericht dieser Version benötigt"),
        ReportError::InvalidPolicy(detail) => format!("Closed SLO table required: {detail}"),
        ReportError::Cancelled => cancellation(),
    })
}

fn compare(options: Options<'_>, argv: &[String], cwd: &Path, root: Option<&Path>, record: &mut Option<Run>, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
    let language = version::language(&LANGUAGE, LANGUAGES.as_array().unwrap(), argv, &environment, version::system_languages)?;
    let (current, baseline) = if let Some((current, baseline)) = options.files {
        (PathBuf::from(current), PathBuf::from(baseline))
    } else {
        let folder = match options.history {
            Some(folder) => PathBuf::from(folder),
            None => history_default(root.ok_or_else(|| both("The default history needs a repository.", "Der Standardverlauf benötigt ein Repository."))?)?,
        };
        history_from(&cwd.join(&folder), &folder, cancelled)?
    };
    let progress = environment("SEMIO_SCRIPT_PROGRESS");
    if progress.as_deref() == Some("machine") || (progress.as_deref() != Some("human") && !io::stderr().is_terminal()) {
        eprintln!("[script] {}", serde_json::json!({"owner":"repository:build","command":"bench:compare","stage":"running"}));
    } else {
        eprintln!("{}", if language == "de" { "Bench-Berichte werden verglichen" } else { "Comparing bench reports" });
    }
    let result = bench::stored(&read_report(cwd, &current, cancelled)?, &read_report(cwd, &baseline, cancelled)?, language);
    if cancelled() { return Err(cancellation()); }
    if let Some(path) = options.markdown {
        let target = machine_state::normalize(&cwd.join(path));
        let maximum = bench::maximum_output_path();
        if target.to_string_lossy().encode_utf16().count() > maximum { return Err(format!("Path exceeds {maximum} characters: {}", target.display())); }
        latency::persist(&target, (result.markdown + "\n").as_bytes()).map_err(|error| error.to_string())?;
    }
    let output = if options.json { result.json } else { result.text } + "\n";
    if let Some(record) = record { record.copy(output.as_bytes()); }
    if let Err(error) = io::stdout().lock().write_all(output.as_bytes()) {
        if error.kind() != io::ErrorKind::BrokenPipe { return Err(error.to_string()); }
    }
    let count = result.blocking_regressed;
    if count > 0 { return Err(both(format!("Performance regressed in {count} blocking objectives"),
        format!("Die Leistung hat sich bei {count} verbindlichen Zielen verschlechtert"))); }
    let count = result.blocking_over_budget;
    if count > 0 { return Err(both(format!("{count} blocking objectives are over budget"),
        format!("{count} verbindliche Ziele liegen über dem Budget"))); }
    Ok(())
}

/// 🚀️ Handles every native `bench compare` invocation admitted by the build router.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let remaining = build_queries::build_arguments(argv, environment)?;
    let mut words = remaining.into_iter().peekable();
    let mut args = Vec::new();
    for action in ["bench", "compare"] {
        while words.peek().is_some_and(|word| *word == "--lang" || word.starts_with("--lang=")) {
            let word = words.next().unwrap();
            args.push(word);
            if word == "--lang" { args.push(words.next()?); }
        }
        if words.next() != Some(action) { return None; }
    }
    args.extend(words);
    Some(match options(args).and_then(|options| {
        let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
        let root = repository(&cwd);
        if options.files.is_none() && options.history.is_none() && root.is_err() { return Err(root.unwrap_err()); }
        let root = root.ok();
        let signal = script_runtime::observe_cancellation();
        let deadline = latency::timeout_budget();
        let interrupted = || signal.as_ref().is_some_and(|check| check());
        let expired = || deadline.is_some_and(|at| Instant::now() >= at);
        let cancelled = || interrupted() || expired();
        let mut record = root.as_deref().and_then(|root| Run::start(root, argv, &environment));
        let result = if cancelled() { Err(cancellation()) } else { compare(options, argv, &cwd, root.as_deref(), &mut record, &cancelled) };
        let code = if interrupted() { 130 } else if expired() { 143 } else { i32::from(result.is_err()) };
        if let Some(mut record) = record {
            if let Err(error) = &result { record.copy(format!("{error}\n").as_bytes()); }
            record.finish(code);
        }
        if code > 1 { eprintln!("{}", cancellation()); Ok(code) } else { result.map(|()| code) }
    }) {
        Ok(code) => code,
        Err(error) => { eprintln!("{error}"); 1 }
    })
}
