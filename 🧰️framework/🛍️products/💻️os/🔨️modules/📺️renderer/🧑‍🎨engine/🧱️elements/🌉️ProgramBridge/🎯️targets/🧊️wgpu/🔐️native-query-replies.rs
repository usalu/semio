//! 🔐 Correlates native actor query replies without taking unrelated host effects.

use semio_framework::kernel::{Effect, RequestId, RequestOutcome};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, task::{Context, Poll, Waker}};

const MAXIMUM_PENDING: usize = 128;
const MAXIMUM_REPLY: usize = 2048;
type Key = (String, u32, u64);

/// 📄️ The current Shell document identity supplied when the actor reply is committed.
#[derive(Clone, Copy)]
pub struct NativeQueryDocument<'a> {
    pub app_id: &'a str,
    pub generation: u64,
    pub actor_uri: &'a str,
    pub document_key: &'a str,
}

impl NativeQueryDocument<'_> {
    pub(crate) fn matches(self, witness: &semio_renderer_wgpu_kernel_pool::OperationWitness) -> bool {
        witness.matches_document(self.generation, self.actor_uri, self.document_key)
    }
}
#[derive(Default)]
struct Slot { reply: Option<Result<RequestOutcome, &'static str>>, cancelled: bool, waker: Option<Waker>, operation: Option<(semio_renderer_wgpu_kernel_pool::OperationWitness, u64, u64)>, retained: Option<Arc<semio_renderer_wgpu_kernel_pool::RetainedTerminalPage>> }
static NEXT: AtomicU64 = AtomicU64::new(1);
static EXTENSION_NEXT: AtomicU64 = AtomicU64::new(1);

fn next_sequence(counter: &AtomicU64) -> Result<u64, &'static str> {
    counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1).filter(|next| *next < (1u64 << 62))).map_err(|_| "native-query.exhausted")
}

/// 🎫 Allocates a request in the native extension partition without wrapping.
pub fn next_extension_request() -> Result<RequestId, &'static str> {
    next_sequence(&EXTENSION_NEXT).map(RequestId)
}
static PENDING: std::sync::LazyLock<Mutex<BTreeMap<Key, Arc<Mutex<Slot>>>>> = std::sync::LazyLock::new(Default::default);

/// 📨 One exact pending reply; dropping it cancels its owner but keeps the request tombstone until reply or retirement.
pub struct NativeQueryWait { slot: Arc<Mutex<Slot>>, complete: bool }

/// 🎫 Reserves a globally unique query request under its exact plugin and instance.
pub fn reserve(plugin: &str, instance: u32) -> Result<(RequestId, NativeQueryWait), &'static str> {
    if plugin.is_empty() || instance == 0 { return Err("native-query.invalid-owner"); }
    let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if pending.len() >= MAXIMUM_PENDING { return Err("native-query.capacity"); }
    if pending.keys().any(|(_, id, _)| *id == instance) { return Err("native-query.owner-busy"); }
    let sequence = next_sequence(&NEXT)?;
    let id = (1u64 << 62) | sequence;
    let key = (plugin.to_owned(), instance, id);
    let slot = Arc::new(Mutex::new(Slot::default()));
    pending.insert(key.clone(), Arc::clone(&slot));
    Ok((RequestId(id), NativeQueryWait { slot, complete: false }))
}

/// 🪢️ Binds an unsubmitted exact query wait to its mounted operation witness.
pub(crate) fn bind_operation_scope(plugin: &str, instance: u32, req: RequestId, wait: &NativeQueryWait, bridge: &crate::ProgramBridgeEntry, witness: crate::NativeOperationWitness, operation: u64, generation: u64) -> bool {
    if bridge.plugin_id != plugin || !bridge.owns_native_operation_witness(&witness, instance, operation, generation) { return false; }
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&(plugin.to_owned(), instance, req.0)) else { return false };
    if !Arc::ptr_eq(slot, &wait.slot) { return false; }
    let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if state.cancelled || state.reply.is_some() || state.operation.is_some() || state.retained.is_some() { return false; }
    state.operation = Some((witness.into_custody(), operation, generation));
    true
}

