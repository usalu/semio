use super::*;
use semio_s_plugin_norm_compliance::german_check_leaks;

#[test]
fn every_catalogue_entry_explains_missing_input_in_both_languages_and_names_it() {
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
