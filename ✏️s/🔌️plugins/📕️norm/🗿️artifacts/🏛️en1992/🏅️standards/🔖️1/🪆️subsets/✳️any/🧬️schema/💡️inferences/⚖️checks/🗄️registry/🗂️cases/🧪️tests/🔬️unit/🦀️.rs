use super::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn every_catalogue_entry_evaluates_from_the_demo_document() {
    let rows = catalogue_demo_cases();
    assert_eq!(rows.len(), En1992Cases::entries().iter().filter(|entry| is_case_entry(entry.id)).count());
    for row in &rows {
        let results = evaluate_design_case(&design_case::DesignCase::from(row), AnnexChoice::De);
        assert!(!results.is_empty(), "entry {} yields no result", row.entry_id);
        let prefix = format!("cases[id={}]", row.id);
        assert!(results.iter().all(|result| result.subject.path.starts_with(&prefix)), "entry {} is not addressed to its case row", row.entry_id);
    }
}

#[test]
fn demo_case_ids_are_unique_and_addressable() {
    let rows = catalogue_demo_cases();
    let ids: std::collections::BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids.len(), rows.len());
    assert!(ids.iter().all(|id| !id.contains(['.', ']', '='])));
}

#[test]
fn every_demo_case_evaluates_its_entry_instead_of_reporting_missing_inputs() {
    let silent: Vec<String> = catalogue_demo_cases()
        .iter()
        .filter(|row| [AnnexChoice::En, AnnexChoice::De].into_iter().all(|annex| evaluate_design_case(&design_case::DesignCase::from(*row), annex).iter().all(|result| result.id.contains(".input.") || result.status == semio_s_plugin_norm_compliance::CheckStatus::NotApplicable)))
        .map(|row| row.entry_id.clone())
        .collect();
    assert!(silent.is_empty(), "entries whose demo case reports no evaluated result: {silent:?}");
}

#[test]
fn the_vector_demo_values_reach_the_evaluator_input() {
    let rows = catalogue_demo_cases();
    let row = rows.iter().find(|row| row.entry_id == "ST-04").expect("ST-04 demo case");
    let input = case_input(AnnexChoice::De, &design_case::DesignCase::from(row));
    assert_eq!(input.list.get("node_x").map(Vec::len), Some(3));
    assert_eq!(input.list.get("support_node").map(Vec::len), Some(3));
}

#[test]
fn an_entry_is_a_case_or_an_entity_check_never_both() {
    let rows = catalogue_demo_cases();
    for entry in En1992Cases::entries() {
        let has_case = rows.iter().any(|row| row.entry_id == entry.id);
        let realised = matches!(entity_cases::reach::route_of(entry.id), Some(entity_cases::reach::Route::Entity(_) | entity_cases::reach::Route::Check(_)));
        assert_ne!(has_case, realised, "{} is both or neither", entry.id);
    }
}

#[test]
fn the_committed_demo_document_equals_the_seeded_cases_and_covers_the_registry() {
    let fixture = fixture_text!("../../../../../🧪️tests/🧫️fixtures/📇️catalogue/📚️demo-document/🔣️.json");
    let rows = catalogue_demo_cases();
    assert_eq!(fixture.matches("\"entryId\":").count(), rows.len(), "the demo document has a different number of cases than the seeded demo");
    for row in &rows {
        assert!(fixture.contains(&format!("\"id\": \"{}\"", row.id)) && fixture.contains(&format!("\"entryId\": \"{}\"", row.entry_id)), "{} is missing from the demo document", row.id);
    }
    let rows_with_values: usize = rows.iter().map(|row| row.numbers.len() + row.texts.len()).sum();
    assert_eq!(fixture.matches("\"value\":").count(), rows_with_values, "the demo document values drifted from the seeded demo");
    for entry in En1992Cases::entries() {
        assert!(rows.iter().any(|row| row.entry_id == entry.id) || !is_case_entry(entry.id), "{} has neither a case nor an entity check", entry.id);
    }
}

