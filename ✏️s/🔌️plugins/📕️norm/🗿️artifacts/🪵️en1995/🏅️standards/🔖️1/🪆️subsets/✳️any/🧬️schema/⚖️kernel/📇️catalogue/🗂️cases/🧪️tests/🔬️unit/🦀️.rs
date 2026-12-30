use super::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn demo_case_ids_are_unique_and_addressable() {
    let rows = catalogue_demo_cases();
    let ids: std::collections::BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids.len(), rows.len());
    assert!(ids.iter().all(|id| !id.contains(['.', ']', '='])));
}

#[test]
fn every_demo_case_evaluates_its_entry_instead_of_reporting_missing_or_invalid_inputs() {
    let silent: Vec<String> = catalogue_demo_cases()
        .iter()
        .filter(|row| {
            let results = evaluate_design_case(&design_case::DesignCase::from(*row), AnnexChoice::De);
            results.iter().all(|result| result.status == semio_s_plugin_norm_compliance::CheckStatus::NotApplicable) || results.iter().any(|result| result.id.contains(".input."))
        })
        .map(|row| row.entry_id.clone())
        .collect();
    assert!(silent.is_empty(), "entries whose demo case only reports not-applicable or invalid inputs: {silent:?}");
}

#[test]
fn the_committed_demo_document_equals_the_seeded_cases_and_covers_the_registry() {
    let fixture = fixture_text!("../../../../🧪️tests/🧫️fixtures/📇️catalogue/📚️demo-document/🔣️.json");
    let rows = catalogue_demo_cases();
    assert_eq!(fixture.matches("\"entryId\":").count(), rows.len(), "the demo document has a different number of cases than the seeded demo");
    for row in &rows {
        assert!(fixture.contains(&format!("\"id\": \"{}\"", row.id)) && fixture.contains(&format!("\"entryId\": \"{}\"", row.entry_id)), "{} is missing from the demo document", row.id);
    }
    let rows_with_values: usize = rows.iter().map(|row| row.numbers.len() + row.texts.len()).sum();
    assert_eq!(fixture.matches("\"value\":").count(), rows_with_values, "the demo document values drifted from the seeded demo");
    for entry in En1995Cases::entries() {
        assert!(rows.iter().any(|row| row.entry_id == entry.id), "{} has no case in the demo document", entry.id);
    }
}

/// 🔢️ Every failing check of every demo case with undersized levers, and the notch whose depth needs the search, is sized within the bound: at most [`SEARCH_EVALUATIONS`] evaluations per lever input and three lever inputs per entry.
#[test]
fn the_sizing_of_a_failed_check_evaluates_its_case_a_bounded_number_of_times() {
    let (mut sized, mut most_levers, mut searched) = (0usize, 0usize, 0usize);
    let demos: Vec<DesignCase> = catalogue_demo_cases().iter().map(DesignCase::from).collect();
    let mut notch = demos.iter().find(|case| case.entry_id == "T-45").expect("the notch demo").clone();
    notch.values.numbers.extend([("b", 200.0), ("h", 400.0), ("h_ef", 100.0), ("x", 0.0), ("v_d", 19687.5), ("sc", 1.0)].map(|(key, value)| (key.to_owned(), value)));
    notch.values.texts.extend([("class", "GL28h"), ("duration", "medium")].map(|(key, value)| (key.to_owned(), value.to_owned())));
    for demo in demos.into_iter().chain([notch]) {
        let entry = design_case::entry::<En1995Cases>(&demo.entry_id).expect("the entry of a demo case");
        let levers: Vec<&str> = design_case::declared::<En1995Cases>(&entry).iter().filter(|input| input.lever).map(|input| input.key).collect();
        most_levers = most_levers.max(levers.len());
        for share in [1.0, 0.75, 0.5, 0.25] {
            let mut case = demo.clone();
            levers.iter().for_each(|key| { case.values.numbers.entry((*key).to_owned()).and_modify(|value| *value *= share); });
            for mut result in design_case::evaluate_case::<En1995Cases>(&case, AnnexChoice::De).into_iter().filter(|result| result.utilization > 1.0 && !result.id.starts_with("case.")) {
                let evaluations = std::cell::Cell::new(0usize);
                let id = result.id.clone();
                let reached = |key: &str, size: f64| {
                    evaluations.set(evaluations.get() + 1);
                    resized_utilization(&case, AnnexChoice::De, &id, key, size)
                };
                prove_sizing(&entry, &case, &mut result, &reached, &|_, _, required| Some(required));
                let bound = SEARCH_EVALUATIONS * levers.len();
                assert!(evaluations.get() <= bound, "{} at {share}: {} evaluations, at most {bound}", result.id, evaluations.get());
                sized += 1;
                searched += usize::from(evaluations.get() > levers.len());
            }
        }
    }
    assert!(sized > 0 && searched > 0, "{sized} failing checks sized, {searched} with a search");
    assert!(most_levers <= 3, "an entry with {most_levers} levers raises the bound of every failing check");
}

/// 🔢️ The search spends one evaluation on a size whose first estimate fits or does not help, three on one that never suffices, the bisection on one whose first estimate is too large, and its full budget on one that suffices late.
#[test]
fn the_search_for_a_sufficient_size_counts_its_evaluations() {
    let rows: [(&dyn Fn(f64) -> f64, usize, Option<f64>); 6] = [(&|factor| 2.0 / factor, 1, Some(2.0)), (&|factor| 2.0 / (factor * factor), 1 + BISECTION_STEPS, Some(std::f64::consts::SQRT_2)), (&|_| 2.5, 1, None), (&|_| 1.9, 3, None), (&|factor| if factor >= 3.0 { 1.0 } else { 1.5 }, 2 + BISECTION_STEPS, Some(3.0)), (&|factor| if factor >= 7.0 { 1.0 } else { 1.5 }, SEARCH_EVALUATIONS, Some(7.0))];
    for (row, (check, expected, factor)) in rows.into_iter().enumerate() {
        let evaluations = std::cell::Cell::new(0usize);
        let found = sufficient_factor(2.0, &|factor| {
            evaluations.set(evaluations.get() + 1);
            Some(check(factor))
        });
        assert_eq!(evaluations.get(), expected, "row {row}");
        assert_eq!(found.is_some(), factor.is_some(), "row {row}");
        assert!(found.zip(factor).is_none_or(|(found, factor)| found >= factor && found - factor <= 4.0 / 1024.0), "row {row}: {found:?}");
    }
}
