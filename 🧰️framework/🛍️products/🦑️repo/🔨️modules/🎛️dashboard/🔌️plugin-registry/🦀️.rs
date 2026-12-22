//! 🔌️ Verifies and regenerates the canonical plugin and playground registry.

use crate::proc::spawn_inherit;
use dashboard_core::catalog::configured_catalog_root;
use std::path::Path;

// #region 🔖️Command
/// 🔧️ Verifies and regenerates the canonical plugin and playground registry.
pub fn run(root: &Path, subcommand: &str) -> i32 {
    match subcommand {
        "check" => {
            let problems = match configured_catalog_root(root){Ok(output)=>check_generated_plugin_registry(output.as_deref()),Err(error)=>vec![error]};
            if problems.is_empty() {
                println!("plugin registry catalog is fresh.");
                0
            } else {
                for problem in &problems {
                    eprintln!("{problem}");
                }
                1
            }
        }
        _ => match generate_command(std::env::var("SEMIO_CATALOG_PUBLISHER_PROJECT").ok().as_deref(), std::env::current_exe().ok().as_deref()) {
            Ok((program, args)) => spawn_inherit(&program, &args.iter().map(String::as_str).collect::<Vec<_>>(), root, &[]),
            Err(error) => { eprintln!("{error}"); 1 }
        },
    }
}
// #endregion 🔖️Command

// #region 🔖️Generate
/// 🚀️ The native `repo run <project>:generate` invocation that publishes the catalog: the running `repo` binary itself, else `repo` from the path, never a JavaScript runtime.
fn generate_command(project: Option<&str>, executable: Option<&Path>) -> Result<(String, Vec<String>), String> {
    let project = project.unwrap_or("@semio-tech/plugin-registry");
    if project.is_empty() || project.starts_with('-') || project.contains(char::is_whitespace) { return Err("Catalog publisher project refused".into()); }
    let program = executable.filter(|path| path.file_stem().and_then(std::ffi::OsStr::to_str).is_some_and(|stem| stem.eq_ignore_ascii_case("repo"))).map_or_else(|| "repo".to_string(), |path| path.display().to_string());
    Ok((program, vec!["run".into(), format!("{project}:generate")]))
}
// #endregion 🔖️Generate

// #region 🔖️GeneratedCatalog
fn check_generated_plugin_registry(publication:Option<&Path>) -> Vec<String> {
    let Some(output)=publication else{return Vec::new();};
    ["🔌️plugins.json", "🎠️playgrounds.json"]
        .iter()
        .filter_map(|name| match std::fs::read_to_string(output.join(name)) {
            Ok(text) if serde_json::from_str::<serde_json::Value>(&text).is_ok() => None,
            Ok(_) => Some(format!("plugin registry catalog is invalid JSON: generated/{name}")),
            Err(_) => Some(format!("plugin registry catalog is missing: generated/{name} (run `repo run @semio-tech/plugin-registry:generate`)")),
        })
        .collect()
}
// #endregion 🔖️GeneratedCatalog

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests
