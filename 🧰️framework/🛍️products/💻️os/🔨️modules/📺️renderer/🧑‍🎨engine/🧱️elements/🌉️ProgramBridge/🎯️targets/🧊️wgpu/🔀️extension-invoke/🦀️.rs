//! 🔀️ Extension invoke: the native twin of the browser's `dispatchInvokeExtension` (`🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors`). A requester's `Effect::InvokeExtension` is routed to the live-activated extension actor (`KernelRequest::ActivateExtension`) as one inbound `Event::Request`, the actor's `Effect::Respond` is settled into the SAME answer or fault the browser completes with, and exactly one `Event::Completed` goes back to the requesting instance. The routing and the settling are pure ([`route_extension_invoke`], [`settle_extension_answer`]) and shared with the law; the kernel exchange is native only. See [`super`].

use super::*;
use semio_framework::kernel::Fault;

pub use semio_framework::kernel::extension_routing::{extension_fault, route_extension_invoke, settle_extension_answer, ExtensionAnswer, ExtensionRoute, ExtensionTarget, EXTENSION_ANSWER_CEILING_BYTES, EXTENSION_REQUEST_CEILING_BYTES};

#[cfg(not(target_arch = "wasm32"))]
static INBOUND_REQUEST_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// 🔀️ One invoke, end to end: route, activate beside the requester when needed, exchange, settle, and complete the requester once. Every refusal reaches the requester as a fault completion (never an `Err`), like the browser; only a failed completion is an `Err`.
#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn dispatch_native(requester: &ProgramBridgeEntry, instance_id: u32, extension_id: &str, capability: &str, request_json: &str, req: u64) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
    let result = match invoke_answer(requester, instance_id, extension_id, capability, request_json).await {
        Ok(json) => match wasm_program_exchange::json_to_pack(&json) {
            Ok(pack) => semio_framework::kernel::RequestOutcome::Ok(pack),
            Err(message) => semio_framework::kernel::RequestOutcome::Err(wasm_program_exchange::fault_to_pack(&extension_fault("extension.invoke-failed", message, extension_id, Some(instance_id)))),
        },
        Err(fault) => semio_framework::kernel::RequestOutcome::Err(wasm_program_exchange::fault_to_pack(&fault)),
    };
    requester.complete_extension_request(instance_id, req, result).await
}

#[cfg(not(target_arch = "wasm32"))]
async fn invoke_answer(requester: &ProgramBridgeEntry, instance_id: u32, extension_id: &str, capability: &str, request_json: &str) -> Result<String, Fault> {
    let target = extension_splice::extension_invoke_target(extension_id);
    let route = route_extension_invoke(target.as_ref().map(|target| ExtensionTarget { host: target.host.as_deref(), instance: target.instance }), &requester.plugin_id, instance_id, extension_id, capability, request_json.len())?;
    let target = target.expect("a routed extension has a target");
    let payload = request_json.as_bytes().to_vec();
    let sequence = || semio_framework::kernel::RequestId(INBOUND_REQUEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let activate = || async {
        let host = target.host.as_deref().unwrap_or(&requester.plugin_id);
        let instance = target.entry.activate_extension_instance(instance_id, host, &target.capabilities).await.map_err(|error| extension_fault("extension.invoke-failed", error.to_string(), extension_id, Some(instance_id)))?;
        extension_splice::remember_extension_instance(extension_id, Some(instance));
        Ok::<u32, Fault>(instance)
    };
    let live = match route {
        ExtensionRoute::Live(instance) => instance,
        ExtensionRoute::ActivateBeside => activate().await?,
    };
    let mut answer = target.entry.answer_extension_request(live, instance_id, sequence(), capability, payload.clone()).await;
    if matches!(answer, ExtensionAnswer::Failed(_)) && target.host.is_some() && matches!(route, ExtensionRoute::Live(_)) {
        if let Ok(fresh) = activate().await {
            answer = target.entry.answer_extension_request(fresh, instance_id, sequence(), capability, payload).await;
        }
    }
    settle_extension_answer(answer, extension_id, capability, instance_id, |bytes| wasm_program_exchange::fault_from_pack(bytes))
}

#[cfg(test)]
#[path = "../../../🧪️tests/🔀️extension-invoke/🦀️.rs"]
mod extension_invoke_tests;
