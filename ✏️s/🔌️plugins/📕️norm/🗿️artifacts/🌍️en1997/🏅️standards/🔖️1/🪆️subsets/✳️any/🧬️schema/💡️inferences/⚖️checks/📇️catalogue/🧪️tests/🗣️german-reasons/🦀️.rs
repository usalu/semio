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

/// ⚖️ The shared law: whatever single input lacks or is wrong, the refusal reads in both languages and advises on an input.
#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1997Cases>();
}

/// 🗂️ A gap in the second ground test profile is named with the profile and the layer, and the row advises on the case, as the vocabulary holds the inputs of the first profile only.
#[test]
fn a_gap_in_a_further_profile_names_the_profile_and_the_layer() {
    let case = Case::new("profiles", AnnexChoice::De).with_n("d", 0.6).with_n("p1_h1", 4.0).with_n("p1_qs1", 5.0e4).with_n("p1_qb", 2.0e6).with_n("p2_h1", 3.0).with_n("p2_h3", 3.0);
    let refusal = evaluate_outcomes("PILE-11", &case).expect_err("gap");
    assert_eq!((refusal.code, refusal.en.as_str(), refusal.de.as_str()), ("input.missing", "Profile 2: The input “layer thickness 2” is missing", "Profil 2: Die Eingabe „Schichtdicke 2“ fehlt"));
    let rows = evaluate_case("PILE-11", &case);
    assert!(rows.len() == 1 && rows[0].status == CheckStatus::UnverifiedBasis && rows[0].remedies.iter().all(|remedy| remedy.target.path == "cases[id=profiles]") && !rows[0].remedies.is_empty(), "{rows:?}");
}

/// 🧭️ A refusal points at the input of a design case and at the row of an entity, never at a case the document does not hold.
#[test]
fn a_refusal_points_at_the_input_of_a_case_and_at_the_row_of_an_entity() {
    let case = Case::new("probe", AnnexChoice::De).with_n("gamma", 18_000.0);
    let paths = |rows: Vec<CheckResult>| rows.into_iter().flat_map(|row| row.remedies).map(|remedy| remedy.target.path).collect::<Vec<_>>();
    assert_eq!(paths(evaluate_case("RW-01", &case)), ["cases[id=probe].numbers[id=h].value"]);
    assert_eq!(paths(outcomes_to_results("RW-01", &case, evaluate_standalone("RW-01", &case))), ["catalogue[id=probe]"]);
}

/// 📚️ Every input an entry reads has a row in the vocabulary; without one nobody could enter it.
#[test]
fn every_input_of_every_entry_can_be_entered() {
    use semio_s_plugin_norm_compliance::design_case::spec;
    let absent: Vec<String> = registry().into_iter().flat_map(|entry| entry.inputs.iter().filter(|key| spec::<En1997Cases>(entry.id, key).is_none()).map(|key| format!("{} {key}", entry.id))).collect();
    assert!(absent.is_empty(), "{absent:?}");
}

/// 🔟️ The steps of an outcome are written once per language: the German ones with the decimal comma.
#[test]
fn the_steps_of_an_outcome_read_in_both_languages() {
    let compared = Outcome::force("sliding", "Sliding", "Gleiten", 1.5, 20.25).steps;
    assert_eq!((compared.en.as_str(), compared.de.as_str()), ("Sliding: demand 1.5000 vs resistance 20.2500", "Gleiten: Beanspruchung 1,5000 gegen Widerstand 20,2500"));
    let told = Outcome::number("i", "Gradient", "Gefälle", 0.0025).steps;
    assert_eq!((told.en.as_str(), told.de.as_str()), ("Gradient = 2.5000e-3", "Gefälle = 2,5000e-3"));
}
