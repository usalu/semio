use super::*;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
    refusals: Vec<Refusal>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    tank: ShwTank,
    start_temperature_c: f64,
    dt_s: f64,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    draw_fraction: f64,
    temperature_c: f64,
    mean_temperature_c: f64,
    heat_w: f64,
    purchased_w: f64,
    draw_w: f64,
    loss_w: f64,
    stored_w: f64,
    unmet_w: f64,
    carrier: String,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
    tank: ShwTank,
    draw_fraction: f64,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("hot water fixture")
}

#[test]
fn steps_match_the_independent_oracle() {
    for case in fixture().cases {
        let mut temperature = case.start_temperature_c;
        for (hour, expected) in case.steps.iter().enumerate() {
            let step = case.tank.step(temperature, expected.draw_fraction, case.dt_s).expect("accepted tank");
            for (name, actual, wanted) in [
                ("temperature", step.temperature_c, expected.temperature_c),
                ("mean temperature", step.mean_temperature_c, expected.mean_temperature_c),
                ("heat", step.heat_w, expected.heat_w),
                ("purchased", step.purchased_w, expected.purchased_w),
                ("draw", step.draw_w, expected.draw_w),
                ("loss", step.loss_w, expected.loss_w),
                ("stored", step.stored_w, expected.stored_w),
                ("unmet", step.unmet_w, expected.unmet_w),
            ] {
                assert!((actual - wanted).abs() <= 1e-6 * wanted.abs().max(1.0), "{} step {hour} {name}: {actual} != {wanted}", case.name);
            }
            assert!((step.heat_w - step.draw_w - step.loss_w - step.stored_w).abs() <= 1e-6 * step.heat_w.abs().max(1.0), "{} step {hour} balance", case.name);
            assert_eq!(format!("{:?}", step.purchase().0), expected.carrier, "{}", case.name);
            assert_eq!(step.purchase().1, EndUse::WaterSystems);
            temperature = step.temperature_c;
        }
    }
}

#[test]
fn impossible_statements_are_refused_in_both_languages() {
    for refusal in fixture().refusals {
        assert_eq!(refusal.tank.step(refusal.tank.setpoint_c, refusal.draw_fraction, 3600.0).err(), Some(refusal.code.as_str()));
        for language in ["en", "de"] {
            assert!(shw_text(&refusal.code, language).is_some(), "{} {language}", refusal.code);
        }
        assert_eq!(shw_text(&refusal.code, ""), None);
    }
}
