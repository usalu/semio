//! 🎞️ The native media of one `OsHost`: the presenter that plays the slots a presented frame carries, the byte transfers and decodes that run off the UI thread, the pointer, key, cut and assistive-technology routes of its transport controls, and the repaint it asks of the windows that show them. See [`super`].

use semio_renderer_wgpu_media_presenter::{DecodedMedia, MediaAccessibility, MediaInput, MediaPointer, NativeMediaFault, NativeMediaHost, UiImageUploads};
use semio_renderer_wgpu_media_slots::PresentedMediaSlot;
use semio_renderer_wgpu_native_platform::native_accessibility::{publish_native_accessibility_windows, NativeAccessibilityWindow};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

const MAXIMUM_FRAME_DELTA_MS: f64 = 250.0;

/// 🏷️ The window id a slot's transport controls announce under.
pub const ACCESSIBILITY_WINDOW_PREFIX: &str = "media.";

#[path = "inbox.rs"]
mod inbox;
use inbox::TransferInbox;

fn current_transfer(current: Option<&Arc<std::sync::atomic::AtomicBool>>, captured: &Arc<std::sync::atomic::AtomicBool>) -> bool {
    !captured.load(Ordering::Relaxed) && current.is_some_and(|current| Arc::ptr_eq(current, captured))
}

fn transfer_window<'a>(resource_is_current: bool, current: Option<&Arc<std::sync::atomic::AtomicBool>>, captured: &Arc<std::sync::atomic::AtomicBool>, window: Option<&'a str>) -> Option<&'a str> {
    if resource_is_current && current_transfer(current, captured) { window } else { None }
}

fn retain_preview_failure<T>(pending: &mut BTreeMap<String, T>, token: String, entry: T) -> bool {
    if !pending.contains_key(&token) && pending.len() >= semio_renderer_wgpu_media_slots::PRESENTED_MEDIA_SLOT_CAPACITY { return false; }
    pending.insert(token, entry);
    true
}

struct PendingPreviewFailure {
    failure: Arc<semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure>,
    acknowledged: bool,
}

const TRANSFER_RUNNING: u8 = 0;
const TRANSFER_SETTLED: u8 = 1;
const TRANSFER_UNCONFIRMED: u8 = 2;

struct StartedTransfer {
    activation: semio_renderer_wgpu_program_bridge::PreviewActivation,
    cancel: Arc<std::sync::atomic::AtomicBool>,
    settled: Arc<std::sync::atomic::AtomicU8>,
}

struct TransferSettlement {
    state: Arc<std::sync::atomic::AtomicU8>,
    confirmed: bool,
}

impl Drop for TransferSettlement {
    fn drop(&mut self) {
        self.state.store(if self.confirmed { TRANSFER_SETTLED } else { TRANSFER_UNCONFIRMED }, Ordering::Release);
        semio_renderer_wgpu_host_base::wake_host();
    }
}

fn transfer_ready_to_start(previous: Option<(&Arc<std::sync::atomic::AtomicBool>, u8)>, current: &Arc<std::sync::atomic::AtomicBool>) -> bool {
    previous.is_none_or(|(cancel, settlement)| !Arc::ptr_eq(cancel, current) && settlement == TRANSFER_SETTLED)
}

fn preview_failure_fallback(locale: Option<&str>) -> &'static str {
    match locale {
        Some("en") => "Could not load the preview.",
        Some("de") => "Die Vorschau konnte nicht geladen werden.",
        _ => "",
    }
}

enum TransferEvent {
    Progress { done: u64, total: u64, detail: String },
    Decoded { decoded: Result<DecodedMedia, NativeMediaFault> },
    Ended { failure: Option<semio_renderer_wgpu_program_bridge::ProgramFault> },
}

