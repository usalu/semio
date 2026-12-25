use super::*;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
    refusals: Vec<Refusal>,
}

#[derive(Deserialize)]
struct Case {
    fault: Fault,
    availability: f64,
    stated: Vec<f64>,
    changed: Vec<f64>,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
    fault: Fault,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fault fixture")
}

#[test]
fn effects_match_the_independent_oracle() {
    for case in fixture().cases {
        assert_eq!(case.fault.refusal(), None);
        let (fault, stated, available) = (case.fault, &case.stated, case.availability);
        let changed = match fault.parameters {
            FaultParameters::ThermostatOffset { .. } => vec![fault.setpoint_c(stated[0], available)],
            FaultParameters::BoilerDegradation { .. } => vec![fault.boiler_efficiency(stated[0], available)],
            FaultParameters::ChillerFouling { .. } => {
                let (capacity, cop) = fault.chiller(stated[0], stated[1], available);
                vec![capacity, cop]
            }
            FaultParameters::DamperStuck { .. } => vec![fault.outdoor_air_fraction(stated[0], available)],
        };
        assert_eq!(changed.len(), case.changed.len());
        for (actual, wanted) in changed.iter().zip(&case.changed) {
            assert!((actual - wanted).abs() <= 1e-9 * wanted.abs().max(1.0), "{fault:?}: {actual} != {wanted}");
        }
    }
}

#[test]
fn impossible_statements_are_refused_in_both_languages() {
    for refusal in fixture().refusals {
        assert_eq!(refusal.fault.refusal(), Some(refusal.code.as_str()));
        for language in ["en", "de"] {
            assert!(fault_text(&refusal.code, language).is_some(), "{} {language}", refusal.code);
        }
        assert_eq!(fault_text(&refusal.code, ""), None);
    }
}
