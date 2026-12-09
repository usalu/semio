//! 🕸️ `schema runtime-graph`: dispatches to the package that contributes the command. A package contributes `["schema", "runtime-graph", …]` as `metadata.semio.workspaceCommand` of a
//! target of its `📋️project.json`; the longest declared prefix of the command line selects the target, which runs as `repo run <project>:<target> -- <remaining arguments>`.
//! @see ../🟦️.ts (`SchemaScript.run`)
//! @see ../../../🏃️process/🧭️routing/🧩️contributions/🟦️.ts (`ownedScriptRoutes`, `resolveOwnedScriptRoute`)

use crate::child::{End, Job, Program, Spawner};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::repository_scan::discover_packages;
use semio_framework_repo_discovery::taxonomy::Taxonomy;
use semio_framework_repo_discovery::Stop;
use std::io::Write;

/// 🧾️ One declared owner contribution: the command words, the project and the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route { pub command: Vec<String>, pub project: String, pub target: String }

/// 🔎️ Reads the contribution a target declares; `Err` when the declaration is not a list of at least two words of `[a-zA-Z0-9-]`.
pub fn declared(value: &Json, path: &str, target: &str) -> Result<Option<Vec<String>>, String> {
    let Some(declaration) = value.get("metadata").and_then(|node| node.get("semio")).and_then(|node| node.get("workspaceCommand")) else { return Ok(None) };
    let words: Vec<String> = declaration.as_array().iter().filter_map(|word| word.as_str().filter(|text| !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).map(str::to_owned)).collect();
    if !matches!(declaration, Json::Arr(_)) || words.len() != declaration.as_array().len() || words.len() < 2 { return Err(format!("Invalid owned command {path}:{target}")); }
    Ok(Some(words))
}

/// 🚦️ Resolves the longest admitted command prefix; two routes of the same length are ambiguous.
pub fn resolve<'a>(routes: &'a [Route], segments: &[String]) -> Result<Option<(&'a Route, Vec<String>)>, String> {
    let mut matches: Vec<&Route> = routes.iter().filter(|route| route.command.iter().enumerate().all(|(index, word)| segments.get(index) == Some(word))).collect();
    matches.sort_by_key(|route| std::cmp::Reverse(route.command.len()));
    let Some(best) = matches.first() else { return Ok(None) };
    if matches.get(1).is_some_and(|other| other.command.len() == best.command.len()) { return Err(format!("Ambiguous owned command {}", segments.join(" "))); }
    Ok(Some((best, segments[best.command.len()..].to_vec())))
}

/// 🚀️ The `repo` arguments that run a selected route.
pub fn run_arguments(route: &Route, rest: &[String]) -> Vec<String> {
    let mut words = vec!["run".to_owned(), format!("{}:{}", route.project, route.target)];
    if !rest.is_empty() { words.push("--".to_owned()); words.extend(rest.iter().cloned()); }
    words
}

/// 🛑️ Why the scan ended early.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Halt { Cancelled, Failed(String) }

impl From<String> for Halt {
    fn from(message: String) -> Self { Halt::Failed(message) }
}

/// 🔭️ Reads the contributions of every present package; errors are the TypeScript wording.
pub fn collect(context: &Context<'_>) -> Result<Vec<Route>, Halt> {
    let taxonomy = Taxonomy::load(context.root)?;
    let progress = |visited: usize| { if visited % 2000 == 0 { let _ = writeln!(std::io::stderr(), "[schema runtime-graph] {}", context.say(format!("scanning packages: {visited} directories"), format!("Pakete werden gesucht: {visited} Verzeichnisse"))); } };
    let packages = discover_packages(context.root, &taxonomy, context.cancelled, &progress).map_err(|stop| match stop { Stop::Cancelled => Halt::Cancelled, Stop::Failed(text) => Halt::Failed(text) })?;
    let (mut routes, mut keys): (Vec<Route>, Vec<String>) = (Vec::new(), Vec::new());
    for package in packages {
        if context.stopped() { return Err(Halt::Cancelled); }
        let path = context.root.join(&package.package_rel).join("📋️project.json");
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let project = Json::parse(&text).ok_or_else(|| format!("{} is not valid JSON.", path.display()))?;
        for (target, raw) in project.get("targets").map_or(&[][..], Json::entries) {
            let Some(command) = declared(raw, &path.display().to_string(), target)? else { continue };
            let name = project.get("name").and_then(Json::as_str).filter(|name| !name.is_empty()).ok_or_else(|| format!("Invalid owned command identity {}:{target}", path.display()))?;
            let key = command.join(" ");
            if keys.contains(&key) { return Err(Halt::Failed(format!("Duplicate owned command {key}"))); }
            keys.push(key);
            routes.push(Route { command, project: name.to_owned(), target: target.clone() });
        }
    }
    Ok(routes)
}

/// ▶️ Runs `schema runtime-graph` and returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], spawner: &dyn Spawner, err: &mut dyn Write) -> i32 {
    let mut segments = vec!["schema".to_owned()];
    segments.extend(args.iter().cloned());
    let routes = match collect(context) {
        Ok(routes) => routes,
        Err(Halt::Cancelled) => return context.cancel(err, "schema runtime-graph"),
        Err(Halt::Failed(message)) => { let _ = writeln!(err, "[schema runtime-graph] {message}"); return 1; }
    };
    let selected = match resolve(&routes, &segments) {
        Ok(Some(selected)) => selected,
        Ok(None) => { let _ = writeln!(err, "[schema runtime-graph] {}", context.say("No present owner contributes schema runtime-graph", "Kein vorhandener Eigentümer steuert schema runtime-graph bei")); return 1; }
        Err(message) => { let _ = writeln!(err, "[schema runtime-graph] {message}"); return 1; }
    };
    let root = context.root.to_string_lossy().into_owned();
    let job = Job {
        program: Program::Repo, arguments: run_arguments(selected.0, &selected.1), directory: context.root.to_path_buf(),
        environment: vec![("SEMIO_WORKSPACE_ROOT".to_owned(), Some(root.clone())), ("REPO_ROOT".to_owned(), Some(root)), ("SEMIO_LANGUAGE".to_owned(), Some(context.language.to_owned()))],
        budget_ms: 0,
    };
    let _ = writeln!(err, "[schema runtime-graph] {}", context.say(format!("running {}:{} (Ctrl+C)", selected.0.project, selected.0.target), format!("{}:{} läuft (Strg+C)", selected.0.project, selected.0.target)));
    match spawner.run(&job, context.cancelled) {
        Ok(End::Exited(0)) => 0,
        Ok(End::Cancelled) => context.cancel(err, "schema runtime-graph"),
        Ok(End::Exited(status)) => { let _ = writeln!(err, "[schema runtime-graph] {}", context.say(format!("{} exited with status {status}", job.arguments.join(" ")), format!("{} endete mit Status {status}", job.arguments.join(" ")))); 1 }
        Ok(_) => { let _ = writeln!(err, "[schema runtime-graph] {}", context.say("the owner command was stopped", "der Eigentümerbefehl wurde angehalten")); 1 }
        Err(text) => { let _ = writeln!(err, "[schema runtime-graph] {}", text.render(Some(context.language))); 1 }
    }
}
