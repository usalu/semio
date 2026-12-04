//! 🔄️ Plans and runs upgrades for the package roots declared by the checkout.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Deserialize)]
struct Recipe {
    target: String,
    ecosystem: String,
    manifest: String,
    commands: Vec<Vec<String>>,
}

struct Step {
    manifest: PathBuf,
    args: Vec<String>,
    dotnet: bool,
}

fn plan(root: &Path, target: &str, document: &Value) -> Result<Vec<Step>, CliError> {
    let recipes: Vec<Recipe> = serde_json::from_str(include_str!("🔣️.json")).expect("dependency update recipes");
    if target != "all" && !recipes.iter().any(|recipe| recipe.target == target) {
        return Err(format!("Unknown update target / Unbekanntes Aktualisierungsziel: {target}").into());
    }
    let physical_root = std::fs::canonicalize(root).map_err(|error| error.to_string())?;
    let updates = document["updates"].as_array().ok_or("Missing dependency declarations / Fehlende Abhängigkeitsdeklarationen")?;
    let mut steps = Vec::new();
    for recipe in recipes.iter().filter(|recipe| target == "all" || target == recipe.target) {
        let mut manifests = BTreeSet::new();
        for update in updates.iter().filter(|update| update["package-ecosystem"] == recipe.ecosystem.as_str()) {
            let paths: Vec<&str> = match (update.get("directory"), update.get("directories")) {
                (Some(path), None) => vec![path.as_str().ok_or("Invalid directory")?],
                (None, Some(paths)) => paths.as_array().ok_or("Invalid directories")?.iter().map(|p| p.as_str().ok_or("Invalid directory")).collect::<Result<_, _>>()?,
                _ => return Err("Expected directory or directories / Verzeichnisangabe fehlt oder ist mehrdeutig".into()),
            };
            for path in paths {
                let relative = path.strip_prefix('/').ok_or("Expected checkout-relative directory")?;
                if relative.contains(['\\', ':']) || Path::new(relative).components().any(|part| !matches!(part, Component::Normal(_))) {
                    return Err(format!("Invalid package root / Ungültiger Paketpfad: {path}").into());
                }
                let pattern = if relative.is_empty() { recipe.manifest.clone() } else { format!("{relative}/{}", recipe.manifest) };
                for name in semio_framework_repo_workspace::filepath_glob_at(root, &pattern)? {
                    let name = root.join(name);
                    if !name.is_file() {
                        continue;
                    }
                    let physical = std::fs::canonicalize(&name).map_err(|error| error.to_string())?;
                    if !physical.starts_with(&physical_root) {
                        return Err(format!("Package outside checkout / Paket außerhalb der Arbeitskopie: {}", name.display()).into());
                    }
                    manifests.insert(name);
                }
            }
        }
        for manifest in manifests {
            let filename = manifest.file_name().and_then(|name| name.to_str()).ok_or("Invalid manifest filename")?;
            for command in &recipe.commands {
                steps.push(Step { manifest: manifest.clone(), args: command.iter().map(|word| if word == "{manifest}" { filename.to_owned() } else { word.clone() }).collect(), dotnet: recipe.target == "dotnet" });
            }
        }
    }
    Ok(steps)
}

#[derive(Default)]
struct Report {
    bytes: Vec<u8>,
    truncated: bool,
}

