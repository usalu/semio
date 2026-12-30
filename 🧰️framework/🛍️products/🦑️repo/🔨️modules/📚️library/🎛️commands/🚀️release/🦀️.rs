//! 🚀️ Native `publish`, `components` and `release`. Each command validates its arguments exactly like the retired TypeScript fronts, plans the
//! owning graph target and runs it through `repo run` with progress and cancellation. `publish` maps its slice to the target that builds the
//! checksummed local deliverable; `components` and `release` start the target of the TypeScript build driver (descriptor emission, Cargo component
//! passes, transpile, `wasm-opt`, module probes), which stays the owner of those passes: its jco module rewriting is the only reach of the
//! TypeScript compiler. `--dry-run` prints the plan and starts nothing.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🧫️fixtures/🔣️.json (vectors recorded from the retired TypeScript fronts)
//! @see 🧪️tests/🔣️.json (iteration routing cases shared with the TypeScript law)

use std::path::Path;

pub use semio_framework_repo_command_code_style::{RegistryRunner, Runner, Text};

/// 🧪️ The flag that prints the plan and starts nothing.
pub const DRY_RUN: &str = "--dry-run";

/// 🎯️ The graph target that owns the `components` driver.
pub const COMPONENTS_TARGET: &str = "workspace:components";

/// 🎯️ The graph target that owns the `release` driver.
pub const RELEASE_TARGET: &str = "workspace:release";

/// 📦️ Every publish slice and the target that builds its local deliverable; nothing uploads or pushes.
pub const PUBLISH_SLICES: [(&str, &str); 2] = [("os-hub", "os-hub:publish"), ("os-mcp", "@semio-tech/framework-os-mcp-rs:publish")];

/// 📖️ The usage line of `components`.
pub const COMPONENTS_USAGE: &str = "components describe <plugin-id…>|--all [--profile release|prototype] [--facet model|browser] [--snapshot-sources|--snapshot-root <absolute-path>] [--minimum-lane-free <bytes>] | components iterate <plugin-id> [--snapshot-sources|--source-snapshot <path>] | components profile-independence [--sample <n>] [--seed <n>]|<plugin-id…> [--snapshot-root <absolute-path>] | components export-model <plugin-id> <crate-path> <existing-output-parent>";

/// 🧭️ The three commands of this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command { Publish, Components, Release }

impl Command {
    /// 🏷️ The command word.
    pub fn label(self) -> &'static str { match self { Self::Publish => "publish", Self::Components => "components", Self::Release => "release" } }
}

/// 🧩️ How a component iteration retains its sources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Snapshot { Fresh, Managed, Path(String) }

/// 🧩️ A valid `components iterate` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Iteration { pub plugin_id: String, pub snapshot: Snapshot }

/// ✅ Parses the arguments after `components iterate`; `None` is a refusal.
pub fn parse_component_iteration(args: &[String]) -> Option<Iteration> {
    let plugin_id = args.first().filter(|word| !word.is_empty() && !word.starts_with('-'))?.clone();
    let option = args.get(1).map(String::as_str);
    match (args.len(), option, args.get(2)) {
        (1, _, _) => Some(Iteration { plugin_id, snapshot: Snapshot::Fresh }),
        (2, Some("--snapshot-sources"), _) => Some(Iteration { plugin_id, snapshot: Snapshot::Managed }),
        (3, Some("--source-snapshot"), Some(path)) if !path.trim().is_empty() && !path.starts_with('-') => Some(Iteration { plugin_id, snapshot: Snapshot::Path(path.clone()) }),
        _ => None,
    }
}

/// 📞️ One tool call of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call { pub tool: &'static str, pub arguments: Vec<String> }

/// 🚦️ What a validated invocation does: an optional provisioning step, then the owning target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan { pub ensure_dependencies: bool, pub call: Call }

fn say(en: impl Into<String>, de: impl Into<String>) -> Text { Text { en: en.into(), de: de.into() } }

fn target(target: &str, forwarded: &[String], owned: bool) -> Plan {
    let streamed = owned.then(|| "--output=stream".to_owned());
    let tail = (!forwarded.is_empty()).then(|| "--".to_owned()).into_iter().chain(forwarded.iter().cloned());
    Plan { ensure_dependencies: owned, call: Call { tool: "repo", arguments: ["run".to_owned(), target.to_owned()].into_iter().chain(streamed).chain(tail).collect() } }
}