fn slot_resource(slot: &PresentedMediaSlot) -> Option<semio_renderer_wgpu_program_bridge::ProgramMediaPlaybackResource> {
    let resource = slot.props.get("resource")?;
    let window_config_generation = match resource.get("windowConfigGeneration") {
        None => None,
        Some(value) => {
            let text = value.as_str()?;
            Some(text.parse::<u64>().ok().filter(|number| number.to_string() == text)?)
        }
    };
    let revision = resource.get("revision")?.as_str()?.parse().ok()?;
    let generation = resource.get("generation")?.as_str()?.parse().ok()?;
    let variant = u32::try_from(resource.get("variant")?.as_u64()?).ok()?;
    if resource.get("appInstanceId")?.as_u64()? != u64::from(slot.app_instance_id)
        || resource.get("parentDocumentId")?.as_str()? != slot.parent_document_id
        || resource.get("controllerId")?.as_str()? != slot.controller_id
        || resource.get("revision")?.as_str()? != slot.props.get("revision")?.as_str()? {
        return None;
    }
    Some(semio_renderer_wgpu_program_bridge::ProgramMediaPlaybackResource {
        instance: slot.app_instance_id,
        port: resource.get("outputPort")?.as_str()?.to_owned(),
        parent_document_id: slot.parent_document_id.clone(),
        revision, generation, variant,
        window_id: window_config_generation.map(|_| slot.window_id.clone()), window_config_generation,
        media_type: slot.props.get("mediaType")?.as_str()?.to_owned(),
    })
}

/// 🏁️ What a routed input did: whether a media control took it, and the cut action JSON (`{windowId, controllerId, action, args}`, the page host's media action) it asks the shell to run.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MediaRoute {
    pub taken: bool,
    pub action: Option<String>,
    /// 🔁️ The event is also the page's (a press focuses the slot node in the engine like any focusable node, so the page's Tab order continues from it).
    pub pass_through: bool,
}

/// 🎛️ Native playback of the media slots of a window.
pub struct NativeMedia {
    host: NativeMediaHost,
    inbox: Arc<Mutex<TransferInbox<TransferEvent>>>,
    preview_failures: BTreeMap<String, PendingPreviewFailure>,
    started: BTreeMap<String, StartedTransfer>,
    owners: BTreeMap<String, (String, String)>,
    resources: BTreeMap<String, semio_renderer_wgpu_program_bridge::ProgramMediaPlaybackResource>,
    windows: BTreeMap<String, String>,
    nodes: Vec<(String, String, u64)>,
    engine_slot: Option<String>,
    backward: bool,
    active: BTreeSet<String>,
    last_seconds: Option<f64>,
}

impl NativeMedia {
    pub fn new() -> Self {
        Self { host: NativeMediaHost::new(true), inbox: Arc::new(Mutex::new(TransferInbox::new(semio_renderer_wgpu_media_slots::PRESENTED_MEDIA_SLOT_CAPACITY))), preview_failures: BTreeMap::new(), started: BTreeMap::new(), owners: BTreeMap::new(), resources: BTreeMap::new(), windows: BTreeMap::new(), nodes: Vec::new(), engine_slot: None, backward: false, active: BTreeSet::new(), last_seconds: None }
    }

