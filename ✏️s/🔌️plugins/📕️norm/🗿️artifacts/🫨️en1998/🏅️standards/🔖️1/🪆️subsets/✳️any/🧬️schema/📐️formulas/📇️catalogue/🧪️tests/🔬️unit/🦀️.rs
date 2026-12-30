use super::*;
use design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::QuantityKind;

fn run(id: &str) {
    let entry = design_case::entry::<En1998Cases>(id).expect("catalogue entry");
    let case = design_case::seed::<En1998Cases>(&entry, "case-test");
    assert!(design_case::issues::<En1998Cases>(&entry, &case.values).is_empty(), "{id}: the example values are valid vocabulary rows");
    assert_eq!(design_case::declared::<En1998Cases>(&entry).len(), entry.inputs.len(), "{id}: every declared input has a vocabulary row");
    let results = evaluate_design_case(&case, AnnexChoice::En);
    assert!(!results.is_empty(), "{id}: no result");
    for result in &results {
        assert!(!result.clause.section.is_empty() && result.clause.family == entry.part, "{id}: clause link");
        if result.status != semio_s_plugin_norm_compliance::CheckStatus::Info {
            assert!(result.utilization.is_finite() && result.utilization > 0.0, "{id}: utilisation {}", result.utilization);
        }
        assert!(result.subject.path == format!("cases[id={}]", case.id), "{id}: addressed to the case row");
        assert!(!result.id.contains(".input."), "{id}: input issue {}", result.id);
    }
}

/// 🧾️ The catalogue rows of `case`. The input rows stand in front of them: one failing row for every text that is no offered choice, and no other.
fn calculated(case: &design_case::DesignCase) -> Vec<semio_s_plugin_norm_compliance::CheckResult> {
    let refused = |key: &str, value: &str| design_case::spec::<En1998Cases>(&case.entry_id, key).is_some_and(|input| input.kind == design_case::InputKind::Choice && input.choices.iter().all(|choice| choice.value != value));
    let expected: Vec<String> = case.values.texts.iter().filter(|(key, value)| refused(key, value)).map(|(key, _)| format!("case.{}.input.{}.{key}", case.entry_id.to_ascii_lowercase(), case.id)).collect();
    let (inputs, rows): (Vec<_>, Vec<_>) = evaluate_design_case(case, AnnexChoice::En).into_iter().partition(|row| row.id.starts_with("case."));
    assert_eq!(inputs.iter().map(|row| row.id.clone()).collect::<Vec<_>>(), expected);
    assert!(inputs.iter().all(|row| row.status == semio_s_plugin_norm_compliance::CheckStatus::Fail && !row.remedies.is_empty()));
    rows
}

macro_rules! entry_tests {
    ($($name:ident => $id:literal),* $(,)?) => { $(#[test] fn $name() { run($id); })* };
}

entry_tests! {
    base_shear_from_design_spectrum => "C98-01",
    elastic_response_force => "C98-02",
    vertical_seismic_force => "C98-03",
    modal_response_spectrum => "C98-04",
    ground_type_from_layers => "C98-05",
    liquefaction_safety => "C98-06",
    pile_inertial_moment => "C98-07",
    diaphragm_chord_force => "C98-08",
    tower_modal_damping_by_component => "C98-09",
    cable_stiffness_for_a_guyed_mast => "C98-10",
    buried_pipe_wave_passage => "C98-11",
    bridge_ground_motion_set_a => "C98-12",
    bridge_ground_motion_set_b => "C98-13",
    bridge_combined_spatial_effect => "C98-14",
    concrete_jacket_corrections => "C98-15",
    steel_jacket_shear => "C98-16",
    steel_jacket_splice_clamping => "C98-17",
    frp_concrete_member_shear => "C98-18",
    welded_pipe_under_differential_ground_movement => "C98-19",
    concrete_pipe_strain_and_leak_tightness => "C98-20",
    buried_pipe_joint_combination => "C98-21",
    pipe_fault_crossing_design_measures => "C98-22",
    horizontal_silo_wall_pressure => "C98-23",
    frp_confinement_pressure => "C98-24",
    cyclic_frp_hinge_contribution => "C98-25",
    frp_confinement_demand => "C98-26",
    frp_circular_splice => "C98-27",
    pipeline_rupture_alignment => "C98-28",
    fault_burial_and_interface_friction => "C98-29",
}

#[test]
fn a_missing_input_is_a_single_open_result() {
    let entry = design_case::entry::<En1998Cases>("C98-01").expect("entry");
    let mut case = design_case::seed::<En1998Cases>(&entry, "case-gap");
    case.values.numbers.remove("mass");
    let results = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
}

#[test]
fn worked_steps_carry_the_decimal_comma_in_german_and_keep_clause_numbers_and_sources() {
    use evaluators::{german_steps, Row};
    let pairs: Vec<[String; 2]> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/german-steps.json")).expect("pairs");
    for [steps, german] in &pairs {
        assert_eq!(german_steps(steps), *german);
    }
    let row = Row::new("k", "K", "K", QuantityKind::Force, 1.0, 2.0, "F = 1.5 N".into()).cited("Report 4.2, F1.2");
    assert_eq!((row.steps.en.as_str(), row.steps.de.as_str()), ("F = 1.5 N; source: Report 4.2, F1.2.", "F = 1,5 N; Quelle: Report 4.2, F1.2."));
    for entry in En1998Cases::entries() {
        for result in evaluate_design_case(&design_case::seed::<En1998Cases>(&entry, "decimals"), AnnexChoice::En) {
            assert!(!result.explanation.en.contains("Quelle") && !result.explanation.de.contains("source:"), "{}: {:?}", result.id, result.explanation);
        }
    }
}

#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1998Cases>();
}

#[test]
fn a_refusal_names_exactly_the_inputs_at_fault_and_a_check_not_needed_names_none() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/refusals.json")).expect("refusals");
    for row in &rows {
        let entry = design_case::entry::<En1998Cases>(row["entry"].as_str().unwrap()).expect("entry");
        let mut case = design_case::seed::<En1998Cases>(&entry, "refusal");
        for (key, value) in row["numbers"].as_object().into_iter().flatten() {
            case.values = case.values.with_number(key, value.as_f64().unwrap());
        }
        for (key, value) in row["texts"].as_object().into_iter().flatten() {
            case.values = case.values.with_text(key, value.as_str().unwrap());
        }
        for key in row["without"].as_array().into_iter().flatten().filter_map(|key| key.as_str()) {
            case.values.numbers.remove(key);
            case.values.texts.remove(key);
        }
        let status = if row["status"] == "NotApplicable" { CheckStatus::NotApplicable } else { CheckStatus::UnverifiedBasis };
        let fields: Vec<String> = row["fields"].as_array().unwrap().iter().filter_map(|key| key.as_str()).map(|key| {
            let number = design_case::spec::<En1998Cases>(entry.id, key).expect("declared input").is_number();
            design_case::input_path("refusal", key, number)
        }).collect();
        let results = calculated(&case);
        assert_eq!(results.len(), 1, "{row}");
        assert_eq!(results[0].status, status, "{row}");
        assert_eq!(results[0].remedies.iter().map(|remedy| remedy.target.path.clone()).collect::<Vec<_>>(), fields, "{row}");
        assert_ne!(results[0].explanation.en, results[0].explanation.de, "{row}");
    }
}

