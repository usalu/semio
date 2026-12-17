//! 🧪️ The pure core against the golden corpus of the TypeScript twin and the independent Python oracle.

use crate::access::Q;
use crate::aggregate::summarize;
use crate::render::{format_report, format_summary, Surroundings};
use crate::select::{filter, origins, render_json, select_sections};
use crate::summary::summarize_report;
use std::collections::BTreeSet;
use semio_framework_io_ordered_json::Json;

fn corpus() -> Json { Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("corpus") }
fn views() -> Json { Json::parse(include_str!("🧫️fixtures/🖨️views.json")).expect("views") }

fn facts_of(corpus: &Json, case: &Json) -> Json {
    if case.has("facts") { return case.at("facts").clone(); }
    corpus.at("cases").list().iter().find(|row| row.at("id").text() == case.at("id").text()).expect("corpus case").at("facts").clone()
}

#[test]
fn the_report_of_every_case_is_byte_identical_to_the_typescript_twin() {
    let (corpus, views) = (corpus(), views());
    assert!(views.at("cases").list().len() >= 32);
    for case in views.at("cases").list() {
        let report = summarize(&facts_of(&corpus, case), case.at("language").text());
        same(&report.pretty(), case.at("views").at("report").text(), case.at("id").text());
    }
}

fn utc(at: f64) -> String {
    let seconds = (at / 1000.0).floor() as i64 % 86_400;
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds % 3600 / 60, seconds % 60)
}

fn lines(value: &Json) -> Vec<String> { value.list().iter().map(|line| line.text().to_owned()).collect() }

#[test]
fn every_view_is_byte_identical_to_the_typescript_twin() {
    let (corpus, views) = (corpus(), views());
    let nothing = |_: &str, _: &Json, _: &str, _: usize| Vec::<String>::new();
    let around = Surroundings { clock: &utc, section: &nothing };
    let sections: Vec<String> = crate::text::policy()["summary"]["sections"].as_array().expect("sections").iter().map(|name| name.as_str().expect("name").to_owned()).collect();
    for case in views.at("cases").list() {
        let (name, language, view) = (case.at("id").text(), case.at("language").text(), case.at("views"));
        let report = summarize(&facts_of(&corpus, case), language);
        let summary = summarize_report(&report, 20);
        same(&render_json(&summary, 3, 200), view.at("summaryJson").text(), name);
        assert_eq!(format_summary(language, &summary, &around), lines(view.at("summaryText")), "summary text {name}");
        assert_eq!(summarize_report(&report, 2).at("runs").compact(), view.at("summaryLimited").compact(), "limited summary {name}");
        assert_eq!(format_report(language, &report, 20, None, &around), lines(view.at("detailText")), "detail {name}");
        assert_eq!(format_report(language, &report, 2, None, &around), lines(view.at("detailLimited")), "limited detail {name}");
        for section in &sections {
            let only = BTreeSet::from([section.clone()]);
            assert_eq!(format_report(language, &report, 20, Some(&only), &around), lines(view.at("sections").at(section)), "section {section} {name}");
        }
        assert_eq!(select_sections(&report, &["findings", "sources", "workers"], None).compact(), view.at("selection").text(), "selection {name}");
        match view.at("origin") {
            origin if origin.is_null() => assert!(origins(&report).is_empty(), "origins {name}"),
            origin => {
                let chosen = origin.at("name").text();
                let narrowed = filter(&report, chosen).expect("known origin");
                assert_eq!(format_report(language, &narrowed, 20, None, &around), lines(origin.at("text")), "origin text {name}");
                let names: Vec<&str> = sections.iter().map(String::as_str).collect();
                same(&select_sections(&narrowed, &names, Some(chosen)).pretty(), origin.at("json").text(), name);
            }
        }
        assert_eq!(filter(&report, "no-such-origin").err().expect("unknown origin"), view.at("unknownOrigin").text(), "unknown origin {name}");
    }
}

fn same(left: &str, right: &str, name: &str) {
    if left == right { return; }
    let (a, b): (Vec<&str>, Vec<&str>) = (left.lines().collect(), right.lines().collect());
    let at = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
    panic!("case {name} line {at}\nleft  {:?}\nright {:?}", &a[at.saturating_sub(2)..(at + 3).min(a.len())], &b[at.saturating_sub(2)..(at + 3).min(b.len())]);
}

#[test]
fn the_cause_of_an_offline_worker_is_the_one_of_the_shared_vectors() {
    let vectors = Json::parse(include_str!("🧫️fixtures/🔕️offline-cause.json")).expect("offline cause vectors");
    assert!(vectors.at("rows").list().len() >= 9);
    for row in vectors.at("rows").list() {
        assert_eq!(crate::aggregate::offline_cause(row.at("worker"), Some(row.at("memory"))), row.at("cause").text(), "{}", row.at("name").text());
    }
}

#[test]
fn the_first_error_of_a_worker_reaches_the_summary_row_and_both_languages_of_the_text() {
    let (corpus, nothing) = (corpus(), |_: &str, _: &Json, _: &str, _: usize| Vec::<String>::new());
    let around = Surroundings { clock: &utc, section: &nothing };
    let case = corpus.at("cases").list().iter().find(|row| row.at("facts").compact().contains("\"fault\":null")).expect("a case with a worker row");
    let facts = Json::parse(&case.at("facts").compact().replacen("\"fault\":null", "\"fault\":\"error: Cannot find module x\"", 1)).expect("facts");
    for (language, summary_text, row_text) in [("en", ", first error: error: Cannot find module x", "first error: error: Cannot find module x"), ("de", ", erster Fehler: error: Cannot find module x", "erster Fehler: error: Cannot find module x")] {
        let report = summarize(&facts, language);
        let rows = report.at("workers").at("rows").list();
        assert_eq!(rows.iter().filter(|row| row.at("fault").text() == "error: Cannot find module x").count(), 1);
        assert!(format_report(language, &report, 20, None, &around).iter().any(|line| line.contains(summary_text)), "detail {language}");
        let summary = summarize_report(&report, 20);
        let listed = summary.at("workers").at("rows").list();
        assert!(listed.iter().any(|row| row.at("fault").text() == "error: Cannot find module x"), "summary row {language}");
        assert!(format_summary(language, &summary, &around).iter().any(|line| line.contains(row_text)), "summary text {language}");
    }
}

#[test]
fn the_heal_findings_are_the_ones_of_the_python_oracle_in_both_languages() {
    let vectors = Json::parse(include_str!("🧫️fixtures/🩹️heals.json")).expect("heal vectors");
    assert_eq!(vectors.at("cases").list().len(), 2);
    for case in vectors.at("cases").list() {
        let report = summarize(case.at("facts"), case.at("language").text());
        let found: Vec<Json> = report.at("findings").list().iter().filter(|row| matches!(row.at("id").text(), "worker-auto-healed" | "worker-heal-failed" | "worker-replica-wedged" | "worker-publish-held" | "worker-stale-reassert" | "worker-stale-reassert-rebaselined")).cloned().collect();
        assert_eq!(found.len(), case.at("findings").list().len(), "{}", case.at("id").text());
        for (left, right) in found.iter().zip(case.at("findings").list()) { same(&left.pretty(), &right.pretty(), case.at("id").text()); }
    }
}
