//! 🧪️ The disk arbitration probe against stated runner answers: the vectors are checked by the independent Python model (`🐍️.py`), nothing here touches the real daemon.
//! @see ./🐍️.py

use super::*;
use crate::repo_cli::doctor::ports::System;
use semio_framework_repo_doctor::analysis;
use std::{sync::Mutex, time::Instant};

struct Stated { list: Ran, info: Ran, calls: Mutex<Vec<(String, Vec<String>, u64)>> }

impl Runner for Stated {
    fn run(&self, program: &str, args: &[&str], timeout: Duration, _: &(dyn Fn() -> bool + Sync)) -> Ran {
        self.calls.lock().unwrap().push((program.to_owned(), args.iter().map(|word| (*word).to_owned()).collect(), timeout.as_secs()));
        if program == DISKUTIL { self.list.clone() } else { self.info.clone() }
    }
}

fn stated(case: &Json) -> Stated {
    let list = match case.g("list").s() { "answered" => Ran::Done { exit: Some(0), stdout: "/dev/disk0\n".into() }, "timedOut" => Ran::TimedOut, _ => Ran::Done { exit: Some(1), stdout: String::new() } };
    let info = case.g("attachedImages").on().map_or(Ran::Unavailable, |images| Ran::Done { exit: Some(0), stdout: (0..images as usize).map(|at| format!("image-path      : /images/{at}.dmg\nimage-alias     : /images/{at}.dmg\n")).collect() });
    Stated { list, info, calls: Mutex::default() }
}

fn table(case: &Json) -> Vec<Json> { case.g("processes").as_array().to_vec() }

fn finding(facts: &Json) -> Option<Vec<String>> {
    let document = Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(0)).with("platform", Json::str("darwin")).with("probes", Json::arr([])).with("diskArbitration", facts.clone());
    analysis::analyze(&document).findings.iter().find(|row| row.id.starts_with("host.disk-arbitration")).map(|row| vec![row.id.clone(), row.severity.to_owned()])
}

#[test]
fn every_vector_yields_the_stated_facts_and_finding() {
    let vectors = Json::parse(include_str!("🔣️.json")).expect("authored vectors");
    assert!(vectors.g("cases").as_array().len() >= 16);
    for case in vectors.g("cases").as_array() {
        let name = case.g("name").s();
        let runner = stated(case);
        let facts = observe(case.g("platform").s(), &runner, &table(case), &|| false);
        let expected = case.g("expect").g("facts");
        match &facts {
            None => assert!(expected.is_null(), "{name}"),
            Some(facts) => {
                assert_eq!(facts.pretty(), expected.pretty(), "facts of {name}");
                let stated: Vec<String> = case.g("expect").g("finding").as_array().iter().map(|row| row.s().to_owned()).collect();
                assert_eq!(finding(facts), (!stated.is_empty()).then_some(stated), "finding of {name}");
            }
        }
    }
}

#[test]
fn a_foreign_platform_runs_nothing() {
    let runner = Stated { list: Ran::TimedOut, info: Ran::Unavailable, calls: Mutex::default() };
    for platform in ["linux", "win32"] { assert!(observe(platform, &runner, &[], &|| false).is_none()); }
    assert!(runner.calls.lock().unwrap().is_empty());
}

#[test]
fn only_the_bounded_read_only_listing_runs_and_never_the_recovery() {
    let runner = Stated { list: Ran::TimedOut, info: Ran::Done { exit: Some(0), stdout: String::new() }, calls: Mutex::default() };
    observe("darwin", &runner, &[], &|| false).unwrap();
    let calls = runner.calls.lock().unwrap();
    assert_eq!(calls.iter().map(|row| (row.0.as_str(), row.1.join(" "))).collect::<Vec<_>>(), [(DISKUTIL, "list".to_owned()), (HDIUTIL, "info".to_owned())]);
    assert_eq!(calls[0].2, POLICY.g("diskArbitration").g("listProbeSeconds").n() as u64);
    assert!(calls.iter().all(|row| !row.0.contains("killall") && !row.0.contains("sudo")));
}

#[test]
fn the_system_runner_kills_a_program_that_outlives_its_deadline() {
    let started = Instant::now();
    assert_eq!(System.run("/bin/sleep", &["60"], Duration::from_millis(700), &|| false), Ran::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(matches!(System.run("/bin/echo", &["ok"], Duration::from_secs(10), &|| false), Ran::Done { exit: Some(0), .. }));
    assert_eq!(System.run("/nonexistent/program", &[], Duration::from_secs(1), &|| false), Ran::Unavailable);
}

#[test]
fn the_policy_names_the_recovery_and_the_catalogue_carries_it_in_both_languages() {
    let recovery = POLICY.g("diskArbitration").g("recoveryCommand").s().to_owned();
    assert_eq!(recovery, "sudo killall diskarbitrationd");
    let facts = Json::obj().with("probe", Json::str("timedOut")).with("probeSeconds", Json::Int(10)).with("hungProcesses", Json::Int(1)).with("orphanImageHelpers", Json::Int(2));
    let document = Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(0)).with("platform", Json::str("darwin")).with("probes", Json::arr([])).with("diskArbitration", facts);
    let row = analysis::analyze(&document).findings.remove(0).json;
    for language in ["en", "de"] { assert!(row.g("detail").g(language).s().contains("10 s") && row.g("fix").g("note").g(language).s().contains(&recovery), "{language}"); }
    assert_eq!(row.g("fix").g("kind").s(), "ask");
}
