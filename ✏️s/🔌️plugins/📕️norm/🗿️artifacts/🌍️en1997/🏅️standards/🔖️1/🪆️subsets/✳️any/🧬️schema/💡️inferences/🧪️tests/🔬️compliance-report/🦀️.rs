//! 🔬 Compliance report projection tests.

use crate::evaluate;
use semio_s_artifact_norm_en1997_checks::catalogue::catalogue_demo_cases;
use semio_s_artifact_norm_en1997_model::{compliant_demo, noncompliant_demo, En1997Snapshot};
use semio_s_plugin_norm_compliance::{german_check_leaks, AnnexChoice};

/// 🧾️ The compliant document holds every limit it is compared with and claims no more than its basis: nothing fails, every open row cites an unverified registry row, states its reason (sliding, active earth and the governing situation in words of their own) or has a remedy, and the report complies as soon as no row is open.
#[test]
fn the_compliant_document_fails_nothing_and_complies_as_soon_as_no_row_is_open() {
    let report = evaluate(&compliant_demo());
    let failing: Vec<_> = report.failing().map(|check| check.id.as_str()).collect();
    assert!(failing.is_empty(), "{failing:?}");
    let compared: Vec<_> = report.checks.iter().filter(|check| !check.ndps().is_empty()).filter_map(|check| check.rated_utilisation().map(|used| (check, used))).collect();
    assert!(compared.len() >= 10, "{} compared rows cite a registry row", compared.len());
    for (check, used) in compared {
        assert!(used <= 1.0 + 1e-9, "{}: {used}", check.id);
    }
    for check in report.unverified() {
        let states = check.explanation.en.contains("not verified, because") && check.explanation.de.contains("nicht nachgewiesen, weil");
        let own_words = ["en1997.6.5.3.sliding.", "en1997.6.5.3.active-earth.", "en1997.governing.situation"].iter().any(|family| check.id.starts_with(family));
        assert!(check.unverified_basis() || states || own_words || !check.remedies.is_empty(), "{} is open without a reason: {}", check.id, check.explanation.en);
    }
    assert_eq!(report.complies(), report.unverified().next().is_none());
}

#[test]
fn evaluate_noncompliant_fails() {
    let report = evaluate(&noncompliant_demo());
    assert!(!report.complies());
    assert!(report.summary.fail >= 4);
}

/// 🔟️ Whether a value is written with the decimal point: one after an equals sign, or a number with three decimals or more; clause numbers are neither.
fn has_pointed_value(text: &str) -> bool {
    let long = |word: &str| word.trim_start_matches('(').split_once('.').is_some_and(|(whole, decimals)| whole.parse::<i64>().is_ok() && decimals.chars().take_while(char::is_ascii_digit).count() >= 3);
    text.split_whitespace().any(long) || text.replace(' ', "").split('=').skip(1).any(|value| {
        let value = value.trim_start_matches(['-', '+']);
        let rest = value.trim_start_matches(|c: char| c.is_ascii_digit());
        rest.len() < value.len() && rest.strip_prefix('.').is_some_and(|decimals| decimals.starts_with(|c: char| c.is_ascii_digit()))
    })
}

/// 🇩🇪️ No value of a German explanation or remedy is written with the decimal point, while the English ones are: the two demo documents and a design case of every catalogue entry under both annexes.
#[test]
fn german_values_are_written_with_the_decimal_comma() {
    assert!(has_pointed_value("e = 0.12 m") && !has_pointed_value("e = 0,12 m (EN 1997-1, 6.5.4)"));
    assert!(has_pointed_value("demand 1.5000 vs resistance 2") && !has_pointed_value("EN 1997-1 6.5.4, Bild 2.14"));
    let cases = |annex| En1997Snapshot { annex, cases: catalogue_demo_cases(), ..compliant_demo() };
    let reports = [compliant_demo(), noncompliant_demo(), cases(AnnexChoice::En), cases(AnnexChoice::De)].map(|document| evaluate(&document));
    let english: Vec<String> = reports.iter().flat_map(|report| german_check_leaks(&report.checks)).collect();
    assert!(english.is_empty(), "{english:#?}");
    let copies = || reports.iter().flat_map(|report| &report.checks).flat_map(|check| std::iter::once(&check.explanation).chain(check.remedies.iter().map(|remedy| &remedy.action)));
    let pointed: Vec<&str> = copies().map(|copy| copy.de.as_str()).filter(|text| has_pointed_value(text)).collect();
    assert!(pointed.is_empty(), "{pointed:#?}");
    assert!(copies().any(|copy| has_pointed_value(&copy.en)));
}
