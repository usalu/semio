use semio_s_artifact_norm_din4108_checks::part_7::pressure_test::{AirflowBasis, PressureTest, TestScope, evaluate_pressure_test};
use semio_s_artifact_norm_din4108_checks::part_7::pressure_test::catalogue::Din4108PressureCases;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus, Quantity, QuantityKind, design_case::{CaseCatalogue, evaluate_case, seed}};

#[test]
fn gmodg_pressure_test_fixtures() {
    for row in include_str!("pressure-tests.tsv").lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        let bool_at = |index: usize| cells[index] == "1";
        let number = |index: usize| cells[index].parse::<f64>().unwrap();
        let basis = match cells[7] {
            "volume" => AirflowBasis::Volume,
            "envelope_area" => AirflowBasis::EnvelopeArea { envelope_area_m2: number(8) },
            value => panic!("unknown basis {value}"),
        };
        let scope = match cells[9] {
            "whole_building" => TestScope::WholeBuilding,
            "non_residential_zone" => TestScope::NonResidentialZone {
                non_residential: bool_at(10),
                only_selected_zones: bool_at(11),
                different_requirements: bool_at(12),
            },
            "exterior_unit_sample" => TestScope::ExteriorUnitSample {
                identical_units: bool_at(13),
                exterior_access_only: bool_at(14),
                annex_nb_confirmed: bool_at(15),
            },
            value => panic!("unknown scope {value}"),
        };
        let test = PressureTest {
            before_completion: bool_at(1), annex_na_confirmed: bool_at(2), conditioned_volume_m3: number(3),
            mechanical_ventilation: bool_at(4), pressurisation_m3_h: number(5), depressurisation_m3_h: number(6), basis, scope,
        };
        match evaluate_pressure_test(test) {
            Ok(outcome) => {
                assert_eq!(cells[16], "ok", "{}", cells[0]);
                assert_eq!(outcome.limit_m3_h, number(17), "{}", cells[0]);
                assert_eq!(outcome.pressurisation_passes, bool_at(18), "{}", cells[0]);
                assert_eq!(outcome.depressurisation_passes, bool_at(19), "{}", cells[0]);
                assert_eq!(outcome.eligible(), bool_at(18) && bool_at(19), "{}", cells[0]);
            }
            Err(gap) => assert_eq!(format!("{gap:?}"), cells[16], "{}", cells[0]),
        }
    }
}

    #[test]
    fn pressure_examples_show_both_directions_and_surface_input_gaps() {
        for entry in Din4108PressureCases::entries() {
            let mut case = seed::<Din4108PressureCases>(&entry, "example");
            let results = evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De);
            assert_eq!(results.len(), 2, "{}", entry.id);
            assert!(results.iter().all(|row| row.status == CheckStatus::Pass));
            let (kind, divisor) = if entry.id == "G26-02" || case.values.numbers["test_volume"] > 1500.0 {
                (QuantityKind::AirPermeability, case.values.numbers["test_area"])
            } else {
                (QuantityKind::VentilationRate, case.values.numbers["test_volume"])
            };
            assert_eq!(results[0].computed, Quantity::new(kind, case.values.numbers["test_pressurisation"] / divisor));
            assert_eq!(results[1].computed, Quantity::new(kind, case.values.numbers["test_depressurisation"] / divisor));
            assert_eq!(results[0].limit.kind, kind);
            case.values.numbers.insert("test_depressurisation".into(), 50_000.0);
            let results = evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De);
            assert_eq!(results[0].status, CheckStatus::Pass);
            assert_eq!(results[1].status, CheckStatus::Fail);
            assert!(results[1].remedies.iter().any(|remedy| !remedy.applicable && remedy.target.path.ends_with("numbers[id=test_depressurisation].value")));
            case.values.texts.insert("test_protocol".into(), "unconfirmed".into());
            let results = evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De);
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].status, CheckStatus::UnverifiedBasis);
        }
    }

    #[test]
    fn volume_boundary_selects_the_statutory_basis_for_zones_and_samples() {
        for id in ["G26-01", "G26-03", "G26-04"] {
            let entry = Din4108PressureCases::entries().into_iter().find(|entry| entry.id == id).unwrap();
            let mut case = seed::<Din4108PressureCases>(&entry, id);
            case.values.numbers.insert("test_volume".into(), 1500.0);
            assert_eq!(evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De)[0].limit.kind, QuantityKind::VentilationRate);
            case.values.numbers.insert("test_volume".into(), 1500.01);
            if id == "G26-01" {
                let result = evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De);
                assert_eq!(result[0].status, CheckStatus::UnverifiedBasis);
                continue;
            }
            let results = evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De);
            assert_eq!(results[0].limit, Quantity::new(QuantityKind::AirPermeability, 2.5));
            assert_eq!(results[1].limit.kind, QuantityKind::AirPermeability);
            case.values.numbers.remove("test_area");
            let results = evaluate_case::<Din4108PressureCases>(&case, AnnexChoice::De);
            assert_eq!(results[0].status, CheckStatus::UnverifiedBasis);
        }
    }

#[test]
fn pressure_test_wire_form_matches_the_shared_cases() {
    use semio_os_kernel::{DslValue, FromValue, ToValue};
    let cases: serde_json::Value = serde_json::from_str(include_str!("pressure-wire.json")).unwrap();
    for case in cases["valid"].as_array().unwrap() {
        let test = PressureTest::from_value(DslValue::from(&case["value"])).unwrap_or_else(|error| panic!("{}: {error:?}", case["id"]));
        assert_eq!(serde_json::Value::from(&test.to_value()), case["value"], "{}", case["id"]);
    }
    for case in cases["invalid"].as_array().unwrap() {
        assert!(PressureTest::from_value(DslValue::from(&case["value"])).is_err(), "{}", case["id"]);
    }
}
