//! 🏭️ Native route of the graph producer: `repo graph --graph-policy=fresh` publishes the generation into the custody store.

use semio_framework_repo_graph_producer::{prepare, publish, seal_native, Error, Options, Report};
use semio_framework_repo_library_build_graph::public_catalogue;
use std::cell::RefCell;
use std::io::Write;
use std::path::Path;

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let mut words = args.iter().map(String::as_str).take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if let Some(rest) = word.strip_prefix(flag) {
            if let Some(found) = rest.strip_prefix('=') { return Some(found); }
            if rest.is_empty() { return words.next(); }
        }
    }
    None
}

fn language(args: &[String], env: &dyn Fn(&str) -> Option<String>) -> &'static str {
    let chosen = value(args, "--language").map(str::to_owned).or_else(|| env("LANG"));
    if chosen.is_some_and(|text| text.starts_with("de")) { "de" } else { "en" }
}

/// 🌱️ Whether the arguments ask for a fresh graph read.
pub(super) fn requests_fresh(args: &[String]) -> bool { value(args, "--graph-policy") == Some("fresh") }

/// 🏭️ Seals the graph natively into the custody store of the repository (or the native directory when no store is admitted); the error is the exit code after it has been reported.
pub(crate) fn seal(root: &Path, args: &[String], env: &dyn Fn(&str) -> Option<String>, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Report, i32> {
    let language = language(args, env);
    let say = |line: &str| eprintln!("{line}");
    let inputs = public_catalogue::producer_identity(root, cancelled).ok();
    let options = Options { language: language.to_owned(), identity: inputs.as_ref().map(|row| row.0.clone()), implementation: inputs.as_ref().map(|row| row.1.clone()), registry_source: inputs.as_ref().map(|row| row.2.clone()), ..Options::default() };
    let prepared = match prepare(root, &options, cancelled, &say) {
        Ok(prepared) => prepared,
        Err(Error::Cancelled) => return Err(130),
        Err(Error::Io(error)) => { eprintln!("{error}"); return Err(1); }
    };
    let slot = RefCell::new(Some(prepared));
    let stored = inputs.is_some().then(|| super::super::graph_reset::with_store(root, env, cancelled, &say, |store, _| {
        let prepared = slot.borrow_mut().take()?;
        Some(publish(prepared, store, &options, cancelled, &say))
    }));
    let published = match stored {
        Some(Err(error)) => { eprintln!("graph custody store refused the publication: {error:?}"); return Err(if cancelled() { 130 } else { 1 }); }
        Some(Ok(outcome)) => outcome,
        None => None,
    };
    let outcome = match published {
        Some(outcome) => outcome,
        None => match slot.take() { Some(prepared) => seal_native(prepared, root, &options, &say), None => return Err(1) },
    };
    match outcome {
        Ok(report) => Ok(report),
        Err(Error::Cancelled) => Err(130),
        Err(Error::Io(error)) => { eprintln!("{error}"); Err(1) }
    }
}

/// 🏭️ Seals the graph and prints its summary or document; exits 130 once cancelled.
pub(super) fn serve_fresh(root: &Path, args: &[String], env: &dyn Fn(&str) -> Option<String>, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    let report = match seal(root, args, env, cancelled) { Ok(report) => report, Err(code) => return Some(code) };
    let text = if args.iter().any(|word| word == "--json") || value(args, "--file").is_some() {
        serde_json::to_string_pretty(&report.graph).ok()? + "\n"
    } else {
        format!("generation={} projects={} targets={} edges={}\n", report.generation, report.projects, report.targets, report.edges)
    };
    if let Some(file) = value(args, "--file") { std::fs::write(root.join(file), text).ok()?; return Some(0); }
    Some(if std::io::stdout().lock().write_all(text.as_bytes()).is_ok() { 0 } else { 1 })
}