/// 🎯️ The section a user picks never hides the governing one: independent values from beam theory (F_d L/8D) and the fixed long pile (V/2β).
#[test]
fn a_chosen_section_stands_beside_the_largest_demand() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let rows = |id: &str, numbers: &[(&str, f64)]| {
        let entry = design_case::entry::<En1998Cases>(id).expect("entry");
        let mut case = design_case::seed::<En1998Cases>(&entry, "section");
        for (key, value) in numbers {
            case.values = case.values.with_number(key, *value);
        }
        calculated(&case)
    };
    let chord = rows("C98-08", &[("f_storey", 800_000.0), ("gamma_d", 1.3), ("span_dia", 24.0), ("depth_dia", 12.0), ("x_pos", 2.0), ("chord_area", 5.0e-4), ("chord_fd", 435.0)]);
    assert!((chord[0].computed.value - 260_000.0).abs() < 1e-6 && (chord[1].computed.value - 79_444.444_444_444_44).abs() < 1e-6);
    assert_eq!((chord[0].status, chord[1].status), (CheckStatus::Fail, CheckStatus::Pass));
    let pile = rows("C98-07", &[("z_check", 3.0), ("m_rd", 100_000.0)]);
    assert!((pile[0].computed.value - 423_617.0).abs() < 200.0, "{}", pile[0].computed.value);
    assert_eq!((pile[0].status, pile[1].status), (CheckStatus::Fail, CheckStatus::Pass));
    let ground = rows("C98-05", &[("h_1", 10.0), ("h_2", 20.0), ("h_3", 30.0), ("vs_1", 150.0), ("vs_2", 250.0), ("vs_3", 800.0), ("vs_min", 300.0)]);
    assert!((ground[0].limit.value - 204.545_454_545_454_55).abs() < 1e-9 && ground[0].status == CheckStatus::Fail);
    let sand = rows("C98-06", &[("n1_60", 17.0), ("fines_percent", 10.0), ("a_max", 1.5), ("z_depth", 18.0), ("sigma_v", 342_000.0), ("sigma_v_eff", 185_000.0), ("magnitude", 7.5), ("f_l_min", 1.25)]);
    assert!(sand[0].status == CheckStatus::Fail && (sand[0].limit.value - 1.06).abs() < 0.01, "{}", sand[0].limit.value);
}

#[test]
fn the_demo_cases_cover_every_entry_once() {
    let rows = catalogue_demo_cases();
    let entries = En1998Cases::entries();
    assert_eq!(rows.len(), entries.len());
    assert_eq!(entries.len(), ENTRIES.len());
    for (row, entry) in rows.iter().zip(&entries) {
        assert_eq!(row.entry_id, entry.id);
        assert!(!evaluate_design_case(&DesignCase::from(row), AnnexChoice::De).is_empty());
    }
}

#[test]
fn modal_damping_follows_annex_b_and_uses_the_correct_spectrum_branch() {
    use crate::part_6::MODAL_DAMPING_RATIOS;
    use semio_s_plugin_norm_compliance::CheckStatus;

    for (line, actual) in include_str!("tower-modal-damping.tsv").lines().skip(1).zip(MODAL_DAMPING_RATIOS) {
        let [key, lower, upper] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert_eq!(actual, (key, lower.parse().unwrap(), upper.parse().unwrap()));
    }
    let entry = design_case::entry::<En1998Cases>("C98-09").unwrap();
    let mut case = design_case::seed::<En1998Cases>(&entry, "damping");
    case.values = case.values.with_number("t_1", 0.0).with_number("a_g", 1.5)
        .with_number("s_soil", 1.0).with_number("mass", 10000.0);
    let result = evaluate_design_case(&case, AnnexChoice::En);
    assert!((result[0].computed.value - 0.029).abs() < 1e-12);
    assert!((result[1].computed.value - 15000.0).abs() < 1e-8);
    assert!(result.iter().all(|check| check.status == CheckStatus::Pass));
    case.values = case.values.with_number("tw_sway_energy", 100.0).with_number("tw_sway_xi", 20.0);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::Fail);
    case.values = case.values.with_text("tw_damping_source", "experimental").with_number("xi_percent", 20.0);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::Pass);
}

#[test]
fn the_elastic_spectrum_scales_the_short_period_ramp_from_the_ground_acceleration() {
    let entry = design_case::entry::<En1998Cases>("C98-02").unwrap();
    let mut case = design_case::seed::<En1998Cases>(&entry, "short-period");
    case.values = case.values.with_number("t_1", 0.05).with_number("a_g", 1.5).with_number("t_b", 0.15)
        .with_number("s_soil", 1.0).with_number("xi_percent", 20.0).with_number("mass", 10000.0);
    let expected = 15000.0 * (1.0 + (2.5 * (10.0_f64 / 25.0).sqrt() - 1.0) / 3.0);
    assert!((evaluate_design_case(&case, AnnexChoice::En)[0].computed.value - expected).abs() < 1e-8);
}

#[test]
fn mast_cable_applies_the_strict_preload_boundary_and_reports_stiffness() {
    use crate::part_6::guy_cable_stiffness_n_m;
    use semio_s_plugin_norm_compliance::CheckStatus;
    for line in include_str!("guy-cable-stiffness.tsv").lines().skip(1) {
        let [length, area, angle, modulus, wrap, weight, stress, expected] =
            line.split('\t').map(|v| v.parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let result = guy_cable_stiffness_n_m(length, area, angle, modulus, wrap, weight, stress).unwrap();
        assert!((result - expected).abs() < 1e-7);
    }
    let entry = design_case::entry::<En1998Cases>("C98-10").unwrap();
    let mut case = design_case::seed::<En1998Cases>(&entry, "guyed");
    let report = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(report[0].status, CheckStatus::Pass);
    assert_eq!(report[2].status, CheckStatus::Info);
    assert!((report[2].computed.value - 3_333_333.333_333_334).abs() < 1e-7);
    case.values = case.values.with_number("guy_seismic_stress", 250e6);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::Fail);
    case.values = case.values.with_number("guy_mast_height", 40.0);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("guy_sag_model", "sag");
    let result = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(result[0].status, CheckStatus::Fail);
    assert!(result[2].computed.value < report[2].computed.value);
}

#[test]
fn buried_pipe_strain_verification_requires_a_wave_basis_and_sufficient_bond() {
    let entry = design_case::entry::<En1998Cases>("C98-11").unwrap();
    let mut case = En1998Cases::new_document_case(&entry, "pipe");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("pipe_wave_basis", "stable-welded");
    let report = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(report.len(), 3);
    assert!(report.iter().all(|result| result.status == CheckStatus::Pass));
    case.values = case.values.with_number("pipe_available_shear", 0.0);
    let report = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(report.len(), 1);
    assert_eq!(report[0].status, CheckStatus::Fail);
}

#[test]
fn differential_pipe_checks_require_evidence_and_report_each_limit() {
    let entry = design_case::entry::<En1998Cases>("C98-19").unwrap();
    let case = En1998Cases::new_document_case(&entry, "differential");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let keys = ["radius", "thickness", "tension", "compression", "global"];
    let fixtures = include_str!("../../../../../🧪️tests/🧫️fixtures/📏️differential-pipe/🔣️.tsv");
    for line in fixtures.lines().skip(1) {
        let parts = line.split('\t').collect::<Vec<_>>();
        let mut tested = case.clone();
        tested.values = tested.values.with_text("pipe_deformation_basis", parts[1]);
        for (key, value) in keys.iter().zip(&parts[2..7]) {
            let key = format!("pipe_deformation_{key}");
            if value.is_empty() {
                tested.values.numbers.remove(&key);
            } else {
                tested.values = tested.values.with_number(&key, value.parse::<f64>().unwrap());
            }
        }
        let results = evaluate_design_case(&tested, AnnexChoice::En);
        let statuses: String = results.iter().map(|row| match row.status {
            CheckStatus::Pass => '1',
            CheckStatus::Fail => '0',
            CheckStatus::UnverifiedBasis => 'U',
            other => panic!("Unexpected {other:?} for {}", parts[0]),
        }).collect();
        assert_eq!(statuses, parts[7], "{}", parts[0]);
    }
}

