use super::*;
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, DesignCase};

/// 🇩🇪️ The annex a demo case is evaluated with: the German one, except where it has no value and the case is rightly not decided.
fn annex_of(entry_id: &str) -> AnnexChoice {
    if entry_id == "PR-07" { AnnexChoice::En } else { AnnexChoice::De }
}

fn demo(entry_id: &str) -> Case {
    let row = catalogue_demo_cases().into_iter().find(|row| row.entry_id == entry_id).expect("demo case");
    case_input(AnnexChoice::De, &DesignCase::from(&row))
}

/// 🩹️ Whether the open row offers a remedy on the input `key`, for a list on its first element.
fn names(row: &CheckResult, key: &str) -> bool {
    row.id.contains(".input.") && row.remedies.iter().any(|remedy| [key.to_string(), format!("{key}.0")].iter().any(|key| remedy.target.path.ends_with(&format!("[id={key}].value"))))
}

fn without(mut case: Case, keys: &[&str]) -> Case {
    case.num.retain(|key, _| !keys.contains(&key.as_str()));
    case.text.retain(|key, _| !keys.contains(&key.as_str()));
    case
}

#[test]
fn every_valid_fallback_names_entries_and_inputs_of_the_catalogue() {
    for row in VALID_FALLBACKS {
        assert!(!row.en.is_empty() && !row.de.is_empty(), "{:?} states its reason", row.keys);
        for key in row.keys {
            assert!(case_inputs::VOCABULARY.iter().any(|input| input.key == *key), "{key} is no case input");
        }
        for id in row.entries {
            assert!(entry(id).is_some(), "{id} is no catalogue entry");
        }
    }
}

/// ⏱️ A coarse resolution and a short fire, so that evaluating an entry once per input stays fast; which inputs it reads does not depend on them.
const COARSE: &[(&str, f64)] = &[("t_min", 30.0), ("steps", 40.0), ("kappa_points", 20.0), ("bisect", 10.0)];

/// 🌱️ The complete demo case of every catalogue entry, whether or not the entry is reached through a design case: an input the examples leave empty and the evaluator asks for is filled with a value that has no effect.
fn complete_cases() -> Vec<(&'static str, Case)> {
    registry()
        .iter()
        .map(|row| {
            let listed = En1992Cases::entries().into_iter().find(|entry| entry.id == row.id).expect("case entry");
            let mut case = case_input(annex_of(row.id), &demo_case(&listed));
            for key in ["c2_left", "c2_right"].into_iter().filter(|key| row.inputs.contains(key)) {
                case = case.with_n(key, 1.0e6);
            }
            for (key, value) in COARSE {
                if let Some(entered) = case.num.get_mut(*key) {
                    *entered = *value;
                }
            }
            (row.id, case)
        })
        .collect()
}

fn entered(case: &Case) -> Vec<String> {
    case.num.keys().chain(case.text.keys()).chain(case.list.keys()).cloned().collect()
}

fn without_one(case: &Case, key: &str) -> Case {
    let mut case = without(case.clone(), &[key]);
    case.list.remove(key);
    case
}

/// 🧮️ Inputs that replace a value the entry otherwise computes from entered inputs, reads from its clause or drops as "none", or whose absence the row itself states (`m_char`: the section counts as cracked; `m_qp` of SL-06: the entered σ_s and x count as they are, for a cracked section).
const REPLACED: &[(&[&str], &[&str])] = &[
    (&["A-09"], &["i", "l0"]),
    (&["B-02"], &["fbd", "sigma_sd"]),
    (&["B-07"], &["fctd_t"]),
    (&["FA-03", "FA-05", "FA-08", "FA-11", "FA-13"], &["hef_eff"]),
    (&["FA-04"], &["n_rk_p0"]),
    (&["LQ-02"], &["eps_free"]),
    (&["LQ-03"], &["sigma_s", "m_char"]),
    (&["P-01"], &["opening_w"]),
    (&["SL-04", "BR-05"], &["act", "sigma_s_allowed"]),
    (&["SL-06"], &["alpha_e", "sigma_s", "m_char", "m_qp"]),
    (&["V-02"], &["n_ed", "sigma_cp"]),
    (&["V-03", "BR-03"], &["cot_theta"]),
];

