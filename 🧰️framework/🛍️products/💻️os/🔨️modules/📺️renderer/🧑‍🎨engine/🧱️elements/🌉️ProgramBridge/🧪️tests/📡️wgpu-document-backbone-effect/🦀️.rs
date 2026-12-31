//! 📡️ The document-backbone effect a browser guest emits, read back by the Rust half of the JS
//! program bridge: the plugin bridge (`🐚️plugin-bridge/🟦️.ts` `wgpuBackboneMessageEffect`) projects a
//! guest `send-message` to `Backbone { uri }` onto the host `Effect` JSON, and the wasm32
//! `document_backbone_effects` parses the bridge answer with this exact `from_json_str` call. The
//! TypeScript half asserts the projection over the SAME fixture, so the two halves cannot drift.
//!
//! Fixture: `🧑‍🎨engine/🧫️fixtures/📡️wgpu-document-backbone/🔣️.json`.

use semio_framework::kernel::{Effect, InvocationResult, MessageEndpoint};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📡️wgpu-document-backbone/🔣️.json")).expect("document backbone fixture parses")
}

fn expected(host: &serde_json::Value) -> Effect {
    let message = &host["sendMessage"];
    Effect::SendMessage {
        target: MessageEndpoint::Backbone { uri: message["target"]["backbone"]["uri"].as_str().expect("fixture uri").to_string() },
        payload: semio_framework_value::bytes::decode_base64(message["payload"].as_str().expect("fixture payload")).expect("fixture base64"),
     origin: None }
}

#[test]
fn a_projected_backbone_effect_parses_into_the_host_send_message() {
    let fixture = fixture();
    let projected: Vec<&serde_json::Value> = fixture["effects"].as_array().expect("effects").iter().map(|law| &law["host"]).filter(|host| !host.is_null()).collect();
    assert_eq!(projected.len(), 1);
    for host in projected {
        let parsed = semio_framework_pack_json::from_json_str::<Effect>(&host.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("host effect parses");
        assert_eq!(parsed, expected(host));
    }
}

#[test]
fn the_bridge_answer_carries_the_backbone_effect_to_the_shell() {
    let fixture = fixture();
    let answer = &fixture["answer"]["json"];
    let parsed = semio_framework_pack_json::from_json_str::<InvocationResult>(&answer.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("bridge answer parses");
    assert_eq!(parsed.requested_effects, vec![expected(&answer["requestedEffects"][0])]);
}

#[test]
fn a_payload_in_the_array_form_is_refused() {
    let fixture = fixture();
    let refused = fixture["refused"].as_array().expect("refused");
    assert_eq!(refused.len(), 1);
    for law in refused {
        let error = semio_framework_pack_json::from_json_str::<Effect>(&law["host"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect_err("array form refused");
        assert!(error.to_string().contains("an array of numbers is refused"), "{error}");
    }
}
