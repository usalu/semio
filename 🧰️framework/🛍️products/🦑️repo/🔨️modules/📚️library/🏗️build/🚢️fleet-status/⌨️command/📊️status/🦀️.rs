//! 📊️ `repo fleet status` natively: the arguments, the readers at once, the report and every output form (summary, `--detail`, `--origin`, `--section`, `--json`) without starting the build runtime.
//!
//! @see ../🟦️.ts the TypeScript twin and oracle, ../../📥️readers/🦀️.rs the readers

use super::{self as readers, policy, session_store, Base};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::aggregate::summarize;
use semio_framework_repo_fleet_status::render::{format_report, format_summary, Surroundings};
use semio_framework_repo_fleet_status::select::{filter, render_json, select_sections};
use semio_framework_repo_fleet_status::summary::summarize_report;
use semio_framework_repo_fleet_status::text::fill;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;
use std::sync::{atomic::AtomicBool, mpsc, Arc};
use std::time::{Duration, Instant};

#[path = "🕒️clock/🦀️.rs"]
pub mod clock;

#[path = "🏃️running/🦀️.rs"]
mod running;

#[path = "🖥️hosts/🦀️.rs"]
mod hosts;

/// 🧭️ What `repo fleet status` was asked for.
#[derive(Debug, PartialEq)]
pub struct Selection { pub section: Option<String>, pub origin: Option<String>, pub detail: bool, pub json: bool, pub limit: usize }

/// 🧭️ The closed arguments of `fleet status`; `None` for anything else, which the TypeScript command refuses in both languages, and for the delegated sections (`--section=hosts`), which the TypeScript command answers from the host records and the scheduler.
pub fn route(argv: &[String], env: session_store::Environment<'_>, backends: &[serde_json::Value]) -> Option<Selection> {
    let mut input = argv.iter().map(String::as_str);
    let mut args: Vec<(&str, Option<&str>)> = Vec::new();
    let mut backend = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    while let Some(arg) = input.next() {
        let (key, value) = arg.split_once('=').map_or((arg, None), |(key, value)| (key, Some(value)));
        match key {
            "-h" | "--help" | "--" => return None,
            "--language" => { value.or_else(|| input.next()).filter(|value| !value.starts_with('-'))?; }
            "--tool" => backend = Some(value.or_else(|| input.next())?.to_owned()),
            "--workers" => workers = Some(value.or_else(|| input.next())?.to_owned()),
            "--graph-policy" => graph = Some(value.or_else(|| input.next())?.to_owned()),
            "--section" | "--limit" | "--origin" => args.push((key, Some(value.or_else(|| input.next()).filter(|value| !value.starts_with('-') && !value.is_empty())?))),
            _ => args.push((key, value)),
        }
    }
    if args.first() == Some(&("build", None)) { args.remove(0); }
    let [("fleet", None), ("status", None), options @ ..] = args.as_slice() else { return None };
    if backend.is_some_and(|id| !backends.iter().any(|entry| entry["id"] == id))
        || workers.is_some_and(|flag| !matches!(flag.as_str(), "" | "on" | "off"))
        || graph.is_some_and(|flag| !matches!(flag.as_str(), "fresh" | "current")) { return None; }
    let sections: Vec<&str> = policy()["summary"]["sections"].as_array()?.iter().filter_map(|name| name.as_str()).collect();
    let delegated: Vec<&str> = policy()["summary"]["delegatedSections"].as_array()?.iter().filter_map(|name| name.as_str()).collect();
    let (mut seen, mut selection) = (BTreeSet::new(), Selection { section: None, origin: None, detail: false, json: false, limit: 20 });
    for (flag, value) in options {
        if !seen.insert(*flag) { return None; }
        match (*flag, *value) {
            ("--json", None) => selection.json = true,
            ("--detail", None) => selection.detail = true,
            ("--origin", Some(name)) => selection.origin = Some(name.to_owned()),
            ("--section", Some(name)) if sections.contains(&name) => selection.section = Some(name.to_owned()),
            ("--section", Some(name)) if delegated.contains(&name) => return None,
            ("--limit", Some(value)) => {
                let number = value.parse::<u64>().ok().filter(|number| (1..=policy()["runs"]["maximumRows"].as_u64().unwrap_or_default()).contains(number))?;
                selection.limit = number as usize;
            }
            _ => return None,
        }
    }
    Some(selection)
}