/// 🎫️ Binds a reserved query to the exact mounted retained-result handoff before submission.
pub(crate) fn bind_retained_scope(plugin: &str, instance: u32, req: RequestId, wait: &NativeQueryWait, bridge: &crate::ProgramBridgeEntry, handoff: Arc<semio_renderer_wgpu_kernel_pool::RetainedTerminalPage>) -> bool {
    if bridge.plugin_id != plugin || !bridge.owns_native_retained_handoff(instance, &handoff) { return false; }
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&(plugin.to_owned(), instance, req.0)) else { return false };
    if !Arc::ptr_eq(slot, &wait.slot) { return false; }
    let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if state.cancelled || state.reply.is_some() || state.operation.is_some() || state.retained.is_some() { return false; }
    state.retained = Some(handoff);
    true
}

/// 🔎️ Rechecks one exact retained query response against its original live handoff.
pub fn exact_retained_response(plugin: &str, instance: u32, effects: &[Effect], bridge: &crate::ProgramBridgeEntry) -> bool {
    if bridge.plugin_id != plugin { return false; }
    let [Effect::Respond { req, result }] = effects else { return false };
    let size = match result { RequestOutcome::Ok(bytes) | RequestOutcome::Err(bytes) => bytes.len() };
    if size > MAXIMUM_REPLY { return false; }
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&(plugin.to_owned(), instance, req.0)) else { return false };
    let state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    !state.cancelled && state.reply.is_none() && state.operation.is_none()
        && state.retained.as_ref().is_some_and(|handoff| bridge.owns_native_retained_handoff(instance, handoff))
}

/// 📬️ Delivers only the committed response while its exact handoff remains live.
pub fn route_retained(plugin: &str, instance: u32, effects: &mut Vec<Effect>, bridge: &crate::ProgramBridgeEntry) -> bool {
    if bridge.plugin_id != plugin { return false; }
    let [Effect::Respond { req, result }] = effects.as_slice() else { return false };
    let size = match result { RequestOutcome::Ok(bytes) | RequestOutcome::Err(bytes) => bytes.len() };
    if size > MAXIMUM_REPLY { return false; }
    let key = (plugin.to_owned(), instance, req.0);
    let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&key).cloned() else { return false };
    let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if state.cancelled || state.reply.is_some() || state.operation.is_some()
        || !state.retained.as_ref().is_some_and(|handoff| bridge.owns_native_retained_handoff(instance, handoff)) { return false; }
    let Some(Effect::Respond { result, .. }) = effects.pop() else { return false };
    pending.remove(&key);
    state.retained = None;
    state.reply = Some(Ok(result));
    let wake = state.waker.take();
    drop(state);
    drop(pending);
    if let Some(waker) = wake { waker.wake(); }
    true
}

/// 🧮️ Only the issuing range can name the actor query payload.
pub(crate) fn operation_query_payload(url: &str, payload: &str) -> bool {
    payload == "identity" || payload == url && payload.len() <= 87 && payload.starts_with("semio-blob:")
}

fn single_bounded_response(effects: &[Effect]) -> Option<RequestId> {
    let [Effect::Respond { req, result }] = effects else { return None };
    let size = match result { RequestOutcome::Ok(bytes) | RequestOutcome::Err(bytes) => bytes.len() };
    (size <= MAXIMUM_REPLY).then_some(*req)
}

/// 🔎️ Identifies the exact operation reply, including a reply whose owner was revoked after submission.
pub fn exact_operation_response(plugin: &str, instance: u32, effects: &[Effect], bridge: &crate::ProgramBridgeEntry) -> bool {
    if bridge.plugin_id != plugin { return false; }
    let Some(req) = single_bounded_response(effects) else { return false };
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&(plugin.to_owned(), instance, req.0)) else { return false };
    let state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    state.retained.is_none() && state.operation.is_some()
}

