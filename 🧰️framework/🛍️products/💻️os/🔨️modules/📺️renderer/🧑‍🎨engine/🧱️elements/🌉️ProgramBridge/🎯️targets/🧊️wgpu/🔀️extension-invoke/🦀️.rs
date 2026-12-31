//! 🔀️ Extension invoke: the native twin of the browser's `dispatchInvokeExtension` (`🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors`). A requester's `Effect::InvokeExtension` is routed to the live-activated extension actor (`KernelRequest::ActivateExtension`) as one inbound `Event::Request`, the actor's `Effect::Respond` is settled into the SAME answer or fault the browser completes with, and exactly one `Event::Completed` goes back to the requesting instance. The routing and the settling are pure ([`route_extension_invoke`], [`settle_extension_answer`]) and shared with the law; the kernel exchange is native only. See [`super`].

use super::*;
use semio_framework::kernel::Fault;

use semio_framework::kernel::extension_routing::{extension_session, stamp_extension_session, ExtensionSessions, EXTENSION_NOTIFICATION_REQUEST, EXTENSION_SESSION_CAPABILITIES};
#[cfg(not(target_arch = "wasm32"))]
use semio_framework::kernel::extension_routing::{extension_release_request, EXTENSION_CLAIMS_CAPABILITY};

/// 🗺️ The extensions each requester session reached, and the closed sessions still owed to them.
#[cfg(not(target_arch = "wasm32"))]
static SESSIONS: std::sync::LazyLock<std::sync::Mutex<(ExtensionSessions, Vec<(u32, String, String)>)>> = std::sync::LazyLock::new(Default::default);

#[cfg(not(target_arch = "wasm32"))]
fn sessions() -> std::sync::MutexGuard<'static, (ExtensionSessions, Vec<(u32, String, String)>)> {
    SESSIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 👋️ Owes every extension the closed instance reached its release; the next dispatch delivers it without the requester.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn close_session(plugin_id: &str, instance_id: u32) {
    let session = extension_session(plugin_id, instance_id);
    let mut owner = sessions();
    let targets = owner.0.close(&session);
    owner.1.extend(targets.into_iter().map(|target| (instance_id, session.clone(), target)));
}

/// 🚚️ Delivers owed releases to the extension instances still alive.
#[cfg(not(target_arch = "wasm32"))]
async fn flush_releases() {
    let owed = std::mem::take(&mut sessions().1);
    for (origin, session, extension_id) in owed {
        let Some(target) = extension_splice::extension_invoke_target(&extension_id) else { continue };
        let Some(live) = target.instance else { continue };
        let Ok(sequence) = crate::native_query_replies::next_extension_request() else { continue };
        target.entry.answer_extension_request(live, origin, sequence, EXTENSION_CLAIMS_CAPABILITY, extension_release_request(&session).into_bytes()).await;
    }
}

/// 🔕️ A fire-and-forget request: an empty `extension_id` reaches every extension the session used; answers are dropped.
#[cfg(not(target_arch = "wasm32"))]
async fn notify(requester: &ProgramBridgeEntry, instance_id: u32, extension_id: &str, capability: &str, request_json: &str) {
    let session = extension_session(&requester.plugin_id, instance_id);
    let targets = if extension_id.is_empty() { sessions().0.targets(&session) } else { vec![extension_id.to_string()] };
    let request = stamp_extension_session(capability, request_json, &session);
    for target in targets {
        if let Err(fault) = invoke_answer(requester, instance_id, &target, capability, &request).await {
            eprintln!("extension notification {capability} for {target} refused: {}", fault.message);
        }
    }
}

pub use semio_framework::kernel::extension_routing::{extension_fault, route_extension_invoke, settle_extension_answer, ExtensionAnswer, ExtensionRoute, ExtensionTarget, EXTENSION_ANSWER_CEILING_BYTES, EXTENSION_REQUEST_CEILING_BYTES};

#[cfg(not(target_arch = "wasm32"))]
fn guard_extension_answer(current: bool, answer: ExtensionAnswer, extension_id: &str, instance_id: u32) -> Result<ExtensionAnswer, Fault> {
    if current { Ok(answer) } else { Err(extension_fault("extension.invoke-failed", "extension registration changed during invocation", extension_id, Some(instance_id))) }
}

