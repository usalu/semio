//! 🛠️ Native `cpp [setup|configure|build|test|all]` router. It admits exactly one closed command and the build mode, answers `all`
//! itself and hands every other command to the native CMake owner script that holds the compiler, tool and product custody.
//! @see 🧫️fixtures/🔣️.json (cases whose expectations were produced by the retired TypeScript router)

use std::path::{Path, PathBuf};

/// 🗣️ One message in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub de: String,
}

impl Text {
    fn new(en: impl Into<String>, de: impl Into<String>) -> Self { Self { en: en.into(), de: de.into() } }

    /// 🖨️ Renders one language, or both when none was selected.
    pub fn render(&self, language: Option<&str>) -> String {
        match language { Some("en") => self.en.clone(), Some("de") => self.de.clone(), _ => format!("{} / {}", self.en, self.de) }
    }
}

/// 🧭️ The closed command taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command { All, Setup, Configure, Build, Test, Custody, TestToolchain }

impl Command {
    /// 🏷️ The word the owner script receives.
    pub fn word(self) -> &'static str {
        match self { Self::All => "all", Self::Setup => "setup", Self::Configure => "configure", Self::Build => "build", Self::Test => "test", Self::Custody => "custody", Self::TestToolchain => "test-toolchain" }
    }
}

/// 🚦️ What a validated invocation does.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    Complete { mode: String },
    Delegate { command: Command, mode: String },
}

/// 🎚️ Selects one build mode without aliases.
pub fn read_mode(value: Option<&str>) -> Result<String, Text> {
    match value.unwrap_or("prototype") {
        mode @ ("prototype" | "release") => Ok(mode.to_owned()),
        _ => Err(Text::new("Build mode must be prototype or release", "Der Build-Modus muss prototype oder release sein")),
    }
}

/// ✅ Admits the segments after `cpp` and the mode selected by the environment.
pub fn plan(segments: &[String], mode: Option<&str>) -> Result<Plan, Text> {
    let (command, rest) = segments.split_first().map_or(("all", &[][..]), |(word, rest)| (word.as_str(), rest));
    if !rest.is_empty() {
        return Err(Text::new("CMake accepts exact host preset and Original mode only", "CMake akzeptiert nur das exakte Host-Preset und den Original-Modus"));
    }
    let mode = read_mode(mode)?;
    let command = match command {
        "all" => return Ok(Plan::Complete { mode }),
        "setup" => Command::Setup, "configure" => Command::Configure, "build" => Command::Build, "test" => Command::Test,
        "custody" => Command::Custody, "test-toolchain" => Command::TestToolchain,
        _ => return Err(Text::new("Closed CMake command required", "Geschlossener CMake-Befehl erforderlich")),
    };
    Ok(Plan::Delegate { command, mode })
}

/// 📜️ The owner script of the CMake native graph.
pub const OWNER: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛠️cmake/📜️script.ts";

/// 🚀️ The invocation that runs the owner script: this executable, the script, then `cpp <command>`.
pub fn owner_arguments(root: &Path, command: Command) -> Vec<String> {
    vec![root.join(OWNER).to_string_lossy().into_owned(), "cpp".to_owned(), command.word().to_owned()]
}

/// 🔌 Runs the owner script behind a tool-independent interface; returns its exit code.
pub trait Owner {
    fn run(&self, arguments: &[String], mode: &str, cancelled: &dyn Fn() -> bool) -> Result<i32, Text>;
}

/// 🚪 Runs the owner through this very executable so its script route admits the invocation.
pub struct SelfOwner {
    pub executable: PathBuf,
    pub directory: PathBuf,
}

impl Owner for SelfOwner {
    fn run(&self, arguments: &[String], mode: &str, cancelled: &dyn Fn() -> bool) -> Result<i32, Text> {
        let failure = |error: std::io::Error| Text::new(format!("Cannot start the CMake owner: {error}"), format!("Der CMake-Eigentümer konnte nicht gestartet werden: {error}"));
        let mut child = std::process::Command::new(&self.executable).args(arguments).current_dir(&self.directory).env("SEMIO_BUILD_MODE", mode).spawn().map_err(failure)?;
        loop {
            if let Some(status) = child.try_wait().map_err(failure)? { return Ok(status.code().unwrap_or(1)); }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); return Ok(130); }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }
}

/// ▶️ Runs `cpp` and returns the process exit code.
pub fn run(root: &Path, language: Option<&str>, mode: Option<&str>, segments: &[String], owner: &dyn Owner, cancelled: &dyn Fn() -> bool) -> i32 {
    let fail = |text: &Text| { eprintln!("[cpp] {}", text.render(language)); 1 };
    match plan(segments, mode) {
        Err(error) => fail(&error),
        Ok(Plan::Complete { mode }) => { println!("[cpp] Completed the {mode} native graph"); 0 }
        Ok(Plan::Delegate { command, mode }) => match owner.run(&owner_arguments(root, command), &mode, cancelled) {
            Ok(0) => 0,
            Ok(code) => fail(&Text::new(format!("cpp {} exited with status {code}", command.word()), format!("cpp {} endete mit Status {code}", command.word()))),
            Err(error) => fail(&error),
        },
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
