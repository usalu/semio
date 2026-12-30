//! 🧪️ The Rust stated zeros over the same cases as the TypeScript and Python twins, and the row a check shows.

use super::*;
use crate::{CheckResult, ClauseId, Quantity, QuantityKind};
use semio_framework_value::FromValue;

fn cases() -> DslValue {
    semio_framework_pack_json::from_json_str(include_str!("../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn text(value: &DslValue, key: &str) -> String {
    value.get(key).and_then(DslValue::as_str).unwrap().to_owned()
}

fn list<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    value.get(key).and_then(DslValue::as_array).unwrap()
}

fn statements(value: &DslValue, key: &str) -> Vec<StatedZero> {
    list(value, key).iter().map(|row| StatedZero { path: text(row, "path"), reason: text(row, "reason") }).collect()
}

fn paths(cases: &DslValue) -> Vec<ZeroPath> {
    let held = |value: &str| -> &'static str { Box::leak(value.to_owned().into_boxed_str()) };
    list(cases, "paths")
        .iter()
        .map(|rule| ZeroPath {
            template: held(&text(rule, "template")),
            member: rule.get("member").and_then(DslValue::as_str).map(held),
            used: rule.get("used").and_then(DslValue::as_bool).unwrap(),
            hint: ("the data sheet", "das Datenblatt"),
        })
        .collect()
}

fn rows(value: &DslValue) -> StatedZerosRows {
    StatedZerosRows { stated: statements(value, "stated"), withdrawn: Vec::<String>::from_value(value.get("withdrawn").unwrap().clone()).unwrap() }
}

#[test]
fn every_shared_case_holds() {
    let cases = cases();
    let paths = paths(&cases);
    for case in list(&cases, "basis") {
        let expected = case.get("expected").unwrap();
        let expected = match text(expected, "basis").as_str() {
            "stated" => ZeroBasis::Stated(text(expected, "reason")),
            "reasonMissing" => ZeroBasis::ReasonMissing,
            _ => ZeroBasis::Open,
        };
        assert_eq!(zero_basis(&statements(case, "statements"), &paths, &text(case, "entry"), || case.get("root").unwrap().clone()), expected, "{}", text(case, "id"));
    }
    for case in list(&cases, "faults") {
        let named = |fault| match fault {
            StatementFault::NotAccepted => "notAccepted",
            StatementFault::Repeated => "repeated",
            StatementFault::Missing => "missing",
            StatementFault::NotZero => "notZero",
        };
        let found: Vec<_> = statement_faults(&statements(case, "statements"), &paths, case.get("root").unwrap()).into_iter().map(|(index, fault)| (index as f64, named(fault).to_owned())).collect();
        let expected: Vec<_> = list(case, "expected").iter().map(|pair| pair.as_array().unwrap()).map(|pair| (pair[0].as_f64().unwrap(), pair[1].as_str().unwrap().to_owned())).collect();
        assert_eq!(found, expected, "{}", text(case, "id"));
    }
    for case in list(&cases, "followed") {
        let held = statements(case, "statements");
        let expected: Vec<_> = list(case, "kept").iter().map(|index| held[index.as_f64().unwrap() as usize].clone()).collect();
        assert_eq!(followed(&held, case.get("before").unwrap(), case.get("after").unwrap()), expected, "{}", text(case, "id"));
    }
    for case in list(&cases, "restated") {
        let renamed = case.get("renamed").and_then(DslValue::as_array).map(|pair| (pair[0].as_str().unwrap(), pair[1].as_str().unwrap()));
        let found = restated(&statements(case, "statements"), &statements(case, "held"), case.get("before").unwrap(), case.get("after").unwrap(), renamed);
        assert_eq!(found, statements(case, "expected"), "{}", text(case, "id"));
    }
    for case in list(&cases, "rows") {
        let (base, steps, expected) = (statements(case, "base"), list(case, "steps").iter().map(rows).collect::<Vec<_>>(), statements(case, "expected"));
        assert_eq!(steps.iter().fold(base.clone(), |held, step| step.applied(&held)), expected, "{}", text(case, "id"));
        let together = steps.into_iter().reduce(|mut all, step| { all.absorb(step); all }).unwrap();
        assert_eq!(together.applied(&base), expected, "{}", text(case, "id"));
        assert_eq!(together.inverse(&base).applied(&expected), base, "{}", text(case, "id"));
    }
}

#[test]
fn a_check_counts_a_stated_zero_quotes_the_reason_and_keeps_a_failure() {
    let cases = cases();
    let paths = paths(&cases);
    let root = list(&cases, "basis")[0].get("root").unwrap().clone();
    let copy = |text: &str| LocalizedCopy::new(text, text);
    let row = || CheckResult::assess("site", "1", ClauseId::new("EN", "1", "1"), SubjectRef::whole(copy("Site")), copy("Site"));
    let compared = |status| row().utilization(Quantity::new(QuantityKind::Dimensionless, 0.5), Quantity::new(QuantityKind::Dimensionless, 1.0)).status(status).explanation(copy("Assessed.")).remedies_attached_by("test");
    let judged = |check, reason: Option<&str>| {
        let held: Vec<_> = reason.map(|reason| StatedZero { path: "site.sApR".into(), reason: reason.into() }).into_iter().collect();
        rests_on_zeros(check, vec![SubjectRef::new("site", "site.sApR", LocalizedCopy::new("Acceleration", "Beschleunigung"))], &held, &paths, || root.clone()).build()
    };
    let stated = judged(compared(CheckStatus::Pass), Some("Zone map 0"));
    assert_eq!((stated.status, stated.remedies.len()), (CheckStatus::Pass, 0));
    assert_eq!(stated.explanation.en, "Assessed. Stated as meant to be 0: Acceleration (“Zone map 0”).");
    assert_eq!(stated.explanation.de, "Assessed. Als gemeinte 0 bestätigt: Beschleunigung („Zone map 0“).");
    for (reason, action) in [(None, "Enter the value: Acceleration. If the 0 is meant, state it with a reason: the data sheet."), (Some(" "), "The 0 is stated without a reason. Give the reason: the data sheet.")] {
        let open = judged(compared(CheckStatus::Pass), reason);
        assert_eq!((open.status, open.remedies[0].action.en.as_str()), (CheckStatus::UnverifiedBasis, action));
    }
    let failed = judged(compared(CheckStatus::Fail), Some("Zone map 0"));
    assert_eq!((failed.status, failed.explanation.en.as_str()), (CheckStatus::Fail, "Assessed."));
    let excluded = |reason| judged(row().not_applicable(copy("No seismic action.")), reason);
    assert_eq!((excluded(Some("Zone map 0")).status, excluded(None).status), (CheckStatus::NotApplicable, CheckStatus::UnverifiedBasis));
}

#[test]
fn an_imported_list_is_sorted_not_empty_and_states_a_path_once() {
    let rows = |paths: &[&str]| paths.iter().map(|path| StatedZero { path: (*path).into(), reason: "Data sheet".into() }).collect::<Vec<_>>();
    let refused = |paths: &[&str]| statements_refusal(Some(&rows(paths))).map(|copy| copy.en);
    assert_eq!((statements_refusal(None), refused(&["a", "b"])), (None, None));
    assert_eq!(refused(&[]).as_deref(), Some("An empty list of stated zeros is left out."));
    assert_eq!(refused(&["a", "a"]).as_deref(), Some("Stated 0 at `a`: the 0 is stated twice."));
    assert_eq!(refused(&["b", "a"]).as_deref(), Some("Stated zeros are sorted by path; `a` comes too late."));
}