#[test]
fn concrete_pipe_and_joint_assessments_match_the_published_case_fixtures() {
    for (entry_id, evidence, fixture) in [
        ("C98-20", "pipe_concrete_basis", include_str!("../../../../../🧪️tests/🧫️fixtures/🧱️concrete-pipes/🧱️concrete.tsv")),
        ("C98-21", "pipe_joint_basis", include_str!("../../../../../🧪️tests/🧫️fixtures/🧱️concrete-pipes/🔗️joints.tsv")),
    ] {
        let entry = design_case::entry::<En1998Cases>(entry_id).unwrap();
        let mut lines = fixture.lines();
        let columns = lines.next().unwrap().split('\t').collect::<Vec<_>>();
        let keys = &columns[2..columns.len()-1];
        let initial = En1998Cases::new_document_case(&entry, entry_id);
        assert_eq!(evaluate_design_case(&initial, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
        for line in lines {
            let values = line.split('\t').collect::<Vec<_>>();
            let mut case = initial.clone();
            case.values = case.values.with_text(evidence, values[1]);
            for (key, value) in keys.iter().zip(&values[2..values.len()-1]) {
                if value.is_empty() {
                    case.values.numbers.remove(*key);
                } else {
                    case.values = case.values.with_number(*key, value.parse().unwrap());
                }
            }
            let checks = evaluate_design_case(&case, AnnexChoice::En);
            let flags: String = checks.iter().map(|result| match result.status {
                CheckStatus::Pass => '1',
                CheckStatus::Fail => '0',
                CheckStatus::UnverifiedBasis => 'U',
                other => panic!("Unexpected {other:?} for {}", values[0]),
            }).collect();
            assert_eq!(flags, *values.last().unwrap(), "{}", values[0]);
        }
    }
}

#[test]
fn fault_crossing_assesses_the_two_sides_independently() {
    let entry = design_case::entry::<En1998Cases>("C98-22").unwrap();
    let initial = En1998Cases::new_document_case(&entry, "crossing");
    assert_eq!(evaluate_design_case(&initial, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let mut records = include_str!("../../../../../🧪️tests/🧫️fixtures/🛤️fault-crossing.tsv").lines();
    let columns: Vec<_> = records.next().unwrap().split('\t').collect();
    for line in records {
        let fields: Vec<_> = line.split('\t').collect();
        let mut case = initial.clone();
        case.values = case.values.with_text(columns[1], fields[1]).with_text(columns[2], fields[2]);
        for (key, value) in columns[3..9].iter().zip(&fields[3..9]) {
            if value.is_empty() {
                case.values.numbers.remove(*key);
            } else {
                case.values = case.values.with_number(*key, value.parse().unwrap());
            }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        let flags: String = results.iter().map(|result| match result.status {
            CheckStatus::Pass => '1',
            CheckStatus::Fail => '0',
            CheckStatus::UnverifiedBasis => 'U',
            CheckStatus::Info => 'I',
            other => panic!("Unexpected {other:?} for {}", fields[0]),
        }).collect();
        assert_eq!(flags, fields[9], "{}", fields[0]);
    }
}

#[test]
fn silo_pressure_reports_a_signed_increment_and_refuses_suction() {
    let entry = design_case::entry::<En1998Cases>("C98-23").unwrap();
    let mut case = En1998Cases::new_document_case(&entry, "silo");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("silo_pressure_basis", "confirmed")
        .with_number("silo_pressure_azimuth", 180.0);
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert!(rows.iter().all(|row| row.status == CheckStatus::Info));
    assert_eq!(rows.iter().map(|row| row.computed.value).collect::<Vec<_>>(), [8000.0, -8000.0, 2000.0]);

    case.values = case.values.with_number("silo_pressure_static", 7999.0);
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, CheckStatus::UnverifiedBasis);
    assert!(rows[0].id.ends_with(".redistribution.silo"));

    case.values = case.values.with_text("silo_pressure_section", "hopper")
        .with_number("silo_pressure_height", 1.0)
        .with_number("silo_pressure_slope", 60.0)
        .with_number("silo_pressure_static", 20_000.0);
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert!((rows[0].computed.value - 16_000.0).abs() < 1e-6);
    assert!((rows[2].computed.value - 4_000.0).abs() < 1e-6);
}

#[test]
fn frp_confinement_requires_documented_basis_and_reports_pressure() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1998Cases>("C98-24").unwrap();
    let mut case = En1998Cases::new_document_case(&entry, "confinement");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("conf_basis", "confirmed");
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(rows[0].status, CheckStatus::Info);
    assert!((rows[0].computed.value - 9_900_000.0).abs() < 1e-6);
    case.values = case.values.with_text("conf_section", "rectangular").with_number("conf_gap", 100.0);
    assert!((evaluate_design_case(&case, AnnexChoice::En)[0].computed.value - 757_968.75).abs() < 1e-6);
}

#[test]
fn cyclic_frp_requires_a_full_hinge_wrap_and_reports_only_contribution() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1998Cases>("C98-25").unwrap();
    let mut case = En1998Cases::new_document_case(&entry, "hinge");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("cyclic_frp_basis", "confirmed");
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, CheckStatus::Info);
    assert!((rows[0].computed.value - 864_000.0).abs() < 1e-6);
    case.values = case.values.with_number("cyclic_frp_length", 499.0);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn frp_confinement_demand_requires_documented_basis() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1998Cases>("C98-26").unwrap();
    let mut case = En1998Cases::new_document_case(&entry, "demand");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("conf_demand_basis", "confirmed");
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, CheckStatus::Info);
    assert!((rows[0].computed.value - 490_000.0).abs() < 1e-6);
    case.values = case.values.with_number("conf_jacket_strain", 0.015);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn frp_splice_requires_documented_circular_basis() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1998Cases>("C98-27").unwrap();
    let mut case = En1998Cases::new_document_case(&entry, "splice");
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    case.values = case.values.with_text("frp_splice_basis", "confirmed");
    let rows = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.status == CheckStatus::Info));
    assert!((rows[0].computed.value - 1_614_857.142857).abs() < 0.01);
    assert!((rows[1].computed.value - 0.001414857142857).abs() < 1e-10);
    case.values = case.values.with_number("frp_splice_existing", 2.0);
    assert_eq!(evaluate_design_case(&case, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn rupture_alignment_uses_project_evidence_without_a_safety_verdict() {
    let entry = design_case::entry::<En1998Cases>("C98-28").unwrap();
    let initial = En1998Cases::new_document_case(&entry, "alignment");
    assert_eq!(evaluate_design_case(&initial, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    for line in include_str!("../../../../../🧪️tests/🧫️fixtures/🛤️rupture-alignment.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let mut case = initial.clone();
        for (key, value) in ["pipe_alignment_basis", "pipe_alignment_route", "pipe_alignment_fittings"].iter().zip(&fields[1..4]) {
            case.values = case.values.with_text(*key, *value);
        }
        let flags: String = evaluate_design_case(&case, AnnexChoice::En).iter().map(|row| match row.status {
            CheckStatus::Info => 'I', CheckStatus::Warning => 'W', CheckStatus::UnverifiedBasis => 'U',
            other => panic!("Unexpected {other:?} for {}", fields[0]),
        }).collect();
        assert_eq!(flags, fields[4], "{}", fields[0]);
    }
}

#[test]
fn fault_burial_compares_project_depths_and_friction_evidence() {
    let entry = design_case::entry::<En1998Cases>("C98-29").unwrap();
    let initial = En1998Cases::new_document_case(&entry, "burial");
    assert_eq!(evaluate_design_case(&initial, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    for line in include_str!("../../../../../🧪️tests/🧫️fixtures/🛤️fault-burial.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let mut case = initial.clone();
        case.values = case.values.with_text("pipe_burial_basis", fields[1]).with_number("pipe_burial_selected", fields[2].parse().unwrap()).with_number("pipe_burial_practical", fields[3].parse().unwrap()).with_text("pipe_burial_friction", fields[4]);
        let flags: String = evaluate_design_case(&case, AnnexChoice::En).iter().map(|row| match row.status {
            CheckStatus::Info => 'I', CheckStatus::Warning => 'W', CheckStatus::UnverifiedBasis => 'U',
            other => panic!("Unexpected {other:?} for {}", fields[0]),
        }).collect();
        assert_eq!(flags, fields[5], "{}", fields[0]);
    }
}

#[test]
fn buried_pipeline_wave_passage_requires_stability_and_excluded_permanent_hazards() {
    let entry = design_case::entry::<En1998Cases>("C98-53").expect("buried pipeline screening");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-site-screening.json")).unwrap();
    let status = |key: &str| match key {
        "info" => CheckStatus::Info,
        "not-applicable" => CheckStatus::NotApplicable,
        "unverified" => CheckStatus::UnverifiedBasis,
        _ => panic!("unexpected fixture state"),
    };
    for row in vectors {
        let mut case = empty.clone();
        let target = row["target"].as_str().unwrap();
        for field in ["scope", "reference", "ground", "fault", "liquefaction", "landslide", "lateral", "other"] {
            case.values = case.values.with_text(&format!("buried_site_screening_{field}"), row[field].as_str().unwrap());
        }
        case.values = case.values.with_text(&format!("buried_site_screening_{target}_model"), row["modelReference"].as_str().unwrap());
        let results = evaluate_design_case(&case, AnnexChoice::En);
        let key = row["route"].as_str().unwrap();
        assert_eq!(results[0].id, format!("en1998.c98-53.{key}.pipeline"));
        assert_eq!(results[0].status, status(row["routeStatus"].as_str().unwrap()), "{row}");
        if results.len() == 1 {
            assert_eq!(results[0].status, status(row["hazardStatus"].as_str().unwrap()), "{row}");
        } else {
            assert_eq!(results.len(), 6);
            let result = results.iter().find(|result| result.id == format!("en1998.c98-53.{target}.pipeline")).expect("matching hazard");
            assert_eq!(result.status, status(row["hazardStatus"].as_str().unwrap()), "{row}");
            assert!(result.evidence_only, "{row}");
        }
    }
}

#[test]
fn welded_pipe_fault_crossing_reviews_combined_deformation_and_local_instability() {
    let entry = design_case::entry::<En1998Cases>("C98-54").expect("fault crossing orientation");
    let empty = En1998Cases::new_document_case(&entry, "crossing");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-fault-orientation.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "axial", "bending", "compression"] {
            case.values = case.values.with_text(&format!("fault_orientation_{field}"), row[field].as_str().unwrap());
        }
        let status = match row["status"].as_str().unwrap() {
            "Info" => CheckStatus::Info,
            "Warning" => CheckStatus::Warning,
            "Fail" => CheckStatus::Fail,
            "NotApplicable" => CheckStatus::NotApplicable,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            _ => panic!("unexpected fixture state"),
        };
        let key = row["key"].as_str().unwrap();
        let results = calculated(&case);
        assert_eq!(results.len(), 1, "{row}");
        assert_eq!(results[0].id, format!("en1998.c98-54.{key}.crossing"), "{row}");
        assert_eq!(results[0].status, status, "{row}");
        assert!(results[0].evidence_only, "{row}");
    }
}

#[test]
fn buried_pipeline_travelling_wave_reports_geophysics_and_soil_deformation() {
    use crate::part_4::pipe_wave::travelling_wave_ground_deformation;

    let entry = design_case::entry::<En1998Cases>("C98-55").expect("buried pipeline wave model");
    let empty = En1998Cases::new_document_case(&entry, "wave");
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-travelling-wave.json")).unwrap();
    let fields = ["velocity", "long_speed", "acceleration", "trans_speed"];
    for row in vectors {
        let mut case = empty.clone();
        for field in ["basis", "reference"] {
            case.values = case.values.with_text(&format!("pipe_ground_wave_{field}"), row[field].as_str().unwrap());
        }
        for field in fields {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_ground_wave_{field}"), value);
            }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert!(results.iter().all(|result| result.evidence_only), "{row}");
        match row["status"].as_str().unwrap() {
            "Info" => {
                let [velocity, long_speed, acceleration, trans_speed] = fields.map(|field| row[field].as_f64().unwrap());
                let ground = travelling_wave_ground_deformation(velocity, long_speed, acceleration, trans_speed).unwrap();
                assert!((ground.axial_strain - row["strain"].as_f64().unwrap()).abs() < 1e-12, "{row}");
                assert!((ground.curvature_per_m - row["curvature"].as_f64().unwrap()).abs() < 1e-12, "{row}");
                assert_eq!(results.len(), 2, "{row}");
                assert_eq!(results[0].id, "en1998.c98-55.soil-strain.wave", "{row}");
                assert_eq!(results[1].id, "en1998.c98-55.soil-curvature.wave", "{row}");
                assert!(results.iter().all(|result| result.status == CheckStatus::Info), "{row}");
            }
            "NotApplicable" => {
                assert_eq!(results.len(), 1, "{row}");
                assert_eq!(results[0].status, CheckStatus::NotApplicable, "{row}");
            }
            "UnverifiedBasis" => {
                assert_eq!(results.len(), 1, "{row}");
                assert_eq!(results[0].status, CheckStatus::UnverifiedBasis, "{row}");
            }
            _ => panic!("unexpected fixture state"),
        }
    }
}

#[test]
fn buried_pipeline_fault_model_projects_signed_ground_displacements() {
    use evaluators::buried_pipe_fault_displacement::project;

    let entry = design_case::entry::<En1998Cases>("C98-57").expect("buried pipeline fault displacement");
    let empty = En1998Cases::new_document_case(&entry, "fault");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-fault-displacement.json")).unwrap();
    let fields = ["x", "y", "z", "heading", "inclination"];
    for row in vectors {
        let mut case = empty.clone();
        for field in ["basis", "reference"] {
            case.values = case.values.with_text(&format!("pipe_fault_shift_{field}"), row[field].as_str().unwrap());
        }
        for field in fields {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_fault_shift_{field}"), value);
            }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert!(results.iter().all(|result| result.evidence_only), "{row}");
        match row["status"].as_str().unwrap() {
            "Info" => {
                let [x, y, z, heading, inclination] = fields.map(|field| row[field].as_f64().unwrap());
                let projected = project([x, y, z], heading, inclination).unwrap();
                assert_eq!(results.len(), 3, "{row}");
                for (i, label) in ["axial", "side", "normal"].into_iter().enumerate() {
                    assert!((projected[i] - row[label].as_f64().unwrap()).abs() < 1e-12, "{row}");
                    assert_eq!(results[i].id, format!("en1998.c98-57.{label}.fault"), "{row}");
                    assert_eq!(results[i].status, CheckStatus::Info, "{row}");
                }
            }
            "NotApplicable" => {
                assert_eq!(results.len(), 1, "{row}");
                assert_eq!(results[0].status, CheckStatus::NotApplicable, "{row}");
            }
            "UnverifiedBasis" => {
                assert_eq!(results.len(), 1, "{row}");
                assert_eq!(results[0].status, CheckStatus::UnverifiedBasis, "{row}");
            }
            _ => panic!("unexpected fixture state"),
        }
    }
}

#[test]
fn buried_pipeline_limit_state_route_is_qualified_by_hazard_and_ultimate_evidence() {
    let entry = design_case::entry::<En1998Cases>("C98-58").expect("buried pipeline limit states");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-limit-states.json")).unwrap();
    let status = |key: &str| match key {
        "Info" => CheckStatus::Info,
        "Fail" => CheckStatus::Fail,
        "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
        "NotApplicable" => CheckStatus::NotApplicable,
        _ => panic!("unexpected fixture state"),
    };
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "hazard", "ultimate", "ultimate_source", "route", "damage"] {
            case.values = case.values.with_text(&format!("buried_limit_{field}"), row[field].as_str().unwrap());
        }
        let results = calculated(&case);
        assert!(results.iter().all(|result| result.evidence_only), "{row}");
        assert_eq!(results[0].status, status(row["first"].as_str().unwrap()), "{row}");
        let mut report = semio_s_plugin_norm_compliance::CheckReport::default();
        report.extend(results.iter().cloned());
        let blocks_compliance = ["first", "damage_status"].into_iter().any(|field|
            matches!(row[field].as_str(), Some("Fail" | "UnverifiedBasis")));
        assert_eq!(report.complies(), !blocks_compliance, "{row}");
        if let Some(key) = row["damage_key"].as_str() {
            assert_eq!(results.len(), 2, "{row}");
            assert_eq!(results[0].id, "en1998.c98-58.uls.pipeline", "{row}");
            assert_eq!(results[1].id, format!("en1998.c98-58.{key}.pipeline"), "{row}");
            assert_eq!(results[1].status, status(row["damage_status"].as_str().unwrap()), "{row}");
        } else {
            assert_eq!(results.len(), 1, "{row}");
        }
    }
}

#[test]
fn buried_pipeline_fault_design_records_all_decision_factors() {
    let entry = design_case::entry::<En1998Cases>("C98-59").expect("fault crossing design decision");
    let empty = En1998Cases::new_document_case(&entry, "crossing");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-fault-design-decision.json")).unwrap();
    let status = |key: &str| match key {
        "Info" => CheckStatus::Info,
        "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
        "NotApplicable" => CheckStatus::NotApplicable,
        _ => panic!("unexpected fixture state"),
    };
    let factors = ["cost", "activity", "rupture", "environment", "other"];
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "decision"].into_iter().chain(factors) {
            case.values = case.values.with_text(&format!("fault_design_{field}"), row[field].as_str().unwrap());
        }
        let results = calculated(&case);
        assert!(results.iter().all(|result| result.evidence_only), "{row}");
        let key = row["key"].as_str().unwrap();
        assert_eq!(results[0].id, format!("en1998.c98-59.{key}.crossing"), "{row}");
        assert_eq!(results[0].status, status(row["status"].as_str().unwrap()), "{row}");
        if let Some(missing) = row["missing"].as_str() {
            assert_eq!(results.len(), 6, "{row}");
            for (factor, finding) in factors.into_iter().zip(&results[1..]) {
                let expected = if missing.split(',').any(|gap| gap == factor) { CheckStatus::UnverifiedBasis } else { CheckStatus::Info };
                assert_eq!(finding.id, format!("en1998.c98-59.{factor}.crossing"), "{row}");
                assert_eq!(finding.status, expected, "{row}");
            }
        } else {
            assert_eq!(results.len(), 1, "{row}");
        }
    }
}

