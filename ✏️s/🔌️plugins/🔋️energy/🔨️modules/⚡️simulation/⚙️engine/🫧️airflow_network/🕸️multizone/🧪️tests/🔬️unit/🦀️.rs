use super::*;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
    refusals: Vec<Refusal>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    network: AfMultizone,
    outdoor: AfAir,
    pressure_pa: f64,
    wind_speed_m_s: f64,
    wind_direction_deg: f64,
    zones: Vec<AfAir>,
    open_fractions: Vec<f64>,
    pressures_pa: Vec<f64>,
    exchange: Vec<Expected>,
}

#[derive(Deserialize)]
struct Expected {
    outdoor_air_m3_s: f64,
    mixing_mass_kg_s: f64,
    mixing_w_k: f64,
    mixing_temperature_c: f64,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
    network: AfMultizone,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("airflow fixture")
}

fn close(actual: f64, wanted: f64, tolerance: f64) -> bool {
    (actual - wanted).abs() <= tolerance * wanted.abs().max(1.0)
}

#[test]
fn solutions_match_the_independent_oracle() {
    for case in fixture().cases {
        let conditions = AfConditions { outdoor: case.outdoor, pressure_pa: case.pressure_pa, wind_speed_m_s: case.wind_speed_m_s, wind_direction_deg: case.wind_direction_deg, zones: &case.zones, open_fractions: &case.open_fractions };
        let mut solve = case.network.start(&conditions).expect("accepted network");
        while !case.network.iterate(&mut solve, &conditions) {
            assert!(solve.iterations < 100, "{} residual {}", case.name, solve.residual_kg_s);
        }
        for (actual, wanted) in solve.pressures_pa.iter().zip(&case.pressures_pa) {
            assert!(close(*actual, *wanted, 1e-5), "{} pressure {actual} != {wanted}", case.name);
        }
        for (actual, wanted) in case.network.exchange(&solve, &conditions).iter().zip(&case.exchange) {
            for (name, actual, wanted) in [
                ("outdoor air", actual.outdoor_air_m3_s, wanted.outdoor_air_m3_s),
                ("mixing mass", actual.mixing_mass_kg_s, wanted.mixing_mass_kg_s),
                ("mixing conductance", actual.mixing_w_k, wanted.mixing_w_k),
                ("mixing temperature", actual.mixing_temperature_c, wanted.mixing_temperature_c),
            ] {
                assert!(close(actual, wanted, 1e-5), "{} {name}: {actual} != {wanted}", case.name);
            }
        }
    }
}

#[test]
fn impossible_networks_are_refused_in_both_languages() {
    for refusal in fixture().refusals {
        assert_eq!(refusal.network.refusal(), Some(refusal.code.as_str()));
        for language in ["en", "de"] {
            assert!(airflow_text(&refusal.code, language).is_some(), "{} {language}", refusal.code);
        }
        assert_eq!(airflow_text(&refusal.code, ""), None);
    }
}
