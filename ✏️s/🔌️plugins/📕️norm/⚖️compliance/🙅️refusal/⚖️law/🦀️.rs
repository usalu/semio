//! ⚖️ Whatever single input a design case lacks or gets wrong, its refusal reads in both languages and names an input to correct.

use crate::design_case::{self, CaseCatalogue, CaseIssue};
use crate::{AnnexChoice, CheckStatus, UnitId};

/// ⚖️ Perturbs every declared input of every entry of `C` and judges each refused row under both annexes; a named input the entry does not declare trips the assertion in [`super::Refusal::copy`].
pub fn assert_refusals_are_bilingual_and_name_an_input<C: CaseCatalogue>() {
    assert_marked_inputs_are_counts_or_answers::<C>();
    for entry in C::entries() {
        let declared = design_case::declared::<C>(&entry);
        let mut confirmed = design_case::seed::<C>(&entry, "refusal");
        for row in declared.iter().filter(|row| row.choices.iter().any(|choice| choice.value == "verified")) {
            confirmed.values = confirmed.values.with_text(row.key, "verified");
        }
        let mut cases = vec![design_case::seed::<C>(&entry, "refusal"), confirmed.clone()];
        for row in &declared {
            let mut without = confirmed.clone();
            without.values.numbers.remove(row.key);
            without.values.texts.remove(row.key);
            cases.push(without);
            if row.is_number() {
                for value in [Some(0.0), row.range.map(|range| range.0), row.range.map(|range| range.1)].into_iter().flatten() {
                    let mut changed = confirmed.clone();
                    changed.values = changed.values.with_number(row.key, value);
                    cases.push(changed);
                }
            } else {
                for value in row.choices.iter().map(|choice| choice.value).chain(["no-such-option"]) {
                    let mut changed = confirmed.clone();
                    changed.values = changed.values.with_text(row.key, value);
                    cases.push(changed);
                }
            }
        }
        for case in &cases {
            let refused: Vec<_> = [AnnexChoice::En, AnnexChoice::De].into_iter().flat_map(|annex| design_case::evaluate_case::<C>(case, annex)).filter(|check| matches!(check.status, CheckStatus::UnverifiedBasis | CheckStatus::Fail) && check.id.contains(".input.") && !check.id.starts_with("case.")).collect();
            for check in &refused {
                assert_ne!(check.explanation.en, check.explanation.de, "{}: {:?}", entry.id, check.explanation);
                assert!(!check.explanation.de.contains("{label}"), "{}: {:?}", entry.id, check.explanation);
                assert!(!check.remedies.is_empty(), "{}: no input is named by {:?}", entry.id, check.explanation);
            }
            let leaks = crate::german_check_leaks(&refused);
            assert!(leaks.is_empty(), "{}: {leaks:?}", entry.id);
        }
    }
}

/// ⚖️ A count, class or yes or no row is dimensionless, is scoped where its key also names another quantity, and holds for the example values of every entry.
pub fn assert_marked_inputs_are_counts_or_answers<C: CaseCatalogue>() {
    let vocabulary = C::vocabulary();
    for row in vocabulary.iter().filter(|row| row.whole || row.yes_no) {
        assert_eq!(row.unit, UnitId::One, "{}: a count or an answer has no unit", row.key);
        assert!(!row.scope.is_empty() || vocabulary.iter().filter(|other| other.key == row.key && other.is_number()).count() == 1, "{}: the key also names another quantity, so the mark needs a scope", row.key);
    }
    for entry in C::entries() {
        let found = design_case::issues::<C>(&entry, &design_case::seed::<C>(&entry, "marked").values);
        assert!(!found.iter().any(|issue| matches!(issue, CaseIssue::Fraction { .. } | CaseIssue::NotYesNo { .. })), "{}: {found:?}", entry.id);
    }
}