/// 🕳️ A design case never fills an input itself: every input an evaluator assumes is offered by its entry, and without any one input either whole rows are gone and the rest keep their values, or the case is open and names what is missing.
#[test]
fn no_design_case_hides_a_default() {
    let (mut locked, mut hidden, mut internal) = (std::collections::BTreeSet::new(), Vec::new(), std::collections::BTreeSet::new());
    let coded = |text: &str| text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').any(|word| word.contains('_') && word.split('_').any(|part| part.len() > 3) && case_inputs::VOCABULARY.iter().any(|input| input.key == word));
    for (id, full) in complete_cases() {
        let offered = entry(id).expect("entry").inputs;
        let rows = |case: &Case| evaluate_case(id, case).into_iter().map(|row| (row.id.clone(), row.utilization.to_bits(), row.limit.value.to_bits(), row.explanation.en.clone())).collect::<Vec<_>>();
        let complete = rows(&full);
        assert!(!complete.iter().any(|row| row.3.contains("own assumption") || row.0.contains(".input.")), "{id}: the demo case is complete: {complete:#?}");
        for key in entered(&full) {
            let case = without_one(&full, &key);
            let copies: Vec<LocalizedCopy> = evaluate_case(id, &case).into_iter().flat_map(|row| [row.title, row.explanation].into_iter().chain(row.remedies.into_iter().map(|remedy| remedy.action))).collect();
            internal.extend(copies.into_iter().flat_map(|copy| [copy.en, copy.de]).filter(|text| coded(text)));
            let (_, read) = record_fallbacks(|| evaluate_outcomes(id, &case).is_ok());
            locked.extend(read.keys().filter(|key| !is_valid_fallback(id, key) && !offered.contains(&key.as_str())).map(|key| format!("{id}.{key}")));
            if is_valid_fallback(id, &key) || REPLACED.iter().any(|(entries, keys)| entries.contains(&id) && keys.contains(&key.as_str())) {
                continue;
            }
            let left = rows(&case);
            let open = left.iter().any(|row| row.0.contains(".input.") || row.3.contains("own assumption"));
            if !open && !left.iter().all(|row| complete.iter().any(|full| (&full.0, full.1, full.2) == (&row.0, row.1, row.2))) {
                hidden.push(format!("{id}.{key}"));
            }
        }
    }
    assert!(internal.is_empty(), "texts with the key of an input: {internal:#?}");
    assert!(locked.is_empty(), "assumed inputs that no form offers: {locked:?}");
    assert!(hidden.is_empty(), "inputs whose absence changes a value without a word: {hidden:?}");
}

#[test]
fn a_missing_input_opens_the_case_and_a_valid_fallback_does_not() {
    let rows = |case: &Case| evaluate_case("V-05", case);
    let light = demo("V-05").with_n("v_ed", 1.0e5);
    let [open]: [CheckResult; 1] = rows(&without(light.clone(), &["roughness", "beta"])).try_into().expect("one open row");
    assert_eq!((open.id.as_str(), open.status), ("en1992.v-05.input.case-v-05", CheckStatus::UnverifiedBasis));
    assert!(open.explanation.en.contains("is missing") && open.explanation.de.contains("fehlt"), "{}", open.explanation.de);
    assert_eq!(open.remedies.iter().map(|r| r.target.path.as_str()).collect::<Vec<_>>(), ["cases[id=case-v-05].texts[id=roughness].value"]);
    assert!(rows(&without(light, &["beta"])).iter().all(|row| !row.id.contains(".input.") && !row.explanation.en.contains("own assumption")));
    let heavy = rows(&without(demo("V-05").with_n("v_ed", 1.0e9), &["roughness"]));
    assert!(heavy.iter().any(|row| row.status == CheckStatus::Fail && row.explanation.en.contains("own assumption, not entered: Roughness of the interface = Rough]") && row.explanation.de.contains("eigene Annahme, nicht eingegeben: Rauigkeit der Fuge = Rau]")));
    assert!(heavy.iter().any(|row| row.id.contains(".input.")) && heavy.iter().all(|row| row.status == CheckStatus::Fail || row.id.contains(".input.")));
}

#[test]
fn the_edges_the_type_and_the_installation_factor_of_an_anchor_are_never_assumed() {
    let complete = complete_cases();
    for (id, keys) in [("FA-04", &["gamma_inst"][..]), ("FA-05", &["gamma_inst", "type", "e_nx", "e_ny", "x_min", "x_max", "y_min", "y_max"][..]), ("FA-08", &["gamma_inst", "type", "e_nx", "e_ny", "x_min", "x_max", "y_min", "y_max"][..]), ("FA-09", &["gamma_inst", "c2_left", "c2_right", "e_v"][..])] {
        let case = &complete.iter().find(|row| row.0 == id).expect("entry").1;
        for key in keys {
            let rows = evaluate_case(id, &without_one(case, key));
            assert!(rows.iter().all(|row| matches!(row.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis)), "{id} without {key}");
            assert!(rows.iter().any(|row| names(row, key)), "{id} names {key}");
        }
    }
}

