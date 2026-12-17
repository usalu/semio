//! 🛫️ The pre-launch check: `repo prelaunch <project>...` runs `cargo check --keep-going` over the closure of the launched projects through the repo cargo path (unit cache, capacity admission), reports every rustc diagnostic with progress and cancellation and exits with the outcome code before any slow build or launch starts.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛫️prelaunch/🧬️schema/🔣️.json

use semio_framework_repo_cli_launcher_context as version;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

/// 🏷️ The verb of a check process, by which the daemon waits for its exit before it starts anything else of a launch.
pub const GATE_VERB: &str = "prelaunch";

/// 🌐️ The languages of the check texts; no language is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language { En, De }

/// 🔤️ The text keys of the check, one entry per key of the schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text { Title, Progress, Broken, Clean, Cancelled, Unavailable, Empty }

impl Text {
    pub const ALL: [(Text, &'static str); 7] = [(Text::Title, "title"), (Text::Progress, "progress"), (Text::Broken, "broken"), (Text::Clean, "clean"), (Text::Cancelled, "cancelled"), (Text::Unavailable, "unavailable"), (Text::Empty, "empty")];

    /// 📖️ The template of one key in one language.
    pub fn template(self, language: Language) -> &'static str {
        match (self, language) {
            (Text::Title, Language::En) => "Checking before launch",
            (Text::Title, Language::De) => "Prüfung vor dem Start",
            (Text::Progress, Language::En) => "{done} of {total} crates checked, {errors} errors",
            (Text::Progress, Language::De) => "{done} von {total} Crates geprüft, {errors} Fehler",
            (Text::Broken, Language::En) => "Launch stopped: {errors} errors in {crates} crates",
            (Text::Broken, Language::De) => "Start abgebrochen: {errors} Fehler in {crates} Crates",
            (Text::Clean, Language::En) => "Closure compiles, launching",
            (Text::Clean, Language::De) => "Abhängigkeiten kompilieren, Start läuft",
            (Text::Cancelled, Language::En) => "Check cancelled, nothing launched",
            (Text::Cancelled, Language::De) => "Prüfung abgebrochen, nichts gestartet",
            (Text::Unavailable, Language::En) => "Check unavailable: {reason}",
            (Text::Unavailable, Language::De) => "Prüfung nicht verfügbar: {reason}",
            (Text::Empty, Language::En) => "No Rust packages in {target}, nothing to check",
            (Text::Empty, Language::De) => "Keine Rust-Pakete in {target}, nichts zu prüfen",
        }
    }

    /// 🧩️ Fills the named placeholders of the template.
    pub fn render(self, language: Language, arguments: &[(&str, String)]) -> String {
        arguments.iter().fold(self.template(language).to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
    }
}

/// 🚦️ How a check ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome { Clean, Broken, Cancelled, Unavailable }

impl Outcome {
    /// 🔢️ The exit code the check process reports, so a launch that requires it never starts on anything but `Clean`.
    pub fn exit_code(self) -> i32 {
        match self { Outcome::Clean => 0, Outcome::Broken => 1, Outcome::Cancelled => 130, Outcome::Unavailable => 75 }
    }

    /// 🏷️ The schema name of the outcome.
    pub fn name(self) -> &'static str {
        match self { Outcome::Clean => "clean", Outcome::Broken => "broken", Outcome::Cancelled => "cancelled", Outcome::Unavailable => "unavailable" }
    }
}

/// 🩺️ One rustc diagnostic with the crate that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub crate_name: String,
    pub code: Option<String>,
    pub error: bool,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub message: String,
    pub rendered: Option<String>,
}

/// 📈️ What has been checked so far.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress { pub crates_done: u32, pub crates_total: u32, pub errors: u32 }

/// 🧾️ The result of one check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report { pub outcome: Outcome, pub diagnostics: Vec<Diagnostic>, pub progress: Progress }

impl Report {
    fn empty(outcome: Outcome) -> Self {
        Self { outcome, diagnostics: Vec::new(), progress: Progress::default() }
    }

    /// 🧮️ The crates that carry at least one error, in first-seen order.
    pub fn broken_crates(&self) -> Vec<&str> {
        let mut crates: Vec<&str> = Vec::new();
        for diagnostic in self.diagnostics.iter().filter(|diagnostic| diagnostic.error) {
            if !crates.contains(&diagnostic.crate_name.as_str()) { crates.push(&diagnostic.crate_name); }
        }
        crates
    }

