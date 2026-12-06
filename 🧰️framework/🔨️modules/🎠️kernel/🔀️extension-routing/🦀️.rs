//! 🔀️ Neutral extension routing: where a guest's `Effect::InvokeExtension` goes and how the extension actor's answer settles into the JSON text or the fault the requester is completed with. One law shared by every shell and host — the wgpu `ProgramBridge`, the browser's `dispatchInvokeExtension` (same fixture `🏛️ShellHost/🧪️tests/🧫️fixtures/🔣️extension-invocation.json`) and the headless MCP gateway — so no host copies the refusal codes, scopes or ceilings.

use crate::{Fault, FaultCode, FaultOrigin, FaultScope};

/// 📏️ The largest request one capability call may carry (the contiguous guest-request ceiling the browser refuses with `extension.request-too-large`).
pub const EXTENSION_REQUEST_CEILING_BYTES: usize = semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES;
/// 📏️ The largest answer the host accepts back (the host-answer ceiling the browser refuses with `extension.answer-too-large`).
pub const EXTENSION_ANSWER_CEILING_BYTES: usize = semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES;

//#region 🧭️PureRouting
/// 🔎️ What the registry knows of an enabled extension program: the host plugin it extends and its live actor instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtensionTarget<'a> {
    pub host: Option<&'a str>,
    pub instance: Option<u32>,
}

/// 🧭️ Where a request goes: to the extension's live instance, or to an instance activated beside the requester first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionRoute {
    Live(u32),
    ActivateBeside,
}

/// 📥️ What the extension actor answered, as the exchange saw it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtensionAnswer {
    Ok(Vec<u8>),
    Fault(Vec<u8>),
    Unanswered,
    Failed(String),
}

/// 🧯️ A fault of the browser's shape: origin `os`, never retryable, scoped to the extension (and the requesting instance unless `instance` is `None`).
pub fn extension_fault(code: &str, message: impl Into<String>, extension_id: &str, instance: Option<u32>) -> Fault {
    Fault::new(FaultOrigin::Os, FaultCode::new(code), message).with_scope(FaultScope { plugin_id: Some(extension_id.to_string()), instance_id: instance.map(|id| id.to_string()), ..FaultScope::default() })
}

/// 🧭️ Routes one invoke. Refused exactly as the browser refuses: no enabled program, or one that extends a plugin other than the requester's, is `extension.invoke-unavailable`; an empty capability is `extension.invoke-failed`; a request over the ceiling is `extension.request-too-large`. A program with neither a live instance nor a declared host has nothing to activate and is unavailable.
pub fn route_extension_invoke(target: Option<ExtensionTarget<'_>>, requester_plugin: &str, requester_instance: u32, extension_id: &str, capability: &str, request_bytes: usize) -> Result<ExtensionRoute, Fault> {
    let unavailable = || extension_fault("extension.invoke-unavailable", "extension.invoke-unavailable", extension_id, Some(requester_instance));
    let target = target.ok_or_else(unavailable)?;
    if target.host.is_some_and(|host| host != requester_plugin) {
        return Err(unavailable());
    }
    if capability.is_empty() {
        return Err(extension_fault("extension.invoke-failed", "extension.capability-required", extension_id, Some(requester_instance)));
    }
    if request_bytes > EXTENSION_REQUEST_CEILING_BYTES {
        return Err(extension_fault("extension.request-too-large", format!("{capability} request of {request_bytes} B for {extension_id} exceeds the {EXTENSION_REQUEST_CEILING_BYTES}-byte contiguous guest-request ceiling"), extension_id, None));
    }
    match (target.instance, target.host) {
        (Some(instance), _) => Ok(ExtensionRoute::Live(instance)),
        (None, Some(_)) => Ok(ExtensionRoute::ActivateBeside),
        (None, None) => Err(unavailable()),
    }
}

/// ⚖️ Settles the actor's answer into the capability's JSON text, or the fault the requester is completed with. `decode_fault` reads the actor's fault bytes; undecodable ones are `extension.answer-not-a-fault`.
pub fn settle_extension_answer(answer: ExtensionAnswer, extension_id: &str, capability: &str, instance: u32, decode_fault: impl Fn(&[u8]) -> Option<Fault>) -> Result<String, Fault> {
    match answer {
        ExtensionAnswer::Ok(bytes) if bytes.len() > EXTENSION_ANSWER_CEILING_BYTES => Err(extension_fault("extension.answer-too-large", format!("extension answer of {} B exceeds the {EXTENSION_ANSWER_CEILING_BYTES}-byte host-answer ceiling", bytes.len()), extension_id, None)),
        ExtensionAnswer::Ok(bytes) => {
            let text = String::from_utf8(bytes).map_err(|error| extension_fault("extension.invoke-failed", error.to_string(), extension_id, Some(instance)))?;
            semio_framework_pack_json::parse(&text, semio_framework_pack_json::JsonMemberPolicy::Replace).map_err(|error| extension_fault("extension.invoke-failed", error.to_string(), extension_id, Some(instance)))?;
            Ok(text)
        }
        ExtensionAnswer::Fault(bytes) => Err(decode_fault(&bytes).unwrap_or_else(|| extension_fault("extension.answer-not-a-fault", format!("extension {extension_id} refused {capability} with {} undecodable bytes", bytes.len()), extension_id, None))),
        ExtensionAnswer::Unanswered => Err(extension_fault("extension.request-unanswered", format!("extension {extension_id} did not answer {capability} within 1 of 1 turns"), extension_id, None)),
        ExtensionAnswer::Failed(message) => Err(extension_fault("extension.invoke-failed", message, extension_id, Some(instance))),
    }
}
//#endregion 🧭️PureRouting

#[cfg(test)]
mod laws {
    use super::*;

    #[test]
    fn extension_answer_accepts_json_and_returns_the_original_text() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🔣️extension-invocation.json")).unwrap();
        for row in fixture["answerJsonValidation"].as_array().unwrap() {
            let text = row["text"].as_str().unwrap();
            let accepted = row["accepted"].as_bool().unwrap();
            assert_eq!(serde_json::from_str::<serde_json::Value>(text).is_ok(), accepted, "{text}");
            let answer = settle_extension_answer(ExtensionAnswer::Ok(text.as_bytes().to_vec()), "flow-extension-text", "evaluate", 7, |_| None);
            if accepted {
                assert_eq!(answer.unwrap(), text);
            } else {
                assert_eq!(answer.unwrap_err().code.0, "extension.invoke-failed");
            }
        }
    }

    #[test]
    fn the_shared_fixture_codes_are_the_codes_this_routing_raises() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🔣️extension-invocation.json")).unwrap();
        let unavailable = fixture["missing"].as_array().unwrap().iter().find(|row| row["phase"] == "invoke").unwrap()["code"].as_str().unwrap().to_string();
        for target in [None, Some(ExtensionTarget { host: Some("other"), instance: Some(3) }), Some(ExtensionTarget { host: None, instance: None })] {
            let fault = route_extension_invoke(target, "flow", 7, "flow-extension-text", "evaluate", 10).unwrap_err();
            assert_eq!(fault.code.0, unavailable);
        }
        assert_eq!(route_extension_invoke(Some(ExtensionTarget { host: Some("flow"), instance: Some(3) }), "flow", 7, "x", "evaluate", 10).unwrap(), ExtensionRoute::Live(3));
        assert_eq!(route_extension_invoke(Some(ExtensionTarget { host: Some("flow"), instance: None }), "flow", 7, "x", "evaluate", 10).unwrap(), ExtensionRoute::ActivateBeside);
    }
}