fn settle_operation_reply(state: &mut Slot, result: RequestOutcome,
    current: impl FnOnce(&semio_renderer_wgpu_kernel_pool::OperationWitness, u64, u64) -> bool,
) {
    let Some((witness, operation, generation)) = state.operation.take() else { return; };
    if !state.cancelled && state.reply.is_none() {
        state.reply = Some(if current(&witness, operation, generation) {
            Ok(result)
        } else {
            Err("native-query.document-changed")
        });
    }
}

/// 📬️ Releases the committed slot and delivers bytes only while its operation and document remain live.
pub fn route_operation(plugin: &str, instance: u32, effects: &mut Vec<Effect>, bridge: &crate::ProgramBridgeEntry, document: Option<NativeQueryDocument<'_>>) -> bool {
    if bridge.plugin_id != plugin { return false; }
    let Some(req) = single_bounded_response(effects) else { return false };
    let key = (plugin.to_owned(), instance, req.0);
    let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&key).cloned() else { return false };
    let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if state.retained.is_some() || state.operation.is_none() { return false; }
    let Some(Effect::Respond { result, .. }) = effects.pop() else { return false };
    pending.remove(&key);
    settle_operation_reply(&mut state, result, |witness, operation, generation| {
        bridge.owns_native_custody_witness(witness, instance, operation, generation)
            && document.is_some_and(|document| document.matches(witness))
    });
    let wake = state.waker.take();
    drop(state);
    drop(pending);
    if let Some(waker) = wake { waker.wake(); }
    true
}

/// 🔎️ Rechecks an exact pending response against its originally bound live operation.
pub(crate) fn exact_owned_response(plugin: &str, instance: u32, effects: &[Effect], bridge: &crate::ProgramBridgeEntry, operation: u64, generation: u64, document: NativeQueryDocument<'_>) -> bool {
    let [Effect::Respond { req, result }] = effects else { return false };
    let size = match result { RequestOutcome::Ok(bytes) | RequestOutcome::Err(bytes) => bytes.len() };
    if size > MAXIMUM_REPLY { return false; }
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&(plugin.to_owned(), instance, req.0)) else { return false };
    let state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    !state.cancelled && state.reply.is_none() && state.operation.as_ref().is_some_and(|(witness, owned_operation, owned_generation)| *owned_operation == operation && *owned_generation == generation && bridge.owns_native_custody_witness(witness, instance, operation, generation) && document.matches(witness))
}

/// ♻️ Releases a request the pool proved was never submitted to its actor.
pub fn discard_declined(plugin: &str, instance: u32, req: RequestId, wait: &NativeQueryWait) -> bool {
    let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let key = (plugin.to_owned(), instance, req.0);
    if !pending.get(&key).is_some_and(|slot| Arc::ptr_eq(slot, &wait.slot)) { return false; }
    pending.remove(&key);
    let mut state = wait.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    state.cancelled = true;
    state.waker = None;
    true
}

/// 🎯 Accepts one live response belonging to the sole outstanding query of its instance.
pub fn exact_response(plugin: &str, instance: u32, effects: &[Effect]) -> bool {
    let [Effect::Respond { req, result }] = effects else { return false };
    let size = match result { RequestOutcome::Ok(bytes) | RequestOutcome::Err(bytes) => bytes.len() };
    if size > MAXIMUM_REPLY { return false; }
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(slot) = pending.get(&(plugin.to_owned(), instance, req.0)) else { return false };
    let state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    !state.cancelled && state.reply.is_none() && state.operation.is_none() && state.retained.is_none()
}

