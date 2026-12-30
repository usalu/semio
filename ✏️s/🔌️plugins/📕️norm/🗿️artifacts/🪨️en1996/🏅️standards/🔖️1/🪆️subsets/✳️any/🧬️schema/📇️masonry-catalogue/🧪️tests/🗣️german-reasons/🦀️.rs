use super::*;
use semio_s_plugin_norm_compliance::german_check_leaks;

#[test]
fn every_catalogue_entry_explains_missing_input_in_both_languages() {
    let mut leaks = Vec::new();
    for entry in registry() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let case = Case::new("probe", annex);
            if let Err(refusal) = evaluate_outcomes(entry.id, &case) {
                assert!(refusal.en != refusal.de && !refusal.fields.is_empty(), "{}: {refusal}", entry.id);
            }
            leaks.extend(german_check_leaks(&evaluate_case(entry.id, &case)));
        }
    }
    assert!(leaks.is_empty(), "English sentences in German check texts: {leaks:#?}");
}

#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1996Cases>();
}

/// 🇩🇪️ Only the point inside a decimal number becomes a comma.
#[test]
fn a_formula_gets_the_comma_only_inside_a_decimal_number() {
    assert_eq!(german_formula("K=0.60, z=0.95 d; α=1.0e-5, x_c=.5 (EN 772-1 Table A.1, 6.1.3) M2.5 12.50."), "K=0,60, z=0,95 d; α=1,0e-5, x_c=.5 (EN 772-1 Table A.1, 6.1.3) M2.5 12,50.");
}