    fn drain(&mut self, slots: &[PresentedMediaSlot]) -> BTreeSet<String> {
        let mut dirty = BTreeSet::new();
        let transfers = self.inbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner).drain();
        for (token, transfer) in transfers {
            let Some(window) = transfer_window(self.resources.contains_key(&token), self.host.presenter().cancel_flag(&token).as_ref(), &transfer.cancel, self.windows.get(&token).map(String::as_str)) else { continue };
            dirty.insert(window.to_owned());
            for event in transfer.progress.into_iter().chain(transfer.terminal) {
                match event {
                    TransferEvent::Progress { done, total, detail } => self.host.presenter().transfer_progress(&token, done, total, &detail),
                    TransferEvent::Decoded { decoded } => self.host.finish_decode(&token, decoded),
                    TransferEvent::Ended { failure } => {
                        let slot = slots.iter().find(|slot| slot.token == token);
                        let locale = slot.and_then(|slot| slot.props.get("locale")).and_then(|value| value.as_str());
                        let failed = failure.is_some();
                        if let Some(fault) = failure.filter(semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure::is_app_fault) {
                            if let (Some(slot), Some(resource)) = (slot.filter(|slot| !slot.occluded), self.resources.get(&token)) {
                                let retained = semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure {
                                    window_id: slot.window_id.clone(), controller_id: slot.controller_id.clone(), plugin_id: slot.plugin_id.clone(),
                                    resource: resource.clone(), fault, current: transfer.cancel.clone(),
                                };
                                let inserted = retain_preview_failure(&mut self.preview_failures, token.clone(), PendingPreviewFailure { failure: Arc::new(retained), acknowledged: false });
                                debug_assert!(inserted, "one bounded preview failure per live slot");
                            }
                        }
                        self.host.presenter().transfer_ended(&token, failed.then(|| preview_failure_fallback(locale).to_owned()));
                    }
                }
            }
        }
        dirty
    }

    fn start_transfers(&mut self, slots: &[PresentedMediaSlot]) -> BTreeSet<String> {
        let mut dirty = BTreeSet::new();
        self.started.retain(|token, previous| {
            if !previous.activation.is_live() {
                previous.cancel.store(true, Ordering::Release);
                return false;
            }
            slots.iter().any(|slot| &slot.token == token) || previous.settled.load(Ordering::Acquire) != TRANSFER_SETTLED
        });
        let unresolved: Vec<String> = self.started.iter().filter(|(_, previous)| previous.settled.load(Ordering::Acquire) == TRANSFER_UNCONFIRMED).map(|(token, _)| token.clone()).collect();
        for token in unresolved {
            if self.host.presenter().refuse_retry(&token) {
                if let Some(window) = self.windows.get(&token) { dirty.insert(window.clone()); }
            }
        }
        for token in self.host.awaiting_bytes() {
            let (Some(slot), Some(cancel)) = (slots.iter().find(|slot| slot.token == token), self.host.presenter().cancel_flag(&token)) else { continue };
            let previous = self.started.get(&token).map(|owner| (&owner.cancel, owner.settled.load(Ordering::Acquire)));
            if !transfer_ready_to_start(previous, &cancel) { continue; }
            if !self.started.contains_key(&token) && self.started.len() >= semio_renderer_wgpu_media_slots::PRESENTED_MEDIA_SLOT_CAPACITY { continue; }
            let Some(resource) = slot_resource(slot) else {
                self.host.presenter().transfer_ended(&token, Some("framework.media.transport@1 · resource".to_owned()));
                dirty.insert(slot.window_id.clone());
                continue;
            };
            let Some(activation) = semio_renderer_wgpu_program_bridge::preview_activation(resource.instance) else {
                if self.host.presenter().refuse_retry(&token) { dirty.insert(slot.window_id.clone()); }
                continue;
            };
            let settled = Arc::new(std::sync::atomic::AtomicU8::new(TRANSFER_RUNNING));
            self.started.insert(token.clone(), StartedTransfer { activation, cancel: cancel.clone(), settled: settled.clone() });
            let mut settlement = TransferSettlement { state: settled, confirmed: false };
            let inbox = Arc::clone(&self.inbox);
            semio_renderer_wgpu_host_base::spawn_app_task(async move {

                let push = |event: TransferEvent| {
                    let is_terminal = !matches!(&event, TransferEvent::Progress { .. });
                    let mut inbox = inbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    let wake = inbox.push(&token, &cancel, event, is_terminal);
                    drop(inbox);
                    if wake { semio_renderer_wgpu_host_base::wake_host(); }
                };
                let collected = semio_renderer_wgpu_program_bridge::collect_media_export(
                    &resource,
                    &|| cancel.load(Ordering::Relaxed),
                    &mut |done, total, detail: &str| push(TransferEvent::Progress { done, total, detail: detail.to_owned() }),
                )
                .await;
                settlement.confirmed = collected.as_ref().map_or_else(|fault| !semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure::is_cleanup_unconfirmed(fault), |_| true);
                match collected {
                    Ok(bytes) => {
                        let decoded = semio_renderer_wgpu_media_presenter::load_native_media(&bytes, &mut |done, total| push(TransferEvent::Progress { done, total, detail: String::new() }), &|| cancel.load(Ordering::Relaxed));
                        push(TransferEvent::Decoded { decoded });
                    }
                    Err(error) => push(TransferEvent::Ended { failure: (!cancel.load(Ordering::Relaxed)).then_some(error) }),
                }
            });
        }
        dirty
    }

    /// 📮️ Returns one unacknowledged, still-current app failure for mailbox admission.
    pub fn pending_preview_failure(&mut self) -> Option<Arc<semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure>> {
        self.preview_failures.values().find(|entry| !entry.acknowledged && entry.failure.is_current()).map(|entry| Arc::clone(&entry.failure))
    }

    /// ✅️ Records mailbox admission for the exact transfer while retaining its cancellation authority.
    pub fn acknowledge_preview_failure(&mut self, current: &Arc<std::sync::atomic::AtomicBool>) -> bool {
        if let Some(entry) = self.preview_failures.values_mut().find(|entry| Arc::ptr_eq(&entry.failure.current, current)) {
            entry.acknowledged = true;
            true
        } else {
            false
        }
    }

    fn prune_preview_failures(&mut self, slots: &[PresentedMediaSlot]) {
        let presenter = self.host.presenter();
        self.preview_failures.retain(|token, entry| {
            let failure = &entry.failure;
            let slot = slots.iter().find(|slot| &slot.token == token);
            let valid = slot.is_some_and(|slot| !slot.occluded && slot.window_id == failure.window_id && slot.controller_id == failure.controller_id
                && slot.plugin_id == failure.plugin_id && slot_resource(slot).as_ref() == Some(&failure.resource))
                && current_transfer(presenter.cancel_flag(token).as_ref(), &failure.current);
            if !valid { failure.current.store(true, Ordering::Release); }
            valid
        });
    }

    fn remember(&mut self, slots: &[PresentedMediaSlot]) {
        self.owners = slots.iter().map(|slot| (slot.token.clone(), (slot.window_id.clone(), slot.controller_id.clone()))).collect();
        self.resources = slots.iter().filter_map(|slot| slot_resource(slot).map(|resource| (slot.token.clone(), resource))).collect();
        self.windows = slots.iter().map(|slot| (slot.token.clone(), slot.window_id.clone())).collect();
        self.nodes = slots.iter().map(|slot| (slot.token.clone(), slot.window_id.clone(), slot.node_id.parse().unwrap_or(0))).collect();
    }

    /// 🔦️ The slot whose node holds the page's Tab focus right now, read from the retained engine.
    fn engine_focused_slot(&self) -> Option<String> {
        semio_renderer_wgpu_contracts::UI_ENGINE.with(|cell| {
            let engine = cell.borrow();
            self.nodes.iter().find(|(_, window, node)| engine.focused_document_node(window) == Some(*node)).map(|(token, _, _)| token.clone())
        })
    }

    /// 🔁️ Follows the page's focus into and out of the slots: when the engine's focus lands on a slot node the media focus enters it (first stop, or last when the traversal came backward), unless a press already focused a row there; when it leaves, the media focus is released.
    fn sync_focus(&mut self) {
        if self.nodes.is_empty() {
            self.engine_slot = None;
            self.host.release();
            return;
        }
        let focused = self.engine_focused_slot();
        if focused == self.engine_slot {
            return;
        }
        self.engine_slot = focused.clone();
        match focused {
            Some(token) if self.host.focused_token() != Some(token.as_str()) => {
                self.host.enter(&token, self.backward);
            }
            Some(_) => {}
            None => self.host.release(),
        }
    }

    fn announce(&self) {
        let windows = self
            .host
            .accessibility_nodes()
            .into_iter()
            .map(|(token, nodes)| NativeAccessibilityWindow { window_id: format!("{ACCESSIBILITY_WINDOW_PREFIX}{token}"), window_generation: 0, nodes })
            .collect();
        publish_native_accessibility_windows(windows);
    }

    /// 🖼️ Presents one frame's slots at `now` seconds and answers the windows whose retained paint must run again: those with a slot that plays or loads, so the picture, the position and the progress they draw keep moving.
    pub fn present(&mut self, slots: &[PresentedMediaSlot], now: f64) -> Vec<String> {
        let delta = self.last_seconds.map_or(0.0, |last| ((now - last) * 1000.0).clamp(0.0, MAXIMUM_FRAME_DELTA_MS));
        self.last_seconds = Some(now);
        self.prune_preview_failures(slots);
        self.remember(slots);
        let mut dirty = self.drain(slots);
        self.sync_focus();
        let busy = self.host.present_overlays(slots, delta as u64, &mut UiImageUploads);
        dirty.extend(self.start_transfers(slots));
        self.announce();
        self.active = slots.iter().filter(|slot| self.host.is_active(&slot.token)).map(|slot| slot.token.clone()).collect();
        let mut windows: Vec<String> = if busy { self.active.iter().filter_map(|token| self.windows.get(token).cloned()).collect() } else { Vec::new() };
        dirty.extend(windows.drain(..));
        dirty.into_iter().collect()
    }

    /// 🪟️ Every window that shows a media slot, for a repaint after input changed what the controls draw.
    pub fn windows(&self) -> Vec<String> {
        let mut windows: Vec<String> = self.windows.values().cloned().collect();
        windows.sort();
        windows.dedup();
        windows
    }

    fn route(&self, input: MediaInput) -> MediaRoute {
        match input {
            MediaInput::Ignored => MediaRoute::default(),
            MediaInput::Consumed => MediaRoute { taken: true, ..Default::default() },
            MediaInput::KeepArtifact { token } => {
                let action = self.owners.get(&token).zip(self.resources.get(&token)).map(|((window_id, controller_id), resource)| {
                    let mut args = serde_json::json!({ "windowId": window_id, "parentDocumentId": resource.parent_document_id,
                        "revision": resource.revision.to_string(), "generation": resource.generation.to_string(), "variant": resource.variant });
                    if let Some(generation) = resource.window_config_generation { args["windowConfigGeneration"] = generation.to_string().into(); }
                    serde_json::json!({ "windowId": window_id, "controllerId": controller_id,
                        "action": semio_renderer_wgpu_program_bridge::KEEP_PLAYBACK_ARTIFACT_ACTION_ID, "args": args }).to_string()
                });
                MediaRoute { taken: true, action, pass_through: false }
            }
            MediaInput::Cut { token, request } => {
                let action = self.owners.get(&token).map(|(window_id, controller_id)| {
                    serde_json::json!({ "windowId": window_id, "controllerId": controller_id, "action": request.action_id, "args": { "revision": request.revision, "value": request.value } }).to_string()
                });
                MediaRoute { taken: true, action, pass_through: false }
            }
        }
    }

    /// 🖱️ Routes a pointer press, move or release at logical `(x, y)`.
    pub fn pointer(&mut self, phase: MediaPointer, x: f32, y: f32) -> MediaRoute {
        let input = self.host.pointer(phase, x, y);
        let mut route = self.route(input);
        route.pass_through = route.taken && phase == MediaPointer::Down;
        route
    }

    /// ⌨️ Routes a key to the slot that holds the focus.
    pub fn key(&mut self, key: &str, shift: bool, ctrl: bool, alt: bool, meta: bool) -> MediaRoute {
        let tab = key == "Tab" && !ctrl && !alt && !meta;
        if tab {
            self.backward = shift;
            if self.host.focused_token().is_none() {
                if let Some(token) = self.engine_focused_slot() {
                    if self.host.enter(&token, shift) {
                        self.engine_slot = Some(token);
                        return MediaRoute { taken: true, ..Default::default() };
                    }
                }
            }
        }
        let input = self.host.key(key, shift, ctrl, alt, meta);
        self.route(input)
    }

    /// ♿️ Routes one assistive-technology action on a media window (`window_id` is `media.<slot token>`); a window that is not a media window is not taken.
    pub fn accessibility(&mut self, window_id: &str, key: &str, event: MediaAccessibility) -> MediaRoute {
        let Some(token) = window_id.strip_prefix(ACCESSIBILITY_WINDOW_PREFIX) else { return MediaRoute::default() };
        let input = self.host.accessibility(token, key, event);
        self.route(input)
    }
}