/// 🎚️ Values that let a choice show: entries, numbers to enter, inputs to leave out, where the examples cover the effect of a choice.
const TELLING: &[(&[&str], &[(&str, f64)], &[&str])] = &[
    (&["A-06"], &[("xu_d", 0.1)], &[]),
    (&["B-07"], &[("t", 3.0)], &["fctd_t"]),
    (&["BR-02", "D-03", "D-04", "LQ-05"], &[("phi", 8.0), ("fck", 20.0)], &[]),
    (&["FA-01"], &[("y_compression", -75.0)], &[]),
    (&["FA-09"], &[("c2_left", 1.0e6), ("c2_right", 1.0e6)], &[]),
    (&["LQ-01"], &[("class", 0.0)], &[]),
    (&["M-04"], &[("t", 7.0)], &[]),
    (&["SL-05"], &[("restraint", 1.0)], &[]),
    (&["SL-06"], &[], &["wk_lim"]),
    (&["PR-07"], &[], &["r_sup", "r_inf"]),
];

/// 🟰️ Choices with the same rule: entries, input, the groups and why. The clause references are not checked against the printed standards.
const SAME: &[(&[&str], &str, &[&[&str]], &str)] = &[
    (&["A-06"], "steel_class", &[&["B", "C"]], "5.5(4)"),
    (&["BR-02", "D-03", "D-04", "LQ-05"], "exposure", &[&["XC2", "XC3"], &["XD1", "XS1"], &["XD2", "XS2"], &["XD3", "XS3"]], "Table 4.4N"),
    (&["BR-05"], "exposure", &[&["X0", "XC1", "XC2", "XC3", "XC4", "XD1", "XD2", "XD3", "XS1", "XS2", "XS3"]], "EN 1992-2 Table 7.101N, without bonded tendons"),
    (&["LQ-01", "SL-06"], "exposure", &[&["X0", "XC1"], &["XC2", "XC3", "XC4", "XD1", "XD2", "XD3", "XS1", "XS2", "XS3"]], "Table 7.1N"),
    (&["BR-04", "F-03", "F-04", "F-07"], "kind", &[&["pretensioned", "post_strand_plastic"]], "Table 6.4N"),
    (&["BR-04"], "tendon_kind", &[&["pretensioned", "post_strand_plastic"]], "Table 6.4N"),
    (&["D-06", "R-01"], "kind", &[&["beam", "beam_ss"]], "a beam without further detail is simply supported, the less favourable table"),
    (&["F-01"], "structure", &[&["bridge", "crane", "railway"]], "6.8.1"),
    (&["PR-07"], "bond", &[&["pre_tensioned", "unbonded"]], "5.10.9(1)"),
];

type Row = (String, CheckStatus, u64, u64, u64);

