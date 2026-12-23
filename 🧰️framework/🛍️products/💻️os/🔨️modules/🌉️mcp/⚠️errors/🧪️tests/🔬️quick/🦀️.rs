//! 🧱️ Errors_quick of the foundation crate: Gateway vocabulary: errors, handles, audit lane, reports, local session files and delegated credentials.

use crate::errors::{GatewayError, GatewayErrorCode};

#[test]
fn code_serializes_screaming_snake() {
    assert_eq!(serde_json::to_string(&GatewayErrorCode::InputInvalid).unwrap(), "\"INPUT_INVALID\"");
    assert_eq!(serde_json::to_string(&GatewayErrorCode::SideEffectRejected).unwrap(), "\"SIDE_EFFECT_REJECTED\"");
}

#[test]
fn tool_error_payload_carries_all_fields() {
    let error = GatewayError::new(GatewayErrorCode::NotFound, "no such capability").with_details(serde_json::json!({"capabilityId": "x"}));
    let payload = error.to_tool_error_payload();
    assert_eq!(payload["code"], "NOT_FOUND");
    assert_eq!(payload["message"], "no such capability");
    assert_eq!(payload["details"]["capabilityId"], "x");
    assert_eq!(payload["retryable"], false);
}

#[test]
fn json_rpc_parts_map_input_invalid_to_invalid_params() {
    let error = GatewayError::new(GatewayErrorCode::InputInvalid, "bad arg");
    let (code, message, _data) = error.to_json_rpc_parts();
    assert_eq!(code, -32602);
    assert_eq!(message, "bad arg");
}

#[test]
fn implements_std_error() {
    let error = GatewayError::new(GatewayErrorCode::Internal, "boom");
    let boxed: Box<dyn std::error::Error> = Box::new(error.clone());
    assert_eq!(boxed.to_string(), "Internal: boom");
    assert_eq!(error.to_string(), "Internal: boom");
}

#[test]
fn retryable_flag_round_trips() {
    let error = GatewayError::new(GatewayErrorCode::BudgetExceeded, "quota").retryable();
    assert!(error.retryable);
    let payload = error.to_tool_error_payload();
    assert_eq!(payload["retryable"], true);
}

#[test]
fn every_code_round_trips_through_json() {
    let codes = [
        GatewayErrorCode::InputInvalid,
        GatewayErrorCode::PreconditionFailed,
        GatewayErrorCode::RevisionConflict,
        GatewayErrorCode::PermissionDenied,
        GatewayErrorCode::ApprovalRequired,
        GatewayErrorCode::PluginUnavailable,
        GatewayErrorCode::SideEffectRejected,
        GatewayErrorCode::Cancelled,
        GatewayErrorCode::CompensationFailed,
        GatewayErrorCode::NotFound,
        GatewayErrorCode::BudgetExceeded,
        GatewayErrorCode::Internal,
    ];
    for code in codes {
        let json = serde_json::to_string(&code).unwrap();
        let back: GatewayErrorCode = serde_json::from_str(&json).unwrap();
        assert_eq!(back, code);
    }
}

/// 🌍️ Every projected error says what happened and what to do in English and German; a site's own remedy wins.
#[test]
fn every_projected_error_carries_both_languages() {
    for code in [
        GatewayErrorCode::InputInvalid,
        GatewayErrorCode::PreconditionFailed,
        GatewayErrorCode::RevisionConflict,
        GatewayErrorCode::PermissionDenied,
        GatewayErrorCode::ApprovalRequired,
        GatewayErrorCode::PluginUnavailable,
        GatewayErrorCode::SideEffectRejected,
        GatewayErrorCode::Cancelled,
        GatewayErrorCode::CompensationFailed,
        GatewayErrorCode::NotFound,
        GatewayErrorCode::BudgetExceeded,
        GatewayErrorCode::Internal,
    ] {
        let payload = GatewayError::new(code, "x").to_tool_error_payload();
        let (_, _, data) = GatewayError::new(code, "x").to_json_rpc_parts();
        for details in [&payload["details"], &data["details"]] {
            for member in ["summary", "remedy"] {
                let (english, german) = (details[member]["en"].as_str().expect("en"), details[member]["de"].as_str().expect("de"));
                assert!(!english.is_empty() && !german.is_empty() && english != german, "{code:?} {member}");
            }
        }
    }
    let own = GatewayError::new(GatewayErrorCode::NotFound, "x").with_details(serde_json::json!({ "remedy": { "en": "a", "de": "b" }, "id": 1 })).to_tool_error_payload();
    assert_eq!((own["details"]["remedy"]["de"].clone(), own["details"]["id"].clone()), ("b".into(), 1.into()));
    let summarized = serde_json::json!({ "summary": { "en": "a", "de": "b" }, "cause": "own" });
    assert_eq!(GatewayError::new(GatewayErrorCode::PluginUnavailable, "x").with_details(summarized.clone()).to_tool_error_payload()["details"], summarized);
}
