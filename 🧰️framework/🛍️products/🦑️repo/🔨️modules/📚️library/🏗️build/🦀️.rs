//! 🏗️ Native `build [canvas fonts|storybook|assets|repo-cli|repo-server]`: the closed slice router of the workspace build. A target slice runs
//! `repo run <target> --configuration=<mode>` and `canvas fonts` and `storybook` run in the TypeScript owner that holds their custody.
//! @see 🎯️targets/🧬️schema/🔣️.json
//! @see 🧪️tests/🧫️fixtures/🔣️.json (vectors checked against the retired TypeScript router)

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static TARGETS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🎯️targets/🧬️schema/🔣️.json")).expect("build target schema"));

/// 📜️ The TypeScript owner of the slices that keep their TypeScript custody.
pub const OWNER: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📜️script.ts";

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

/// 🚦️ What a validated invocation does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Complete { mode: String },
    Owner { slice: &'static str, mode: String },
    Run { target: String, mode: String, rest: Vec<String> },
}

/// 🎚️ Selects one build mode without aliases; an unset mode is the prototype.
pub fn read_mode(value: Option<&str>) -> Result<String, Text> {
    match value.unwrap_or("prototype") {
        mode @ ("prototype" | "release") => Ok(mode.to_owned()),
        _ => Err(Text::new("Build mode must be prototype or release", "Der Build-Modus muss prototype oder release sein")),
    }
}

/// 🎯️ Selects one canonical build leaf from the closed authored contract.
pub fn canonical_target(slice: &str) -> Option<&'static str> {
    TARGETS["$defs"]["Targets"]["properties"].get(slice).and_then(|row| row["const"].as_str())
}

/// ✅ Admits the segments after `build` and the mode selected by the environment.
pub fn plan(segments: &[String], mode: Option<&str>) -> Result<Plan, Text> {
    let mode = read_mode(mode)?;
    let Some((slice, rest)) = segments.split_first() else { return Ok(Plan::Complete { mode }) };
    match slice.as_str() {
        "canvas" if segments.len() == 2 && segments[1] == "fonts" => Ok(Plan::Owner { slice: "canvas", mode }),
        "canvas" => Err(Text::new("Expected build canvas fonts", "Erwartet: build canvas fonts")),
        "storybook" if segments.len() == 1 => Ok(Plan::Owner { slice: "storybook", mode }),
        "storybook" => Err(Text::new("Storybook build accepts only its declared intent", "Der Storybook-Build akzeptiert nur seine deklarierte Absicht")),
        other => canonical_target(other)
            .map(|target| Plan::Run { target: target.to_owned(), mode, rest: rest.to_vec() })
            .ok_or_else(|| Text::new(format!("Unknown build slice: {other}"), format!("Unbekannter Build-Teil: {other}"))),
    }
}

/// 🚀️ The arguments of the `run` operation for a target slice.
pub fn run_arguments(target: &str, mode: &str, rest: &[String]) -> Vec<String> {
    let mut arguments = vec!["run".to_owned(), target.to_owned(), format!("--configuration={mode}")];
    if !rest.is_empty() { arguments.push("--".to_owned()); arguments.extend_from_slice(rest); }
    arguments
}

/// 🚀️ The arguments that run a slice in the TypeScript owner: the owner script, `build`, then the slice words.
pub fn owner_arguments(root: &Path, slice: &str) -> Vec<String> {
    let mut arguments = vec![root.join(OWNER).to_string_lossy().into_owned(), "build".to_owned(), slice.to_owned()];
    if slice == "canvas" { arguments.push("fonts".to_owned()); }
    arguments
}

/// 🔌 Runs this executable behind a tool-independent interface; returns its exit code.
pub trait Runner {
    fn run(&self, arguments: &[String], mode: &str, directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text>;
}

/// 🚪 Runs this very executable so the operation and the script route admit the invocation.
pub struct SelfRunner { pub executable: PathBuf }

impl Runner for SelfRunner {
    fn run(&self, arguments: &[String], mode: &str, directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text> {
        let failure = |error: std::io::Error| Text::new(format!("Cannot start the build owner: {error}"), format!("Der Build-Eigentümer konnte nicht gestartet werden: {error}"));
        let mut child = semio_framework_repo_workspace::spawn_command(&self.executable.to_string_lossy()).args(arguments).current_dir(directory).env("SEMIO_BUILD_MODE", mode).spawn().map_err(failure)?;
        loop {
            if let Some(status) = child.try_wait().map_err(failure)? { return Ok(status.code().unwrap_or(1)); }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); return Ok(130); }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }
}

/// ▶️ Runs `build` and returns the process exit code.
pub fn run(root: &Path, language: Option<&str>, mode: Option<&str>, segments: &[String], runner: &dyn Runner, cancelled: &dyn Fn() -> bool) -> i32 {
    let fail = |text: &Text| { eprintln!("[build] {}", text.render(language)); 1 };
    let execute = |arguments: Vec<String>, mode: &str, label: &str| {
        eprintln!("[build] {} (Ctrl+C)", Text::new(format!("running {label}"), format!("{label} läuft")).render(language));
        match runner.run(&arguments, mode, root, cancelled) {
            Ok(0) => 0,
            Ok(130) => 130,
            Ok(code) => fail(&Text::new(format!("{label} exited with status {code}"), format!("{label} endete mit Status {code}"))),
            Err(error) => fail(&error),
        }
    };
    match plan(segments, mode) {
        Err(error) => fail(&error),
        Ok(Plan::Complete { mode }) => { println!("[build] Completed the {mode} workspace build graph."); 0 }
        Ok(Plan::Owner { slice, mode }) => execute(owner_arguments(root, slice), &mode, &format!("build {slice}")),
        Ok(Plan::Run { target, mode, rest }) => execute(run_arguments(&target, &mode, &rest), &mode, &format!("run {target}")),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
