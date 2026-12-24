use super::*;

/// 😌️ The neutral row of the ISO 7730 validation table (PMV -0.01).
fn neutral_input() -> ComfortInput {
    ComfortInput { air_temp_c: 23.5, mean_radiant_temp_c: 25.5, air_speed_m_s: 0.1, relative_humidity: 0.6, metabolic_rate_met: 1.2, clothing_insulation_clo: 0.5, external_work_met: 0.0 }
}

#[test]
fn operative_equals_air_when_equal_mrt() {
    let top = operative_temp_c(22.0, 22.0, 0.1);
    assert!((top - 22.0).abs() < 0.5);
}

#[test]
fn pmv_near_zero_at_neutral() {
    let p = pmv(&neutral_input());
    assert!(p.abs() < 0.1, "pmv={p}");
}

#[test]
fn ppd_minimum_at_zero_pmv() {
    let p = ppd(0.0);
    assert!((p - 5.0).abs() < 1.0);
}

#[test]
fn pmv_increases_when_too_warm() {
    let mut hot = neutral_input();
    hot.air_temp_c = 30.0;
    hot.mean_radiant_temp_c = 30.0;
    assert!(pmv(&hot) > pmv(&neutral_input()));
}

#[test]
fn adaptive_range_centers_on_outdoor() {
    let (lo, hi) = adaptive_comfort_range_c(AdaptiveStandard::Ashrae55, 20.0, 1);
    let center = 0.5 * (lo + hi);
    assert!((center - (0.31 * 20.0 + 17.8)).abs() < 0.5);
}

#[test]
fn mrt_from_surfaces() {
    let temps_k = [293.15, 303.15];
    let vfs = [0.5, 0.5];
    let mrt = mean_radiant_temp_c(&temps_k, &vfs);
    assert!(mrt > 20.0 && mrt < 30.0);
}

#[test]
fn pmv_reproduces_the_iso_7730_validation_table() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("comfort fixture");
    let tolerance = law["tolerance"].as_f64().expect("tolerance");
    for case in law["cases"].as_array().expect("cases") {
        let number = |key: &str| case[key].as_f64().expect("case number");
        let input = ComfortInput { air_temp_c: number("airTemperatureC"), mean_radiant_temp_c: number("radiantTemperatureC"), air_speed_m_s: number("airSpeedMS"), relative_humidity: number("relativeHumidity"), metabolic_rate_met: number("metabolicRateMet"), clothing_insulation_clo: number("clothingClo"), external_work_met: 0.0 };
        let vote = pmv(&input);
        assert!((vote - number("pmv")).abs() <= tolerance, "{case}: {vote}");
    }
}
