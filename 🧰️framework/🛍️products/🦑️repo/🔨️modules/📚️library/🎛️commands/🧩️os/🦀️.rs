//! 💻️ Native `os` and `semio` workspace commands: headless OS studio run and the `.semio` file processor.
//! @see 🧫️fixtures/🔣️.json (language-agnostic cases, expected output taken from the retired TypeScript implementation)

use std::path::Path;

/// 🗣️ One message in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub de: String,
}

impl Text {
    pub fn new(en: impl Into<String>, de: impl Into<String>) -> Self { Self { en: en.into(), de: de.into() } }

    /// 🖨️ Renders one language, or both when none was selected.
    pub fn render(&self, language: Option<&str>) -> String {
        match language { Some("en") => self.en.clone(), Some("de") => self.de.clone(), _ => format!("{} / {}", self.en, self.de) }
    }
}

#[path = "🧭️arguments/🦀️.rs"]
pub mod arguments;
#[path = "🚪️cargo-gate/🦀️.rs"]
pub mod gate;
#[path = "👁️watch/🦀️.rs"]
pub mod watch;
#[path = "🔎️locator/🦀️.rs"]
pub mod locator;

pub use gate::{CargoCall, CargoGate, RepoCargoGate};
pub use locator::RegistryWatcher;
pub use watch::WatcherLocator;

const POLICY: &str = "🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/🎚️config/🏛️host-driver-policy.json";

/// 🌐️ What a command run needs from its process.
pub struct Context<'a> {
    pub root: &'a Path,
    pub language: Option<&'a str>,
    pub cancelled: &'a dyn Fn() -> bool,
}

fn fail(context: &Context<'_>, tag: &str, text: &Text) -> i32 {
    eprintln!("[{tag}] {}", text.render(context.language));
    1
}

fn status(context: &Context<'_>, tag: &str, arguments: &[String], code: i32) -> i32 {
    if code == 0 { return 0; }
    fail(context, tag, &Text::new(format!("cargo {} exited with status {code}", arguments.join(" ")), format!("cargo {} endete mit Status {code}", arguments.join(" "))))
}

fn run_watch(context: &Context<'_>, gate: &dyn CargoGate, locator: &dyn WatcherLocator, rest: &[String], runner_arguments: &[String], environment: &[(String, String)]) -> Result<(), Text> {
    let bundle = arguments::watch_bundle(rest, context.root)?;
    let executable = gate::build_runner(gate, context.root, environment, context.cancelled)?;
    if (context.cancelled)() { return Ok(()); }
    let watcher = locator.locate()?;
    watch::supervise(&watch::Watch { watcher: &watcher, executable: &executable, bundle: &bundle, directory: context.root, arguments: runner_arguments, environment }, context.cancelled)
}

/// 🕸️ `os run <bundle>.studio`: computes a workflow without a UI, once or supervised by the resident watcher.
pub fn run_os(context: &Context<'_>, gate: &dyn CargoGate, locator: &dyn WatcherLocator, segments: &[String]) -> i32 {
    let tag = "os";
    if segments.first().map(String::as_str) != Some("run") {
        let name = segments.first().map_or_else(|| "undefined".to_owned(), |word| serde_json::Value::String(word.clone()).to_string());
        return fail(context, tag, &Text::new(format!("unknown subcommand {name}"), format!("unbekannter Unterbefehl {name}")));
    }
    let rest = &segments[1..];
    if let Err(error) = arguments::validate(rest) { return fail(context, tag, &error); }
    let policy = context.root.join(POLICY);
    let runner_arguments = arguments::with_policy(rest, &policy.to_string_lossy());
    let environment = vec![("SEMIO_REPO_ROOT".to_owned(), context.root.to_string_lossy().into_owned())];
    if arguments::has_flag(rest, "--watch") {
        return match run_watch(context, gate, locator, rest, &runner_arguments, &environment) { Ok(()) => 0, Err(error) => fail(context, tag, &error) };
    }
    let cargo: Vec<String> = ["run", "-p", "semio-os-run", "--"].iter().map(|word| (*word).to_owned()).chain(runner_arguments).collect();
    match gate.run(&CargoCall { arguments: cargo.clone(), environment, directory: context.root.to_path_buf(), capture: false }, context.cancelled) {
        Ok(outcome) => status(context, tag, &cargo, outcome.code),
        Err(error) => fail(context, tag, &error),
    }
}

/// 🧬 `semio inspect|verify|open|convert <path>`: the universal `.semio` file processor.
pub fn run_semio(context: &Context<'_>, gate: &dyn CargoGate, segments: &[String]) -> i32 {
    let tag = "semio";
    if segments.is_empty() {
        return fail(context, tag, &Text::new("usage: repo semio <inspect|verify|open|convert> <path>", "Verwendung: repo semio <inspect|verify|open|convert> <Pfad>"));
    }
    let cargo: Vec<String> = ["run", "-p", "semio-os-kernel", "--features", "native-bin", "--bin", "semio", "--"].iter().map(|word| (*word).to_owned()).chain(segments.iter().cloned()).collect();
    match gate.run(&CargoCall { arguments: cargo.clone(), environment: Vec::new(), directory: context.root.to_path_buf(), capture: false }, context.cancelled) {
        Ok(outcome) => status(context, tag, &cargo, outcome.code),
        Err(error) => fail(context, tag, &error),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
