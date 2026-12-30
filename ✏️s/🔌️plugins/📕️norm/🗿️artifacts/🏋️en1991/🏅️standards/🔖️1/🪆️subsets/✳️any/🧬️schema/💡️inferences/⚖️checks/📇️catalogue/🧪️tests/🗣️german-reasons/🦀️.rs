use super::*;
use semio_s_plugin_norm_compliance::german_check_leaks;

fn demo(id: &str, annex: AnnexChoice) -> Case {
    let row = catalogue_demo_cases().into_iter().find(|row| row.entry_id == id).unwrap_or_else(|| panic!("{id} has a demo case"));
    case_input(annex, &semio_s_plugin_norm_compliance::design_case::DesignCase::from(&row))
}

fn names(check: &CheckResult, key: &str) -> bool { check.remedies.iter().any(|remedy| remedy.target.path.contains(&format!("[id={key}]")) || remedy.target.path.contains(&format!("[id={key}."))) }

/// ⚖️ Whatever single input a case lacks or gets wrong, its refusal reads in both languages and names an input to correct.
#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1991Cases>();
}

/// 🎯️ Every number, choice and series of every complete demo case is replaced by wrong values: no refusal leaks English into German, and an open one offers a remedy.
#[test]
fn every_refusal_of_a_wrong_value_is_german_and_offers_a_remedy() {
    let (mut faults, mut refusals) = (Vec::new(), 0);
    for entry in registry() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let full = demo(entry.id, annex);
            if evaluate_outcomes(entry.id, &full).is_err() { continue; }
            let numbers = full.num.keys().flat_map(|key| [-1.0, 0.0, 0.5, 1.0e300, f64::INFINITY, f64::NAN].map(|value| (key, full.clone().with_n(key, value))));
            let texts = full.text.keys().map(|key| (key, full.clone().with_s(key, "Q9")));
            let series = full.vec.keys().map(|key| (key, full.clone().with_v(key, &[])));
            for (key, case) in numbers.chain(texts).chain(series) {
                let Err(refusal) = evaluate_outcomes(entry.id, &case) else { continue };
                refusals += 1;
                let checks = evaluate_case(entry.id, &case);
                let open = checks[0].status == CheckStatus::UnverifiedBasis;
                if !german_check_leaks(&checks).is_empty() || (open && checks[0].remedies.is_empty()) {
                    faults.push(format!("{} {key}: {refusal} | {}", entry.id, checks[0].explanation.de));
                }
            }
        }
    }
    assert!(faults.is_empty(), "refusals with English in German or without a remedy: {faults:#?}");
    assert!(refusals > 300, "{refusals} refusals");
}