/// 🔀️ One invoke, end to end: route, activate beside the requester when needed, exchange, settle, and complete the requester once. Every refusal reaches the requester as a fault completion (never an `Err`), like the browser; only a failed completion is an `Err`.
#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn dispatch_native(requester: &ProgramBridgeEntry, instance_id: u32, extension_id: &str, capability: &str, request_json: &str, req: u64) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
    flush_releases().await;
    if req == EXTENSION_NOTIFICATION_REQUEST {
        notify(requester, instance_id, extension_id, capability, request_json).await;
        return Ok(semio_framework::kernel::InvocationResult { output: semio_framework_value::DslValue::Null, mutations: Vec::new(), inverse_group: semio_framework::kernel::UndoGroup { invocation_id: semio_framework::kernel::InvocationId(String::new()), mutations: Vec::new(), inverse_mutations: Vec::new(), member_edits: Vec::new() }, diagnostics: Vec::new(), requested_effects: Vec::new(), events: Vec::new(), ui_scope: Default::default(), history_patch: None });
    }
    let session = extension_session(&requester.plugin_id, instance_id);
    if EXTENSION_SESSION_CAPABILITIES.contains(&capability) {
        sessions().0.note(&session, extension_id);
    }
    let request = stamp_extension_session(capability, request_json, &session);
    let result = match invoke_answer(requester, instance_id, extension_id, capability, &request).await {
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
    let sequence = || crate::native_query_replies::next_extension_request().map_err(|error| extension_fault("extension.invoke-failed", error, extension_id, Some(instance_id))); 
    let stale = || extension_fault("extension.invoke-failed", "extension registration changed during invocation", extension_id, Some(instance_id));
    let activate = || async {
        if !extension_splice::extension_result_is_current(extension_id, &target.token, target.instance) { return Err(stale()); }
        let host = target.host.as_deref().unwrap_or(&requester.plugin_id);
        let instance = target.entry.activate_extension_instance(instance_id, host, &target.capabilities).await.map_err(|error| extension_fault("extension.invoke-failed", error.to_string(), extension_id, Some(instance_id)))?;
        if !extension_splice::remember_extension_instance(extension_id, &target.token, target.instance, &target.entry, instance) {
            return Err(extension_fault("extension.invoke-failed", "extension registration changed during activation", extension_id, Some(instance_id)));
        }
        Ok::<u32, Fault>(instance)
    };
    let live = match route {
        ExtensionRoute::Live(instance) => instance,
        ExtensionRoute::ActivateBeside => activate().await?,
    };
    let answer = target.entry.answer_extension_request(live, instance_id, sequence()?, capability, payload.clone()).await;
    let mut answer = guard_extension_answer(extension_splice::extension_result_is_current(extension_id, &target.token, Some(live)), answer, extension_id, instance_id)?;
    if matches!(answer, ExtensionAnswer::Failed(_)) && target.host.is_some() && matches!(route, ExtensionRoute::Live(_)) {
        if let Ok(fresh) = activate().await {
            answer = target.entry.answer_extension_request(fresh, instance_id, sequence()?, capability, payload).await;
            answer = guard_extension_answer(extension_splice::extension_result_is_current(extension_id, &target.token, Some(fresh)), answer, extension_id, instance_id)?;
        } else if !extension_splice::extension_result_is_current(extension_id, &target.token, target.instance) {
            return Err(stale());
        }
    }
    settle_extension_answer(answer, extension_id, capability, instance_id, |bytes| wasm_program_exchange::fault_from_pack(bytes))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn stale_invoke_answer_returns_the_exact_fault_without_reusing_the_answer() {
    let result = guard_extension_answer(false, ExtensionAnswer::Ok(b"{\"old\":true}".to_vec()), "fixture", 7);
    let Err(fault) = result else { panic!("a stale answer must be refused") };
    assert_eq!((fault.code.0.as_str(), fault.message.as_str(), fault.scope.plugin_id.as_deref(), fault.scope.instance_id.as_deref()), ("extension.invoke-failed", "extension registration changed during invocation", Some("fixture"), Some("7")));
    assert!(matches!(guard_extension_answer(true, ExtensionAnswer::Ok(b"{}".to_vec()), "fixture", 7), Ok(ExtensionAnswer::Ok(_))));
}