    /// 🖨️ Lists every diagnostic grouped by crate, then the one-line verdict in the chosen language.
    pub fn render(&self, language: Language, reason: &str) -> String {
        let mut out = String::new();
        for name in self.broken_crates() {
            out.push_str(&format!("{name}\n"));
            for diagnostic in self.diagnostics.iter().filter(|diagnostic| diagnostic.error && diagnostic.crate_name == name) {
                let at = match (&diagnostic.file, diagnostic.line) { (Some(file), Some(line)) => format!("{file}:{line}"), (Some(file), None) => file.clone(), _ => String::new() };
                out.push_str(&format!("  {} {} {}\n", diagnostic.code.as_deref().unwrap_or("error"), at, diagnostic.message));
            }
        }
        let verdict = match self.outcome {
            Outcome::Clean => Text::Clean.render(language, &[]),
            Outcome::Broken => Text::Broken.render(language, &[("errors", self.progress.errors.to_string()), ("crates", self.broken_crates().len().to_string())]),
            Outcome::Cancelled => Text::Cancelled.render(language, &[]),
            Outcome::Unavailable => Text::Unavailable.render(language, &[("reason", reason.to_owned())]),
        };
        out.push_str(&verdict);
        out
    }
}

fn crate_of(message: &serde_json::Value) -> String {
    message["target"]["name"].as_str().map(str::to_owned).or_else(|| {
        let id = message["package_id"].as_str()?;
        let tail = id.rsplit_once('#').map_or(id, |(_, tail)| tail);
        Some(tail.split_once('@').map_or_else(|| id.trim_end_matches(['/', '#']).rsplit('/').next().unwrap_or(id), |(name, _)| name).to_owned())
    }).unwrap_or_default()
}

fn diagnostic_of(line: &serde_json::Value) -> Option<Diagnostic> {
    let message = &line["message"];
    let level = message["level"].as_str()?;
    if level != "error" && level != "warning" { return None; }
    let span = message["spans"].as_array().and_then(|spans| spans.iter().find(|span| span["is_primary"].as_bool() == Some(true)));
    Some(Diagnostic {
        crate_name: crate_of(line),
        code: message["code"]["code"].as_str().map(str::to_owned),
        error: level == "error",
        file: span.and_then(|span| span["file_name"].as_str()).map(str::to_owned),
        line: span.and_then(|span| span["line_start"].as_u64()).map(|line| line as u32),
        column: span.and_then(|span| span["column_start"].as_u64()).map(|column| column as u32),
        message: message["message"].as_str().unwrap_or_default().to_owned(),
        rendered: message["rendered"].as_str().map(str::to_owned),
    })
}

/// 🏃️ Consumes the `--message-format=json` lines of one cargo check, reports progress after every finished crate and stops at once when cancelled; a stream that ends before `build-finished` is `Unavailable`.
pub fn run(lines: impl IntoIterator<Item = String>, crates_total: u32, cancelled: impl Fn() -> bool, mut progress: impl FnMut(&Progress)) -> Report {
    let mut report = Report { outcome: Outcome::Unavailable, diagnostics: Vec::new(), progress: Progress { crates_done: 0, crates_total, errors: 0 } };
    for line in lines {
        if cancelled() { report.outcome = Outcome::Cancelled; return report; }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
        match value["reason"].as_str() {
            Some("compiler-message") => if let Some(diagnostic) = diagnostic_of(&value) {
                if diagnostic.error { report.progress.errors += 1; }
                report.diagnostics.push(diagnostic);
                progress(&report.progress);
            },
            Some("compiler-artifact") => { report.progress.crates_done += 1; progress(&report.progress); }
            Some("build-finished") => {
                report.outcome = if value["success"].as_bool() == Some(true) && report.progress.errors == 0 { Outcome::Clean } else { Outcome::Broken };
                return report;
            }
            _ => {}
        }
    }
    report
}

fn quoted(line: &str, key: &str) -> Option<String> {
    let rest = line.trim().strip_prefix(key)?.trim_start().strip_prefix('=')?.trim();
    Some(rest.strip_prefix('"')?.split('"').next()?.to_owned())
}

