//! 🏡 Projects the closed resident slice command from the paired repository.
use super::{admission::graph_plan::Start, script_runtime, Path, Value};
use crate::repo_cli::{machine_state, version};
use std::process::Command;


pub(super) fn command(root: &Path, registry: &Value, env: &dyn Fn(&str) -> Option<String>) -> Result<Command,String> {
    let source=root.join(super::admission::graph_plan::worker_module());
    if !source.symlink_metadata().is_ok_and(|metadata|metadata.is_file()) { return Err("registered graph worker source unavailable".into()); }
    let runtime=script_runtime::runtime_executable(root,registry,"bun",&[],env,&mut None)
        .ok_or("registered Bun runtime unavailable")?;
    let mut command=Command::new(runtime);
    command.current_dir(root).arg(source);
    Ok(command)
}

pub(super) fn configure(command: &mut Command, start: Start) -> Result<(),String> {
    let dispatch:Value=serde_json::from_str(&start.dispatch).map_err(|error|error.to_string())?;
    let workspace=Path::new(dispatch["root"].as_str().ok_or("graph worker root required")?);
    if !workspace.is_absolute() || version::paired_root(workspace)? != Some(workspace) || !dispatch["arguments"].is_array() {
        return Err("paired graph slice dispatch required".into());
    }
    let spool=Path::new(&start.spool);
    let home=machine_state::path(workspace, [".cache","scratch"], &|key| std::env::var(key).ok());
    if spool.parent()!=Some(home.as_path()) || !spool.symlink_metadata().is_ok_and(|metadata|metadata.is_dir()) {
        return Err("owned graph worker spool required".into());
    }
    command.current_dir(workspace).env_clear().envs(start.environment).env("SEMIO_SLICE_REQUEST",start.dispatch).env("SEMIO_SLICE_SPOOL",start.spool)
        .env("SEMIO_SLICE_NATIVE_CHANNEL","1").env("SEMIO_TOOL_REPO",std::env::current_exe().map_err(|error|error.to_string())?);
    Ok(())
}