/// 📬 Removes only registered exact responses; all unrelated effects retain their order and ownership.
pub fn route(plugin: &str, instance: u32, effects: &mut Vec<Effect>) {
    let mut kept = Vec::with_capacity(effects.len());
    for effect in std::mem::take(effects) {
        match effect {
            Effect::Respond { req, result } => {
                let key = (plugin.to_owned(), instance, req.0);
                let slot = {
                    let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if pending.get(&key).is_some_and(|slot| { let state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner); state.operation.is_some() || state.retained.is_some() }) { continue; }
                    pending.remove(&key)
                };
                if let Some(slot) = slot {
                    let wake = {
                        let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        if state.cancelled { None } else {
                            let size = match &result { RequestOutcome::Ok(bytes) | RequestOutcome::Err(bytes) => bytes.len() };
                            state.reply = Some(if size <= MAXIMUM_REPLY { Ok(result) } else { Err("native-query.reply-extent") });
                            state.waker.take()
                        }
                    };
                    if let Some(waker) = wake { waker.wake(); }
                } else if req.0 >> 62 != 1 { kept.push(Effect::Respond { req, result }); }
            }
            other => kept.push(other),
        }
    }
    *effects = kept;
}

/// 🚧 Fails pending waits while retaining tombstones for replies from the same live owner.
pub fn fail_owner(plugin: &str, instance: u32) {
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut wakes = Vec::new();
    for ((owner, id, _), slot) in pending.iter() {
        if owner == plugin && *id == instance {
            let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if !state.cancelled {
                state.cancelled = true;
                state.reply = Some(Err("native-query.owner-desynchronized"));
                if let Some(waker) = state.waker.take() { wakes.push(waker); }
            }
        }
    }
    drop(pending);
    for waker in wakes { waker.wake(); }
}

/// 🪦 Fails all requests of a retired owner and releases their tombstones.
pub fn retire_owner(plugin: &str, instance: u32) {
    let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let keys: Vec<_> = pending.keys().filter(|(owner, id, _)| owner == plugin && *id == instance).cloned().collect();
    let mut wakes = Vec::new();
    for key in keys {
        if let Some(slot) = pending.remove(&key) {
            let mut state = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if !state.cancelled { state.reply = Some(Err("native-query.owner-retired")); if let Some(waker) = state.waker.take() { wakes.push(waker); } }
        }
    }
    drop(pending);
    for waker in wakes { waker.wake(); }
}

impl Future for NativeQueryWait {
    type Output = Result<RequestOutcome, &'static str>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let reply = {
            let mut state = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(reply) = state.reply.take() { Some(reply) } else { state.waker = Some(cx.waker().clone()); None }
        };
        match reply { Some(reply) => { self.complete = true; Poll::Ready(reply) }, None => Poll::Pending }
    }
}

