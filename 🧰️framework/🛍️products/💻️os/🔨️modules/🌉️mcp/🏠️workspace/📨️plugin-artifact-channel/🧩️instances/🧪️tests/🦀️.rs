//! 🧪️ Verifies headless activation against the instance lifecycle's neutral result vectors.

use super::*;

#[test]
fn readiness_requires_a_settled_ack_of_the_matching_captured_receipt() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let request: ActorInstanceOpenRequest = serde_json::from_value(corpus["request"].clone()).unwrap();
    let captured: ActorInstanceLifecycleReceipt = serde_json::from_value(corpus["captured"].clone()).unwrap();
    for (name, steps) in corpus["cases"].as_object().unwrap() {
        let mut acknowledging = false;
        for step in steps.as_array().unwrap() {
            let status: TurnStatus = serde_json::from_value(step["status"].clone()).unwrap();
            let receipt = if step["receipt"] == "captured" {
                Some(captured)
            } else {
                serde_json::from_value(step["receipt"].clone()).unwrap()
            };
            let actual = match instance_open_progress(request, acknowledging, &status, receipt) {
                Ok(InstanceOpenProgress::WaitForCapture) => "wait",
                Ok(InstanceOpenProgress::Acknowledge(exact)) => {
                    assert_eq!(exact, captured, "{name}");
                    acknowledging = true;
                    "ack"
                }
                Ok(InstanceOpenProgress::Live) => "live",
                Err(_) => "refused",
            };
            assert_eq!(step["progress"], actual, "{name}");
        }
    }
}

/// 🪪️ Regression (note `artifact_export` stall): the gateway opened its export guest as instance 0, whose live cleanup the mounted-owner identity refuses on every turn, so the archive load behind it never ran. The minimum is read from the mounted-owner schema, the rows are judged by `🐍️guest-instance-oracle.py`.
#[test]
fn guest_instances_start_at_the_mounted_owner_schema_minimum() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../../🔌️plugin/🏇️mounted-owner/🧬️schema/🔣️.json")).unwrap();
    let minimum = schema["$defs"]["IdentityV1"]["properties"]["instanceId"]["minimum"].as_u64().unwrap();
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️guest-instance-ids.json")).unwrap();
    assert_eq!(corpus["minimum"].as_u64().unwrap(), minimum);
    assert_eq!(u64::from(PluginArtifactChannel::FIRST_GUEST_INSTANCE), minimum);
    for row in corpus["rows"].as_array().unwrap() {
        let instance = row["instance"].as_u64().unwrap() as u32;
        assert_eq!(PluginArtifactChannel::guest_instance_refusal(instance).is_some(), row["refused"].as_bool().unwrap(), "instance {instance}");
    }
}

#[test]
fn continuation_retains_lifecycle_receipt_until_acknowledgment_is_admitted() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let request: ActorInstanceOpenRequest = serde_json::from_value(corpus["request"].clone()).unwrap();
    let captured: ActorInstanceLifecycleReceipt = serde_json::from_value(corpus["captured"].clone()).unwrap();
    let mut owed = None;
    retain_open_continuation(request, &mut owed, None).unwrap();
    assert!(owed.is_none());
    retain_open_continuation(request, &mut owed, Some(captured)).unwrap();
    assert!(matches!(owed, Some(Event::InstanceLifecycleAck(_))));
    retain_open_continuation(request, &mut owed, None).unwrap();
    assert!(matches!(owed, Some(Event::InstanceLifecycleAck(_))));
    assert!(retain_open_continuation(request, &mut owed, Some(captured)).is_err());
}