/// 📖️ A row names each offered input for which a value of the standard stands in, with its source and status in both languages; an entered value, a cautious choice and a member check have no such note.
#[test]
fn a_value_of_the_standard_is_named_where_it_stands_in_for_an_input() {
    let note = "[not entered, value of the standard: ";
    let mut named = std::collections::BTreeSet::new();
    for (id, full) in complete_cases() {
        for key in entry(id).expect("entry").inputs.iter().filter(|key| is_valid_fallback(id, key)) {
            let case = without_one(&full, key);
            let (_, read) = record_fallbacks(|| evaluate_outcomes(id, &case).is_ok());
            let standard = read.contains_key(*key) && VALID_FALLBACKS.iter().any(|row| row.standard && row.keys.contains(key) && (row.entries.is_empty() || row.entries.contains(&id)));
            let texts: Vec<LocalizedCopy> = evaluate_case(id, &case).into_iter().filter(|row| !row.id.contains(".input.")).map(|row| row.explanation).collect();
            let name = input_name(id, key);
            let part = |text: &str, start: &str, end: &str, name: &str| text.split_once(start).and_then(|(_, rest)| rest.split_once(end)).is_some_and(|(items, _)| items.split("; ").filter_map(|item| item.strip_prefix(name)).any(|rest| rest.starts_with(" = ") || rest.starts_with(" (")));
            for text in &texts {
                assert_eq!((part(&text.en, note, "; not compared with", &name.en), part(&text.de, "[nicht eingegeben, Wert der Norm: ", "; nicht mit der gedruckten", &name.de)), (standard, standard), "{id} without {key}: {}", text.en);
            }
            if standard && !texts.is_empty() {
                named.insert(format!("{id}.{key}"));
                assert!(evaluate_rows(id, &case, false).iter().all(|row| !row.explanation.en.contains(note)), "{id}: a member check states no input");
            }
        }
    }
    for pair in ["A-09.as", "A-09.phi_ef", "A-09.rm", "A-10.ei", "A-11.c0", "BR-08.as", "R-02.moisture", "SL-06.wk_lim", "V-03.z"] {
        assert!(named.contains(pair), "{pair} is named: {named:?}");
    }
}

#[test]
fn an_additional_check_asks_for_all_of_its_inputs() {
    let steel = Case::new("a", AnnexChoice::De).with_n("n_ed", 1.0e4).with_n("v_ed", 5.0e3).with_n("n_rd_s", 4.0e4);
    let open = |case: &Case| evaluate_case("FA-10", case).into_iter().find(|row| row.id.contains(".input."));
    assert!(open(&steel).is_some_and(|row| names(&row, "v_rd_s")));
    let steel = steel.with_n("v_rd_s", 2.0e4);
    assert!(open(&steel).is_none());
    assert!(open(&steel.with_n("n_rd_c", 3.0e4).with_n("v_rd_c", 2.0e4)).is_some_and(|row| ["n_rd_p", "n_rd_sp", "n_rd_cb", "v_rd_cp"].iter().all(|key| names(&row, key))));
}

#[test]
fn a_refusal_is_a_failure_an_open_basis_or_no_effect() {
    let only = |id: &str, case: &Case| {
        let mut rows = evaluate_case(id, case);
        assert_eq!(rows.len(), 1, "{id}");
        rows.remove(0)
    };
    assert_eq!(only("S-06", &demo("S-06").with_n("n_ed", 5.0e7)).status, CheckStatus::Fail);
    let open = only("V-05", &without(demo("V-05"), &["bi"]));
    assert_eq!(open.status, CheckStatus::UnverifiedBasis);
    assert!(names(&open, "bi") && open.explanation.en != open.explanation.de, "{}", open.explanation.de);
}

#[test]
fn no_demo_case_rests_on_an_own_assumption() {
    let assumed: Vec<String> = catalogue_demo_cases().iter().flat_map(|row| evaluate_case(&row.entry_id, &case_input(annex_of(&row.entry_id), &DesignCase::from(row)))).filter(|r| r.explanation.en.contains("own assumption") || r.id.contains(".input.")).map(|r| format!("{}: {}", r.id, r.explanation.en)).collect();
    assert!(assumed.is_empty(), "{assumed:#?}");
}