/// 🗣️ Refusals the demo cases do not reach, with a part of their German sentence and the inputs they point at.
#[test]
fn refusals_beyond_the_demo_cases_say_what_to_correct() {
    let (en, de) = (|id: &str| demo(id, AnnexChoice::En), |id: &str| demo(id, AnnexChoice::De));
    let empty = |annex| Case::new("empty", annex);
    let cases: [(&str, Case, &str, &[&str]); 20] = [
        ("E11.01", en("E11.01").with_s("material2", "peat"), "keine Wichte für „peat“", &["material2", "gamma2"]),
        ("E11.02", de("E11.02").with_n("wall_load", 7000.0), "Die Wand wiegt 7,00 kN/m", &["wall_load"]),
        ("E11.03", de("E11.03").with_s("category", "A"), "keine Kategorie A; sie hat A1", &["category"]),
        ("E11.05", de("E11.05").with_s("category", "Z"), "für die Kategorie Z keine eigene Geländerlast", &["category"]),
        ("E12.03", de("E12.03").with_s("bb_source", "typical_use").with_n("bb_use_chi", 1.5), "muss größer als 0 und höchstens 1 sein", &["bb_use_chi"]),
        ("E12.03", de("E12.03").with_s("bb_source", "survey").with_n("bb_survey_mj", -1.0), "muss mindestens 0 MJ/m² sein", &["bb_survey_mj"]),
        ("E12.03.1", de("E12.03.1").with_s("bb_brigade", "onsite_two").with_n("bb_response_min", 12.0), "muss größer als 0 min und kleiner als 10 min sein", &["bb_response_min"]),
        ("E12.03.1", de("E12.03.1").with_s("bb_failure_group", "agricultural").with_s("bb_consequence", "high"), "keinen Zielwert für landwirtschaftliche Gebäude", &["bb_consequence"]),
        ("E12.10", en("E12.10").with_v("times_min", &[0.0, 0.0]).with_v("temps_c", &[20.0, 30.0]), "Die Zeiten müssen von Wert zu Wert zunehmen", &["times_min"]),
        ("E12.10", en("E12.10").with_v("temps_c", &[20.0]), "Zu jeder Zeit gehört eine Temperatur", &["temps_c"]),
        ("E13.01", de("E13.01").with_n("c_e", 0.0), "muss größer als 0 sein", &["c_e"]),
        ("E13.10", de("E13.10").with_n("n_years", 4.0), "muss mindestens 5 a sein", &["n_years"]),
        ("E14.06", empty(AnnexChoice::En).with_n("n_years", 1.0), "muss größer als 1 a sein", &["n_years"]),
        ("E14.16", empty(AnnexChoice::En).with_n("q_p", 500.0), "Breite und Luftdichte", &["b", "rho", "c_fr", "a_fr"]),
        ("E17.07", en("E17.07").with_v("p_d_h", &[]), "diese Listen sind leer oder kürzer: Schadenswahrscheinlichkeit", &["p_d_h"]),
        ("E2.18.3", en("E2.18.3").with_n("rail_aero_clearance_min", 5.0).with_n("rail_aero_clearance_max", 3.0), "Der kleinste Abstand", &["rail_aero_clearance_min", "rail_aero_clearance_max"]),
        ("E3.02", en("E3.02").with_n("wheels", 2.5), "muss eine ganze Zahl sein", &["wheels"]),
        ("E3.03", empty(AnnexChoice::En), "Die Werte mindestens einer Kraft eingeben", &["sum_q_r", "skew_rad", "s_b"]),
        ("E4.01", empty(AnnexChoice::En), "Siloinhalt angeben", &["capacity_t", "hc", "dc"]),
        ("E4.09.1", en("E4.09.1").with_n("tank_pressure_min", 9.0e3).with_n("tank_pressure_max", 1.0e3), "Der minimale Druck", &["tank_pressure_min", "tank_pressure_max"]),
    ];
    for (entry, case, sentence, keys) in cases {
        let check = &evaluate_case(entry, &case)[0];
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{entry}");
        assert!(check.explanation.de.contains(sentence), "{entry}: {}", check.explanation.de);
        for key in keys { assert!(names(check, key), "{entry} points at {key}: {}", check.explanation.de); }
        assert_eq!(check.remedies.len() == 1, keys.len() == 1, "{entry} points at nothing else: {:?}", check.remedies);
    }
}

/// ❄️ The exceptional snow load is not applicable once the site is entered as outside the North German lowland, whatever else is missing, and says that this limit is unverified; without the answer the case stays open and asks for it.
#[test]
fn the_exceptional_snow_load_follows_the_entered_lowland() {
    let outside = &evaluate_case("E13.09", &Case::new("south", AnnexChoice::De).with_n("north_german_lowland", 0.0))[0];
    assert_eq!(outside.status, CheckStatus::NotApplicable);
    assert!(outside.explanation.de.contains("nicht am gedruckten Anhang geprüft") && outside.explanation.en.contains("not verified against the printed annex"));
    assert!(outside.ndps().iter().any(|cited| *cited == "ndp.en1991.1-3.exceptional-factor"), "{:?}", outside.ndps());
    let unanswered = &evaluate_case("E13.09", &Case::new("open", AnnexChoice::De))[0];
    assert_eq!(unanswered.status, CheckStatus::UnverifiedBasis);
    assert!(names(unanswered, "north_german_lowland"));
}