impl Drop for NativeMedia {
    fn drop(&mut self) {
        for entry in self.preview_failures.values() { entry.failure.current.store(true, Ordering::Release); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_waits_for_old_transfer_settlement_before_reusing_token() {
        let old = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let next = Arc::new(std::sync::atomic::AtomicBool::new(false));
        assert!(!transfer_ready_to_start(Some((&old, TRANSFER_RUNNING)), &old));
        assert!(!transfer_ready_to_start(Some((&old, TRANSFER_RUNNING)), &next));
        assert!(transfer_ready_to_start(None, &old));
        assert!(!transfer_ready_to_start(Some((&old, TRANSFER_UNCONFIRMED)), &next));
        assert!(!transfer_ready_to_start(Some((&old, TRANSFER_SETTLED)), &old));
        assert!(transfer_ready_to_start(Some((&old, TRANSFER_SETTLED)), &next));
    }

    #[test]
    fn preview_failure_fallback_uses_the_slot_locale() {
        assert_eq!(preview_failure_fallback(Some("en")), "Could not load the preview.");
        assert_eq!(preview_failure_fallback(Some("de")), "Die Vorschau konnte nicht geladen werden.");
        assert_eq!(preview_failure_fallback(None), "");
    }

    #[test]
    fn mailbox_refusal_retains_failure_and_ack_preserves_cancellation_authority() {
        let current = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let failure = Arc::new(semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure {
            window_id: "listen".into(), controller_id: "controller".into(), plugin_id: "plugin".into(),
            resource: semio_renderer_wgpu_program_bridge::ProgramMediaPlaybackResource {
                instance: 1, port: "playback:out".into(), parent_document_id: "document".into(), revision: 2, generation: 3,
                variant: 0, media_type: "audio/wav".into(), window_id: None, window_config_generation: None,
            },
            fault: semio_renderer_wgpu_program_bridge::ProgramFault::from("failure"), current: current.clone(),
        });
        let mut host = NativeMedia::new();
        host.preview_failures.insert("token".into(), PendingPreviewFailure { failure: failure.clone(), acknowledged: false });
        assert!(Arc::ptr_eq(&host.pending_preview_failure().unwrap(), &failure));
        assert!(Arc::ptr_eq(&host.pending_preview_failure().unwrap(), &failure));
        assert!(host.acknowledge_preview_failure(&current));
        assert!(host.pending_preview_failure().is_none());
        assert!(failure.is_current());
        host.prune_preview_failures(&[]);
        assert!(!failure.is_current());
        assert!(host.preview_failures.is_empty());
    }

    #[test]
    fn pending_preview_failures_are_bounded_and_replace_only_the_same_slot() {
        let mut pending = BTreeMap::new();
        for index in 0..semio_renderer_wgpu_media_slots::PRESENTED_MEDIA_SLOT_CAPACITY {
            assert!(retain_preview_failure(&mut pending, index.to_string(), index));
        }
        assert!(!retain_preview_failure(&mut pending, "overflow".into(), 100));
        assert!(retain_preview_failure(&mut pending, "0".into(), 100));
        assert_eq!(pending.get("0"), Some(&100));
    }

    #[test]
    fn only_a_current_transfer_invalidates_its_window() {
        let captured = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let other = Arc::new(std::sync::atomic::AtomicBool::new(false));
        assert_eq!(transfer_window(true, Some(&captured), &captured, Some("listen")), Some("listen"));
        assert_eq!(transfer_window(false, Some(&captured), &captured, Some("listen")), None);
        assert_eq!(transfer_window(true, Some(&other), &captured, Some("listen")), None);
        assert_eq!(transfer_window(true, Some(&captured), &captured, None), None);
    }

    #[test]
    fn stale_transfer_must_match_the_live_uncancelled_slot() {
        let old = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let replacement = Arc::new(std::sync::atomic::AtomicBool::new(false));
        assert!(current_transfer(Some(&old), &old));
        assert!(!current_transfer(None, &old));
        assert!(!current_transfer(Some(&replacement), &old));
        old.store(true, Ordering::Relaxed);
        assert!(!current_transfer(Some(&old), &old));
    }

    #[test]
    fn acknowledged_preview_failure_is_invalidated_by_same_token_identity_changes() {
        for change in 0..8 {
            let rect = semio_renderer_wgpu_media_slots::PresentedMediaRect { x: 0.0, y: 0.0, width: 400.0, height: 200.0 };
            let mut props = serde_json::json!({
                "revision": "7", "mediaType": "audio/wav", "resource": {
                    "controllerId": "c", "appInstanceId": 3, "parentDocumentId": "room",
                    "outputPort": "playback:out", "revision": "7", "generation": "18", "variant": 1,
                    "windowConfigGeneration": "9"
                }
            });
            let mut slot = PresentedMediaSlot {
                token: "same-token".into(), window_id: "listen".into(), node_id: "1".into(), node_key: "media".into(),
                rect: rect.clone(), clip: rect, paint_order: 0, occluded: false, plugin_id: "plugin".into(),
                controller_id: "c".into(), app_instance_id: 3, parent_document_id: "room".into(),
                props: semio_framework_value::DslValue::from(props.clone()),
            };
            let mut host = NativeMedia::new();
            host.host.present(&[slot.clone()], 0, &mut UiImageUploads);
            let current = host.host.presenter().cancel_flag(&slot.token).expect("presenter slot");
            let failure = Arc::new(semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure {
                window_id: slot.window_id.clone(), controller_id: slot.controller_id.clone(), plugin_id: slot.plugin_id.clone(),
                resource: slot_resource(&slot).expect("resource"), fault: semio_renderer_wgpu_program_bridge::ProgramFault::from("failure"), current: current.clone(),
            });
            host.preview_failures.insert(slot.token.clone(), PendingPreviewFailure { failure: failure.clone(), acknowledged: false });
            host.prune_preview_failures(&[slot.clone()]);
            assert!(failure.is_current(), "unchanged owner {change}");
            assert!(host.acknowledge_preview_failure(&current));
            match change {
                0 => props["resource"]["variant"] = 2.into(),
                1 => props["resource"]["windowConfigGeneration"] = "10".into(),
                2 => { props["revision"] = "8".into(); props["resource"]["revision"] = "8".into(); }
                3 => slot.plugin_id = "other".into(),
                4 => { slot.controller_id = "other".into(); props["resource"]["controllerId"] = "other".into(); }
                5 => { slot.app_instance_id = 4; props["resource"]["appInstanceId"] = 4.into(); }
                6 => slot.window_id = "other".into(),
                _ => slot.occluded = true,
            }
            slot.props = semio_framework_value::DslValue::from(props);
            host.prune_preview_failures(&[slot]);
            assert!(!failure.is_current(), "changed owner {change}");
            assert!(host.preview_failures.is_empty(), "retired owner {change}");
            assert!(host.pending_preview_failure().is_none());
            assert!(!host.acknowledge_preview_failure(&current));
        }
    }

    #[test]
    fn keep_route_uses_the_selected_window_and_resource() {
        let rect = semio_renderer_wgpu_media_slots::PresentedMediaRect { x: 0.0, y: 0.0, width: 400.0, height: 200.0 };
        let slot = PresentedMediaSlot {
            token: "token".into(), window_id: "listen".into(), node_id: "1".into(), node_key: "media".into(),
            rect: rect.clone(), clip: rect, paint_order: 0, occluded: false, plugin_id: "p".into(),
            controller_id: "c".into(), app_instance_id: 3, parent_document_id: "room".into(),
            props: semio_framework_value::DslValue::from(serde_json::json!({
                "revision": "7", "mediaType": "audio/wav", "resource": { "controllerId": "c", "appInstanceId": 3,
                    "parentDocumentId": "room", "outputPort": "playback:out", "revision": "7",
                    "generation": "18", "variant": 65538, "windowConfigGeneration": "18446744073709551615" }
            })),
        };
        let mut host = NativeMedia::new();
        host.remember(&[slot]);
        let route = host.route(MediaInput::KeepArtifact { token: "token".into() });
        let action: serde_json::Value = serde_json::from_str(route.action.as_deref().unwrap()).unwrap();
        assert_eq!(action, serde_json::json!({ "windowId": "listen", "controllerId": "c", "action": "keepPlaybackArtifact",
            "args": { "windowId": "listen", "parentDocumentId": "room", "revision": "7", "generation": "18",
                "variant": 65538, "windowConfigGeneration": "18446744073709551615" } }));
        assert!(host.route(MediaInput::KeepArtifact { token: "foreign".into() }).action.is_none());
    }
}