/// 🔽️ Every offered value of every picker of a design case is calculated by its own rule or refused: two values with the same results are listed in [`SAME`], and nothing listed there differs.
#[test]
fn every_offered_choice_of_a_design_case_has_its_own_result_or_is_refused() {
    let mut faults = Vec::new();
    for listed in En1992Cases::entries() {
        let id = listed.id;
        let mut case = case_input(AnnexChoice::De, &demo_case(&listed));
        for (_, numbers, left_out) in TELLING.iter().filter(|row| row.0.contains(&id)) {
            case.num.retain(|key, _| !left_out.contains(&key.as_str()));
            case.num.extend(numbers.iter().map(|(key, value)| (key.to_string(), *value)));
        }
        let pickers: Vec<(&str, Vec<&str>)> = entry(id)
            .expect("entry")
            .inputs
            .iter()
            .filter_map(|key| design_case::spec::<En1992Cases>(id, key))
            .filter(|row| !row.choices.is_empty())
            .map(|row| (row.key, row.choices.iter().map(|choice| choice.value).collect()))
            .collect();
        for (key, values) in &pickers {
            let mut bases = vec![case.clone()];
            for (other, others) in pickers.iter().filter(|picker| picker.0 != *key) {
                bases = bases.iter().flat_map(|base| others.iter().map(move |value| base.clone().with_s(other, value))).collect();
            }
            let results: Vec<(&str, Vec<Row>)> = values
                .iter()
                .map(|value| {
                    let rows = [AnnexChoice::En, AnnexChoice::De].into_iter().flat_map(|annex| bases.iter().map(move |base| Case { annex, ..base.clone().with_s(key, value) })).flat_map(|case| evaluate_case(id, &case));
                    (*value, rows.map(|row| (row.id, row.status, row.utilization.to_bits(), row.limit.value.to_bits(), row.computed.value.to_bits())).collect())
                })
                .collect();
            let refused = |rows: &[Row]| rows.iter().all(|row| row.0.contains(".input."));
            if results.iter().all(|(_, rows)| refused(rows)) {
                faults.push(format!("{id}.{key}: no choice is calculated"));
            }
            for (at, (first, rows)) in results.iter().enumerate().filter(|(_, (_, rows))| !refused(rows)) {
                for (second, others) in results[at + 1..].iter().filter(|(_, rows)| !refused(rows)) {
                    let listed = SAME.iter().any(|row| row.0.contains(&id) && row.1 == *key && row.2.iter().any(|group| group.contains(first) && group.contains(second)));
                    if (rows == others) != listed {
                        faults.push(format!("{id}.{key}: {first} and {second} give {} results", if listed { "different" } else { "the same" }));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// 🔒️ A wall end and a round column at an edge or a corner fail when even the full perimeter with β = 1 cannot carry the load, and stay open below that limit; what does not depend on the perimeter is judged as usual.
#[test]
fn a_wall_end_and_a_round_edge_column_fail_only_where_the_full_perimeter_proves_it() {
    let of = |id: &str| case_input(AnnexChoice::De, &demo_case(&En1992Cases::entries().into_iter().find(|entry| entry.id == id).expect("entry"))).with_n("delta_v", 0.0).with_n("p_force", 0.0);
    for case in [of("P-01").with_s("position", "wall_end"), of("P-01").with_s("position", "edge").with_n("circular", 1.0)] {
        let rows = evaluate_case("P-01", &case);
        assert_eq!(rows.iter().map(|row| (row.id.contains(".input."), row.status)).collect::<Vec<_>>(), [(true, CheckStatus::UnverifiedBasis)]);
    }
    for id in ["P-03", "P-04", "P-05", "P-07"] {
        for (position, circular) in [("wall_end", 0.0), ("edge", 1.0), ("corner", 1.0)] {
            for annex in [AnnexChoice::En, AnnexChoice::De] {
                let rows = |load: f64| evaluate_case(id, &Case { annex, ..of(id).with_s("position", position).with_n("circular", circular).with_n("v_ed", load) });
                let judged = |rows: &[CheckResult]| rows.iter().filter(|row| row.id.contains(".util")).map(|row| (row.status, row.utilization)).collect::<Vec<_>>();
                let heavy = rows(1.0e8);
                assert!(!judged(&heavy).is_empty() && judged(&heavy).iter().all(|row| row.0 == CheckStatus::Fail), "{id} {position}");
                assert!(heavy.iter().filter(|row| row.id.contains(".util")).all(|row| row.explanation.en.contains("shorter than the full one") && row.explanation.de.contains("kürzer als der hier angesetzte volle")), "{id} {position}");
                let limit = 1.0e8 / judged(&heavy).iter().map(|row| row.1).fold(0.0, f64::max);
                let (below, above) = (rows(limit * 0.99), rows(limit * 1.01));
                assert!(judged(&below).is_empty() && judged(&above).iter().any(|row| row.0 == CheckStatus::Fail), "{id} {position}");
                for rows in [&below, &above] {
                    let open: Vec<&CheckResult> = rows.iter().filter(|row| row.id.contains(".input.")).collect();
                    assert!(open.len() <= 1 && open.iter().all(|row| row.status == CheckStatus::UnverifiedBasis && row.explanation.en.contains("no confirmed rule") && row.explanation.de.contains("keine bestätigte Regel")), "{id} {position}");
                }
                assert!(below.iter().any(|row| row.id.contains(".input.")), "{id} {position} stays open below the limit");
            }
        }
        assert!(evaluate_case(id, &of(id)).iter().all(|row| !row.id.contains(".input.")), "{id}");
    }
}

/// 🧮️ The small-column reduction of the resistance holds for a full perimeter only, so it never makes the bound of a wall end fail.
#[test]
fn the_bound_of_a_wall_end_leaves_out_the_reduction_for_small_columns() {
    let small = case_input(AnnexChoice::De, &demo_case(&En1992Cases::entries().into_iter().find(|entry| entry.id == "P-03").expect("entry"))).with_n("c1", 100.0).with_n("c2", 100.0).with_n("v_ed", 1.0e8);
    let of = |position: &str| evaluate_case("P-03", &small.clone().with_s("position", position)).into_iter().find(|row| row.id.contains(".util.")).expect("row");
    assert!(of("wall_end").limit.value > of("interior").limit.value && of("wall_end").utilization < of("interior").utilization);
}

/// 📏 The outer perimeter of the stud rings is that of the entered position: at the distance `r_out` the perimeter has the length `u_out`.
#[test]
fn the_stud_rings_reach_the_outer_perimeter_of_the_column_position() {
    use punching_and_struts::{position_of, u_at_offset};
    let base = case_input(AnnexChoice::De, &demo_case(&En1992Cases::entries().into_iter().find(|entry| entry.id == "P-04").expect("entry")));
    for position in ["interior", "edge", "corner"] {
        let case = base.clone().with_s("position", position);
        let out = evaluate_outcomes("P-04", &case).expect("outcomes");
        let of = |key: &str| out.iter().find(|row| row.key == key).expect(key).value() * 1.0e3;
        let reached = u_at_offset(position_of(position).expect("position"), case.num["c1"], case.num["c2"], of("r_out"));
        assert!((reached - of("u_out")).abs() <= 1.0e-6 * reached.abs(), "{position}: {reached} against {}", of("u_out"));
    }
    let round = evaluate_outcomes("P-04", &base.clone().with_n("circular", 1.0)).expect("outcomes");
    let of = |key: &str| round.iter().find(|row| row.key == key).expect(key).value() * 1.0e3;
    assert!((std::f64::consts::PI * (base.num["c1"] + 2.0 * of("r_out")) - of("u_out")).abs() <= 1.0e-6 * of("u_out"));
}

/// 🙅️ Every refusal of a design case reads in both languages and gives an advice.
/// 📐️ Shear reinforcement stands at 45° to 90° (9.2.2(1)), bent-up punching bars at 30° to 90° (9.4.3(4)); outside of it the angle is refused by name and nothing is calculated with it.
#[test]
fn an_impossible_link_angle_is_refused_by_name() {
    for (entry, angle, refused) in [("BR-03", 900_000.0, true), ("BR-03", 9.0, true), ("BR-03", 0.0, true), ("BR-03", 45.0, false), ("V-05", 100.0, true), ("DT-03", 40.0, true), ("P-04", 29.0, true), ("P-04", 30.0, false)] {
        let mut case = demo_case(En1992Cases::entries().iter().find(|known| known.id == entry).expect("an entry"));
        case.values = case.values.with_number("alpha_deg", angle);
        let results = evaluate_design_case(&case, AnnexChoice::De);
        let named = |result: &CheckResult| result.id.starts_with("case.") && result.id.ends_with(".alpha_deg") && result.explanation.en.contains("not calculated") && result.explanation.de.contains("nicht berechnet");
        assert_eq!(results.iter().all(named), refused, "{entry} at {angle}°: {results:?}");
        assert!(!refused || results.iter().all(|result| result.status == semio_s_plugin_norm_compliance::CheckStatus::Fail), "{entry} at {angle}°");
    }
}

/// 🧱️ Dense reinforcement never raises the resistance of a short anchor, and an anchor without this entry gets the smaller one (EN 1992-4 7.2.1.4(6)).
#[test]
fn dense_reinforcement_reduces_the_concrete_cone_of_a_short_anchor() {
    let resistance = |depth: f64, dense: Option<f64>| {
        let case = Case::new("short", AnnexChoice::De).with_n("fck", 30.0).with_n("hef", depth).with_n("cracked", 1.0);
        let case = dense.map_or(case.clone(), |value| case.with_n("dense_reinforcement", value));
        evaluate_outcomes("FA-13", &case).expect("a resistance").iter().find(|outcome| outcome.key == "v_rk_cp").expect("V_Rk,cp").value()
    };
    let (wide, dense, silent) = (resistance(50.0, Some(0.0)), resistance(50.0, Some(1.0)), resistance(50.0, None));
    assert!((dense / wide - 0.75).abs() < 1e-12 && silent == dense, "{wide} {dense} {silent}");
    assert_eq!(resistance(100.0, Some(0.0)), resistance(100.0, Some(1.0)), "from 100 mm on the reinforcement does not matter");
}

#[test]
fn every_refusal_is_bilingual_and_gives_an_advice() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1992Cases>();
}

/// 🙅️ What a refusal means for its row, and that the advice reaches the user: it survives the shared evaluation of a stored case.
#[test]
fn a_refused_case_has_the_status_and_the_advice_of_its_reason() {
    type Edit = fn(design_case::CaseValues) -> design_case::CaseValues;
    fn list(mut values: design_case::CaseValues, key: &str, entered: &[f64]) -> design_case::CaseValues {
        values.numbers.retain(|stored, _| !stored.starts_with(&format!("{key}.")));
        values.with_vector(key, entered)
    }
    let stored = |id: &str, edit: Edit| {
        let listed = En1992Cases::entries().into_iter().find(|entry| entry.id == id).expect("entry");
        let mut case = demo_case(&listed);
        case.values = edit(case.values);
        evaluate_design_case(&case, AnnexChoice::De)
    };
    let rows: [(&str, Edit, CheckStatus, &str, &[&str]); 12] = [
        ("T-05", |v| v.with_number("bimoment", 1.0e15), CheckStatus::Fail, "Gurtquerschnitt", &[]),
        ("S-06", |v| v.with_number("n_ed", 5.0e7), CheckStatus::Fail, "zweiachsiger Biegung", &[]),
        ("S-03", |v| v.with_number("m_ed", 1.0e15), CheckStatus::Fail, "Höchstwert", &[]),
        ("AL-01", |v| v.with_number("h", 100.0).with_number("a", 50.0), CheckStatus::UnverifiedBasis, "Hebelarm", &["h", "a"]),
        ("T-03", |v| list(v, "stiffness", &[0.0, 0.0]), CheckStatus::UnverifiedBasis, "Torsionssteifigkeiten", &["stiffness.0"]),
        ("SL-05", |v| v.with_number("sigma_s", 5.0e3), CheckStatus::UnverifiedBasis, "Tabellen", &["sigma_s", "wk_lim"]),
        ("A-03", |v| v.with_number("m", 0.0), CheckStatus::UnverifiedBasis, "mindestens 1", &["m"]),
        ("FA-11", |v| list(list(v, "ax", &[0.0]), "ay", &[0.0, 200.0]), CheckStatus::UnverifiedBasis, "beide Koordinaten", &["ax.0"]),
        ("P-01", |v| v.with_text("position", "wall_end"), CheckStatus::UnverifiedBasis, "keine bestätigte Regel", &[]),
        ("P-03", |v| v.with_text("position", "wall_end").with_number("v_ed", 1.0e4), CheckStatus::UnverifiedBasis, "keine bestätigte Regel", &[]),
        ("B-08", |v| v.with_text("shape", "welded"), CheckStatus::UnverifiedBasis, "keine bestätigte Regel", &[]),
        ("PR-07", |mut v| { v.numbers.retain(|key, _| !["r_sup", "r_inf"].contains(&key.as_str())); v }, CheckStatus::UnverifiedBasis, "5.10.9(1)", &["r_sup", "r_inf"]),
    ];
    for (id, edit, status, german, keys) in rows {
        let shown = stored(id, edit);
        let row = shown.iter().find(|row| row.id.contains(".input.") && !row.id.starts_with("case.")).unwrap_or_else(|| panic!("{id}: {shown:?}"));
        assert_eq!(row.status, status, "{id}");
        assert!(row.explanation.de.contains(german), "{id}: {}", row.explanation.de);
        let case = format!("cases[id={}]", demo_case_id(id));
        let expected: Vec<String> = if keys.is_empty() { vec![case.clone()] } else { keys.iter().map(|key| format!("{case}.numbers[id={key}].value")).collect() };
        let named: Vec<String> = row.remedies.iter().map(|remedy| remedy.target.path.clone()).collect();
        assert!(expected.iter().all(|path| named.contains(path)) && (status == CheckStatus::Fail || named.len() == expected.len()), "{id}: {named:?}");
    }
}