impl Drop for NativeQueryWait {
    fn drop(&mut self) {
        if self.complete { return; }
        let mut state = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        state.cancelled = true;
        state.waker = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operation_query_requires_exactly_one_bounded_response() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔐️native-query-reply-shapes.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let effects: Vec<_> = (0..row["responses"].as_u64().unwrap()).map(|_| if row["foreign"].as_bool().unwrap_or(false) { Effect::BlobLoad { req: RequestId(1), hash: "x".into() } } else { Effect::Respond { req: RequestId(1), result: RequestOutcome::Ok(vec![0; row["bytes"].as_u64().unwrap() as usize]) } }).collect();
            assert_eq!(single_bounded_response(&effects).is_some(), row["expected"].as_bool().unwrap(), "{row}");
        }
    }

    #[test]
    fn operation_query_is_limited_to_its_effect_identity_or_url() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔐️native-query-reply-shapes.json")).unwrap();
        let url = format!("semio-blob:{}:17b", "ab".repeat(32));
        for row in fixture["queries"].as_array().unwrap() {
            let payload = match row["payload"].as_str().unwrap() { "identity" => "identity".to_owned(), "exact" => url.clone(), "other" => format!("semio-blob:{}:17b", "cd".repeat(32)), "long" => format!("semio-blob:{}", "a".repeat(100)), _ => panic!("fixture") };
            if row["foreign"].as_bool().unwrap_or(false) { continue; }
            let expected_url = if row["payload"] == "long" { &payload } else { &url };
            assert_eq!(operation_query_payload(expected_url, &payload), row["expected"].as_bool().unwrap(), "{row}");
        }
    }

    #[test]
    fn committed_operation_reply_retires_its_slot_even_after_cancellation() {
        use semio_renderer_wgpu_kernel_pool::{
            activate_operation_custody, bind_operation_window, capture_operation_witness,
            record_operation_birth, retire_operation_custody, WindowRegistry,
        };
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔐️native-query-reply-shapes.json")).unwrap();
        for (index, row) in fixture["operationSettlement"].as_array().unwrap().iter().enumerate() {
            let instance = 1_988_987 + index as u32;
            let owner = Arc::new(());
            let windows = WindowRegistry::default();
            assert!(activate_operation_custody(instance, &owner, "app"));
            assert!(record_operation_birth(instance, &owner, "app", 42, 3));
            let window = windows.issue("plugin", instance, "app", "world").unwrap();
            assert!(bind_operation_window("plugin", instance, &owner, "app", 42, 3, window));
            let witness = capture_operation_witness(instance, &owner, "app", 42, 3).unwrap();
            let mut slot = Slot {
                operation: Some((witness, 42, 3)),
                cancelled: row["cancelled"].as_bool().unwrap(),
                ..Default::default()
            };
            settle_operation_reply(&mut slot, RequestOutcome::Ok(vec![17]), |_, _, _| row["current"].as_bool().unwrap());
            assert!(slot.operation.is_none());
            let result = match slot.reply {
                Some(Ok(RequestOutcome::Ok(bytes))) if bytes == [17] => "delivered",
                Some(Err("native-query.document-changed")) => "refused",
                None => "retired",
                _ => panic!("unexpected operation receipt"),
            };
            assert_eq!(result, row["result"].as_str().unwrap(), "{row}");
            retire_operation_custody(instance, &owner);
        }
    }

    #[test]
    fn request_sequence_refuses_before_leaving_its_partition() {
        let counter = AtomicU64::new((1u64 << 62) - 2);
        assert_eq!(next_sequence(&counter), Ok((1u64 << 62) - 2));
        assert_eq!(next_sequence(&counter), Err("native-query.exhausted"));
        assert_eq!(next_sequence(&counter), Err("native-query.exhausted"));
    }
    #[test]
    fn exact_response_refuses_other_effects_foreign_or_cancelled_owners() {
        let instance = 1_940_032;
        let (req, wait) = reserve("plugin", instance).unwrap();
        assert!(reserve("plugin", instance).is_err());
        assert!(reserve("other", instance).is_err());
        let response = || Effect::Respond { req, result: RequestOutcome::Ok(vec![1]) };
        assert!(exact_response("plugin", instance, &[response()]));
        assert!(!exact_response("other", instance, &[response()]));
        assert!(!exact_response("plugin", instance, &[response(), response()]));
        drop(wait);
        assert!(!exact_response("plugin", instance, &[response()]));
        retire_owner("plugin", instance);
    }

    #[test]
    fn declined_submission_releases_only_its_original_request() {
        let instance = 1_940_033;
        let (req, wait) = reserve("plugin", instance).unwrap();
        assert!(!discard_declined("other", instance, req, &wait));
        assert!(!discard_declined("plugin", instance, RequestId(req.0 + 1), &wait));
        assert!(discard_declined("plugin", instance, req, &wait));
        let (_, next) = reserve("plugin", instance).unwrap();
        drop(next);
        retire_owner("plugin", instance);
    }

    #[test]
    fn orphaned_query_responses_never_reach_ordinary_effects() {
        let mut effects = vec![Effect::Respond { req: RequestId((1u64 << 62) | 91), result: RequestOutcome::Ok(vec![1]) }];
        route("plugin", 1_940_034, &mut effects);
        assert!(effects.is_empty());
    }

}
