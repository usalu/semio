//! 🧪️ The live read model against the golden corpus of the pure core: facts in, the same view out, whichever way the readers report them.

use super::live::{base, Model, LANGUAGES, ROWS};
use super::{ids, merge, section_lines, Event};
use crate::status::clock;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::aggregate::summarize;
use semio_framework_repo_fleet_status::render::{format_summary, Surroundings};
use semio_framework_repo_fleet_status::summary::summarize_report;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const META: [&str; 4] = ["version", "atMs", "workspace", "sources"];

fn corpus() -> Json { Json::parse(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).expect("corpus") }

fn started(facts: &Json, cancelled: Arc<AtomicBool>) -> (Model, super::Base) {
    let base = base(Path::new(facts.at("workspace").text()), facts.at("atMs").num() as u64, cancelled);
    let mut model = Model::new();
    model.begin(&base, None);
    (model, base)
}

fn report(model: &Model, language: &str) -> Vec<String> {
    let around = Surroundings { clock: &clock::clock, section: &section_lines };
    format_summary(language, &summarize_report(&summarize(&model.facts(), language), ROWS), &around)
}

fn parts(facts: &Json) -> Vec<(&'static str, Json)> {
    let mut parts: Vec<(&'static str, Json)> = ids().into_iter().map(|id| (id, Json::obj())).collect();
    for (key, value) in facts.entries().iter().filter(|(key, _)| !META.contains(&key.as_str())) {
        parts[0].1.set(key, value.clone());
    }
    parts
}

#[test]
fn every_corpus_case_gives_the_same_facts_and_lines_whichever_way_the_readers_report() {
    let corpus = corpus();
    assert!(corpus.at("cases").list().len() >= 20);
    for case in corpus.at("cases").list() {
        let facts = case.at("facts");
        let (mut whole, base) = started(facts, Arc::default());
        let (mut streamed, _) = started(facts, Arc::default());
        let all = parts(facts);
        for (id, part) in &all { whole.apply(Event::Done(id, &Ok(part.clone())), false); }
        for (id, part) in &all { streamed.apply(Event::Partial(id, part), false); }
        assert_eq!(streamed.view().refreshing.len(), ids().len(), "partials do not end a reader {}", case.at("id").text());
        for (id, part) in &all { streamed.apply(Event::Done(id, &Ok(part.clone())), false); }
        let mut expected: Vec<(String, Json)> = Vec::new();
        merge(&mut expected, all[0].1.clone());
        for (key, value) in &expected { assert_eq!(whole.facts().at(key), value, "{key} of {}", case.at("id").text()); }
        for language in LANGUAGES {
            assert_eq!(report(&whole, language), report(&streamed, language), "{language} {}", case.at("id").text());
            assert_eq!(whole.view().lines_in(language), report(&whole, language).as_slice());
        }
        assert!(whole.view().refreshing.is_empty() && whole.view().failed.is_empty());
        assert_eq!(base.now, facts.at("atMs").num() as u64);
    }
}

#[test]
fn a_failed_reader_keeps_its_last_good_section_and_names_the_failure() {
    let corpus = corpus();
    let facts = corpus.at("cases").list()[0].at("facts").clone();
    let (mut model, _) = started(&facts, Arc::default());
    let all = parts(&facts);
    for (id, part) in &all { model.apply(Event::Done(id, &Ok(part.clone())), false); }
    let before = report(&model, "en");
    model.begin(&started(&facts, Arc::default()).1, None);
    assert_eq!(report(&model, "en"), before, "the last good facts stay while the readers refresh");
    assert_eq!(model.view().refreshing.len(), ids().len());
    model.apply(Event::Done(all[0].0, &Err("timed out".to_owned())), false);
    let view = model.view();
    assert_eq!(view.failed.len(), 1);
    assert_eq!((view.failed[0].id.as_str(), view.failed[0].error.as_str()), (all[0].0, "timed out"));
    let after = report(&model, "en");
    assert_eq!(after[1..6], before[1..6], "a failed reader keeps its last good section");
    assert!(after[0].contains("1 warning(s)") && !before[0].contains("1 warning(s)"), "the failed source is warned about");
    assert!(!view.refreshing.iter().any(|id| id == all[0].0));
}

#[test]
fn a_cancelled_reader_is_neither_good_nor_failed() {
    let corpus = corpus();
    let facts = corpus.at("cases").list()[0].at("facts").clone();
    let stop = Arc::new(AtomicBool::new(false));
    let (mut model, _) = started(&facts, stop.clone());
    let stable = Json::obj().with("behind", Json::from(1_u64));
    model.apply(Event::Done("backlog", &Ok(stable)), false);
    let replacement = Json::obj().with("behind", Json::from(2_u64));
    stop.store(true, Ordering::Relaxed);
    model.apply(Event::Partial("backlog", &replacement), true);
    model.apply(Event::Done("backlog", &Ok(replacement)), true);
    model.apply(Event::Cancelled("backlog"), true);
    assert_eq!(model.facts().at("behind").num(), 1.0);
    assert!(model.view().failed.is_empty());
}