/// ✅ Plans one command from the segments after its name, without `--dry-run`.
pub fn plan(command: Command, segments: &[String]) -> Result<Plan, Text> {
    match command {
        Command::Publish => {
            let names = PUBLISH_SLICES.map(|(name, _)| name).join(" | ");
            match segments.first() {
                None => Err(say(format!("usage: repo publish <{names}>"), format!("Verwendung: repo publish <{names}>"))),
                Some(slice) => PUBLISH_SLICES.iter().find(|(name, _)| name == slice).map(|(_, target_name)| target(target_name, &[], false)).ok_or_else(|| say(format!("unknown slice {slice:?}"), format!("unbekannter Bereich {slice:?}"))),
            }
        }
        Command::Components => {
            let admitted = match segments.first().map(String::as_str) {
                Some("describe" | "profile-independence") => true,
                Some("iterate") => parse_component_iteration(&segments[1..]).is_some(),
                Some("export-model") => segments.len() == 4 && segments[1..].iter().all(|word| !word.is_empty() && !word.starts_with('-')),
                _ => false,
            };
            if admitted {
                let mut planned = target(COMPONENTS_TARGET, segments, true);
                if segments.first().is_some_and(|word| word == "export-model") {
                    planned.call.arguments.insert(3, "--configuration=release".to_owned());
                }
                if segments.first().is_some_and(|word| word == "describe") {
                    let profile = segments.iter().position(|word| word == "--profile").and_then(|index| segments.get(index + 1)).map(String::as_str);
                    if let Some(profile @ ("prototype" | "release")) = profile { planned.call.arguments.insert(3, format!("--configuration={profile}")); }
                }
                Ok(planned)
            } else { Err(say(format!("usage: {COMPONENTS_USAGE}"), format!("Verwendung: {COMPONENTS_USAGE}"))) }
        }
        Command::Release if segments.is_empty() => Ok(target(RELEASE_TARGET, &[], true)),
        Command::Release => Err(say(
            "The release driver accepts no arguments; SEMIO_NATIVE_BUILD_GENERATION=fresh selects a cold generation",
            "Der Release-Treiber nimmt keine Argumente an; SEMIO_NATIVE_BUILD_GENERATION=fresh wählt eine kalte Generation",
        )),
    }
}

/// 🔧️ The provisioning call that installs the dependencies of the build drivers.
pub fn provisioning() -> Call { Call { tool: "repo", arguments: ["dependencies", "ensure"].map(str::to_owned).to_vec() } }

fn words(call: &Call) -> String { format!("{} {}", call.tool, call.arguments.join(" ")) }

/// 🖨️ The plan as printed by `--dry-run`: one line per call.
pub fn render_plan(command: Command, plan: &Plan, language: Option<&str>) -> Vec<String> {
    let line = |prefix: &str, call: &Call, note: Option<Text>| {
        let suffix = note.map(|text| format!(" ({})", text.render(language))).unwrap_or_default();
        format!("[{}] {prefix}{}{suffix}", command.label(), words(call))
    };
    let heading = say("plan: ", "Plan: ").render(language);
    let wait = say("only when node_modules is missing", "nur wenn node_modules fehlt");
    plan.ensure_dependencies.then(|| line(&heading, &provisioning(), Some(wait))).into_iter().chain([line(&heading, &plan.call, None)]).collect()
}

fn step(command: Command, language: Option<&str>, runner: &dyn Runner, call: &Call, root: &Path, cancelled: &dyn Fn() -> bool) -> i32 {
    let label = command.label();
    let shown = words(call);
    eprintln!("[{label}] {} (Ctrl+C)", say(format!("running {shown}"), format!("{shown} läuft")).render(language));
    match runner.run(call.tool, &call.arguments, root, cancelled) {
        Ok(0) => 0,
        Ok(130) => 130,
        Ok(code) => { eprintln!("[{label}] {}", say(format!("{shown} exited with status {code}"), format!("{shown} endete mit Status {code}")).render(language)); 1 }
        Err(error) => { eprintln!("[{label}] {}", error.render(language)); 1 }
    }
}

/// 📖️ The usage a help request prints: the same line a refusal states.
pub fn usage(command: Command) -> Text {
    match command {
        Command::Publish => { let names = PUBLISH_SLICES.map(|(name, _)| name).join(" | "); say(format!("usage: repo publish <{names}>"), format!("Verwendung: repo publish <{names}>")) }
        Command::Components => say(format!("usage: {COMPONENTS_USAGE}"), format!("Verwendung: {COMPONENTS_USAGE}")),
        Command::Release => say("usage: repo release [--dry-run]", "Verwendung: repo release [--dry-run]"),
    }
}

/// ▶️ Runs one command and returns the process exit code: 0 on success or a help request, 130 when cancelled, 1 on a refusal or a failing tool.
pub fn run(command: Command, root: &Path, language: Option<&str>, segments: &[String], runner: &dyn Runner, cancelled: &dyn Fn() -> bool) -> i32 {
    if segments.iter().any(|word| word == "--help" || word == "-h") {
        println!("[{}] {}", command.label(), usage(command).render(language));
        return 0;
    }
    let dry = segments.iter().any(|word| word == DRY_RUN);
    let segments: Vec<String> = segments.iter().filter(|word| *word != DRY_RUN).cloned().collect();
    let planned = match plan(command, &segments) {
        Ok(planned) => planned,
        Err(refusal) => { eprintln!("[{}] {}", command.label(), refusal.render(language)); return 1; }
    };
    if dry {
        render_plan(command, &planned, language).iter().for_each(|line| println!("{line}"));
        return 0;
    }
    if planned.ensure_dependencies && !root.join("node_modules").is_dir() {
        let code = step(command, language, runner, &provisioning(), root, cancelled);
        if code != 0 { return code; }
    }
    step(command, language, runner, &planned.call, root, cancelled)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