#[test]
fn buried_pipeline_system_classification_records_network_reliability_basis() {
    let entry = design_case::entry::<En1998Cases>("C98-60").expect("buried pipeline system classification");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-system-classification.json")).unwrap();
    let status = |key: &str| match key {
        "Info" => CheckStatus::Info,
        "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
        "NotApplicable" => CheckStatus::NotApplicable,
        _ => panic!("unexpected fixture state"),
    };
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "influence", "consequences", "division", "division_source", "reliability"] {
            case.values = case.values.with_text(&format!("buried_system_{field}"), row[field].as_str().unwrap());
        }
        let results = calculated(&case);
        assert!(results.iter().all(|result| result.evidence_only), "{row}");
        let key = row["key"].as_str().unwrap();
        assert_eq!(results[0].id, format!("en1998.c98-60.{key}.pipeline"), "{row}");
        assert_eq!(results[0].status, status(row["status"].as_str().unwrap()), "{row}");
        if key == "network" {
            assert_eq!(results.len(), 3, "{row}");
            for (field, finding) in ["division", "reliability"].into_iter().zip(&results[1..]) {
                let expected = status(row[format!("{field}_status")].as_str().unwrap());
                assert_eq!(finding.id, format!("en1998.c98-60.{field}.pipeline"), "{row}");
                assert_eq!(finding.status, expected, "{row}");
            }
        } else {
            assert_eq!(results.len(), 1, "{row}");
        }
    }
}