fn names<'a>(value: &'a serde_json::Value) -> Vec<&'a str> { value.as_array().map(|ids| ids.iter().filter_map(|id| id.as_str()).collect()).unwrap_or_default() }

fn lacks_worker(facts: &Json, origin: &str) -> bool { !facts.at("workers").at("rows").list().iter().any(|row| row.at("origin").text() == origin) }

/// 🧺️ Reads the facts the selection needs: all readers for a summary, the readers of the section for `--section`, and for an origin of the workers the lookup readers when its row is missing.
pub fn read_facts(selection: &Selection, root: &Path, language: &str, now: u64, environment: Arc<std::collections::BTreeMap<String, String>>, cancelled: Arc<AtomicBool>) -> Json {
    let summary = &policy()["summary"];
    let timeout = Duration::from_millis(policy()["readers"]["timeoutMilliseconds"].as_u64().unwrap_or(5000));
    let section_readers: Option<Vec<&str>> = selection.section.as_deref().and_then(|name| summary["sectionReaders"].get(name)).map(names);
    let origin_readers = names(&summary["originReaders"]);
    let worker_origin = selection.origin.clone().filter(|_| selection.section.as_deref() == Some("workers"));
    let readers: Option<Vec<&str>> = match (&section_readers, &selection.origin) {
        (Some(own), Some(_)) => Some(own.iter().chain(origin_readers.iter()).fold(Vec::new(), |mut all, id| { if !all.contains(id) { all.push(*id); } all })),
        (own, _) => own.clone(),
    };
    let base = Base { root: root.to_path_buf(), language: language.to_owned(), now, origin: selection.origin.clone(), worker_origin: worker_origin.clone(), environment, cancelled };
    let began = Instant::now();
    let interactive = !selection.detail && selection.origin.is_none() && selection.section.is_none();
    let only = if worker_origin.is_none() { readers.as_deref() } else { section_readers.as_deref() };
    let mut facts = readers::collect(&base, only, interactive, timeout);
    if let Some(origin) = worker_origin.as_deref().filter(|origin| lacks_worker(&facts, origin)) {
        let lookup: Vec<&str> = origin_readers.iter().copied().filter(|id| !section_readers.as_ref().is_some_and(|own| own.contains(id))).collect();
        let other = readers::collect(&base, Some(&lookup), false, timeout.saturating_sub(began.elapsed()).max(Duration::from_millis(1)));
        let mut sources: Vec<Json> = facts.at("sources").list().to_vec();
        sources.extend(other.at("sources").list().iter().cloned());
        for (key, value) in other.entries() { facts.set(key, value.clone()); }
        facts.set("sources", Json::Arr(sources));
    }
    facts
}

fn failed_reader(report: &Json, section: &str, readers: &[&str]) -> Option<(String, bool)> {
    let failed = report.at("sources").list().iter().find(|source| !source.at("ok").flag() && readers.contains(&source.at("id").text()))?;
    Some((failed.at("error").show_or("?"), !report.is_defined(section)))
}

