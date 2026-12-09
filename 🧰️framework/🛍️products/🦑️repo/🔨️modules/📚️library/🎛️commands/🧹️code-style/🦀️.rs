//! 🧹️ Native `lint` and `format`: each command plans installed tools and runs them with progress and cancellation. `lint` runs the repository
//! lint graph target through `repo` (`lint repo` only reports the graph complete). `format [--check|--write|--all] [paths...]` runs the pinned
//! `prettier` tool of the tool registry: it checks by default and never writes unasked; the default scope is the files the worktree reports as
//! changed (read-only `git status`), `--all` selects and rewrites the whole workspace, `--write` rewrites the selected scope.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🧫️fixtures/🔣️.json (lint vectors recorded from the retired TypeScript command)

use std::path::{Path, PathBuf};

/// 🎯️ The lint graph target that `lint` runs.
pub const LINT_TARGET: &str = "@semio-tech/repo-lib:lint-dependency-direction";

/// 📦️ The most files one formatter invocation receives.
pub const BATCH: usize = 200;

/// 🗣️ One message in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text { pub en: String, pub de: String }

impl Text {
    fn new(en: impl Into<String>, de: impl Into<String>) -> Self { Self { en: en.into(), de: de.into() } }

    /// 🖨️ Renders one language, or both when none was selected.
    pub fn render(&self, language: Option<&str>) -> String {
        match language { Some("en") => self.en.clone(), Some("de") => self.de.clone(), _ => format!("{} / {}", self.en, self.de) }
    }
}

/// 🧭️ The two commands of this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command { Lint, Format }

/// 🚦️ What a validated `lint` invocation does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Complete,
    Run { tool: &'static str, arguments: Vec<String> },
}

/// ✅ Plans `lint` from the segments after its name.
pub fn plan_lint(segments: &[String]) -> Plan {
    if segments.first().is_some_and(|word| word == "repo") { Plan::Complete } else { Plan::Run { tool: "repo", arguments: vec!["run".to_owned(), LINT_TARGET.to_owned()] } }
}

/// 🎯️ Which files `format` looks at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope { Changed, All, Paths(Vec<String>) }

/// 🎨️ What `format` was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatPlan { pub write: bool, pub scope: Scope }

/// ✅ Plans `format`: `--check` (default) never writes, `--write` rewrites the scope, `--all` selects and rewrites the whole workspace.
pub fn plan_format(segments: &[String]) -> Result<FormatPlan, Text> {
    let (mut check, mut write, mut all, mut paths, mut literal) = (false, false, false, Vec::new(), false);
    for word in segments {
        match word.as_str() {
            _ if literal => paths.push(word.clone()),
            "--" => literal = true,
            "--check" => check = true,
            "--write" => write = true,
            "--all" => all = true,
            other if other.starts_with('-') => return Err(Text::new(format!("Unknown format option: {other} (expected --check, --write, --all or paths)"), format!("Unbekannte Format-Option: {other} (erwartet --check, --write, --all oder Pfade)"))),
            _ => paths.push(word.clone()),
        }
    }
    if check && (write || all) { return Err(Text::new("--check cannot be combined with --write or --all", "--check lässt sich nicht mit --write oder --all verbinden")); }
    if all && !paths.is_empty() { return Err(Text::new("--all selects the whole workspace and takes no paths", "--all wählt den ganzen Workspace und nimmt keine Pfade")); }
    let scope = if all { Scope::All } else if paths.is_empty() { Scope::Changed } else { Scope::Paths(paths) };
    Ok(FormatPlan { write: write || all, scope })
}

/// 🔍️ The files a read-only `git status --porcelain=v1 -z --untracked-files=all` reports as present and changed.
pub fn changed_files(status: &[u8], exists: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut files = Vec::new();
    let mut entries = status.split(|byte| *byte == 0).filter(|entry| !entry.is_empty());
    while let Some(entry) = entries.next() {
        if entry.len() < 4 { continue; }
        let (codes, path) = (&entry[..2], String::from_utf8_lossy(&entry[3..]).into_owned());
        if codes.iter().any(|code| matches!(code, b'R' | b'C')) { entries.next(); }
        if codes.contains(&b'D') && !exists(&path) { continue; }
        if exists(&path) && !files.contains(&path) { files.push(path); }
    }
    files
}