#[test]
fn welded_pipeline_uses_the_selected_factor_for_support_actions() {
    let entry = design_case::entry::<En1998Cases>("C98-43").expect("pipeline and support");
    let empty = En1998Cases::new_document_case(&entry, "pipe");
    let fresh = evaluate_design_case(&empty, AnnexChoice::En);
    assert_eq!(fresh[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-support-seismic-factor.json")).unwrap();
    let status = |key: &str| match key {
        "pass" => CheckStatus::Pass,
        "fail" => CheckStatus::Fail,
        _ => CheckStatus::UnverifiedBasis,
    };
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "source"] {
            case.values = case.values.with_text(&format!("pipe_seismic_support_{field}"), row[field].as_str().unwrap());
        }
        for field in ["radius", "thickness", "q", "force", "resistance"] {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_seismic_support_{field}"), value);
            }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        if row["max_q"].is_null() {
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].status, CheckStatus::UnverifiedBasis);
            continue;
        }
        assert_eq!(results[0].status, status(row["pipe_status"].as_str().unwrap()), "{row}");
        if !results[0].evidence_only {
            assert_eq!(results[0].limit.value, row["max_q"].as_f64().unwrap(), "{row}");
        }
        let adjustment = results.iter().find(|result| result.id.contains(".support-amplification."));
        assert_eq!(adjustment.map(|result| result.computed.value), row["amplification"].as_f64(), "{row}");
        let support = results.last().unwrap();
        assert_eq!(support.status, status(row["support_status"].as_str().unwrap()), "{row}");
        if !support.evidence_only {
            assert_eq!(support.computed.value, row["amplified_force"].as_f64().unwrap(), "{row}");
        }
    }
}

#[test]
fn above_ground_pipeline_requires_spatial_variability_only_for_confirmed_triggers() {
    let entry = design_case::entry::<En1998Cases>("C98-44").expect("pipeline seismic analysis");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert!(evaluate_design_case(&empty, AnnexChoice::En).iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-seismic-analysis.json")).unwrap();
    let status = |key: &str| match key {
        "pass" => CheckStatus::Pass,
        "fail" => CheckStatus::Fail,
        "not-applicable" => CheckStatus::NotApplicable,
        "unverified" => CheckStatus::UnverifiedBasis,
        _ => panic!("unexpected fixture state"),
    };
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "geology", "topography", "directions", "variability"] {
            case.values = case.values.with_text(&format!("pipe_seismic_analysis_{field}"), row[field].as_str().unwrap());
        }
        if let Some(length) = row["lengthM"].as_f64() {
            case.values = case.values.with_number("pipe_seismic_analysis_length", length);
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert!(results.iter().all(|result| result.evidence_only));
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].status, status(row["directionStatus"].as_str().unwrap()), "{row}");
        assert_eq!(results[1].status, status(row["variabilityStatus"].as_str().unwrap()), "{row}");
    }
}

#[test]
fn above_ground_support_movement_respects_the_documented_support_arrangement() {
    let entry = design_case::entry::<En1998Cases>("C98-45").expect("pipeline support differential movement");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-support-differential-movement.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        for field in ["support", "ground", "reference", "method"] {
            case.values = case.values.with_text(&format!("pipe_differential_{field}"), row[field].as_str().unwrap());
        }
        for (field, key) in [("relative", "relativeM"), ("first_peak", "firstPeakM"), ("second_peak", "secondPeakM")] {
            if let Some(value) = row[key].as_f64() {
                case.values = case.values.with_number(&format!("pipe_differential_{field}"), value);
            }
        }
        let expected = match row["status"].as_str().unwrap() {
            "info" => CheckStatus::Info,
            "not-applicable" => CheckStatus::NotApplicable,
            "unverified" => CheckStatus::UnverifiedBasis,
            _ => panic!("unexpected fixture state"),
        };
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, expected, "{row}");
        if let Some(movement) = row["movementM"].as_f64() {
            assert_eq!(results[0].computed.kind, QuantityKind::Length);
            assert!((results[0].computed.value - movement).abs() < 1e-12, "{row}");
        } else {
            assert!(results[0].evidence_only, "{row}");
        }
    }
}