impl Write for Report {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let count = data.len().min((4 * 1024 * 1024usize).saturating_sub(self.bytes.len()));
        self.bytes.extend_from_slice(&data[..count]);
        self.truncated |= count < data.len();
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn completed(code: i32) -> Result<(), CliError> {
    if code == 0 {
        Ok(())
    } else {
        Err(CliError::Exit(code))
    }
}

fn upgrades(report: Report) -> Result<BTreeSet<(String, String, String)>, CliError> {
    if report.truncated {
        return Err("Package report exceeds limit / Paketbericht überschreitet das Limit".into());
    }
    let document: Value = serde_json::from_slice(&report.bytes).map_err(|e| e.to_string())?;
    let mut updates = BTreeSet::new();
    for project in document["projects"].as_array().ok_or("Invalid NuGet project report")? {
        for framework in project["frameworks"].as_array().ok_or("Invalid NuGet frameworks")? {
            if let Some(packages) = framework.get("topLevelPackages") {
                for package in packages.as_array().ok_or("Invalid NuGet packages")? {
                    let target = framework["framework"].as_str().ok_or("Missing NuGet framework")?;
                    let id = package["id"].as_str().ok_or("Missing NuGet package ID")?;
                    let version = package["latestVersion"].as_str().ok_or("Missing NuGet version")?;
                    if [target, id, version].iter().any(|word| word.is_empty() || word.starts_with('-') || !word.bytes().all(|c| c.is_ascii_alphanumeric() || b"._+-".contains(&c))) {
                        return Err("Invalid NuGet package or version".into());
                    }
                    updates.insert((target.to_owned(), id.to_owned(), version.to_owned()));
                }
            }
        }
    }
    Ok(updates)
}

fn apply_step(root: &Path, step: &Step, tool: semio_framework_repo_cli_command_framework::RegisteredTool, machine: bool) -> Result<(), CliError> {
    let directory = step.manifest.parent().ok_or("Missing package root")?;
    let physical = std::fs::canonicalize(&step.manifest).map_err(|e| e.to_string())?;
    if !physical.starts_with(std::fs::canonicalize(root).map_err(|e| e.to_string())?) {
        return Err("Package moved outside checkout / Paket liegt außerhalb der Arbeitskopie".into());
    }
    let run = |args: &[String]| {
        let mut errors = io::stderr();
        completed(tool(root, directory, args, if machine { Some(&mut errors) } else { None })?)
    };
    if step.dotnet {
        let mut report = Report::default();
        completed(tool(root, directory, &step.args, Some(&mut report))?)?;
        for (framework, id, version) in upgrades(report)? {
            let args = ["dotnet", "add", &step.args[2], "package", &id, "--version", &version, "--framework", &framework].map(str::to_owned);
            run(&args)?;
        }
        Ok(())
    } else {
        run(&step.args)
    }
}

pub fn update(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    if invocation.args().len() > 1 {
        return Err("Expected one dependency target / Ein Aktualisierungsziel erwartet".into());
    }
    let target = invocation.args().first().map(String::as_str).unwrap_or("all");
    let root = invocation.root();
    let config = std::fs::read_to_string(root.join(".github/dependabot.yml")).map_err(|e| e.to_string())?;
    let steps = plan(&root, target, &semio_framework_repo_yaml::unmarshal(&config)?)?;
    let apply = invocation.flag("apply") && !invocation.flag("dry-run");
    let machine = invocation.config.format == semio_framework_repo_cli_event_stream::Format::Json;
    let mut rows = Vec::new();
    for step in &steps {
        let manifest = step.manifest.strip_prefix(&root).map_err(|error| error.to_string())?.to_string_lossy().replace('\\', "/");
        if machine {
            rows.push(serde_json::json!({"manifest":manifest,"tool":step.args[0],"args":step.args[1..]}));
        } else {
            invocation.println(&format!("{manifest}  repo tools exec {} -- {}", step.args[0], step.args[1..].join(" ")));
        }
        if apply {
            if let Err(error) = apply_step(&root, step, invocation.registered_tool, machine) {
                if machine {
                    let code = match &error {
                        CliError::Exit(code) => *code,
                        _ => 1,
                    };
                    invocation.println(&serde_json::json!({"version":1,"mode":"apply","steps":rows,"exitCode":code}).to_string());
                }
                return Err(error);
            }
        }
    }
    if machine {
        let mut report = serde_json::json!({"version":1,"mode":if apply { "apply" } else { "plan" },"steps":rows});
        if apply {
            report["exitCode"] = Value::from(0);
        }
        invocation.println(&report.to_string());
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
