//! 🧪️ The language-agnostic comfort vectors (`🧪️tests/🌡️indoor-comfort/🥒️.feature`): every number was written by the independent Python oracle and is reproduced here.

use super::*;
use serde_json::Value;

const VECTORS: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🌡️comfort-vectors/🔣️.json");

#[test]
fn annual_fan_input_at_the_recorded_operating_point_matches_shared_vectors() {
    for row in include_str!("fan-input.tsv").lines().skip(1) {
        let [name, sfp, flow, hours, expected]: [&str; 5] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let input = |value: &str| value.parse::<f64>().unwrap();
        let result = part_5_1::fan_energy_kwh(input(sfp), input(flow), input(hours));
        if expected == "unverified" {
            assert_eq!(result, None, "{name}");
        } else {
            close(result.unwrap(), input(expected), 1e-9, name);
        }
    }
}

#[test]
fn annual_fan_input_is_information_when_above_the_old_reference() {
    let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
    let system = &mut document.vent_systems[0];
    system.sfp_w_m3_s = 1400.0;
    system.fan_q_v_m3_s = 0.5;
    system.fan_t_run_h = 2000.0;
    system.design_airflow_m3_h = 3600.0;
    let check_id = format!("din16798-5-1.fan.{}", system.id);
    let report = check_full_environment(&document);
    let estimate = report.checks.iter().find(|check| check.id == check_id).unwrap();
    assert_eq!(estimate.status, CheckStatus::Info);
    assert!((estimate.computed.value - semio_s_plugin_norm_compliance::Quantity::energy_kwh(1400.0).value).abs() < 1e-3, "the row shows the energy it explains");
    assert!(estimate.explanation.en.starts_with("1400.0 kWh/a"));
    assert!(estimate.explanation.de.starts_with("1400,0 kWh/a"));
    assert!(estimate.remedies.is_empty());

    document.vent_systems[0].fan_t_run_h = 8785.0;
    let report = check_full_environment(&document);
    let missing_basis = report.checks.iter().find(|check| check.id == check_id).unwrap();
    assert_eq!(missing_basis.status, CheckStatus::UnverifiedBasis);
    assert!(missing_basis.remedies.is_empty());
}

#[test]
fn slovenian_monthly_neutral_vectors() {
    for line in include_str!("../../🌀️vent-and-envelope-evaluation/slovenia-monthly.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let actual = vent_and_envelope_evaluation::slovenia_monthly::monthly_energy_kwh(fields[1], fields[2], fields[3].parse().unwrap(), fields[4].parse().unwrap(), fields[5].parse().ok(), fields[6].parse().ok(), fields[7].parse().ok(), fields[8].parse().ok());
        if fields[9] == "invalid" { assert_eq!(actual, None, "{}", fields[0]); } else { close(actual.unwrap(), fields[9].parse().unwrap(), 1e-8, fields[0]); }
    }
}