#[test]
fn above_ground_joint_tightness_requires_a_matched_combined_operating_case() {
    let entry = design_case::entry::<En1998Cases>("C98-46").expect("pipeline joint tightness");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-joint-tightness.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        for (field, key) in [("scope", "scope"), ("id", "joint"), ("analysis", "analysis"), ("basis", "basis"), ("qualification", "qualification"), ("finding", "finding")] {
            case.values = case.values.with_text(&format!("above_ground_joint_{field}"), row[key].as_str().unwrap());
        }
        for (field, key) in [("axial", "axialM"), ("rotation", "rotationRad")] {
            if let Some(value) = row[key].as_f64() {
                case.values = case.values.with_number(&format!("above_ground_joint_{field}"), value);
            }
        }
        let expected = match row["status"].as_str().unwrap() {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            "not-applicable" => CheckStatus::NotApplicable,
            "unverified" => CheckStatus::UnverifiedBasis,
            _ => panic!("unexpected fixture state"),
        };
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, expected, "{row}");
        assert!(results[0].evidence_only, "{row}");
    }
}

#[test]
fn above_ground_lateral_force_acceleration_uses_the_selected_justified_basis() {
    let entry = design_case::entry::<En1998Cases>("C98-47").expect("pipeline lateral-force acceleration");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-lateral-force-acceleration.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "method", "justification"] {
            case.values = case.values.with_text(&format!("pipe_lateral_force_{field}"), row[field].as_str().unwrap());
        }
        for field in ["peak", "justified"] {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_lateral_force_{field}"), value);
            }
        }
        let expected = match row["status"].as_str().unwrap() {
            "info" => CheckStatus::Info,
            "not-applicable" => CheckStatus::NotApplicable,
            "unverified" => CheckStatus::UnverifiedBasis,
            _ => panic!("unexpected fixture state"),
        };
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, expected, "{row}");
        if let Some(acceleration) = row["acceleration"].as_f64() {
            assert_eq!(results[0].computed.kind, QuantityKind::Acceleration);
            assert!((results[0].computed.value - acceleration).abs() < 1e-12, "{row}");
        } else {
            assert!(results[0].evidence_only, "{row}");
        }
    }
}

#[test]
fn above_ground_orthogonal_response_combines_the_same_component_in_both_directions() {
    let entry = design_case::entry::<En1998Cases>("C98-48").expect("pipeline orthogonal response");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-orthogonal-response.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        let quantity = row["quantity"].as_str().unwrap();
        for field in ["method", "reference"] {
            case.values = case.values.with_text(&format!("pipe_orthogonal_{field}"), row[field].as_str().unwrap());
        }
        for axis in ["x", "y"] {
            if let Some(value) = row[axis].as_f64() {
                case.values = case.values.with_number(&format!("pipe_orthogonal_{quantity}_{axis}"), value);
            }
        }
        let expected = match row["status"].as_str().unwrap() {
            "info" => CheckStatus::Info,
            "not-applicable" => CheckStatus::NotApplicable,
            "unverified" => CheckStatus::UnverifiedBasis,
            _ => panic!("unexpected fixture state"),
        };
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, expected, "{row}");
        if let Some(combined) = row["combined"].as_f64() {
            let kind = match quantity {
                "force" => QuantityKind::Force,
                "moment" => QuantityKind::Moment,
                "displacement" => QuantityKind::Length,
                "stress" => QuantityKind::Stress,
                "strain" => QuantityKind::Dimensionless,
                _ => panic!("unexpected response quantity"),
            };
            assert_eq!(results[0].computed.kind, kind, "{row}");
            assert!((results[0].computed.value - combined).abs() <= 1e-12 * combined.abs().max(1.0), "{row}");
        } else {
            assert!(results[0].evidence_only, "{row}");
        }
    }

    let mut case = empty.clone();
    case.values = case.values.with_text("pipe_orthogonal_method", "srss")
        .with_text("pipe_orthogonal_reference", "Matched force and moment components at support S-1")
        .with_number("pipe_orthogonal_force_x", 3000.0).with_number("pipe_orthogonal_force_y", 4000.0)
        .with_number("pipe_orthogonal_moment_x", 2000.0);
    let results = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].computed.value, 5000.0);
    assert_eq!(results[1].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn above_ground_dynamic_model_reviews_mandatory_and_conditional_properties_separately() {
    let entry = design_case::entry::<En1998Cases>("C98-49").expect("pipeline dynamic model review");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-dynamic-model-review.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        let factor = row["factor"].as_str().unwrap();
        let suffix = factor.replace('-', "_");
        case.values = case.values.with_text("pipe_dynamic_model_scope", row["scope"].as_str().unwrap())
            .with_text("pipe_dynamic_model_reference", row["reference"].as_str().unwrap());
        if factor != "basis" {
            case.values = case.values.with_text(&format!("pipe_dynamic_model_{suffix}"), row["finding"].as_str().unwrap());
            if ["foundation", "fluid", "supports", "connections", "joints"].contains(&factor) {
                case.values = case.values.with_text(&format!("pipe_dynamic_model_{suffix}_reason"), row["reason"].as_str().unwrap());
            }
        }
        let expected = match row["status"].as_str().unwrap() {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            "not-applicable" => CheckStatus::NotApplicable,
            "unverified" => CheckStatus::UnverifiedBasis,
            _ => panic!("unexpected fixture state"),
        };
        let results = calculated(&case);
        assert_eq!(results.len(), if factor == "basis" { 1 } else { 9 });
        let result = results.iter().find(|result| result.id == format!("en1998.c98-49.{factor}.pipeline")).expect("matching factor check");
        assert_eq!(result.status, expected, "{row}");
        assert!(result.evidence_only, "{row}");
    }
}

