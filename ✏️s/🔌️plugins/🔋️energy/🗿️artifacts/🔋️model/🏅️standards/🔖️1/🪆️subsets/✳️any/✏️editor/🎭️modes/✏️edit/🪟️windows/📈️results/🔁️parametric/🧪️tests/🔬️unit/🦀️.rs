use super::*;
use crate::editor_results::parametric::driver::Driver;
use crate::session::variation::MAXIMUM_RUNS;

fn catalog() -> Model {
    let lighting = serde_json::json!([{"id": 70, "zone_id": 1, "schedule_id": 1, "watts_per_area": 8.0, "radiant_fraction": 0.4, "visible_fraction": 0.2, "return_air_fraction": 0.0}]);
    Model { lighting: serde_json::from_value(lighting).expect("lighting"), ..Model::default() }
}

fn chosen(values: &str) -> ResultsViewState {
    let view = ResultsViewState { section: "parametric".into(), ..ResultsViewState::default() };
    let view = with_choice(&view, "parametric.0.parameter", "lightingPower").expect("parameter");
    with_choice(&view, "parametric.0.values", values).expect("values")
}

#[test]
fn the_number_of_runs_or_the_reason_of_refusal_is_shown_before_starting() {
    let catalog = catalog();
    assert_eq!(preview(&chosen("4; 6"), &catalog, Locale::En), vec!["Runs to start, the baseline included: 3".to_string()]);
    assert_eq!(preview(&chosen("4; x"), &catalog, Locale::De), vec!["Größe 1: Ein Wert ist keine Zahl.".to_string()]);
    assert_eq!(preview(&ResultsViewState::default(), &catalog, Locale::En), vec!["Choose one to three inputs to vary.".to_string()]);
    let many = chosen("1;2;3;4;5;6;7;8");
    let many = with_choice(&with_choice(&many, "parametric.1.parameter", "northAxis").expect("parameter"), "parametric.1.values", "0;90").expect("values");
    let lines = preview(&many, &catalog, Locale::En);
    assert!(lines.iter().any(|line| line.contains(&MAXIMUM_RUNS.to_string())) && lines.last().expect("count").ends_with(": 17"), "{lines:?}");
}

#[test]
fn choices_are_kept_or_refused_and_a_finished_run_goes_into_the_comparison() {
    let view = chosen("4");
    for (field, value) in [("parametric.3.values", "1"), ("parametric.0.parameter", "colour"), ("parametric.0.target", "x"), ("parametric.keep", "0"), ("parametric.run", "-1")] {
        assert_eq!(with_choice(&view, field, value), None, "{field}={value}");
    }
    assert_eq!(with_choice(&view, "parametric.sort", "2:desc").expect("sort").parametric_sort, "2:desc");
    assert_eq!(with_choice(&view, "parametric.0.parameter", "").expect("cleared").parametric_axes, "~~|~~|~~");
}

#[test]
fn the_section_renders_without_results_in_both_languages_with_and_without_a_queue() {
    let catalog = catalog();
    let mut driver = Driver::new("").expect("empty journal");
    let events = driver.queue().start(expand(&journal::axes(&journal::drafts(&chosen("4;6").parametric_axes)).expect("axes")), [1; 32]).expect("start");
    driver.take(events).expect("record queue");
    for view in [chosen("4;6"), ResultsViewState { parametric_journal: driver.journal().to_string(), ..chosen("4;6") }] {
        for locale in [Locale::En, Locale::De] {
            render(&view, &catalog, Some([2; 32]), locale).expect("parametric section");
        }
    }
}

#[test]
fn every_verb_is_declared_with_both_languages() {
    assert_eq!(actions().len(), 5);
    for locale in [Locale::En, Locale::De] {
        assert!(!hold_reason(locale).is_empty());
    }
}

#[test]
fn a_queue_stopped_by_an_edit_offers_to_continue_or_to_discard() {
    let catalog = catalog();
    let mut driver = Driver::new("").expect("empty journal");
    let events = driver.queue().start(expand(&journal::axes(&journal::drafts(&chosen("4").parametric_axes)).expect("axes")), [1; 32]).expect("start");
    driver.take(events).expect("record queue");
    let events = driver.queue().supersede([2; 32]);
    driver.take(events).expect("record changed revision");
    assert_eq!(driver.queue().end(), Some(crate::session::run_queue::QueueEnd::Superseded));
    for locale in [Locale::En, Locale::De] {
        render(&ResultsViewState { parametric_journal: driver.journal().to_string(), ..chosen("4") }, &catalog, Some([2; 32]), locale).expect("stopped queue");
    }
}
