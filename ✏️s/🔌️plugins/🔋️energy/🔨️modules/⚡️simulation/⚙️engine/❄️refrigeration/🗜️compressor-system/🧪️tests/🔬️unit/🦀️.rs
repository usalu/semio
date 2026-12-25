use super::*;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
    refusals: Vec<Refusal>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    plant: RefrigerationPlant,
    load_fraction: f64,
    defrost_fraction: f64,
    outdoor_c: f64,
    condensing_temperature_c: f64,
    served_w: f64,
    compressor_w: f64,
    fan_w: f64,
    defrost_w: f64,
    rejected_w: f64,
    unmet_w: f64,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
    plant: RefrigerationPlant,
    load_fraction: f64,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("refrigeration fixture")
}

#[test]
fn steps_match_the_independent_oracle() {
    for case in fixture().cases {
        let step = case.plant.step(case.load_fraction, case.defrost_fraction, case.outdoor_c).expect("accepted plant");
        for (name, actual, wanted) in [
            ("condensing", step.condensing_temperature_c, case.condensing_temperature_c),
            ("served", step.served_w, case.served_w),
            ("compressor", step.compressor_w, case.compressor_w),
            ("fan", step.fan_w, case.fan_w),
            ("defrost", step.defrost_w, case.defrost_w),
            ("rejected", step.rejected_w, case.rejected_w),
            ("unmet", step.unmet_w, case.unmet_w),
        ] {
            assert!((actual - wanted).abs() <= 1e-6 * wanted.abs().max(1.0), "{} {name}: {actual} != {wanted}", case.name);
        }
        assert_eq!(step.purchase(), (Carrier::Electricity, EndUse::Refrigeration, step.compressor_w + step.fan_w + step.defrost_w));
    }
}

#[test]
fn impossible_statements_are_refused_in_both_languages() {
    for refusal in fixture().refusals {
        assert_eq!(refusal.plant.step(refusal.load_fraction, 0.0, 20.0).err(), Some(refusal.code.as_str()));
        for language in ["en", "de"] {
            assert!(refrigeration_text(&refusal.code, language).is_some(), "{} {language}", refusal.code);
        }
        assert_eq!(refrigeration_text(&refusal.code, ""), None);
    }
}
