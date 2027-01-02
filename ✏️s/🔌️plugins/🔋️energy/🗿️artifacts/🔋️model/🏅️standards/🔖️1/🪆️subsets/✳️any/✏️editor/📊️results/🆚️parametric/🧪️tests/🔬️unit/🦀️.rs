use super::*;
use crate::editor_config::display_units::UnitSystem;
use crate::report::{comparison_table, Measure, COMPARED};
use crate::session::{run_queue::QueueEvent, variation::{Parameter, Setting}};
use serde_json::Value;

fn si(locale: Locale) -> Measure {
    Measure { system: UnitSystem::Si, locale }
}

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("comparison fixture")
}

fn figures(value: f64) -> Comparable {
    Comparable { values: [value; COMPARED], basis: None }
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().expect("texts").iter().map(|text| text.as_str().expect("text").to_string()).collect()
}

fn fixture_plan(count: usize) -> Vec<Vec<Setting>> {
    (0..count).map(|index| {
        if index == 0 { Vec::new() } else { vec![Setting { parameter: Parameter::NorthAxis, target: None, value: index as f64 }] }
    }).collect()
}

fn queue(case: &Value) -> RunQueue<Comparable> {
    let statuses = texts(&case["statuses"]);
    let mut queue = RunQueue::default();
    queue.apply(QueueEvent::Queued { plan: fixture_plan(statuses.len()), base_revision: [1; 32], queue: 1 });
    for (index, status) in statuses.iter().enumerate() {
        match status.as_str() {
            "done" => queue.apply(QueueEvent::Completed { index, outcome: figures(index as f64) }),
            "faulted" => queue.apply(QueueEvent::Failed { index, reason: RunFailure::Faulted }),
            "unreadable" => queue.apply(QueueEvent::Failed { index, reason: RunFailure::Unreadable }),
            "running" => {
                queue.apply(QueueEvent::Requested { index });
                queue.apply(QueueEvent::Bound { index, run: 1 + index as u64 });
                queue.apply(QueueEvent::Advanced { index, completed: 1, total: Some(2) });
            }
            _ => {}
        }
    }
    if let Some(end) = [QueueEnd::Finished, QueueEnd::Cancelled].into_iter().find(|end| case["end"].as_str() == Some(end.code())) {
        queue.apply(QueueEvent::Ended { end });
    }
    queue
}

#[test]
fn status_and_comparison_arguments_match_the_fixture_in_both_languages() {
    let law = law();
    let labels = texts(&law["labels"]);
    for case in law["cases"].as_array().expect("cases") {
        let queue = queue(case);
        let actual = comparison(&queue, &labels);
        assert_eq!(actual.as_ref().map(|(baseline, _)| baseline.values[0]), case["baseline"].as_f64(), "{}", case["name"]);
        let variants: Vec<Value> = actual.iter().flat_map(|(_, variants)| variants.iter().map(|(name, run)| serde_json::json!([name, run.values[0]]))).collect();
        assert_eq!(&variants, case["variants"].as_array().expect("variants"), "{}", case["name"]);
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let table = status_table(&queue, &labels, locale);
            assert_eq!(table.title, case[key]["headline"].as_str().expect("headline"), "{}", case["name"]);
            assert_eq!(table.rows.iter().map(|row| row[1].clone()).collect::<Vec<_>>(), texts(&case[key]["status"]), "{}", case["name"]);
        }
    }
}

#[test]
fn the_existing_comparison_table_takes_the_queue_results() {
    let law = law();
    let labels = texts(&law["labels"]);
    let (baseline, variants) = comparison(&queue(&law["cases"][2]), &labels).expect("a finished baseline");
    let table = comparison_table(baseline, &variants, si(Locale::En));
    assert_eq!(table.columns.len(), 2 + 2 * variants.len());
    assert_eq!(table.rows.len(), COMPARED);
}

#[test]
fn every_headline_figure_ranks_the_runs_as_the_fixture_does() {
    let law = law();
    let rows = law["figures"].as_array().expect("figures");
    let mut queue = RunQueue::default();
    queue.apply(QueueEvent::Queued { plan: fixture_plan(rows.len()), base_revision: [1; 32], queue: 1 });
    for (index, row) in rows.iter().enumerate() {
        queue.apply(QueueEvent::Completed { index, outcome: Comparable { values: std::array::from_fn(|figure| row[figure].as_f64().unwrap_or(f64::NAN)), basis: None } });
    }
    for ranked in law["rankings"].as_array().expect("rankings") {
        let sort = Sort::parse(ranked["sort"].as_str().expect("sort"));
        let order: Vec<u64> = ranking(&queue, sort).into_iter().map(|(index, _)| index as u64).collect();
        assert_eq!(order, ranked["order"].as_array().expect("order").iter().map(|index| index.as_u64().expect("index")).collect::<Vec<_>>(), "{}", ranked["sort"]);
    }
    let labels = vec!["Baseline".to_string(), "V1".to_string(), "V2".to_string(), "V3".to_string()];
    for locale in [Locale::En, Locale::De] {
        assert_eq!(figure_names(si(locale)).len(), COMPARED);
        assert_eq!(ranked_table(&queue, &labels, Sort::default(), si(locale)).columns.len(), 1 + COMPARED);
        assert_eq!(best_table(&queue, &labels, Sort::default(), 3, si(locale)).expect("variants").columns.len(), 8);
    }
}

