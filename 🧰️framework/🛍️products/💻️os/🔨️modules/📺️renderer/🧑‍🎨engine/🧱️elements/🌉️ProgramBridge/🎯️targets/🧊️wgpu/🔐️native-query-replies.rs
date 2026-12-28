//! 🔐 Correlates native actor query replies without taking unrelated host effects.

use semio_framework::kernel::{Effect, RequestId, RequestOutcome};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, task::{Context, Poll, Waker}};

const MAXIMUM_PENDING: usize = 128;
const MAXIMUM_REPLY: usize = 2048;
type Key = (String, u32, u64);
#[derive(Default)]
struct Slot { reply: Option<Result<RequestOutcome, &'static str>>, cancelled: bool, waker: Option<Waker> }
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
    let sequence = next_sequence(&NEXT)?;
    let id = (1u64 << 62) | sequence;
    let key = (plugin.to_owned(), instance, id);
    let slot = Arc::new(Mutex::new(Slot::default()));
    pending.insert(key.clone(), Arc::clone(&slot));
    Ok((RequestId(id), NativeQueryWait { slot, complete: false }))
}

/// 🔎 Refuses a batch containing a response owned by any other host request.
pub fn responses_owned(plugin: &str, instance: u32, effects: &[Effect]) -> bool {
    let pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut seen = std::collections::BTreeSet::new();
    effects.iter().all(|effect| match effect {
        Effect::Respond { req, .. } => seen.insert(req.0) && pending.contains_key(&(plugin.to_owned(), instance, req.0)),
        _ => true,
    })
}

/// 📬 Removes only registered exact responses; all unrelated effects retain their order and ownership.
pub fn route(plugin: &str, instance: u32, effects: &mut Vec<Effect>) {
    let mut kept = Vec::with_capacity(effects.len());
    for effect in std::mem::take(effects) {
        match effect {
            Effect::Respond { req, result } => {
                let key = (plugin.to_owned(), instance, req.0);
                let slot = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&key);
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
                } else { kept.push(Effect::Respond { req, result }); }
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
    fn request_sequence_refuses_before_leaving_its_partition() {
        let counter = AtomicU64::new((1u64 << 62) - 2);
        assert_eq!(next_sequence(&counter), Ok((1u64 << 62) - 2));
        assert_eq!(next_sequence(&counter), Err("native-query.exhausted"));
        assert_eq!(next_sequence(&counter), Err("native-query.exhausted"));
    }
}
