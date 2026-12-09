//! 🧩️ Native `generate taxonomy census|duplicates|package-adapter`: the deterministic semantic census of the repository, its duplicate
//! evidence and the nested-Cargo package adapter. Output is byte-identical to the TypeScript implementation it replaces.
//! @see 🟦️.ts
//! @see 🧫️fixtures/🔣️.json

#[path = "🔨️census/🦀️.rs"]
pub mod census;
#[path = "🧩️package-adapter/🦀️.rs"]
pub mod package_adapter;
#[path = "🛤️paths/🦀️.rs"]
pub mod paths;
#[path = "🗃️render/🦀️.rs"]
pub mod render;
#[path = "🧮️scanners/🦀️.rs"]
pub mod scanners;
#[path = "🏷️taxonomy-view/🦀️.rs"]
pub mod taxonomy;
#[path = "🎫️ticket/🦀️.rs"]
pub mod ticket;

use census::{Package, PackageProblem, Stop};
use semio_framework_repo_discovery as discovery;
use semio_framework_repo_command_context::Context;
use std::io::Write;

fn option(args: &[String], name: &str) -> Option<String> { args.iter().position(|arg| arg == name).and_then(|at| args.get(at + 1).cloned()) }

fn fail(err: &mut dyn Write, text: String) -> i32 { let _ = writeln!(err, "{text}"); 1 }

fn discover(root: &std::path::Path, context: &Context<'_>) -> Result<discovery::repository_scan::Scanned, Stop> {
    let taxonomy = discovery::taxonomy::Taxonomy::load(root).map_err(Stop::Failed)?;
    let progress = |count: usize| { let _ = writeln!(std::io::stderr(), "{}", context.say(format!("[generate taxonomy] scanned {count} directories"), format!("[generate taxonomy] {count} Verzeichnisse durchsucht"))); };
    discovery::repository_scan::scan_repository(root, &taxonomy, context.cancelled, &progress).map_err(|stop| match stop { discovery::Stop::Cancelled => Stop::Cancelled, discovery::Stop::Failed(message) => Stop::Failed(message) })
}

/// 🔨️ Builds the census of a repository with the scanned packages and their problems.
pub fn analyze(context: &Context<'_>) -> Result<census::Census, Stop> {
    let root = paths::real(&paths::slashed(context.root)).ok_or_else(|| Stop::Failed("repository root cannot be resolved".to_owned()))?;
    let model = taxonomy::Model::load(std::path::Path::new(&root)).map_err(Stop::Failed)?;
    let scanned = discover(std::path::Path::new(&root), context)?;
    let packages: Vec<Package> = scanned.packages.into_iter().map(|package| Package { package_rel: package.package_rel, owner_rel: package.owner_rel, role: package.role, target: package.target }).collect();
    let problems: Vec<PackageProblem> = scanned.problems.into_iter().map(|problem| PackageProblem { kind: problem.kind, path: problem.path, message: problem.message }).collect();
    let progress = |phase: &str, count: usize| { let _ = writeln!(std::io::stderr(), "{}", context.say(format!("[generate taxonomy] {phase}: {count}"), format!("[generate taxonomy] {phase}: {count}"))); };
    census::build(&root, &model, &packages, &problems, context.cancelled, &progress)
}

/// ▶️ Runs the arguments after `taxonomy`.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let operation = args.first().map(String::as_str);
    if operation == Some("package-adapter") { return package_adapter::run(context, args, out, err); }
    let Some(operation) = operation.filter(|name| matches!(*name, "census" | "duplicates")) else {
        let got = operation.map_or("undefined".to_owned(), |name| semio_framework_io_ordered_json::Json::str(name).compact());
        return fail(err, context.say(format!("[generate taxonomy] expected census or duplicates, got {got}."), format!("[generate taxonomy] erwartet census oder duplicates, erhalten {got}.")));
    };
    let Some(ticket) = option(args, "--ticket") else {
        return fail(err, context.say(format!("[generate taxonomy {operation}] --ticket <ticket-id> is required."), format!("[generate taxonomy {operation}] --ticket <ticket-id> ist erforderlich.")));
    };
    let root = paths::slashed(context.root);
    let directory = match ticket::directory(&root, &ticket) { Ok(directory) => directory, Err(message) => return fail(err, message) };
    let census = match analyze(context) {
        Ok(census) => census,
        Err(Stop::Cancelled) => return context.cancel(err, "generate taxonomy"),
        Err(Stop::Failed(message)) => return fail(err, format!("[generate taxonomy {operation}] {message}")),
    };
    let files: [(&str, String); 2] = if operation == "census" {
        [("📊️semantic-census.json", render::census_json(&census)), ("📓️semantic-census.md", render::census_markdown(&census))]
    } else {
        [("📊️semantic-duplicates.json", render::duplicates_json(&census)), ("📓️semantic-duplicates.md", render::duplicates_markdown(&census))]
    };
    for (name, content) in files {
        if let Err(error) = std::fs::write(paths::join(&directory, name), content) { return fail(err, format!("[generate taxonomy {operation}] {error}")); }
    }
    let _ = writeln!(out, "{}", context.say(
        format!("[generate taxonomy {operation}] {} components, {} findings -> {directory}", census.records.len(), census.problems.len()),
        format!("[generate taxonomy {operation}] {} Komponenten, {} Befunde -> {directory}", census.records.len(), census.problems.len())));
    0
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
