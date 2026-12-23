//! 🏁️ Settles the result of one guest operation after its retained origin closes.
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_port::channel_port::InferenceOutcome;
use semio_os_mcp_schema::schema::SnapshotContentStamp;
use semio_os_mcp_workspace::inference_facade::GuestInferenceSource;

#[derive(Debug)]
pub(crate) struct GuestInferenceRun {
    pub inference_schema: String,
    pub payload: Option<Vec<u8>>,
    pub source: Option<GuestInferenceSource>,
    pub content_stamp: Option<SnapshotContentStamp>,
}

/// 🔎️ Projects guest-owned bytes as structured JSON where possible: JSON text as is, otherwise a pack wire value through its JSON form.
pub(crate) fn inference_run_result_value(payload: &[u8]) -> Option<serde_json::Value> {
    let text = std::str::from_utf8(payload).ok().and_then(|text| serde_json::from_str(text).ok());
    text.or_else(|| semio_os_kernel::pack_rt::decode_wire_value(payload).ok().and_then(|value| serde_json::from_str(&semio_framework_pack_json::to_json_string(&value)).ok()))
}

pub(super) fn completed_guest_run(outcome: InferenceOutcome, source: Option<GuestInferenceSource>, content_stamp: Option<SnapshotContentStamp>) -> Result<GuestInferenceRun, GatewayError> {
    if outcome.complete {
        return Ok(GuestInferenceRun { inference_schema: outcome.inference_schema, payload: outcome.payload, source, content_stamp });
    }
    let payload = outcome.payload.as_deref();
    Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "guest inference returned an incomplete result")
        .with_details(serde_json::json!({
            "field": "complete",
            "status": "FAILED",
            "complete": false,
            "inferenceSchema": outcome.inference_schema,
            "untrusted": payload.filter(|payload| payload.len() <= semio_os_mcp_wire::paged_result::RESULT_INLINE_BYTES).and_then(inference_run_result_value).map(|value| semio_os_mcp_schema::schema::untrusted_capability_output(value, None, None)),
            "payloadOmitted": payload.is_some_and(|payload| payload.len() > semio_os_mcp_wire::paged_result::RESULT_INLINE_BYTES),
            "payloadBytes": payload.map_or(0, <[u8]>::len),
        })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completed_result_retains_the_exact_source() {
        let source = GuestInferenceSource {
            service_id: "service".into(), plugin_id: "plugin".into(), declaration: serde_json::json!({"version": 2}),
            snapshot: semio_os_mcp_schema::schema::SnapshotContentStamp { kind: "snapshot-content/v1".into(), artifact_id: "doc".into(), content_sha256: "abc".into() },
            hub_subject: Some(semio_os_mcp_inference_hub::hub_wire::HubInferenceSubjectV1 { hub_origin: "https://hub.invalid".into(), space_id: "space".into(), user_id: "user".into(), authority_generation: 7 }),
        };
        let outcome = InferenceOutcome { inference_schema: "service".into(), complete: true, payload: Some(b"{}".to_vec()) };
        let run = completed_guest_run(outcome, Some(source), None).unwrap();
        let source = run.source.unwrap();
        assert_eq!(source.snapshot.artifact_id, "doc");
        assert_eq!(source.snapshot.content_sha256, "abc");
        assert_eq!(source.declaration, serde_json::json!({"version": 2}));
        assert_eq!(source.hub_subject.unwrap().authority_generation, 7);
        assert_eq!(run.payload.as_deref(), Some(&b"{}"[..]));
    }

    #[test]
    fn only_completed_guest_inference_can_settle_as_success_or_offer_a_commit() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/guest-result.json")).unwrap();
        for row in cases.as_array().unwrap().iter().filter(|row| row["outcome"] != "WRONG_SCHEMA") {
            let name = row["name"].as_str().unwrap();
            let payload = row["wire"].as_str().map(|value| value.as_bytes().to_vec());
            let outcome = InferenceOutcome {
                inference_schema: row["returned"].as_str().unwrap().into(),
                complete: row["complete"].as_bool().unwrap(),
                payload: payload.clone(),
            };
            let result = completed_guest_run(outcome, None, None);
            if row["outcome"] == "SUCCEEDED" {
                let run = result.unwrap();
                assert_eq!(run.inference_schema, row["requested"].as_str().unwrap(), "{name}");
                assert_eq!(run.payload, payload, "{name}");
                assert!(run.source.is_none(), "{name}");
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.code, GatewayErrorCode::PreconditionFailed, "{name}");
                assert_eq!(error.details["untrusted"]["content"], row["payload"], "{name}");
                assert_eq!(error.details["payloadBytes"], row["payloadBytes"], "{name}");
                assert_eq!(error.details["inferenceSchema"], row["requested"], "{name}");
                assert_eq!(error.details["complete"], false, "{name}");
                assert_eq!(error.details["status"], row["outcome"], "{name}");
            }
        }
    }
}