#[test]
fn figures_of_an_earlier_model_stay_listed_and_leave_the_comparison() {
    let mut queue = RunQueue::default();
    queue.apply(QueueEvent::Queued { plan: fixture_plan(3), base_revision: [1; 32], queue: 1 });
    for index in 0..2 {
        queue.apply(QueueEvent::Completed { index, outcome: figures(index as f64) });
    }
    queue.apply(QueueEvent::Ended { end: QueueEnd::Superseded });
    queue.apply(QueueEvent::Continued { base_revision: [2; 32] });
    queue.apply(QueueEvent::Completed { index: 0, outcome: figures(9.0) });
    queue.apply(QueueEvent::Completed { index: 2, outcome: figures(2.0) });
    let labels = vec!["Baseline".to_string(), "V1".to_string(), "V2".to_string()];
    let (_, variants) = comparison(&queue, &labels).expect("baseline");
    assert_eq!(variants.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["V2"]);
    assert_eq!(status_table(&queue, &labels, Locale::En).rows[1][1], "done (earlier model)");
    assert_eq!(status_table(&queue, &labels, Locale::De).rows[1][1], "fertig (früheres Modell)");
    assert_eq!(best_table(&queue, &labels, Sort::default(), 3, si(Locale::En)).expect("variants").columns.len(), 4);
}

#[test]
fn inch_pound_converts_the_ranked_energies_and_keeps_the_order() {
    let mut queue = RunQueue::default();
    queue.apply(QueueEvent::Queued { plan: fixture_plan(2), base_revision: [1; 32], queue: 1 });
    for index in 0..2 {
        queue.apply(QueueEvent::Completed { index, outcome: figures(100.0 * (index + 1) as f64) });
    }
    let labels = vec!["Baseline".to_string(), "V1".to_string()];
    let measure = Measure { system: UnitSystem::Ip, locale: Locale::En };
    let table = ranked_table(&queue, &labels, Sort::default(), measure);
    assert!(table.columns[1].ends_with("[kBtu]"), "{:?}", table.columns);
    assert_eq!(table.rows[0][1], format!("{:.1}", 100.0 / 0.2930710701722222));
}


#[test]
fn cost_without_recorded_basis_is_not_ranked() {
    let mut queue = RunQueue::default(); queue.apply(QueueEvent::Queued { plan: fixture_plan(2), base_revision: [1; 32], queue: 1 });
    for (index, cost) in [(0, 10.0), (1, 1.0)] { let mut outcome = figures(0.0); outcome.values[COMPARED - 1] = cost; queue.apply(QueueEvent::Completed { index, outcome }); }
    let labels = vec!["baseline".to_string(), "variant".to_string()];
    let sort = Sort { figure: COMPARED - 1, descending: false };
    assert_eq!(ranking(&queue, sort).into_iter().map(|(index, _)| index).collect::<Vec<_>>(), vec![0, 1]);
    for locale in [Locale::En, Locale::De] { assert!(best_table(&queue, &labels, sort, 3, si(locale)).is_none()); assert!(ranked_table(&queue, &labels, sort, si(locale)).title.contains(if locale == Locale::En { "unavailable" } else { "nicht verfügbar" })); }
    assert_eq!(Sort::parse("12").figure, 0);
}

#[test]
fn stale_baseline_never_enters_either_comparison_after_incomplete_replay() {
    use super::journal::{self, JournalReadRefusal};
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/stale-baseline.json")).unwrap();
    let old = [fixture["oldRevision"].as_u64().unwrap() as u8; 32];
    let new = [fixture["newRevision"].as_u64().unwrap() as u8; 32];
    let events = [
        QueueEvent::Queued { plan: fixture_plan(3), base_revision: old, queue: 1 },
        QueueEvent::Requested { index: 0 }, QueueEvent::Bound { index: 0, run: 1 }, QueueEvent::Completed { index: 0, outcome: figures(1.0) },
        QueueEvent::Requested { index: 1 }, QueueEvent::Bound { index: 1, run: 2 }, QueueEvent::Completed { index: 1, outcome: figures(2.0) },
        QueueEvent::Requested { index: 2 }, QueueEvent::Ended { end: QueueEnd::Superseded },
        QueueEvent::Continued { base_revision: new }, QueueEvent::Requested { index: 1 }, QueueEvent::Bound { index: 1, run: 3 }, QueueEvent::Completed { index: 1, outcome: figures(3.0) },
    ];
    let text = journal::append("", &events).unwrap();
    assert_eq!(journal::read_checked(&text).err(), Some(JournalReadRefusal::Sequence));
    let mut queue = journal::read(&text).unwrap();
    assert!(queue.stale(0));
    assert!(!queue.stale(1));
    let labels = texts(&fixture["labels"]);
    assert!(comparison(&queue, &labels).is_none());
    for locale in [Locale::En, Locale::De] {
        assert!(best_table(&queue, &labels, Sort::default(), 3, si(locale)).is_none());
        assert!(status_table(&queue, &labels, locale).rows[0][1].contains(if locale == Locale::En { "earlier model" } else { "früheres Modell" }));
    }
    queue.apply(QueueEvent::Completed { index: 0, outcome: figures(4.0) });
    assert!(!queue.stale(0));
    assert_eq!(comparison(&queue, &labels).unwrap().1.len(), 1);
    assert!(best_table(&queue, &labels, Sort::default(), 3, si(Locale::En)).is_some());
}