/// 🚦️ Runs `repo fleet status` for a selection: prints to stdout and the refusal to stderr and returns the exit code.
pub fn run(selection: &Selection, root: &Path, language: &str, cancelled: Arc<AtomicBool>) -> i32 {
    let environment = Arc::new(std::env::vars().collect());
    let now = session_store::now();
    let started = Instant::now();
    let tails = (!selection.detail && selection.origin.is_none() && selection.section.is_none() && !selection.json).then(|| Tails::start(root, language, now));
    let facts = read_facts(selection, root, language, now, environment, cancelled);
    let report = summarize(&facts, language);
    let around = Surroundings { clock: &clock::clock, section: &readers::section_lines };
    let mut out = String::new();
    let mut line = |text: &str| { out.push_str(text); out.push('\n'); };
    if !selection.detail && selection.origin.is_none() && selection.section.is_none() {
        let summary = summarize_report(&report, selection.limit);
        if selection.json { line(&render_json(&summary, 3, 200)); }
        else {
            for text in format_summary(language, &summary, &around) { line(&text); }
            let (running, hosts) = tails.map(|tails| tails.finish(started)).unwrap_or_default();
            for text in running.iter().chain(&hosts) { line(text); }
        }
        return emit(&out, "", 0);
    }
    let view = match selection.origin.as_deref() {
        None => report.clone(),
        Some(origin) => match filter(&report, origin) { Ok(view) => view, Err(message) => return emit("", &format!("{message}\n"), 1) },
    };
    let section_readers: Vec<&str> = selection.section.as_deref().and_then(|name| policy()["summary"]["sectionReaders"].get(name)).map(names).unwrap_or_default();
    let failure = selection.section.as_deref().and_then(|name| failed_reader(&report, name, if section_readers.is_empty() { std::slice::from_ref(&name) } else { &section_readers }));
    let (diagnostic, absent) = match (&failure, selection.section.as_deref()) {
        (Some((reason, absent)), Some(name)) => (fill(language, if *absent { "error.absent" } else { "error.partial" }, &[("section", name.to_owned()), ("reason", reason.clone())]) + "\n", *absent),
        _ => (String::new(), false),
    };
    if selection.json && selection.origin.is_none() && selection.section.is_none() { line(&report.pretty()); }
    else if selection.json {
        let all: Vec<String> = names(&policy()["summary"]["sections"]).into_iter().map(str::to_owned).collect();
        let chosen: Vec<&str> = match selection.section.as_deref() { Some(name) => vec![name], None => all.iter().map(String::as_str).collect() };
        line(&select_sections(&view, &chosen, selection.origin.as_deref()).pretty());
    } else {
        let only = selection.section.as_ref().map(|name| BTreeSet::from([name.clone()]));
        for text in format_report(language, &view, selection.limit, only.as_ref(), &around) { line(&text); }
    }
    emit(&out, &diagnostic, i32::from(absent))
}

/// 🧵️ The lines the text summary appends (running remote operations, totals of the machines): read while the readers run and waited for only until the interactive budget, so they add no time of their own.
struct Tails { running: mpsc::Receiver<Vec<String>>, hosts: mpsc::Receiver<Vec<String>> }

impl Tails {
    fn start(root: &Path, language: &str, now: u64) -> Self {
        fn overlapped(work: impl FnOnce() -> Vec<String> + Send + 'static) -> mpsc::Receiver<Vec<String>> {
            let (send, receive) = mpsc::channel();
            std::thread::spawn(move || { let _ = send.send(work()); });
            receive
        }
        let (running_root, hosts_root) = (root.to_path_buf(), root.to_path_buf());
        let (running_language, hosts_language) = (language.to_owned(), language.to_owned());
        Self {
            running: overlapped(move || running::lines(&running_root, &running_language, now)),
            hosts: overlapped(move || hosts::lines(&hosts_root, &hosts_language, now, &|name| std::env::var(name).ok())),
        }
    }

    fn finish(self, started: Instant) -> (Vec<String>, Vec<String>) {
        let budget = Duration::from_millis(policy()["readers"]["interactiveMilliseconds"].as_u64().unwrap_or(400));
        let wait = |receive: &mpsc::Receiver<Vec<String>>| receive.recv_timeout((started + budget).saturating_duration_since(Instant::now())).unwrap_or_default();
        (wait(&self.running), wait(&self.hosts))
    }
}

fn emit(out: &str, diagnostic: &str, code: i32) -> i32 {
    let _ = std::io::stdout().lock().write_all(out.as_bytes());
    let _ = std::io::stderr().lock().write_all(diagnostic.as_bytes());
    code
}

#[cfg(test)]
mod tails_tests {
    use super::*;

    #[test]
    fn a_tail_that_misses_the_interactive_budget_is_left_out_without_delaying_the_summary() {
        let (ready_send, ready) = mpsc::channel();
        let (_silent_send, silent) = mpsc::channel();
        ready_send.send(vec!["Machines: 1 of 1 report".to_owned()]).unwrap();
        let began = Instant::now();
        let (running, hosts) = Tails { running: ready, hosts: silent }.finish(began);
        let budget = Duration::from_millis(policy()["readers"]["interactiveMilliseconds"].as_u64().unwrap());
        assert_eq!(running, ["Machines: 1 of 1 report"]);
        assert!(hosts.is_empty());
        assert!(began.elapsed() < budget + Duration::from_millis(250));
    }
}
