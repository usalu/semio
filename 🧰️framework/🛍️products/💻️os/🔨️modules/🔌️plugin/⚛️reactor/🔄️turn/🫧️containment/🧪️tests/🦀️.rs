use super::*;
use semio_framework::{Fault, FaultOrigin};
use semio_framework_job::OriginalTurnFailure;
use semio_framework_value::{ValueError, ValueRefusalKind};

fn law() -> serde_json::Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("turn phase fixture") }

fn failure(cause: &str) -> OriginalTurnFailure {
    match cause {
        "custodyFault" => Fault::new(FaultOrigin::Framework, REACTOR_CUSTODY_CODE, "injected").into(),
        "pluginFault" => Fault::new(FaultOrigin::Framework, "plugin.injected", "injected").into(),
        kind => ValueError::literal(ValueRefusalKind::from_wire(kind).expect("refusal kind"), "injected").into(),
    }
}

#[test]
fn a_refused_phase_is_reported_once_and_only_a_broken_invariant_stops_the_actor() {
    for row in law()["phases"].as_array().expect("phases") {
        let cause = row["cause"].as_str().expect("cause");
        let code = row["code"].as_str();
        assert_eq!(turn_phase_fault(&failure(cause)).map(|fault| fault.code.0), code.map(str::to_owned), "{cause}");
        let mut effects = Vec::new();
        admit_turn_refusals(true);
        for _ in 0..2 {
            assert_eq!(contain_turn_phase(Err::<(), _>(failure(cause)), 7, &mut effects).is_ok(), code.is_some(), "{cause}");
        }
        assert_eq!(effects.len(), usize::from(code.is_some()), "{cause}");
        admit_turn_refusals(true);
        let _ = contain_turn_phase(Err::<(), _>(failure(cause)), 7, &mut effects);
        assert_eq!(effects.len(), 2 * usize::from(code.is_some()), "{cause}");
        assert!(effects.iter().all(|effect| matches!(effect, Effect::SendMessage { target: MessageEndpoint::Shell { instance }, .. } if instance.0 == "7")), "{cause}");
    }
    let mut effects = Vec::new();
    assert_eq!(contain_turn_phase(Ok::<_, OriginalTurnFailure>(3), 7, &mut effects).ok(), Some(Some(3)));
    assert!(effects.is_empty());
}
