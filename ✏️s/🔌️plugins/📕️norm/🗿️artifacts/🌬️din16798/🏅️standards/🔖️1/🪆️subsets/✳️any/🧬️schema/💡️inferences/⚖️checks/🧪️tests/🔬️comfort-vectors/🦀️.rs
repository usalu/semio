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
    assert!(estimate.explanation.en.starts_with("1400.0 kWh/a"));
    assert!(estimate.explanation.de.starts_with("1400.0 kWh/a"));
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
        assert_eq!(part_1::acoustic_limit_db(annex, usage, cat), columns[4].parse().ok(), "{line}");
    }
}