fn index_of(root: &Path) -> Arc<Vec<(String, String)>> {
    static CACHE: Mutex<Option<HashMap<PathBuf, (Option<SystemTime>, Arc<Vec<(String, String)>>)>>> = Mutex::new(None);
    let manifest = root.join("Cargo.toml");
    let stamp = std::fs::metadata(&manifest).and_then(|meta| meta.modified()).ok();
    let mut cache = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some((_, index)) = cache.get(root).filter(|(known, _)| *known == stamp) { return Arc::clone(index); }
    let workspace = std::fs::read_to_string(&manifest).unwrap_or_default();
    let members = workspace.lines().filter_map(|line| line.trim().trim_end_matches(',').strip_prefix('"').and_then(|rest| rest.strip_suffix('"'))).filter(|member| member.contains('/'));
    let mut index = Vec::new();
    for member in members {
        let Ok(text) = std::fs::read_to_string(root.join(member).join("Cargo.toml")) else { continue };
        let Some(name) = text.lines().find_map(|line| quoted(line, "name")) else { continue };
        index.push((text.lines().find_map(|line| quoted(line, "id")).unwrap_or_default(), name));
    }
    let index = Arc::new(index);
    cache.insert(root.to_path_buf(), (stamp, Arc::clone(&index)));
    index
}

/// 🗺️ The Cargo packages of a launch target: the members of the workspace whose `package.metadata.semio.id` or package name is the target's project id.
pub fn packages_of(root: &Path, project: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (id, name) in index_of(root).iter() {
        if (name == project || id == project) && !found.contains(name) { found.push(name.clone()); }
    }
    found
}

/// 🧱️ The `repo cargo` arguments of the check over the closure of the packages.
pub fn check_arguments(configuration: &str, packages: &[String]) -> Vec<String> {
    let mut arguments: Vec<String> = ["cargo", "--store=shared"].iter().map(|word| (*word).to_owned()).collect();
    arguments.push(format!("--configuration={configuration}"));
    arguments.extend(["--", "check", "--keep-going", "--tests", "--message-format=json"].iter().map(|word| (*word).to_owned()));
    for package in packages { arguments.extend(["-p".to_owned(), package.clone()]); }
    arguments
}

/// 📋️ The parsed words of `repo prelaunch`: the projects, the configuration and the language when one is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request { pub projects: Vec<String>, pub configuration: String, pub language: Option<Language> }

/// 🔍️ Reads the words after the global prefix; `None` when the command is not `prelaunch`, `Err` for an unknown option.
pub fn read_request(argv: &[String], environment: Option<&str>) -> Option<Result<Request, String>> {
    let mut words = argv.iter().map(String::as_str);
    let mut language = environment.map(str::to_owned);
    let mut configuration = "prototype".to_owned();
    let mut projects = Vec::new();
    let mut seen = false;
    let mut ended = false;
    while let Some(word) = words.next() {
        if ended { projects.push(word.to_owned()); continue; }
        let (key, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        match key {
            "--language" | "--repo" | "--tool" | "--workers" | "--graph-policy" | "--agent" => {
                let Some(value) = value.or_else(|| words.next()) else { return Some(Err(format!("{key} needs a value / {key} braucht einen Wert"))) };
                if key == "--language" { language = Some(value.to_owned()); }
            }
            "--configuration" | "-c" if seen => {
                let Some(value) = value.or_else(|| words.next()) else { return Some(Err(format!("{key} needs a value / {key} braucht einen Wert"))) };
                configuration = value.to_owned();
            }
            "prelaunch" if !seen => seen = true,
            "--" if seen => ended = true,
            _ if !seen => return None,
            _ if key.starts_with('-') => return Some(Err(format!("Unknown option {key} / Unbekannte Option {key}"))),
            _ => projects.push(word.to_owned()),
        }
    }
    if !seen { return None; }
    let language = language.as_deref().and_then(|name| match name { "en" => Some(Language::En), "de" => Some(Language::De), _ => None });
    Some(Ok(Request { projects, configuration, language }))
}

fn announce(languages: &[Language], progress: &Progress) {
    let total = if progress.crates_total == 0 { "?".to_owned() } else { progress.crates_total.to_string() };
    let line: Vec<String> = languages.iter().map(|language| Text::Progress.render(*language, &[("done", progress.crates_done.to_string()), ("total", total.clone()), ("errors", progress.errors.to_string())])).collect();
    eprintln!("{}", line.join(" / "));
}

const CHILD_POLL: Duration = Duration::from_millis(20);

fn run_child(mut command: Command, cancelled: &dyn Fn() -> bool, progress: impl FnMut(&Progress)) -> io::Result<(Report, String)> {
    if cancelled() { return Ok((Report::empty(Outcome::Cancelled), String::new())); }
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn()?;
    let stdout = child.stdout.take().expect("piped Cargo stdout");
    let (sender, receiver) = mpsc::sync_channel(16);
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        for line in reader.by_ref().lines() {
            if sender.send(line).is_err() { break; }
        }
        let _ = io::copy(&mut reader, &mut io::sink());
    });

    let mut read_error = None;
    let lines = std::iter::from_fn(|| loop {
        if cancelled() { return None; }
        match receiver.recv_timeout(CHILD_POLL) {
            Ok(Ok(line)) => return Some(line),
            Ok(Err(error)) => { read_error = Some(error); return None; }
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    });
    let mut report = run(lines, 0, cancelled, progress);
    drop(receiver);
    let status = loop {
        if report.outcome == Outcome::Cancelled || cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            report.outcome = Outcome::Cancelled;
            return Ok((report, String::new()));
        }
        match child.try_wait() {
            Ok(None) => thread::sleep(CHILD_POLL),
            Ok(Some(status)) => break status,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        }
    };

    let mut reason = String::new();
    report.outcome = if status.code() == Some(Outcome::Cancelled.exit_code()) {
        Outcome::Cancelled
    } else if report.progress.errors > 0 {
        Outcome::Broken
    } else if status.success() && read_error.is_none() && report.outcome == Outcome::Clean {
        Outcome::Clean
    } else {
        reason = format!("cargo check: {status}");
        if let Some(error) = read_error { reason.push_str(&format!(" ({error})")); }
        Outcome::Unavailable
    };
    Ok((report, reason))
}

