//! 🛫️ The pre-launch gate of a launch: a launch that builds or runs a Rust project requires one `repo prelaunch` check before anything else starts.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛫️prelaunch/🦀️.rs

use super::{Launch, LaunchProcess, TaskLabel};
pub use semio_framework_repo_prelaunch::GATE_VERB;
use semio_framework_repo_prelaunch::packages_of;
use std::path::Path;

/// 🚪️ The check a launch needs before it starts: one `repo prelaunch` process per Rust project the launch builds or runs through `repo run`, or none when it touches no Cargo package.
pub fn check_of(root: &Path, launch: &Launch) -> Option<Launch> {
    let mut projects: Vec<String> = Vec::new();
    for process in launch.processes.iter().filter(|process| process.cmd == "repo") {
        let Some(target) = (process.args.first().map(String::as_str) == Some("run")).then(|| process.args.get(1)).flatten() else { continue };
        let project = target.split(':').next().unwrap_or_default();
        if !project.is_empty() && !packages_of(root, project).is_empty() && !projects.iter().any(|known| known == project) { projects.push(project.to_owned()); }
    }
    if projects.is_empty() { return None; }
    let label = TaskLabel { verb: GATE_VERB.into(), subject: projects.join(","), ..TaskLabel::default() };
    let processes = projects.iter().map(|project| LaunchProcess {
        command_id: format!("{}:prelaunch", launch.command_id), cmd: "repo".into(), args: ["prelaunch", project].iter().map(|word| (*word).to_owned()).collect(),
        cwd: root.to_path_buf(), env: Vec::new(), label: label.clone(), ready: None, long_running: false,
    }).collect();
    Some(Launch { command_id: format!("{}:prelaunch", launch.command_id), label, processes, requires: Vec::new(), group: None, stop: Default::default() })
}

/// ⛓️ Puts the check before everything the launch starts, so no process of the launch starts unless the check exits with `Clean`.
pub fn gated(mut launch: Launch, check: Launch) -> Launch {
    launch.requires.insert(0, check);
    launch
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