#[test]
fn above_ground_minimum_operating_level_keeps_global_supply_and_local_criteria_independent() {
    let entry = design_case::entry::<En1998Cases>("C98-50").expect("pipeline minimum operating level");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-minimum-operating-level.json")).unwrap();
    let status = |key: &str| match key {
        "pass" => CheckStatus::Pass,
        "fail" => CheckStatus::Fail,
        "not-applicable" => CheckStatus::NotApplicable,
        "unverified" => CheckStatus::UnverifiedBasis,
        _ => panic!("unexpected fixture state"),
    };
    for row in vectors {
        let mut case = empty.clone();
        for (field, key) in [("scope", "scope"), ("reference", "reference"), ("basis", "operatingBasis"), ("buckling", "buckling"), ("equipment", "equipment"), ("supply", "supply")] {
            case.values = case.values.with_text(&format!("pipe_operating_level_{field}"), row[key].as_str().unwrap());
        }
        for (field, key) in [("deformation", "deformationM"), ("yield", "yieldM")] {
            if let Some(value) = row[key].as_f64() {
                case.values = case.values.with_number(&format!("pipe_operating_level_{field}"), value);
            }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        if results.len() == 1 {
            assert_eq!(results[0].id, "en1998.c98-50.basis.pipeline");
            assert_eq!(results[0].status, status(row["deformationStatus"].as_str().unwrap()), "{row}");
        } else {
            assert_eq!(results.len(), 4);
            for (result, key) in results.iter().zip(["deformationStatus", "bucklingStatus", "equipmentStatus", "supplyStatus"]) {
                assert_eq!(result.status, status(row[key].as_str().unwrap()), "{row}");
            }
            if !results[0].evidence_only {
                assert_eq!(results[0].computed.kind, QuantityKind::Length);
                assert_eq!(results[0].limit.value, 1.5 * row["yieldM"].as_f64().unwrap(), "{row}");
            }
        }
    }
}

#[test]
fn above_ground_support_layout_compares_each_documented_component() {
    let entry = design_case::entry::<En1998Cases>("C98-51").unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-support-layout-limits.json")).unwrap();
    let status = |key: &str| match key { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, "not-applicable" => CheckStatus::NotApplicable, "unverified" => CheckStatus::UnverifiedBasis, _ => panic!("unknown status") };
    for row in rows {
        let mut case = En1998Cases::new_document_case(&entry, "pipeline");
        for (field, key) in [("scope", "scope"), ("reference", "reference"), ("strainAuthority", "strain_authority"), ("strainReference", "strain_reference"), ("equipmentScope", "equipment_scope"), ("equipmentAuthority", "equipment_authority"), ("equipmentReference", "equipment_reference")] {
            case.values = case.values.with_text(&format!("pipe_layout_{key}"), row[field].as_str().unwrap());
        }
        for (field, key) in [("strainDemand", "strain_demand"), ("strainLimit", "strain_limit"), ("forceDemandN", "force_demand"), ("forceLimitN", "force_limit"), ("momentDemandNm", "moment_demand"), ("momentLimitNm", "moment_limit")] {
            if let Some(value) = row[field].as_f64() { case.values = case.values.with_number(&format!("pipe_layout_{key}"), value); }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        if results.len() == 1 {
            assert_eq!(results[0].status, status(row["strainStatus"].as_str().unwrap()), "{row}");
        } else {
            assert_eq!(results.len(), 3, "{row}");
            for (result, key) in results.iter().zip(["strainStatus", "forceStatus", "momentStatus"]) { assert_eq!(result.status, status(row[key].as_str().unwrap()), "{row}"); }
        }
    }
}

#[test]
fn above_ground_pipeline_system_classification_follows_recorded_evidence() {
    let entry = design_case::entry::<En1998Cases>("C98-52").unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-system-classification.json")).unwrap();
    let status = |key: &str| match key { "info" => CheckStatus::Info, "not-applicable" => CheckStatus::NotApplicable, "unverified" => CheckStatus::UnverifiedBasis, _ => panic!("unknown status") };
    for row in rows {
        let mut case = En1998Cases::new_document_case(&entry, "pipeline");
        for (field, key) in [("scope", "scope"), ("reference", "reference"), ("influence", "influence"), ("consequences", "consequences"), ("redundancy", "redundancy"), ("redundancyReference", "redundancy_reference")] {
            case.values = case.values.with_text(&format!("pipe_system_class_{key}"), row[field].as_str().unwrap());
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1, "{row}");
        assert_eq!(results[0].status, status(row["status"].as_str().unwrap()), "{row}");
        assert_eq!(results[0].id, format!("en1998.c98-52.{}.pipeline", row["classification"].as_str().unwrap()), "{row}");
    }
}

#[test]
fn pipeline_ultimate_action_records_population_and_environmental_risk_basis() {
    let entry = design_case::entry::<En1998Cases>("C98-61").expect("pipeline ultimate action basis");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/pipe-ultimate-action-risk.json")).unwrap();
    let status = |key: &str| match key {
        "Info" => CheckStatus::Info,
        "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
        "NotApplicable" => CheckStatus::NotApplicable,
        _ => panic!("unexpected fixture state"),
    };
    for row in vectors {
        let mut case = empty.clone();
        for field in ["scope", "reference", "rupture", "remoteness", "population", "environment", "environment_source", "environment_risk", "action"] {
            case.values = case.values.with_text(&format!("pipe_ultimate_risk_{field}"), row[field].as_str().unwrap());
        }
        let results = calculated(&case);
        assert!(results.iter().all(|result| result.evidence_only), "{row}");
        let expected = row["key"].as_str().unwrap();
        assert_eq!(results[0].id, format!("en1998.c98-61.{expected}.pipeline"), "{row}");
        assert_eq!(results[0].status, status(row["status"].as_str().unwrap()), "{row}");
        if let Some(missing) = row["missing"].as_str() {
            assert_eq!(results.len(), 5, "{row}");
            for (key, result) in ["rupture", "remoteness", "population", "environment"].into_iter().zip(&results[1..]) {
                let expected_status = if missing.split(',').any(|gap| gap == key) { CheckStatus::UnverifiedBasis } else { CheckStatus::Info };
                assert_eq!(result.id, format!("en1998.c98-61.{key}.pipeline"), "{row}");
                assert_eq!(result.status, expected_status, "{row}");
            }
            assert_eq!(results[4].status, status(row["environment_status"].as_str().unwrap()), "{row}");
        } else {
            assert_eq!(results.len(), 1, "{row}");
        }
    }
}

#[test]
fn buried_axial_wave_transfer_checks_the_documented_elastic_ranges() {
    use evaluators::buried_pipe_axial_wave_transfer::transfer;

    let entry = design_case::entry::<En1998Cases>("C98-62").expect("buried pipeline axial wave transfer");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-axial-wave-transfer.json")).unwrap();
    let fields = ["amplitude", "wavelength", "rigidity", "soil", "strain_limit", "slip_limit"];
    for row in vectors {
        let mut case = empty.clone();
        for field in ["basis", "reference"] {
            case.values = case.values.with_text(&format!("pipe_axial_transfer_{field}"), row[field].as_str().unwrap());
        }
        for field in fields {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_axial_transfer_{field}"), value);
            }
        }
        let status = match row["status"].as_str().unwrap() {
            "Info" => CheckStatus::Info,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            "NotApplicable" => CheckStatus::NotApplicable,
            _ => panic!("unexpected fixture state"),
        };
        let key = row["key"].as_str().unwrap();
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1, "{row}");
        assert_eq!(results[0].id, format!("en1998.c98-62.{key}.pipeline"), "{row}");
        assert_eq!(results[0].status, status, "{row}");
        assert!(results[0].evidence_only, "{row}");
        if let Some(fraction) = row["transfer"].as_f64() {
            let [amplitude, wavelength, rigidity, soil] =
                ["amplitude", "wavelength", "rigidity", "soil"].map(|field| row[field].as_f64().unwrap());
            let actual = transfer(amplitude, wavelength, rigidity, soil).unwrap();
            assert!((actual.displacement_fraction - fraction).abs() < 1e-12, "{row}");
            assert!((actual.pipe_strain - row["strain"].as_f64().unwrap()).abs() < 1e-12, "{row}");
            assert!((actual.soil_slip_m - row["slip"].as_f64().unwrap()).abs() < 1e-12, "{row}");
        }
    }
}

#[test]
fn buried_transverse_wave_transfer_checks_the_documented_elastic_ranges() {
    use evaluators::buried_pipe_transverse_wave_transfer::transfer;

    let entry = design_case::entry::<En1998Cases>("C98-63").expect("buried pipeline transverse wave transfer");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-transverse-wave-transfer.json")).unwrap();
    let fields = ["amplitude", "wavelength", "modulus", "section_moment", "soil", "fibre_distance", "strain_limit", "slip_limit"];
    for row in vectors {
        let mut case = empty.clone();
        for field in ["basis", "reference"] {
            case.values = case.values.with_text(&format!("pipe_transverse_transfer_{field}"), row[field].as_str().unwrap());
        }
        for field in fields {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_transverse_transfer_{field}"), value);
            }
        }
        let status = match row["status"].as_str().unwrap() {
            "Info" => CheckStatus::Info,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            "NotApplicable" => CheckStatus::NotApplicable,
            _ => panic!("unexpected fixture state"),
        };
        let key = row["key"].as_str().unwrap();
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.len(), 1, "{row}");
        assert_eq!(results[0].id, format!("en1998.c98-63.{key}.pipeline"), "{row}");
        assert_eq!(results[0].status, status, "{row}");
        assert!(results[0].evidence_only, "{row}");
        if let Some(fraction) = row["transfer"].as_f64() {
            let [amplitude, wavelength, modulus, section_moment, soil, fibre_distance] =
                ["amplitude", "wavelength", "modulus", "section_moment", "soil", "fibre_distance"].map(|field| row[field].as_f64().unwrap());
            let actual = transfer(amplitude, wavelength, modulus, section_moment, soil, fibre_distance).unwrap();
            assert!((actual.displacement_fraction - fraction).abs() < 1e-12, "{row}");
            assert!((actual.curvature_per_m - row["curvature"].as_f64().unwrap()).abs() < 1e-12, "{row}");
            assert!((actual.bending_strain - row["strain"].as_f64().unwrap()).abs() < 1e-12, "{row}");
            assert!((actual.soil_slip_m - row["slip"].as_f64().unwrap()).abs() < 1e-12, "{row}");
        }
    }
}