/// 🏁️ Checks the closure of the projects under `root`: exits 0 when it compiles, 1 when it does not, 130 when cancelled and 75 when the check could not run.
pub fn check(root: &Path, request: &Request, cancelled: &(dyn Fn() -> bool + Sync)) -> i32 {
    let spoken = request.language.map_or_else(|| vec![Language::En, Language::De], |language| vec![language]);
    let unavailable = |reason: &str| {
        let report = Report::empty(Outcome::Unavailable);
        for language in &spoken { eprintln!("{}", report.render(*language, reason)); }
        Outcome::Unavailable.exit_code()
    };
    if cancelled() {
        for language in &spoken { println!("{}", Text::Cancelled.template(*language)); }
        return Outcome::Cancelled.exit_code();
    }
    let mut packages: Vec<String> = Vec::new();
    for project in &request.projects {
        let found = packages_of(root, project);
        if found.is_empty() {
            for language in &spoken { eprintln!("{}", Text::Empty.render(*language, &[("target", project.clone())])); }
        }
        for package in found { if !packages.contains(&package) { packages.push(package); } }
    }
    if request.projects.is_empty() { return unavailable("<project>"); }
    if packages.is_empty() { return Outcome::Clean.exit_code(); }
    let executable = match std::env::current_exe() { Ok(executable) => executable, Err(error) => return unavailable(&error.to_string()) };
    let mut command = Command::new(executable);
    command.arg("--repo").arg(root).args(check_arguments(&request.configuration, &packages)).current_dir(root);
    for language in &spoken { eprintln!("{}", Text::Title.template(*language)); }
    let (report, reason) = match run_child(command, cancelled, |progress| announce(&spoken, progress)) {
        Ok(result) => result,
        Err(error) => return unavailable(&error.to_string()),
    };
    let printed: Vec<String> = spoken.iter().map(|language| report.render(*language, &reason)).collect();
    println!("{}", printed.join("\n"));
    report.outcome.exit_code()
}

/// ⌨️ `repo prelaunch <project>... [--configuration=prototype|release] [--language=en|de]`, the native handler of the catalogue operation `prelaunch`.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let environment = std::env::var("SEMIO_LANGUAGE").ok();
    let request = match read_request(argv, environment.as_deref())? {
        Ok(request) => request,
        Err(message) => { eprintln!("{message}"); return Some(2) }
    };
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let interrupt = version::observe_cancellation();
    let cancelled = || interrupt.as_ref().is_some_and(|check| check());
    Some(check(root, &request, &cancelled))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
