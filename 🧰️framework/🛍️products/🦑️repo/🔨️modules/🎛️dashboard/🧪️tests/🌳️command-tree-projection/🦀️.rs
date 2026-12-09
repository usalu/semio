//! 🌳️ Rust side of the dashboard command-tree projection case. The subject half is gated behind
//! the `sut` feature so the oracle role never compiles the implementation under test. The command tree
//! is projected by the inventory crate and the playground launches by the registry crate, both linked as
//! subject host packages of the dashboard owner.
//!
//! @see ./🥒️.feature
//! @see ../../📚️inventory/🦀️.rs
//! @see ../../🎮️registry/🚀️resolve-and-launch/🦀️.rs

use semio_repo_test_host::Adapter;
#[cfg(feature = "sut")]
use semio_repo_test_host::{parse_json, Context, Json, Outcome};

//#region 🔖️Workspace

#[cfg(feature = "sut")]
fn materialise(ctx: &Context, name: &str, reversed: bool) -> Result<std::path::PathBuf, String> {
    let vector = ctx.input_json("shared://🌳️command-tree-projection/🏗️workspace.json")?;
    let mut files: Vec<(String, String)> = vector.array("files").iter().map(|entry| (entry.str("path"), entry.str("content"))).collect();
    if reversed {
        files.reverse();
    }
    let root = ctx.work_dir.join(name);
    let _ = std::fs::remove_dir_all(&root);
    for (path, content) in files {
        let target = path.split('/').fold(root.clone(), |acc, segment| acc.join(segment));
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        std::fs::write(&target, content).map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    }
    Ok(root)
}

//#endregion 🔖️Workspace

//#region 🔖️Scenarios

#[cfg(feature = "sut")]
fn the_fixture_workspace_projects_its_command_tree(ctx: &Context) -> Result<Outcome, String> {
    let root = materialise(ctx, "workspace", false)?;
    let projected = parse_json(&semio_framework_repo_dashboard_inventory::command_tree::tree_json_text(&root))?;
    Ok(Outcome::projection(Json::Object(vec![("tree".to_string(), projected)])))
}

#[cfg(feature = "sut")]
fn the_projection_does_not_depend_on_directory_order(ctx: &Context) -> Result<Outcome, String> {
    let forward = semio_framework_repo_dashboard_inventory::command_tree::tree_json_text(&materialise(ctx, "forward", false)?);
    let backward = semio_framework_repo_dashboard_inventory::command_tree::tree_json_text(&materialise(ctx, "backward", true)?);
    if forward != backward {
        return Err("the projection changed with the order the workspace files were written in".to_string());
    }
    Ok(Outcome::projection(Json::Object(vec![("stable".to_string(), Json::Bool(true)), ("tree".to_string(), parse_json(&forward)?)])))
}

#[cfg(feature = "sut")]
fn a_selected_renderer_runs_its_registered_target(ctx: &Context) -> Result<Outcome, String> {
    use semio_framework_repo_dashboard_registry::{Facts, PlaygroundFacts, Registry, Request};
    let renderer = ctx.row()?.to_string();
    let stated = ctx.scenario.steps.iter().find_map(|(_, text)| text.strip_prefix("the dashboard runs ").and_then(|rest| rest.strip_suffix(" through Nx"))).ok_or("the scenario names no target")?.to_string();
    let target = semio_framework_repo_dashboard_registry::playground_target("variant", &renderer).ok_or_else(|| format!("unknown renderer {renderer}"))?;
    if target != stated {
        return Err(format!("renderer {renderer} resolves to {target}, the scenario states {stated}"));
    }
    let facts = Facts { playgrounds: vec![PlaygroundFacts { variant: "variant".into(), plugin: "plugin".into(), react: 3100, wgpu: 3200, examples: vec!["first".into(), "second".into()], ..Default::default() }], ..Default::default() };
    let registry = Registry::build(&ctx.work_dir, &facts);
    let request = Request { parameters: vec![("renderer".to_string(), renderer.clone()), ("example".to_string(), "second".to_string())], ..Request::default() };
    let launch = registry.resolve_with("playground:variant", &request, Default::default())?;
    let process = launch.processes.first().ok_or("the launch has no process")?;
    let locked = process.env.iter().find(|(key, _)| key == "PLAYGROUND_LOCKED_EXAMPLE_ID").map(|(_, value)| value.clone());
    let native = renderer == "wgpu-native";
    let expected_args: Vec<String> = if native { vec!["run".into(), format!("@semio-tech/framework-os-dev:{target}"), "--".into(), "--example".into(), "second".into()] } else { vec!["run".into(), format!("@semio-tech/framework-os-dev:{target}")] };
    if process.args != expected_args {
        return Err(format!("renderer {renderer} runs {:?}, expected {expected_args:?}", process.args));
    }
    if native == locked.is_some() || (!native && locked.as_deref() != Some("second")) {
        return Err(format!("renderer {renderer} passes the example as {locked:?}"));
    }
    let port = process.ready.as_ref().map(|ready| ready.port);
    let expected_port = match renderer.as_str() { "react" => Some(3100), "wgpu-wasm" => Some(3200), _ => None };
    if port != expected_port {
        return Err(format!("renderer {renderer} is ready on {port:?}, expected {expected_port:?}"));
    }
    Ok(Outcome::projection(Json::Object(vec![
        ("renderer".to_string(), Json::String(renderer)),
        ("target".to_string(), Json::String(target)),
        ("args".to_string(), Json::Array(process.args.iter().map(|word| Json::String(word.clone())).collect())),
        ("example".to_string(), locked.map_or(Json::Null, Json::String)),
        ("port".to_string(), port.map_or(Json::Null, |value| Json::Number(f64::from(value)))),
    ])))
}

//#endregion 🔖️Scenarios

//#region 🔖️Registration

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter
        .subject("the-fixture-workspace-projects-its-command-tree", the_fixture_workspace_projects_its_command_tree)
        .subject("the-projection-does-not-depend-on-directory-order", the_projection_does_not_depend_on_directory_order)
        .subject("a-selected-renderer-runs-its-registered-target", a_selected_renderer_runs_its_registered_target);
    adapter
}

//#endregion 🔖️Registration