#[test]
fn recorded_effectiveness_changes_both_outdoor_air_verdicts() {
    use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
    let mut document = Din16798Snapshot::compliant_office();
    document.annex = AnnexChoice::En;
    document.zones.truncate(1);
    document.vent_systems.truncate(1);
    let system_id = document.vent_systems[0].id.clone();
    document.vent_systems[0].system_type = "central_mech".into();
    let zone = &mut document.zones[0];
    zone.vent_system_id = system_id.clone();
    zone.usage_type = "office".into();
    zone.vent_method = "method_1_perceived_air_quality".into();
    zone.pollution_class = "low".into();
    zone.comfort_category = "II".into();
    zone.floor_area_m2 = 20.0;
    zone.occupants = 4;
    let zone_id = format!("din16798-1.vent.{}", zone.id);
    let capacity_id = format!("din16798-3.capacity.{system_id}");
    let baseline = check_full_environment(&document);
    let unadjusted = baseline.checks.iter().find(|row| row.id == zone_id).unwrap().limit.value;
    let hygienic = part_1::hygienic_outdoor_air_minimum_m3_h(4, OccupancyType::Office);
    assert!(unadjusted > hygienic);
    document.zones[0].outdoor_air_supplied_m3_h = unadjusted;
    document.vent_systems[0].design_airflow_m3_h = unadjusted;
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.zones[0].ventilation_effectiveness_reference = Some("Commissioning measurement VE-1".into());
    let report = check_full_environment(&document);
    let room = report.checks.iter().find(|row| row.id == zone_id).unwrap();
    let capacity = report.checks.iter().find(|row| row.id == capacity_id).unwrap();
    assert_eq!(room.limit.value, unadjusted * 2.0);
    assert_eq!(capacity.computed.value, room.limit.value);
    assert_eq!((room.status, capacity.status), (CheckStatus::Fail, CheckStatus::Fail));

    document.zones[0].ventilation_effectiveness = Some(4.0);
    let report = check_full_environment(&document);
    let room = report.checks.iter().find(|row| row.id == zone_id).unwrap();
    assert_eq!(room.limit.value, hygienic);
    assert_eq!((room.status, room.remedies.len()), (if room.unverified_basis() { CheckStatus::UnverifiedBasis } else { CheckStatus::Pass }, 0));

    document.zones[0].ventilation_effectiveness_reference = Some(" ".into());
    let report = check_full_environment(&document);
    for id in [&zone_id, &capacity_id] {
        assert_eq!(report.checks.iter().find(|row| &row.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    }
    document.zones[0].ventilation_effectiveness_reference = Some("Commissioning measurement VE-1".into());
    document.vent_systems[0].system_type = "natural".into();
    let report = check_full_environment(&document);
    for id in [&zone_id, &capacity_id] {
        assert_eq!(report.checks.iter().find(|row| &row.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    }
}

#[test]
fn limit_concentration_airflow_stays_unverified_until_the_co2_emission_is_confirmed() {
    use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
    const EMISSION: &str = "ndp.en16798-1.co2-emission.person";
    let mut document = Din16798Snapshot::compliant_office();
    document.zones.truncate(1);
    document.vent_systems.truncate(1);
    let system_id = document.vent_systems[0].id.clone();
    document.vent_systems[0].system_type = "central_mech".into();
    document.vent_systems[0].design_airflow_m3_h = 1000.0;
    let zone = &mut document.zones[0];
    zone.vent_system_id = system_id.clone();
    zone.usage_type = "office".into();
    zone.vent_method = "method_2_limit_concentration".into();
    zone.comfort_category = "II".into();
    zone.occupants = 4;
    let zone_id = format!("din16798-1.vent.{}", zone.id);
    let capacity_id = format!("din16798-3.capacity.{system_id}");
    for (annex, required) in [(AnnexChoice::En, 100.0), (AnnexChoice::De, 80_000.0 / 550.0)] {
        document.annex = annex;
        for (supplied, status) in [(200.0, CheckStatus::UnverifiedBasis), (80.0, CheckStatus::UnverifiedBasis), (50.0, CheckStatus::Fail)] {
            document.zones[0].outdoor_air_supplied_m3_h = supplied;
            let report = check_full_environment(&document);
            let room = report.checks.iter().find(|row| row.id == zone_id).unwrap();
            assert_eq!(room.status, status, "{annex:?} {supplied}: only the hygienic minimum decides on its own");
            close(room.limit.value, required, 1e-9, "the airflow requirement stays visible");
            assert_eq!(*room.ndps(), ["ndp.en16798-1.co2-emission.person", "ndp.en16798-1.co2.category-ii", "ndp.en16798-1.outdoor-air.hygienic-min"]);
            assert_eq!(room.remedies.is_empty(), status != CheckStatus::Fail);
        }
    }
    document.annex = AnnexChoice::En;
    document.zones[0].outdoor_air_supplied_m3_h = 100.0;
    document.zones[0].ventilation_effectiveness = Some(0.5);
    document.zones[0].ventilation_effectiveness_reference = Some("Commissioning measurement VE-1".into());
    for (capacity, status) in [(250.0, CheckStatus::UnverifiedBasis), (150.0, CheckStatus::UnverifiedBasis), (90.0, CheckStatus::Fail)] {
        document.vent_systems[0].design_airflow_m3_h = capacity;
        let report = check_full_environment(&document);
        let row = report.checks.iter().find(|row| row.id == capacity_id).unwrap();
        assert_eq!(row.status, status, "{capacity}: the assigned airflow decides on its own");
        close(row.computed.value, 200.0, 1e-9, "the capacity requirement stays visible");
        assert!(row.ndps().iter().any(|id| id == EMISSION));
    }
}

/// 🏢️ Method 2 sizes the air for the persons alone; while method 1 asks for more than is supplied, the row stays open and names both flows.
#[test]
fn a_flow_for_the_persons_alone_stays_open_while_the_building_asks_for_more() {
    let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot { annex: AnnexChoice::En, ..semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office() };
    document.zones[0].vent_method = "method_2_limit_concentration".into();
    document.zones[0].occupants = 1;
    for (effectiveness, persons, building) in [(None, 25.0, 529.2), (Some(0.5), 50.0, 1058.4)] {
        document.zones[0].ventilation_effectiveness = effectiveness;
        document.zones[0].ventilation_effectiveness_reference = effectiveness.map(|_| "commissioning record".into());
        close(part_3::perceived_air_beside_dilution_m3_h(&document, &document.zones[0]).unwrap(), building, 1e-9, "method 1");
        for (supplied, asks) in [(persons, true), (building + 0.1, false)] {
            document.zones[0].outdoor_air_supplied_m3_h = supplied;
            let report = check_full_environment(&document);
            let row = report.checks.iter().find(|row| row.id == "din16798-1.vent.zone-office").unwrap();
            assert_eq!(row.status, CheckStatus::UnverifiedBasis, "{supplied}");
            close(row.limit.value, persons, 1e-9, "method 2");
            for flow in [persons, building] {
                let shown = format!("{flow:.1}");
                assert!(row.explanation.en.contains(&shown) && row.explanation.de.contains(&shown.replace('.', ",")), "{supplied}: {shown}");
            }
            assert_eq!((row.explanation.en.contains("Confirm that the building"), row.explanation.de.contains("Bestätigen, dass das Gebäude")), (asks, asks), "{supplied}");
        }
    }
    document.zones[0].vent_method = "method_1_perceived_air_quality".into();
    assert_eq!(part_3::perceived_air_beside_dilution_m3_h(&document, &document.zones[0]), None);
}

#[test]
fn slovenian_monthly_fan_evidence_reaches_the_normal_report() {
    use semio_s_artifact_norm_din16798_model::MonthlyFanEvidence;
    let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
    document.vent_systems[0].monthly_fan_evidence = Some(MonthlyFanEvidence { scope: "slovenianSimplified".into(), reference: "plan A".into(), year: 2024, m04_hours: Some(720.0), supply_power_kw: Some(0.4), extract_power_kw: Some(0.2), control_factor: Some(0.85), ..Default::default() });
    let id = format!("din16798-5-2.si-monthly.{}.04", document.vent_systems[0].id);
    let report = check_full_environment(&document);
    let annual_id = format!("din16798-5-2.si-annual.{}", document.vent_systems[0].id);
    assert_eq!(report.checks.iter().find(|check| check.id == annual_id).unwrap().status, CheckStatus::UnverifiedBasis);
    let check = report.checks.iter().find(|check| check.id == id).unwrap();
    assert_eq!(check.status, CheckStatus::Info);
    assert!(check.explanation.en.starts_with("367.20 kWh"));
    document.vent_systems[0].monthly_fan_evidence.as_mut().unwrap().m04_hours = Some(721.0);
    let report = check_full_environment(&document);
    assert_eq!(report.checks.iter().find(|check| check.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    let evidence = document.vent_systems[0].monthly_fan_evidence.as_mut().unwrap();
    evidence.m01_hours = Some(1.0);
    evidence.m02_hours = Some(1.0);
    evidence.m03_hours = Some(1.0);
    evidence.m04_hours = Some(1.0);
    evidence.m05_hours = Some(1.0);
    evidence.m06_hours = Some(1.0);
    evidence.m07_hours = Some(1.0);
    evidence.m08_hours = Some(1.0);
    evidence.m09_hours = Some(1.0);
    evidence.m10_hours = Some(1.0);
    evidence.m11_hours = Some(1.0);
    evidence.m12_hours = Some(1.0);
    let report = check_full_environment(&document);
    let annual = report.checks.iter().find(|check| check.id == annual_id).unwrap();
    assert_eq!(annual.status, CheckStatus::Info);
    assert!(annual.explanation.en.starts_with("6.12 kWh"));

}

fn section(name: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(VECTORS).expect("the committed vectors parse")[name].as_array().cloned().unwrap_or_else(|| panic!("section {name}"))
}

fn number(row: &Value, key: &str) -> f64 {
    row[key].as_f64().unwrap_or_else(|| panic!("{key} of {row}"))
}

fn category(row: &Value) -> ComfortCategory {
    [ComfortCategory::I, ComfortCategory::II, ComfortCategory::III, ComfortCategory::IV][row["category"].as_u64().expect("category") as usize - 1]
}

fn close(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!((actual - expected).abs() <= tolerance, "{what}: {actual} against {expected}");
}

#[test]
fn the_predicted_mean_vote_and_dissatisfied_equal_the_oracle() {
    for row in section("pmv") {
        let pmv = part_1::pmv_iso7730(number(&row, "t_op"), number(&row, "rh"), number(&row, "v"), number(&row, "met"), number(&row, "clo"));
        let expected = number(&row, "pmv");
        if expected.abs() < 3.0 {
            close(pmv, expected, 1e-6, &format!("PMV of {row}"));
            close(part_1::ppd_from_pmv(pmv), number(&row, "ppd"), 1e-4, &format!("PPD of {row}"));
        }
    }
}

#[test]
fn the_predicted_mean_vote_reproduces_the_published_iso_7730_table() {
    for row in section("iso7730_table_d1") {
        close(part_1::pmv_iso7730(number(&row, "t_op"), number(&row, "rh"), number(&row, "v"), number(&row, "met"), number(&row, "clo")), number(&row, "pmv"), 0.011, &format!("{row}"));
    }
}

#[test]
fn a_vote_exactly_at_its_limit_is_not_met() {
    use ComfortCategory::{I, II, III, IV};
    let quantity = |value| Quantity::new(QuantityKind::Dimensionless, value);
    for category in [I, II, III, IV] {
        for limit in [part_1::pmv_limit(category), part_1::ppd_limit(category)] {
            for (value, missed) in [(limit.next_down(), false), (limit, true), (limit.next_up(), true)] {
                let check = CheckResult::assess("din16798-1.pmv.test", "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7.2.2", "PMV"), SubjectRef::new("", "zones", loc("Zone", "Zone")), loc("Vote", "Votum")).annex(AnnexChoice::De);
                let row = vote_basis(check.utilization(quantity(value), quantity(limit)), 0.1, value, limit).build();
                assert_eq!(row.status == CheckStatus::Fail, missed, "{category:?}: {value} against {limit}");
            }
        }
    }
}

#[test]
fn a_vote_that_does_not_settle_is_open_and_never_graded() {
    assert!(part_1::pmv_iso7730(24.5, 45.0, 0.0, 1.2, 20.0).is_nan(), "20 clo in still air swings between two clothing temperatures");
    assert!(part_1::invert_t_op_for_pmv(45.0, 0.0, 1.2, 20.0, 0.5, true).is_none());
    assert!(part_1::pmv_iso7730(24.5, 45.0, 0.0, 1.2, 3.0).is_finite());
    let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
    document.zones[0].air_speed_m_s = 0.0001;
    document.zones[0].clothing_clo = 20.0;
    let report = check_full_environment(&document);
    for key in ["pmv", "ppd"] {
        let row = report.checks.iter().find(|row| row.id == format!("din16798-1.{key}.summer.zone-office")).unwrap();
        assert_eq!((row.status, row.rated_utilisation(), row.remedies.is_empty()), (CheckStatus::UnverifiedBasis, None, true), "{key}");
        assert!(row.explanation.en.contains("Outside the range of our model") && row.explanation.en.contains("clothing"), "{key}");
        assert!(row.explanation.de.contains("Außerhalb des Bereichs unseres Modells") && row.explanation.de.contains("Bekleidung"), "{key}");
    }
}

#[test]
fn the_adaptive_bands_equal_the_oracle() {
    for row in section("adaptive") {
        let theta = number(&row, "theta_rm");
        let centre = part_1::adaptive_comfort_temperature_c(theta);
        let bounds = part_1::adaptive_operative_bounds(theta, category(&row));
        close(centre, number(&row, "centre"), 1e-9, "comfort temperature");
        match bounds {
            Some((lower, upper)) => {
                close(lower, number(&row, "lower"), 1e-9, "lower limit");
                close(upper, number(&row, "upper"), 1e-9, "upper limit");
            }
            None => assert!(row["lower"].is_null() && row["upper"].is_null(), "missing range for {row}"),
        }
    }
}

#[test]
fn the_ventilation_components_equal_the_oracle() {
    for row in section("ventilation") {
        let cat = category(&row);
        let pollution = parse_pollution(row["pollution"].as_str().expect("pollution"));
        let persons = number(&row, "occupants") * part_1::outdoor_air_per_person_l_s(cat) * 3.6;
        let building = number(&row, "area") * part_1::outdoor_air_per_area_l_s_m2(cat, pollution) * 3.6;
        close(persons, number(&row, "persons"), 1e-9, "persons component");
        close(building, number(&row, "building"), 1e-9, "building component");
        close(part_1::required_outdoor_air_m3_h(number(&row, "occupants") as u32, number(&row, "area"), cat, pollution), persons + building, 1e-9, "required outdoor air");
    }
}

#[test]
fn the_co2_limits_equal_the_oracle() {
    for row in section("co2") {
        let annex = if row["annex"] == "de" { AnnexChoice::De } else { AnnexChoice::En };
        close(part_1::co2_above_outdoor_ppm(annex, category(&row)), number(&row, "limit_above"), 1e-9, &format!("{row}"));
    }
}

fn oracle_vote(t_op: f64, rh: f64, v: f64, met: f64, clo: f64) -> f64 {
    let row = section("pmv").into_iter().find(|row| [("t_op", t_op), ("rh", rh), ("v", v), ("met", met), ("clo", clo)].iter().all(|(key, value)| (number(row, key) - value).abs() < 1e-12)).unwrap_or_else(|| panic!("no oracle vote for {t_op} {rh} {v} {met} {clo}"));
    number(&row, "pmv")
}

#[test]
fn the_pmv_checks_of_the_example_documents_report_the_oracle_vote() {
    use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
    for document in [Din16798Snapshot::compliant_office(), Din16798Snapshot::residential_method3(), Din16798Snapshot::noncompliant_office()] {
        let report = check_full_environment(&document);
        for zone in &document.zones {
            let limit = part_1::pmv_limit(parse_category(&zone.comfort_category));
            for (season, t_op, clo) in [("summer", zone.t_op_summer_c, zone.clothing_clo), ("winter", zone.t_op_winter_c, 1.0)] {
                let check = report.checks.iter().find(|c| c.id == format!("din16798-1.pmv.{season}.{}", zone.id)).unwrap_or_else(|| panic!("the {season} PMV check of {}", zone.id));
                close(check.utilization, oracle_vote(t_op, zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo).abs() / limit, 1e-6, &format!("{season} PMV utilisation of {}", zone.id));
            }
        }
    }
}

const CROSS_CHECKS: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🔣️.json");

#[test]
fn the_pmv_inversion_reproduces_the_brentq_roots_of_every_category_also_outside_16_to_30_celsius() {
    let rows = serde_json::from_str::<Value>(CROSS_CHECKS).expect("cross-check vectors")["inversion"].as_array().cloned().expect("inversion");
    let limit = |cat: u64| [0.2, 0.5, 0.7, 1.0][cat as usize - 1];
    let mut outside = 0;
    for row in rows {
        let cool = row["side"] == "upper";
        let found = part_1::invert_t_op_for_pmv(number(&row, "rh"), number(&row, "v"), number(&row, "met"), number(&row, "clo"), limit(row["category"].as_u64().expect("category")), cool);
        match row["referenceC"].as_f64() {
            Some(reference) => {
                close(found.unwrap_or_else(|| panic!("a root exists for {row}")), reference, 5e-3, &format!("{row}"));
                outside += usize::from(!(16.0..=30.0).contains(&reference));
            }
            None => assert!(found.is_none(), "no root for {row}"),
        }
    }
    assert!(outside >= 3, "the vectors cover roots outside the old bracket");
}

#[test]
fn the_pmv_inversion_reports_no_root_for_an_unreachable_limit() {
    assert!(part_1::invert_t_op_for_pmv(50.0, 0.1, 1.2, 0.5, 3.5, true).is_none());
}

#[test]
fn airflow_design_methods_match_published_reference_scenarios() {
    let fixtures = include_str!("../../../../../🧪️tests/🧫️fixtures/🌬️design-airflow/🔣️.tsv");
    for line in fixtures.lines().skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let annex = match columns[1] {
            "en" => AnnexChoice::En,
            "de" => AnnexChoice::De,
            other => panic!("unknown annex {other}"),
        };
        let method = match columns[2] {
            "method1" => VentMethod::Method1PerceivedAirQuality,
            "method2" => VentMethod::Method2LimitConcentration,
            "method3" => VentMethod::Method3PredefinedRates,
            other => panic!("unknown method {other}"),
        };
        let category = parse_category(columns[5]);
        let gradient: f64 = columns[8].parse().unwrap();
        if columns[0].starts_with("german-na9-") {
            close(part_1::co2_above_outdoor_ppm(annex, category), gradient, 1e-9, columns[0]);
        }
        let rate = part_1::required_outdoor_air_for_method(
            annex, method, columns[6].parse().unwrap(), columns[7].parse().unwrap(), category,
            parse_usage(columns[3]), parse_pollution(columns[4]), gradient,
        );
        match columns[9] {
            "scope" => assert_eq!(rate, Err(part_1::OutdoorAirBasisGap::OutsideDefaultTable), "{}", columns[0]),
            "gradient" => assert_eq!(rate, Err(part_1::OutdoorAirBasisGap::NoPositiveCo2Gradient), "{}", columns[0]),
            "german_method3" => assert_eq!(rate, Err(part_1::OutdoorAirBasisGap::GermanMethod3), "{}", columns[0]),
            "german_residential" => assert_eq!(rate, Err(part_1::OutdoorAirBasisGap::GermanResidentialBasis), "{}", columns[0]),
            "german_approval" => assert_eq!(rate, Err(part_1::OutdoorAirBasisGap::GermanVeryLowPollutionEvidence), "{}", columns[0]),
            number => close(rate.expect(columns[0]), number.parse().unwrap(), 1e-9, columns[0]),
        }
    }
}


#[test]
fn design_temperatures_match_the_table_rows() {
    let fixtures = include_str!("../../../../../🧪️tests/🧫️fixtures/🌡️design-temperatures/🔣️.tsv");
    for line in fixtures.lines().skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let annex = if columns[0] == "de" { AnnexChoice::De } else { AnnexChoice::En };
        let bounds = part_1::seasonal_design_temperatures(annex, parse_usage(columns[1]), parse_category(columns[2]));
        if columns[3] == "scope" {
            assert_eq!(bounds, None, "{line}");
        } else {
            assert_eq!(bounds, Some((columns[3].parse().unwrap(), columns[4].parse().unwrap())), "{line}");
        }
    }
}


#[test]
fn humidity_and_draught_follow_the_published_design_tables_and_input_ranges() {
    let fixtures = include_str!("../../../../../🧪️tests/🧫️fixtures/🌡️humidity-and-draught/🔣️.tsv");
    for line in fixtures.lines().skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let annex = if columns[0] == "de" { AnnexChoice::De } else { AnnexChoice::En };
        let cat = parse_category(columns[1]);
        let num = |index: usize| columns[index].parse::<f64>().unwrap();
        let humidity = (columns[5] != "-").then(|| (num(5), num(6)));
        let limit = (columns[7] != "-").then(|| num(7));
        assert_eq!(part_1::humidity_band(annex, cat), humidity, "{line}");
        assert_eq!(part_1::draught_limit_percent(annex, cat), limit, "{line}");
        let rate = part_1::draught_rate_percent(num(2), num(3), num(4));
        assert_eq!(rate.is_some(), columns[8] == "yes", "{line}");
        if let (Some(rate), Some(limit)) = (rate, limit) {
            if rate > limit {
                let max = part_1::maximum_air_speed_for_draught(num(2), num(3), num(4), limit);
                assert!(part_1::draught_rate_percent(num(2), max, num(4)).unwrap() <= limit, "{line}");
                assert!(part_1::draught_rate_percent(num(2), max + 0.001, num(4)).unwrap() > limit, "{line}");
            }
        }
    }
}


#[test]
fn lighting_and_equipment_noise_reproduce_the_published_profile_values() {
    let fixtures = include_str!("../../../../../🧪️tests/🧫️fixtures/🔆️lighting-and-noise/🔣️.tsv");
    for line in fixtures.lines().skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let annex = if columns[0] == "de" { AnnexChoice::De } else { AnnexChoice::En };
        let usage = parse_usage(columns[1]);
        let cat = parse_category(columns[2]);
        assert_eq!(part_1::illuminance_min_lx(usage), columns[3].parse().ok(), "{line}");
        assert_eq!(part_1::acoustic_limit_for_room(annex, columns[1], cat), columns[4].parse().ok(), "{line}");
    }
}

#[test]
fn residential_co2_room_types_match_neutral_table() {
    for row in include_str!("../../🏠️zone-evaluation/residential-co2.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let cat = parse_category(c[1]);
        let airflow = part_1::required_outdoor_air_for_room(AnnexChoice::En, VentMethod::Method2LimitConcentration, 1, 25.0, cat, OccupancyType::Residential, PollutionClass::Low, c[0]);
        let expected = c[2].parse::<f64>().ok();
        assert_eq!(part_1::residential_co2_above_outdoor_ppm(c[0], cat), expected, "{row}");
        let gap = if expected.is_some() { part_1::OutdoorAirBasisGap::ResidentialEmissionRate } else { part_1::OutdoorAirBasisGap::ResidentialRoomType };
        assert_eq!(airflow, Err(gap), "{row}");
    }
}

#[test]
fn residential_supply_requires_a_documented_supply_room() {
    for row in include_str!("../../🏠️zone-evaluation/residential-supply.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let method = VentMethod::parse(c[0]);
        let result = part_1::required_outdoor_air_for_room(AnnexChoice::En, method, 2, 20.0, ComfortCategory::II, OccupancyType::Residential, PollutionClass::Low, c[1]);
        if c[2] == "unverified" {
            assert_eq!(result, Err(part_1::OutdoorAirBasisGap::ResidentialRoomType), "{row}");
        } else {
            assert!((result.unwrap() - c[2].parse::<f64>().unwrap()).abs() < 1e-10, "{row}");
        }
    }
}

#[test]
fn german_residential_temperature_requires_the_unit_scope() {
    for row in include_str!("../../🏠️zone-evaluation/german-residential-temperature.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::residential_method3();
        let zone = &mut document.zones[0];
        zone.usage_type = c[0].into();
        zone.comfort_model = c[2].into();
        zone.metabolic_rate_met = c[3].parse().unwrap();
        zone.comfort_category = c[4].into();
        zone.air_speed_m_s = c[7].parse().unwrap();
        zone.clothing_clo = c[8].parse().unwrap();
        if c[1] == "missing" { zone.unoccupied_ventilation = None; }
        else { zone.unoccupied_ventilation.as_mut().unwrap().assessed_area_m2 = c[1].parse().unwrap(); }
        let actual = part_1::seasonal_design_temperatures_for_zone(AnnexChoice::De, zone, parse_category(c[4]));
        if c[5] == "unverified" { assert_eq!(actual, None, "{row}"); }
        else { assert_eq!(actual, Some((c[5].parse().unwrap(), c[6].parse().unwrap())), "{row}"); }
    }
}

#[test]
fn german_large_dwelling_method1_matches_neutral_vectors() {
    for row in include_str!("../../🏠️zone-evaluation/german-dwelling-airflow.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::residential_method3();
        let zone = &mut document.zones[0];
        zone.usage_type = c[0].into(); zone.comfort_category = c[2].into(); zone.vent_method = c[3].into(); zone.pollution_class = c[4].into();
        zone.occupants = c[5].parse().unwrap(); zone.floor_area_m2 = c[6].parse().unwrap();
        if c[1] == "missing" { zone.unoccupied_ventilation = None; } else { zone.unoccupied_ventilation.as_mut().unwrap().assessed_area_m2 = c[1].parse().unwrap(); }
        let result = part_1::required_outdoor_air_for_zone(AnnexChoice::De, zone);
        if c[7] == "unverified" { assert!(result.is_err(), "{row}"); } else { assert!((result.unwrap() - c[7].parse::<f64>().unwrap()).abs() < 1e-9, "{row}"); }
    }
}

#[test]
fn german_personal_fan_correction_matches_neutral_vectors() {
    for row in include_str!("../../🏠️zone-evaluation/personal-fan.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut document = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
        let zone = &mut document.zones[0];
        zone.usage_type = c[1].into(); zone.comfort_category = c[2].into(); zone.comfort_model = c[3].into();
        zone.t_op_summer_c = c[4].parse().unwrap(); zone.metabolic_rate_met = c[5].parse().unwrap();
        zone.clothing_clo = c[6].parse().unwrap(); zone.air_speed_m_s = c[7].parse().unwrap();
        let annex = if c[0] == "De" { AnnexChoice::De } else { AnnexChoice::En };
        let correction = part_1::personal_fan_temperature_correction(annex, zone);
        assert_eq!(correction, c[8].parse().ok(), "{row}");
    }
}