/// 🔟 A shared formula gets the decimal comma in German; names written onto a letter and numbers with several points stay.
#[test]
fn a_shared_formula_reads_with_the_decimal_comma_in_german() {
    assert_eq!(commas("k_r = 0.19(z₀/0.05)^0.07 = 1.25e-3."), "k_r = 0,19(z₀/0,05)^0,07 = 1,25e-3.");
    assert_eq!(commas("BB.10, E4.02, D.1–D.5, 6.3.1.2: x = +0.2, −0.3 m."), "BB.10, E4.02, D.1–D.5, 6.3.1.2: x = +0,2, −0,3 m.");
}

/// 🔟 The steps of every complete demo case write numbers with a point in English and with a comma in German; only clause numbers keep the point there.
#[test]
fn the_steps_of_every_demo_case_use_the_decimal_sign_of_their_language() {
    let clause = |before: &str, word: &str| matches!(before.trim_start_matches('('), "Gleichung" | "Bild" | "Tabelle" | "Abschnitt") || word.starts_with("(6.");
    let comma = |text: &str| text.char_indices().any(|(at, sign)| sign == ',' && text[..at].ends_with(|c: char| c.is_ascii_digit()) && text[at + 1..].starts_with(|c: char| c.is_ascii_digit()));
    let (mut faults, mut read) = (Vec::new(), 0);
    for entry in registry() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            for outcome in evaluate_outcomes(entry.id, &demo(entry.id, annex)).unwrap_or_default() {
                read += 1;
                let words: Vec<&str> = outcome.steps_de.split_whitespace().collect();
                let point = words.iter().enumerate().any(|(at, word)| commas(word) != **word && !clause(at.checked_sub(1).map_or("", |before| words[before]), word));
                if point || comma(&outcome.steps) { faults.push(format!("{} {}: {} | {}", entry.id, outcome.key, outcome.steps, outcome.steps_de)); }
            }
        }
    }
    assert!(faults.is_empty(), "steps with the decimal sign of the other language: {faults:#?}");
    assert!(read > 100, "{read} outcomes");
}

/// 🗣️ Titles, steps and remedies of every calculated demo case read as German: no English sentence and none of the short English words the steps once shared.
#[test]
fn every_calculated_demo_case_reads_as_german() {
    let english = ["Duration", "Group", "margin", "depth", "given", "wind zone", "Category", "Remaining", "controlled", "slender", "squat", " on ", " with ", "Table ", "Equation"];
    let mut faults = Vec::new();
    for entry in registry() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let checks = evaluate_case(entry.id, &demo(entry.id, annex));
            faults.extend(german_check_leaks(&checks));
            faults.extend(checks.iter().filter(|check| english.iter().any(|word| check.explanation.de.contains(word))).map(|check| format!("{}: {}", check.id, check.explanation.de)));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    assert_eq!((case_word("material", "steel", true), case_word("material", "soil_fill", false), case_word("material", "peat", true)), ("Stahl", "Soil fill", "peat"));
    for occupancy in { use semio_s_artifact_norm_en1991_model::FireOccupancy as O; [O::Dwelling, O::Office, O::Hospital, O::School, O::Hotel, O::Library, O::Shopping, O::Theatre, O::Transport] } {
        assert_eq!(part_1_2::occupancy_de(occupancy), form_word("fireOccupancy", part_1_2::occupancy_name(occupancy), true));
    }
    assert_eq!((form_word("constructionActivity", "concreting", true), form_word("roofType", " Hipped ", false), form_word("material", "brick", true), form_word("material", "peat", false)), ("Betonieren", "Hipped roof", "Ziegel", "peat"));
}