#[test]
fn combined_harmonic_pipe_strain_checks_local_and_global_buckling() {
    use evaluators::buried_pipe_combined_harmonic_strain::peak_strain;

    let entry = design_case::entry::<En1998Cases>("C98-64").expect("combined harmonic pipe strain");
    let empty = En1998Cases::new_document_case(&entry, "pipeline");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/buried-pipe-combined-harmonic-strain.json")).unwrap();
    for row in vectors {
        let mut case = empty.clone();
        for field in ["basis", "reference", "global_source"] {
            case.values = case.values.with_text(&format!("pipe_harmonic_strain_{field}"), row[field].as_str().unwrap());
        }
        for field in ["radius", "thickness", "axial", "bending", "phase", "elastic_limit", "global"] {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(&format!("pipe_harmonic_strain_{field}"), value);
            }
        }
        let expected = row["expected"].as_array().unwrap().iter().map(|value| match value.as_str().unwrap() {
            "Pass" => CheckStatus::Pass,
            "Fail" => CheckStatus::Fail,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            "NotApplicable" => CheckStatus::NotApplicable,
            _ => panic!("unexpected fixture state"),
        }).collect::<Vec<_>>();
        let results = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(results.iter().map(|result| result.status).collect::<Vec<_>>(), expected, "{row}");
        if results.len() == 3 {
            for (result, key) in results.iter().zip(["tension", "local-buckling", "global-buckling"]) {
                assert_eq!(result.id, format!("en1998.c98-64.{key}.pipeline"), "{row}");
            }
            assert_eq!(results[2].evidence_only, results[2].status == CheckStatus::UnverifiedBasis, "{row}");
        }
        if let Some(peak) = row["peak"].as_f64() {
            let [axial, bending, phase] = ["axial", "bending", "phase"].map(|field| row[field].as_f64().unwrap());
            assert!((peak_strain(axial, bending, phase).unwrap() - peak).abs() <= 1e-14, "{row}");
        }
    }
}

#[test]
fn frp_chord_rotation_uses_the_corrected_confinement_and_requires_wrap_extent() {
    let entry = design_case::entry::<En1998Cases>("C98-65").expect("FRP chord rotation case");
    let empty = En1998Cases::new_document_case(&entry, "column-end");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/frp-chord-rotation.json")).unwrap();
    let text_fields = [
        ("basis", "frp_rotation_basis"), ("effective_basis", "effective_frp_basis"),
        ("source", "effective_frp_source"), ("rotation_source", "frp_rotation_reference"),
        ("material", "effective_frp_material"),
    ];
    let number_fields = [
        ("width", "effective_frp_width"), ("height", "effective_frp_height"), ("radius", "effective_frp_radius"),
        ("thickness", "effective_frp_thickness"), ("modulus", "effective_frp_modulus"), ("strength", "effective_frp_strength"),
        ("concrete", "effective_frp_concrete"), ("baseline", "frp_rotation_baseline"), ("demand", "frp_rotation_demand"),
        ("gamma", "frp_rotation_gamma"), ("outside", "frp_rotation_outside"),
    ];
    for row in vectors {
        let mut case = empty.clone();
        for (field, key) in text_fields {
            case.values = case.values.with_text(key, row[field].as_str().unwrap());
        }
        for (field, key) in number_fields {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(key, value);
            }
        }
        let results = evaluate_design_case(&case, AnnexChoice::En);
        let expected = row["expected"].as_array().unwrap().iter().map(|value| match value.as_str().unwrap() {
            "Pass" => CheckStatus::Pass,
            "Fail" => CheckStatus::Fail,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            "NotApplicable" => CheckStatus::NotApplicable,
            _ => panic!("unexpected expected status"),
        }).collect::<Vec<_>>();
        assert_eq!(results.iter().map(|result| result.status).collect::<Vec<_>>(), expected, "{row}");
        if let Some(result) = results.iter().find(|result| result.id.ends_with("near-collapse.column-end")) {
            assert!(result.limit.value > row["baseline"].as_f64().unwrap(), "{row}");
        }
    }
}


#[test]
fn frp_end_lap_verifies_yield_plus_reduced_plastic_rotation() {
    let entry = design_case::entry::<En1998Cases>("C98-66").expect("FRP end-lap rotation case");
    let empty = En1998Cases::new_document_case(&entry, "column-end");
    assert_eq!(evaluate_design_case(&empty, AnnexChoice::En)[0].status, CheckStatus::UnverifiedBasis);
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/frp-end-lap-total-rotation.json")).unwrap();
    let text_fields = [
        ("basis", "lap_total_basis"), ("lap_basis", "lap_rotation_basis"),
        ("source", "lap_rotation_source"), ("reference", "lap_total_reference"),
    ];
    let number_fields = [
        ("lap", "lap_rotation_length"), ("wrap", "lap_rotation_wrap"), ("bar", "lap_rotation_bar"),
        ("steel_yield", "lap_rotation_yield"), ("concrete", "lap_rotation_concrete"),
        ("confinement", "lap_rotation_confinement"), ("bars", "lap_rotation_bars"),
        ("yield_rotation", "lap_total_yield"), ("plastic_rotation", "lap_total_plastic"), ("demand", "lap_total_demand"),
    ];
    for row in vectors {
        let mut case = empty.clone();
        for (field, key) in text_fields {
            case.values = case.values.with_text(key, row[field].as_str().unwrap());
        }
        for (field, key) in number_fields {
            if let Some(value) = row[field].as_f64() {
                case.values = case.values.with_number(key, value);
            }
        }
        let expected = match row["status"].as_str().unwrap() {
            "Pass" => CheckStatus::Pass,
            "Fail" => CheckStatus::Fail,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            "NotApplicable" => CheckStatus::NotApplicable,
            _ => panic!("unexpected expected status"),
        };
        let report = evaluate_design_case(&case, AnnexChoice::En);
        assert_eq!(report.len(), 1, "{row}");
        let result = &report[0];
        assert_eq!(result.status, expected, "{row}");
        if let Some(capacity) = row["capacity"].as_f64() {
            assert_eq!(result.id, "en1998.c98-66.near-collapse.column-end", "{row}");
            assert!((result.limit.value - capacity).abs() <= 1e-12, "{row}");
        } else {
            assert!(result.evidence_only, "{row}");
        }
    }
}

#[test]
fn the_rounded_rectangular_splice_thickness_shows_its_unverified_shape_factor_with_the_value() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1998Cases>("C98-31").unwrap();
    let mut case = design_case::seed::<En1998Cases>(&entry, "rect-splice");
    case.values = case.values.with_text("rect_splice_basis", "confirmed");
    let numbers = ["rect_splice_width", "rect_splice_height", "rect_splice_radius", "frp_splice_bar_area", "frp_splice_strength", "frp_splice_perimeter", "frp_splice_count", "frp_splice_bar_diameter", "frp_splice_cover", "frp_splice_length", "frp_splice_existing", "frp_splice_modulus"];
    let vectors = include_str!("../../../🧱️retrofit/frp-rect-splice.tsv");
    let base: Vec<_> = vectors.lines().nth(1).unwrap().split('\t').skip(1).map(|value| value.parse::<f64>().unwrap()).collect();
    for (key, value) in numbers.iter().zip(&base) {
        case.values = case.values.with_number(key, *value);
    }
    let report = evaluate_design_case(&case, AnnexChoice::De);
    let row = |key: &str| report.iter().find(|check| check.id.contains(key)).unwrap_or_else(|| panic!("no row {key}"));
    assert_eq!(row("clamping-pressure").status, CheckStatus::Info);
    assert_eq!(row("jacket-thickness").status, CheckStatus::UnverifiedBasis);
    assert!((row("jacket-thickness").computed.value - base[13] / 1000.0).abs() < 1e-12);
    assert!(row("jacket-thickness").explanation.en.contains("Unverified") && row("jacket-thickness").explanation.de.contains("Ungeprüft"));
}