/// 🔌 Runs planned tools behind a tool-independent interface; returns exit codes and captured output.
pub trait Runner {
    fn run(&self, tool: &str, arguments: &[String], directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text>;
    fn capture(&self, tool: &str, arguments: &[String], directory: &Path) -> Result<(i32, Vec<u8>), Text>;
}

/// 🚪 Runs `repo` as this very executable, `git` through the registry resolution of the workspace crate and every package tool such as `prettier` through `repo tools exec`.
pub struct RegistryRunner { pub executable: PathBuf }

impl RegistryRunner {
    fn command(&self, tool: &str) -> std::process::Command {
        match tool {
            "repo" => std::process::Command::new(&self.executable),
            "git" => semio_framework_repo_workspace::spawn_command(tool),
            _ => { let mut command = std::process::Command::new(&self.executable); command.args(["tools", "exec", tool, "--"]); command }
        }
    }
}

fn start_failure(tool: &str, error: std::io::Error) -> Text {
    Text::new(format!("Cannot start {tool}: {error}"), format!("{tool} konnte nicht gestartet werden: {error}"))
}

impl Runner for RegistryRunner {
    fn run(&self, tool: &str, arguments: &[String], directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text> {
        let mut child = self.command(tool).args(arguments).current_dir(directory).spawn().map_err(|error| start_failure(tool, error))?;
        loop {
            if let Some(status) = child.try_wait().map_err(|error| start_failure(tool, error))? { return Ok(status.code().unwrap_or(1)); }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); return Ok(130); }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    fn capture(&self, tool: &str, arguments: &[String], directory: &Path) -> Result<(i32, Vec<u8>), Text> {
        let output = self.command(tool).args(arguments).current_dir(directory).stderr(std::process::Stdio::inherit()).output().map_err(|error| start_failure(tool, error))?;
        Ok((output.status.code().unwrap_or(1), output.stdout))
    }
}

fn failure(label: &str, language: Option<&str>, text: Text) -> i32 { eprintln!("[{label}] {}", text.render(language)); 1 }

/// ▶️ Runs `lint` and returns the process exit code: 0 on success, 130 when cancelled, 1 when the tool fails.
pub fn run_lint(root: &Path, language: Option<&str>, segments: &[String], runner: &dyn Runner, cancelled: &dyn Fn() -> bool) -> i32 {
    match plan_lint(segments) {
        Plan::Complete => { println!("[lint] Completed the repository lint graph."); 0 }
        Plan::Run { tool, arguments } => {
            let words = format!("{tool} {}", arguments.join(" "));
            eprintln!("[lint] {} (Ctrl+C)", Text::new(format!("running {words}"), format!("{words} läuft")).render(language));
            match runner.run(tool, &arguments, root, cancelled) {
                Ok(code @ (0 | 130)) => code,
                Ok(code) => failure("lint", language, Text::new(format!("{words} exited with status {code}"), format!("{words} endete mit Status {code}"))),
                Err(error) => failure("lint", language, error),
            }
        }
    }
}

/// ▶️ Runs `format` and returns the process exit code: 0 when every selected file is formatted (or was rewritten), 1 on drift or a tool failure, 130 when cancelled.
pub fn run_format(root: &Path, language: Option<&str>, segments: &[String], runner: &dyn Runner, cancelled: &dyn Fn() -> bool) -> i32 {
    let plan = match plan_format(segments) { Ok(plan) => plan, Err(error) => return failure("format", language, error) };
    let files = match &plan.scope {
        Scope::All => vec![".".to_owned()],
        Scope::Paths(paths) => paths.clone(),
        Scope::Changed => {
            let arguments = ["status", "--porcelain=v1", "-z", "--untracked-files=all"].map(str::to_owned);
            match runner.capture("git", &arguments, root) {
                Ok((0, output)) => changed_files(&output, &|path| root.join(path).is_file()),
                Ok((code, _)) => return failure("format", language, Text::new(format!("git status exited with status {code}"), format!("git status endete mit Status {code}"))),
                Err(error) => return failure("format", language, error),
            }
        }
    };
    if files.is_empty() {
        println!("[format] {}", Text::new("no changed files to format", "keine geänderten Dateien zu formatieren").render(language));
        return 0;
    }
    let mode = if plan.write { "--write" } else { "--check" };
    let mut result = 0;
    for (index, batch) in files.chunks(BATCH).enumerate() {
        let arguments: Vec<String> = [mode, "--ignore-unknown"].into_iter().map(str::to_owned).chain(batch.iter().cloned()).collect();
        let first = index * BATCH + 1;
        let (en, de) = (format!("prettier {mode} on files {first}-{} of {}", first + batch.len() - 1, files.len()), format!("prettier {mode} für Dateien {first}-{} von {}", first + batch.len() - 1, files.len()));
        eprintln!("[format] {} (Ctrl+C)", Text::new(en, de).render(language));
        match runner.run("prettier", &arguments, root, cancelled) {
            Ok(0) => {}
            Ok(130) => return 130,
            Ok(code) => {
                result = 1;
                let message = if plan.write { Text::new(format!("prettier exited with status {code}"), format!("prettier endete mit Status {code}")) } else { Text::new(format!("prettier found files that are not formatted (status {code}); run repo format --write to rewrite them"), format!("prettier fand nicht formatierte Dateien (Status {code}); mit repo format --write umschreiben")) };
                eprintln!("[format] {}", message.render(language));
            }
            Err(error) => return failure("format", language, error),
        }
        if cancelled() { return 130; }
    }
    result
}

/// ▶️ Runs one command of this crate.
pub fn run(command: Command, root: &Path, language: Option<&str>, segments: &[String], runner: &dyn Runner, cancelled: &dyn Fn() -> bool) -> i32 {
    match command {
        Command::Lint => run_lint(root, language, segments, runner, cancelled),
        Command::Format => run_format(root, language, segments, runner, cancelled),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
