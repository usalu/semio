//! 🛑️ The bounded Flow cancellation command and its intrinsic Pack acknowledgement.

use super::*;
use semio_framework::{Fault, FaultCode, FaultOrigin};
use semio_framework_job::StepContext;
use semio_framework_pack_json::{JsonMemberPolicy, Value};
use semio_plugin_extension::extension_runtime_lift::ExtensionInvokeStep;

const ACK_EXTENT: usize = 64;

fn bad_request(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Plugin, FaultCode::new(code), message)
}

fn pending() -> ExtensionInvokeStep {
    ExtensionInvokeStep { payload: None, retained_progress: Default::default(), refusal: None }
}

fn reply_admitted(cx: &StepContext<'_>) -> bool {
    let grant = cx.retained_grant();
    !cx.should_yield() && !cx.is_cancelled() && grant.maximum_items > 0 && grant.maximum_depth > 0 &&
        grant.maximum_copy_bytes >= ACK_EXTENT && grant.maximum_capacity_bytes >= ACK_EXTENT
}

fn parse_request(bytes: &[u8], code: &'static str) -> Result<Value, Fault> {
    let request = semio_framework_pack_json::parse_bytes(bytes, JsonMemberPolicy::Reject)
        .map_err(|error| bad_request(code, error.to_string()))?;
    if request.as_object().is_none() {
        return Err(bad_request(code, "a cancellation request must be an object"));
    }
    Ok(request)
}

fn acknowledge(retired: usize, pending: Option<bool>, previous: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<ExtensionInvokeStep, Fault> {
    let payload = encode_acknowledgement(retired as u64, pending)?;
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: payload.len(), retained_capacity_bytes: payload.capacity(), ..Default::default() };
    cx.consume_fuel(1);
    cx.consume_retained(progress).map_err(|error| bad_request("extension.cancel.reply", error.to_string()))?;
    Ok(ExtensionInvokeStep { payload: Some(payload), retained_progress: previous.checked_add(progress).expect("bounded cancellation receipt"), refusal: None })
}

fn encode_acknowledgement(retired: u64, pending: Option<bool>) -> Result<Vec<u8>, Fault> {
    let mut fields = vec![("ok".into(), DslValue::Bool(true)), ("retired".into(), DslValue::Number(semio_framework_value::Number::UInt(retired)))];
    if let Some(pending) = pending {
        fields.push(("pending".into(), DslValue::Bool(pending)));
    }
    let mut observe = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(4096, &mut observe);
    let payload = pack::record::intrinsic::encode_body(&DslValue::Object(fields), &pack::record::EncodeOptions::default(), &mut control)
        .map_err(|error| bad_request("extension.cancel.reply", error.to_string()))?;
    assert!(payload.capacity() <= ACK_EXTENT, "canonical cancellation acknowledgement extent");
    Ok(payload)
}

/// 🛑️ Cancels one exact UInt64 evaluation key, or all jobs when the request leaves both key fields out.
pub fn cancel_evaluation_invoke(registry: Option<&neural_engine::SharedRegistry>, request: &[u8], cx: &mut StepContext<'_>) -> Result<ExtensionInvokeStep, Fault> {
    if !reply_admitted(cx) { return Ok(pending()); }
    const BAD: &str = "extension.evaluate-cancel.bad-request";
    let request = parse_request(request, BAD)?;
    let retired = match (request.get("operatorId"), request.get("nodeHash")) {
        (None, None) => registry.map_or(0, cancel_all_evaluations),
        (Some(operator), Some(hash)) => {
            let operator = operator.as_str().filter(|value| !value.is_empty());
            let Some((operator, hash)) = operator.zip(hash.as_u64()) else {
                return Err(bad_request(BAD, "targeted cancellation requires an operatorId and UInt64 nodeHash"));
            };
            usize::from(registry.is_some_and(|owner| cancel_evaluation(owner, operator, hash)))
        }
        _ => return Err(bad_request(BAD, "targeted cancellation requires an operatorId and UInt64 nodeHash")),
    };
    let mut progress = RetainedCloneProgress::default();
    if let Some(owner) = registry.filter(|owner| evaluation_retirement_pending(owner)) {
        let grant = cx.retained_grant();
        let publish_this_turn = retired != 0;
        let reserve = if publish_this_turn { ACK_EXTENT } else { 0 };
        let body = grant.maximum_copy_bytes - reserve;
        let demand = evaluation_retirement_demands(owner, body).map_err(|error| bad_request("extension.evaluate-cancel.retirement", error.to_string()))?;
        if grant.maximum_items > usize::from(publish_this_turn) && cx.fuel_remaining() > u64::from(publish_this_turn) &&
            demand.copy_bytes <= body && demand.capacity_bytes <= grant.maximum_capacity_bytes - reserve &&
            demand.release_bytes <= grant.maximum_release_bytes && demand.depth <= grant.maximum_depth {
            let fuel_before = cx.fuel_remaining();
            progress = cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_effect_step(cx, demand, |effect| retire_cancelled_evaluations_close_step(owner, body, effect))
            }).map_err(|error| bad_request("extension.evaluate-cancel.retirement", format!("{error:?}")))?.progress();
            if !publish_this_turn && (progress != RetainedCloneProgress::default() || fuel_before != cx.fuel_remaining()) {
                return Ok(ExtensionInvokeStep { retained_progress: progress, ..pending() });
            }
        }
    }
    acknowledge(retired, Some(registry.is_some_and(evaluation_retirement_pending)), progress, cx)
}

/// 🧊️ Cancels an addressed tessellation or all jobs through the owning geometry port.
pub fn cancel_tessellation_invoke(
    request: &[u8],
    cx: &mut StepContext<'_>,
    cancel: impl FnOnce(Option<(&str, f64)>) -> usize,
) -> Result<ExtensionInvokeStep, Fault> {
    if !reply_admitted(cx) { return Ok(pending()); }
    const BAD: &str = "extension.tessellate-cancel.bad-request";
    let request = parse_request(request, BAD)?;
    let target = match (request.get("handle"), request.get("tolerance")) {
        (None, None) => None,
        (Some(handle), Some(tolerance)) => {
            let handle = handle.as_str().filter(|value| !value.is_empty());
            Some(handle.zip(tolerance.as_f64()).ok_or_else(|| bad_request(BAD, "targeted cancellation requires a handle and tolerance"))?)
        }
        _ => return Err(bad_request(BAD, "targeted cancellation requires a handle and tolerance")),
    };
    acknowledge(cancel(target), None, Default::default(), cx)
}

#[cfg(test)]
#[test]
fn cancellation_acknowledgements_fit_their_output_grant_and_decode_exactly() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in cases["acknowledgements"].as_array().unwrap() {
        let retired = case["retired"].as_str().unwrap().parse::<u64>().unwrap();
        let pending = case["pending"].as_bool();
        let bytes = encode_acknowledgement(retired, pending).unwrap();
        assert!(bytes.capacity() <= ACK_EXTENT);
        let hex = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        assert_eq!(hex, case["wireHex"].as_str().unwrap());
        let value = pack::record::decode_value_record_body_exact(&bytes, 1, &pack::PackLimits::default()).unwrap();
        assert_eq!(value.get("ok"), Some(&DslValue::Bool(true)));
        assert_eq!(value.get("retired"), Some(&DslValue::Number(semio_framework_value::Number::UInt(retired))));
        assert_eq!(value.get("pending").and_then(DslValue::as_bool), pending);
    }
}
