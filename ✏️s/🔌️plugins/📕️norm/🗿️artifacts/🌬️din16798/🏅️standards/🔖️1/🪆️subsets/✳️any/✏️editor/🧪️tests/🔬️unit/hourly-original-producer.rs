//! 🧪 Current original action producer ceiling characterization.
use super::*;
use semio_framework_value::DslValue;
use semio_framework_job::OriginalConstructionAdmission;
use semio_os_kernel::OpBinary;
use semio_plugin::{ArtifactApp, ArtifactEditor, EditorApp};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

fn make_hourly_json() -> String {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧪️tests/🧫️hourly-comfort/🔣️.json")).unwrap();
    let mut value = fixture["evidence"].clone();
    value["samples"] = serde_json::Value::Array(vec![fixture["sample"].clone(); 8760]);
    serde_json::to_string(&value).unwrap()
}

fn args(path: &str, value: &str) -> Option<DslValue> {
    Some(DslValue::object([
        ("path".into(), DslValue::String(path.into())),
        ("valueJson".into(), DslValue::String(value.into())),
    ]))
}

#[test]
fn current_original_action_producer_refuses_large_wire_at_default_limit() {
    let body = make_hourly_json();
    assert_eq!(body.as_bytes().len(), 499_539);
    for (name, path) in [("hourly", "zones[id=zone-office].hourlyComfort"), ("ordinary", "zones[id=zone-office].name")] {
        let mut measured_args = args(path, &body);
        let command = Din16798PlayApp::command_from_action("setField", &mut measured_args, &mut None).expect("actual declared action");
        let wire = command.encode_op().expect("actual derived OpBinary");
        eprintln!("{name}: body_bytes={} wire_bytes={}", body.len(), wire.len());
        assert!(wire.len() > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM);
        let grant = OriginalWorkFixture::stock();
        let mut caller = OriginalWorkFixture::new();
        caller.retire_owned(command, grant);
        caller.retire_owned(measured_args, grant);
        caller.retire_owned(wire, grant);

        let factory = <EditorApp<Din16798PlayApp> as ArtifactApp>::original_action_command_producer().expect("actual fallback factory");
        let mut construction = OriginalConstructionAdmission::default();
        let mut producer = None;
        for _ in 0..1024 {
            if producer.is_some() { break; }
            caller.turn(grant, |cx| factory.admit(cx, &mut construction, &mut producer)).expect("original factory birth turn");
        }
        let mut producer = producer.expect("funded original producer");
        let mut original_args = args(path, &body);
        let mut original_fault = None;
        let mut failure = None;
        for _ in 0..1024 {
            if producer.ready() { break; }
            let demand = producer.demands("setField", &original_args, &original_fault, grant.maximum_copy_bytes).expect("original producer demand");
            assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand), "fixture quote itself exceeded its deliberately generous stock: {demand:?}");
            if let Err(error) = caller.turn(grant, |cx| producer.advance("setField", &mut original_args, &mut original_fault, cx)) {
                failure = Some(format!("{error:?}"));
                break;
            }
        }
        let ready = producer.ready();
        for _ in 0..100_000 {
            if producer.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| producer.close_step(cx).map(drop))).expect("paid producer close");
        }
        assert!(producer.terminal_is_empty(), "original producer ownership was not closed");
        drop(producer);
        caller.retire_owned(original_args, grant);
        assert!(original_fault.is_none(), "no external fault was supplied");
        caller.finish();
        assert!(!ready, "{name}: current default unexpectedly accepted the oversized wire");
        let failure = failure.expect("expected a genuine owned producer refusal, not an unpaid indefinite wait");
        assert!(failure.contains("declared maximum"), "{name}: different real blocker: {failure}");
    }
}
