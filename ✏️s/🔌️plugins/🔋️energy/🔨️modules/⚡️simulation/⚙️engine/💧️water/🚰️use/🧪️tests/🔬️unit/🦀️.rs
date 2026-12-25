use super::*;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
    refusals: Vec<Refusal>,
}

#[derive(Deserialize)]
struct Case {
    system: WaterUse,
    fraction: f64,
    dt_s: f64,
    volume_m3: f64,
    pump_w: f64,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
    system: WaterUse,
    fraction: f64,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("water fixture")
}

#[test]
fn volumes_and_pump_power_match_the_independent_oracle() {
    for case in fixture().cases {
        let step = case.system.step(case.fraction, case.dt_s).expect("accepted system");
        assert!((step.volume_m3 - case.volume_m3).abs() <= 1e-12, "{} != {}", step.volume_m3, case.volume_m3);
        assert!((step.pump_w - case.pump_w).abs() <= 1e-9, "{} != {}", step.pump_w, case.pump_w);
    }
}

#[test]
fn impossible_statements_are_refused_in_both_languages() {
    for refusal in fixture().refusals {
        assert_eq!(refusal.system.step(refusal.fraction, 3600.0).err(), Some(refusal.code.as_str()));
        for language in ["en", "de"] {
            assert!(water_text(&refusal.code, language).is_some(), "{} {language}", refusal.code);
        }
        assert_eq!(water_text(&refusal.code, ""), None);
    }
}
