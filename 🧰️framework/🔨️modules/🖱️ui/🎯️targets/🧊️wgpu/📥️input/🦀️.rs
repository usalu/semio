// #region input
//! 🖱️ Pointer and keyboard input state for hit testing.

use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_action::{BoundedAction, BoundedActionBatchReservation, BoundedActionFault, BoundedActionQueue, BoundedActionReservation, QueuedActionDescriptor, RetainedStringAction, RetainedStringActionStep, RETAINED_ACTION_STRING_PAGE_BYTES};
use std::rc::Rc;

use std::collections::HashMap;

type TreeDragPayload = HashMap<String, String>;
const HIT_TARGET_CAPACITY: usize = 8_192;
const PENDING_KEY_CAPACITY: usize = 64;
const PENDING_KEY_BYTE_CAPACITY: usize = 4 * 1024;
const DRAG_POINT_CAPACITY: usize = 4_096;
const INPUT_TEXT_PAGE_BYTES: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipboardIntentSource { pub operation: semio_framework_job::OperationId, pub generation: semio_framework_job::Generation, pub epoch: u64 }
pub enum ClipboardIntentRecipient { Write(String), Window(String), Text { slot: u8, generation: u64 }, Ink { slot: u8, generation: u64 }, Canvas, Workspace(WorkspaceClipboardToken) }
pub struct OriginalClipboardIntent { pub source: ClipboardIntentSource, pub recipient: ClipboardIntentRecipient, pub text: Option<String> }

#[path = "📋️workspace-read/🦀️.rs"]
mod workspace_clipboard_read;
pub use workspace_clipboard_read::{WorkspaceClipboardToken, WorkspaceClipboardResult};

struct RetainedInputAction {
    source: RetainedInputActionSource,
    action: RetainedStringAction,
    receipt: Option<semio_ui_action::ActionQueueReceipt>,
    cancel:RetainedInputActionHandle,
}

#[derive(Clone)]
pub struct RetainedInputActionHandle(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl RetainedInputActionHandle {
    pub fn cancel(&self){self.0.store(true,std::sync::atomic::Ordering::Release);}
    fn cancelled(&self)->bool{self.0.load(std::sync::atomic::Ordering::Acquire)}
}

/// 🎟️ Exclusive ownership of a detached retained action; dropping it cancels that claim.
pub struct RetainedStringActionClaim { cancel: Option<RetainedInputActionHandle> }
impl RetainedStringActionClaim {
    /// ⛔️ Cancels only this claim, including after a later owner has claimed the slot.
    pub fn cancel(&self) { if let Some(cancel) = &self.cancel { cancel.cancel(); } }
}
impl Drop for RetainedStringActionClaim {
    fn drop(&mut self) { self.cancel(); }
}

enum RetainedInputActionSource {
    Root(ui_contract::TextRoot),
    Owned(String),
}

impl RetainedInputActionSource {
    fn len(&self) -> usize {
        match self {
            Self::Root(root) => root.len(),
            Self::Owned(value) => value.len(),
        }
    }

    fn copy_page(&self, start: usize) -> Result<String, BoundedActionFault> {
        match self {
            Self::Root(root) => root.copy_page(start, RETAINED_ACTION_STRING_PAGE_BYTES).map_err(|_| BoundedActionFault::Structure),
            Self::Owned(value) => {
                let mut end = start.saturating_add(RETAINED_ACTION_STRING_PAGE_BYTES).min(value.len());
                while !value.is_char_boundary(end) {
                    end = end.checked_sub(1).ok_or(BoundedActionFault::Structure)?;
                }
                value.get(start..end).map(str::to_owned).ok_or(BoundedActionFault::Structure)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct HitTarget<E> {
    pub rect: Rect,
    pub event: Option<E>,
    pub control_id: Option<String>,
    pub kind: HitKind,
    pub drag_axis: Option<DragAxis>,
    pub drag_data: Option<HashMap<String, String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragAxis {
    Horizontal,
    Vertical,
    Both,
    Ring,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeDropPosition {
    Before,
    After,
    Inside,
}

/// 🏷️ The drag payload key under which a draggable tree row publishes the label its drag ghost shows.
pub const TREE_DRAG_GHOST_LABEL_KEY: &str = "application/x-semio-tree-drag-ghost-label";

/// 🖼️ The drag payload key under which a draggable tree row publishes the icon its drag ghost shows.
pub const TREE_DRAG_GHOST_ICON_KEY: &str = "application/x-semio-tree-drag-ghost-icon";

#[derive(Clone, Debug)]
pub struct TreeDragState {
    pub source_id: String,
    pub drag_data: TreeDragPayload,
    pub x: f32,
    pub y: f32,
    pub drop_target_id: Option<String>,
    pub drop_position: TreeDropPosition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitKind {
    Button,
    Toggle,
    Input,
    Select,
    Slider,
    NumberStepper,
    Ring,
    IconSelect,
    TreeItem,
    TreeDragHandle,
    TreeDropTarget,
    PanelTab,
    NavbarItem,
    Window,
    World3d,
    ComponentScene,
    PanelResize,
    DockSplit,
    DockJoinCorner,
    ScrollRegion,
    ScrollThumb,
    ContextMenu,
    DropdownItem,
    Generic,
}

#[derive(Clone, Debug, Default)]
pub struct PointerModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    /// ⌨️ Whether the key event this snapshot rides on is the OS auto-repeat of a held key; always `false` on pointer events.
    pub repeat: bool,
    /// 🔢️ The digit or bracket of the pressed physical key, for chords a layout types another symbol on; `None` on pointer events.
    pub physical: Option<char>,
}

impl PointerModifiers {
    pub fn ctrl_or_meta(&self) -> bool {
        self.ctrl || self.meta
    }
}

#[derive(Clone, Debug, Default)]
pub struct DragState {
    pub active: bool,
    pub button: i16,
    pub start_x: f32,
    pub start_y: f32,
    pub current_x: f32,
    pub current_y: f32,
    pub target_id: Option<String>,
    pub axis: Option<DragAxis>,
    pub kind: Option<HitKind>,
    pub points: Vec<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyAction {
    Char(String),
    Backspace,
    Delete,
    Enter,
    Escape,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    PageUp,
    PageDown,
    Function(u8),
    Tab,
    Space(bool),
    /// ☰ The dedicated context-menu key of a keyboard (the secondary-click trigger without a pointer); `Shift+F10` is the same request spelled as [`KeyAction::Function`].
    ContextMenu,
}

struct FixedKeyQueue {
    slots: Box<[Option<KeyAction>; PENDING_KEY_CAPACITY]>,
    head: usize,
    len: usize,
    bytes: usize,
}

impl Default for FixedKeyQueue {
    fn default() -> Self {
        Self { slots: Box::new(std::array::from_fn(|_| None)), head: 0, len: 0, bytes: 0 }
    }
}

impl FixedKeyQueue {
    fn key_bytes(key: &KeyAction) -> usize {
        match key {
            KeyAction::Char(value) => value.len(),
            _ => 0,
        }
    }

    fn push_back(&mut self, key: KeyAction) -> Result<(), KeyAction> {
        let bytes = Self::key_bytes(&key);
        if self.len == PENDING_KEY_CAPACITY || bytes > PENDING_KEY_BYTE_CAPACITY || self.bytes.checked_add(bytes).is_none_or(|next| next > PENDING_KEY_BYTE_CAPACITY) {
            return Err(key);
        }
        let index = (self.head + self.len) % PENDING_KEY_CAPACITY;
        self.slots[index] = Some(key);
        self.len += 1;
        self.bytes += bytes;
        Ok(())
    }

    fn push_front(&mut self, key: KeyAction) -> Result<(), KeyAction> {
        let bytes = Self::key_bytes(&key);
        if self.len == PENDING_KEY_CAPACITY || bytes > PENDING_KEY_BYTE_CAPACITY || self.bytes.checked_add(bytes).is_none_or(|next| next > PENDING_KEY_BYTE_CAPACITY) {
            return Err(key);
        }
        self.head = (self.head + PENDING_KEY_CAPACITY - 1) % PENDING_KEY_CAPACITY;
        self.slots[self.head] = Some(key);
        self.len += 1;
        self.bytes += bytes;
        Ok(())
    }

    fn pop_front(&mut self) -> Option<KeyAction> {
        if self.len == 0 {
            return None;
        }
        let key = self.slots[self.head].take();
        self.head = (self.head + 1) % PENDING_KEY_CAPACITY;
        self.len -= 1;
        if let Some(key) = key.as_ref() {
            self.bytes -= Self::key_bytes(key);
        }
        key
    }

    fn pop_back(&mut self) -> Option<KeyAction> {
        if self.len == 0 {
            return None;
        }
        let index = (self.head + self.len - 1) % PENDING_KEY_CAPACITY;
        let key = self.slots[index].take();
        self.len -= 1;
        if let Some(key) = key.as_ref() {
            self.bytes -= Self::key_bytes(key);
        }
        key
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// 🎯️ The pointer's hit authority, double-buffered. `resolved` is the LAST COMPLETE frame's
/// registry and the only buffer `hit_at` ever scans; `staging` is the one a frame build in progress
/// retires entry by entry and then re-mints. A build therefore never empties what the pointer reads,
/// and a pointer event landing at any point inside a build resolves the last complete registry
/// instead of a half-drained one.
///
/// 🩸️ One buffer meant the frame build's bounded retirement (one entry per boundary step,
/// `FrameBuildPhase::InputFrame`) drained the SAME vector `hit_at` resolved against. Measured on
/// `http://127.0.0.1:6118/?plugin=generation3d&mode=generate`, 2026-09-14: a move answered
/// `targets=42 hit=Some((TreeItem, "…add-generation"))` and the press 295 ms later, with the pointer
/// never moving, answered `targets=0 hit=None` — so `addGeneration` dispatched nothing and roughly
/// every second real click on a retained row was lost (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️wgpu-end-to-end-verification-2026-09-14.md` §D).
///
/// ⚖️ Retirement stays bounded: `retire_step` drops exactly one entry per call, and the two buffers
/// swap on `publish`, so the frame that completes hands its predecessor's entries to the next
/// frame's retirement rather than freeing a whole registry in one step.
pub struct HitRegistry<E> {
    staging: Vec<HitTarget<E>>,
    resolved: Vec<HitTarget<E>>,
    generation: u64,
}

impl<E> Default for HitRegistry<E> {
    fn default() -> Self {
        Self { staging: Vec::with_capacity(HIT_TARGET_CAPACITY), resolved: Vec::with_capacity(HIT_TARGET_CAPACITY), generation: 0 }
    }
}

impl<E> HitRegistry<E> {
    fn register(&mut self, target: HitTarget<E>) -> bool {
        if self.staging.len() == HIT_TARGET_CAPACITY {
            return false;
        }
        self.staging.push(target);
        true
    }

    fn resolve(&self, x: f32, y: f32) -> Option<&HitTarget<E>> {
        self.resolved.iter().rev().find(|target| target.rect.contains(x, y))
    }

    fn publish(&mut self) -> u64 {
        std::mem::swap(&mut self.staging, &mut self.resolved);
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    fn retire_step(&mut self) -> bool {
        self.staging.pop().is_some()
    }

    fn close_step(&mut self) -> bool {
        self.staging.pop().is_some() || self.resolved.pop().is_some()
    }

    fn is_empty(&self) -> bool {
        self.staging.is_empty() && self.resolved.is_empty()
    }
}

pub struct InputState<E> {
    pub original_clipboard_source: Option<ClipboardIntentSource>,
    pub original_clipboard_intents: [Option<OriginalClipboardIntent>; 32],
    workspace_clipboard_read: Option<workspace_clipboard_read::WorkspaceClipboardRead>,
    workspace_clipboard_generation: u64,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub pointer_down: bool,
    pub pointer_button: i16,
    pub wheel_delta: f32,
    pub modifiers: PointerModifiers,
    pub drag: DragState,
    pub hovered_id: Option<String>,
    pub focused_id: Option<String>,
    pub text_buffer: ui_contract::TextEditAuthority,
    text_view: String,
    text_view_start: usize,
    pub text_projection_pending: bool,
    text_fault: Option<ui_contract::TextEditFault>,
    action_fault: Option<BoundedActionFault>,
    pub cursor_pos: usize,
    hits: HitRegistry<E>,
    pub pending_actions: BoundedActionQueue,
    retained_action: Option<RetainedInputAction>,
    retained_claim: Option<RetainedInputAction>,
    pending_keys: FixedKeyQueue,
    pub right_click_pos: Option<(f32, f32)>,
}

impl<E> Default for InputState<E> {
    fn default() -> Self {
        Self {
            original_clipboard_source: None,
            original_clipboard_intents: std::array::from_fn(|_| None),
            workspace_clipboard_read: None,
            workspace_clipboard_generation: 0,
            pointer_x: 0.0,
            pointer_y: 0.0,
            pointer_down: false,
            pointer_button: 0,
            wheel_delta: 0.0,
            modifiers: PointerModifiers::default(),
            drag: DragState::default(),
            hovered_id: None,
            focused_id: None,
            text_buffer: ui_contract::TextEditAuthority::default(),
            text_view: String::new(),
            text_view_start: 0,
            text_projection_pending: false,
            text_fault: None,
            action_fault: None,
            cursor_pos: 0,
            hits: HitRegistry::default(),
            pending_actions: BoundedActionQueue::default(),
            retained_action: None,
            retained_claim: None,
            pending_keys: FixedKeyQueue::default(),
            right_click_pos: None,
        }
    }
}

impl<E: Clone> InputState<E> {
    pub fn bind_original_clipboard_dispatch(&mut self, cx: &mut semio_framework_job::StepContext<'_>, epoch: u64) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if epoch == 0 || !cx.original_source_epoch().is_some_and(|incoming| incoming >= epoch) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "clipboard dispatch requires its original admitted causal epoch").into()); }
        let _ = cx.original_source_parent()?;
        let bytes = std::mem::size_of::<ClipboardIntentSource>();
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_copy_bytes < bytes || cx.retained_grant().maximum_depth == 0 { return Ok(false); }
        self.original_clipboard_source = Some(ClipboardIntentSource { operation: cx.operation(), generation: cx.generation(), epoch });
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_bytes: bytes, ..Default::default() })?;
        Ok(true)
    }

    pub fn original_clipboard_has_capacity(&self) -> bool { self.original_clipboard_intents.iter().any(Option::is_none) }

    pub fn retain_original_clipboard_intent(&mut self, recipient: ClipboardIntentRecipient, text: Option<String>) -> Result<(), (ClipboardIntentRecipient, Option<String>)> {
        let Some(source) = self.original_clipboard_source else { return Err((recipient, text)); };
        let Some(slot) = self.original_clipboard_intents.iter_mut().find(|slot| slot.is_none()) else { return Err((recipient, text)); };
        *slot = Some(OriginalClipboardIntent { source, recipient, text });
        Ok(())
    }
    /// 🎨️ Mints one entry into the registry the CURRENT frame build is assembling. It becomes
    /// resolvable only at `publish_hits`, so a half-walked chrome pass never answers a pointer.
    pub fn register_hit(&mut self, target: HitTarget<E>) {
        if !self.hits.register(target) {
            self.text_fault = Some(ui_contract::TextEditFault::ItemCredits);
        }
    }

    /// 🏁️ Promotes the frame build's freshly minted registry to the pointer's authority and hands
    /// the outgoing one to the next build's retirement. Answers the new generation stamp.
    pub fn publish_hits(&mut self) -> u64 {
        self.hits.publish()
    }

    /// ♻️ Retires exactly ONE entry of the registry the previous build left behind — the bounded
    /// step `FrameBuildPhase::InputFrame` drives. Answers `false` once nothing is left to retire.
    pub fn retire_hit_step(&mut self) -> bool {
        self.hits.retire_step()
    }

    /// 🔚️ The last COMPLETE frame's registry — what `hit_at` scans, and what a host reports.
    pub fn hits(&self) -> &[HitTarget<E>] {
        &self.hits.resolved
    }

    /// 🏗️ What the frame build in progress has minted so far. Never resolvable: a walk that is still
    /// running has not laid out everything the pointer could land on.
    pub fn staged_hits(&self) -> &[HitTarget<E>] {
        &self.hits.staging
    }

    /// 🔢️ How many complete registries the pointer authority has published.
    pub fn hit_generation(&self) -> u64 {
        self.hits.generation
    }

    pub fn hit_at(&self, x: f32, y: f32) -> Option<&HitTarget<E>> {
        self.hits.resolve(x, y)
    }

    /// 📍️ Identifies the winning hit in the last complete frame's ordered registry.
    pub fn hit_index_at(&self, x: f32, y: f32) -> Option<usize> {
        self.hits.resolved.iter().rposition(|target| target.rect.contains(x, y))
    }

    pub fn update_hover(&mut self, x: f32, y: f32) {
        self.pointer_x = x;
        self.pointer_y = y;
        self.hovered_id = self.hit_at(x, y).and_then(|hit| hit.control_id.clone());
    }

    pub fn begin_drag(&mut self, x: f32, y: f32, button: i16, target_id: Option<String>, axis: Option<DragAxis>, kind: Option<HitKind>) {
        let mut points = Vec::with_capacity(DRAG_POINT_CAPACITY);
        points.push([x, y]);
        self.drag = DragState { active: true, button, start_x: x, start_y: y, current_x: x, current_y: y, target_id, axis, kind, points };
    }

    pub fn update_drag(&mut self, x: f32, y: f32) {
        if self.drag.active {
            self.drag.current_x = x;
            self.drag.current_y = y;
            if self.drag.points.len() == DRAG_POINT_CAPACITY {
                if let Some(last) = self.drag.points.last_mut() {
                    *last = [x, y];
                }
            } else {
                self.drag.points.push([x, y]);
            }
        }
    }

    pub fn end_drag(&mut self) -> DragState {
        let drag = self.drag.clone();
        self.drag = DragState::default();
        drag
    }

    pub fn reserve_ordered_owned_string_action(&mut self, descriptor: ActionDescriptor, argument: String, source: String) -> Result<semio_ui_action::OwnedStringActionClaim, BoundedActionFault> {
        self.pending_actions.reserve_owned_string(descriptor, argument, source)
    }

    /// 🧾️ Reserves an ordered owned action and its local completion receipt.
    pub fn reserve_ordered_owned_string_action_with_receipt(&mut self, descriptor: ActionDescriptor, argument: String, source: String, receipt: Option<semio_ui_action::ActionQueueReceipt>) -> Result<semio_ui_action::OwnedStringActionClaim, BoundedActionFault> {
        self.pending_actions.reserve_owned_string_with_receipt(descriptor, argument, source, receipt)
    }

    pub fn publish_ordered_owned_string_action(&mut self, claim: semio_ui_action::OwnedStringActionClaim) -> Result<(), BoundedActionFault> {
        self.pending_actions.publish_owned_string(claim)
    }

    pub fn cancel_ordered_owned_string_action(&mut self, claim: semio_ui_action::OwnedStringActionClaim) -> Result<(), BoundedActionFault> {
        self.pending_actions.cancel_owned_string(claim)
    }

    pub fn action_front_kind(&self) -> semio_ui_action::ActionQueueFront { self.pending_actions.front_kind() }

    /// 🚦️ Reports a FIFO head after observing any pending input fault.
    pub fn take_action_front_kind_step(&mut self) -> Result<semio_ui_action::ActionQueueFront, BoundedActionFault> {
        if let Some(fault) = self.action_fault.take() { return Err(fault); }
        Ok(self.pending_actions.front_kind())
    }

    /// 🔔️ A ready FIFO head can advance without another input event.
    pub fn queued_action_runnable(&self) -> bool { matches!(self.pending_actions.front_kind(), semio_ui_action::ActionQueueFront::Flat | semio_ui_action::ActionQueueFront::Owned) }

    pub fn front_owned_action_bytes(&self) -> Option<usize> { self.pending_actions.front_owned_bytes() }

    pub fn take_owned_action_step(&mut self) -> Option<QueuedActionDescriptor> { self.pending_actions.pop_owned_front() }

    pub fn take_action_step(&mut self) -> Result<Option<BoundedAction>, BoundedActionFault> {
        if let Some(fault) = self.action_fault.take() {
            return Err(fault);
        }
        Ok(self.pending_actions.pop_front())
    }

    pub fn take_action_batch_len_step(&mut self) -> Result<Option<usize>, BoundedActionFault> {
        if let Some(fault) = self.action_fault.take() {
            return Err(fault);
        }
        self.pending_actions.front_batch_len()
    }

    #[cfg(test)]
    pub fn drain_events(&mut self) -> Vec<ActionDescriptor> {
        let mut events = Vec::new();
        while let Some(action) = self.take_action_step().expect("action authority live") {
            events.push(action.into_descriptor().expect("bounded action materializes"));
        }
        events
    }

    pub fn take_key_step(&mut self) -> Option<KeyAction> {
        self.pending_keys.pop_front()
    }

    pub fn reserve_action<'a>(&'a mut self, controller_id: &str, action: &str, byte_credits: usize) -> Result<BoundedActionReservation<'a>, BoundedActionFault> {
        self.pending_actions.reserve(controller_id, action, byte_credits)
    }

    /// 🚦️ Orders and de-duplicates one fired intent by its per-surface `seq` before anything is
    /// reserved — the host-side half of the admission React's runtime applies to a `UiIntent`. A
    /// caller that holds the live document passes its revision through
    /// [`crate::wgpu::BoundedActionQueue::admit_intent`] instead, which also refuses a stale one.
    pub fn admit_intent(&mut self, intent: &semio_ui_action::UiIntentCommand) -> semio_ui_action::UiIntentAdmission {
        self.pending_actions.admit_intent_seq(intent)
    }

    pub fn reserve_actions(&mut self, item_credits: usize, byte_credits: usize) -> Result<BoundedActionBatchReservation<'_>, BoundedActionFault> {
        self.pending_actions.reserve_batch(item_credits, byte_credits)
    }

    pub fn claim_action(&mut self, byte_credits: usize) -> Result<semio_ui_action::BoundedActionClaim, BoundedActionFault> {
        self.pending_actions.claim(byte_credits)
    }

    pub fn claim_actions(&mut self, byte_credits: &[usize]) -> Result<semio_ui_action::BoundedActionClaimBatch, BoundedActionFault> {
        self.pending_actions.claim_batch(byte_credits)
    }

    pub fn reserve_claimed_action<'a>(&'a mut self, claim: semio_ui_action::BoundedActionClaim, controller_id: &str, action: &str) -> Result<semio_ui_action::BoundedClaimedActionReservation<'a>, BoundedActionFault> {
        self.pending_actions.reserve_claimed(claim, controller_id, action)
    }

    pub fn draft_claimed_action(&self, claim: semio_ui_action::BoundedActionClaim, controller_id: &str, action: &str) -> Result<semio_ui_action::BoundedClaimedActionDraft, BoundedActionFault> {
        self.pending_actions.draft_claimed(claim, controller_id, action)
    }

    pub fn publish_prepared_claimed_action(&mut self, prepared: semio_ui_action::PreparedClaimedAction) -> Result<(), BoundedActionFault> {
        self.pending_actions.publish_prepared_claimed(prepared)
    }

    pub fn publish_prepared_claimed_actions(&mut self, prepared: semio_ui_action::PreparedClaimedActionBatch) -> Result<(), BoundedActionFault> {
        self.pending_actions.publish_prepared_claimed_batch(prepared)
    }

    pub fn release_action_claim(&mut self, claim: semio_ui_action::BoundedActionClaim) -> Result<(), BoundedActionFault> {
        self.pending_actions.release_claim(claim)
    }

    pub fn publish_action(&mut self, controller_id: &str, action: &str, byte_credits: usize, build: impl FnOnce(&mut semio_ui_action::BoundedActionBuilder, &str) -> Result<(), BoundedActionFault>) -> Result<(), BoundedActionFault> {
        let text_view = self.text_view.as_str();
        let mut reservation = self.pending_actions.reserve(controller_id, action, byte_credits)?;
        build(reservation.builder(), text_view)?;
        reservation.publish()
    }

    fn discard_cancelled_retained_claim(&mut self) {
        if self.retained_claim.as_ref().is_some_and(|claim| claim.cancel.cancelled()) { self.retained_claim = None; }
    }

    /// 🎟️ Reserves and owns one scalar action without making it visible to the frame pump.
    pub fn claim_retained_string_action_owned(&mut self, descriptor: ActionDescriptor, argument: String, source: String) -> Result<RetainedStringActionClaim, BoundedActionFault> {
        self.discard_cancelled_retained_claim();
        if self.retained_action.is_some() || self.retained_claim.is_some() { return Err(BoundedActionFault::ItemCredits); }
        let action = RetainedStringAction::new(descriptor, argument, source.len())?;
        let cancel = RetainedInputActionHandle(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
        self.retained_claim = Some(RetainedInputAction { source: RetainedInputActionSource::Owned(source), action, receipt: None, cancel: cancel.clone() });
        Ok(RetainedStringActionClaim { cancel: Some(cancel) })
    }

    /// 📤️ Activates the exact detached claim after its owner commits.
    pub fn publish_retained_string_action_claim(&mut self, mut claim: RetainedStringActionClaim) -> Result<(), BoundedActionFault> {
        let Some(token) = claim.cancel.as_ref() else { return Err(BoundedActionFault::Structure) };
        if token.cancelled() || self.retained_action.is_some() || !self.retained_claim.as_ref().is_some_and(|held| std::sync::Arc::ptr_eq(&held.cancel.0, &token.0)) {
            return Err(BoundedActionFault::Structure);
        }
        let retained = self.retained_claim.take().ok_or(BoundedActionFault::Structure)?;
        claim.cancel = None;
        self.retained_action = Some(retained);
        Ok(())
    }

    /// 📦️ Starts one large scalar action from the immutable paged text root without flattening it.
    pub fn begin_retained_text_action(&mut self, descriptor: ActionDescriptor, argument: String) -> Result<(), BoundedActionFault> {
        self.discard_cancelled_retained_claim();
        if self.retained_action.is_some() || self.retained_claim.is_some() {
            return Err(BoundedActionFault::ItemCredits);
        }
        let source = RetainedInputActionSource::Root(self.text_buffer.root().clone());
        let action = RetainedStringAction::new(descriptor, argument, source.len())?;
        self.retained_action = Some(RetainedInputAction { source, action, receipt: None, cancel:RetainedInputActionHandle(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))) });
        Ok(())
    }

    pub fn begin_retained_string_action_owned(&mut self, descriptor: ActionDescriptor, argument: String, source: String) -> Result<(), BoundedActionFault> {
        self.begin_retained_string_action_owned_with_receipt(descriptor, argument, source, None)
    }

    /// 🧾️ Stages one complete string and preserves its locally addressed input receipt.
    pub fn begin_retained_string_action_owned_with_receipt(&mut self, descriptor: ActionDescriptor, argument: String, source: String, receipt: Option<semio_ui_action::ActionQueueReceipt>) -> Result<(), BoundedActionFault> {
        self.discard_cancelled_retained_claim();
        if self.retained_action.is_some() || self.retained_claim.is_some() {
            return Err(BoundedActionFault::ItemCredits);
        }
        let action = RetainedStringAction::new(descriptor, argument, source.len())?;
        self.retained_action = Some(RetainedInputAction { source: RetainedInputActionSource::Owned(source), action, receipt, cancel:RetainedInputActionHandle(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))) });
        Ok(())
    }

    /// 📄 Copies at most one retained payload page and yields the complete atomic action once.
    pub fn drive_retained_action_step(&mut self) -> Result<Option<QueuedActionDescriptor>, BoundedActionFault> {
        self.discard_cancelled_retained_claim();
        if self.retained_action.as_ref().is_some_and(|retained|retained.cancel.cancelled()){self.retained_action=None;return Ok(None);}
        let Some(retained) = self.retained_action.as_mut() else { return Ok(None) };
        let page = retained.source.copy_page(retained.action.copied_bytes())?;
        if retained.action.push_page(&page)? == RetainedStringActionStep::Complete {
            let retained = self.retained_action.take().ok_or(BoundedActionFault::Structure)?;
            if retained.cancel.cancelled(){return Ok(None);}
            return retained.action.finish(retained.receipt).map(Some);
        }
        Ok(None)
    }

    pub fn retained_action_pending(&self) -> bool {
        self.retained_action.is_some()
    }

    /// 🚦️ Reports a runnable action or a live detached claim occupying the single retained slot.
    pub fn retained_action_slot_busy(&self) -> bool {
        self.retained_action.is_some() || self.retained_claim.as_ref().is_some_and(|claim| !claim.cancel.cancelled())
    }

    pub fn retained_action_handle(&self)->Option<RetainedInputActionHandle>{self.retained_action.as_ref().map(|retained|retained.cancel.clone())}
    pub fn retained_action_progress(&self,handle:&RetainedInputActionHandle)->Option<(usize,usize)>{self.retained_action.as_ref().filter(|retained|std::sync::Arc::ptr_eq(&retained.cancel.0,&handle.0)&&!handle.cancelled()).map(|retained|(retained.action.copied_bytes(),retained.action.total_bytes()))}

    pub fn cancel_retained_action(&mut self) -> bool {
        self.retained_action.take().is_some()
    }

    pub fn record_action_fault(&mut self, fault: BoundedActionFault) {
        self.action_fault = Some(fault);
        self.text_fault = Some(match fault {
            BoundedActionFault::ByteCredits | BoundedActionFault::StringCredits => ui_contract::TextEditFault::ByteCredits,
            _ => ui_contract::TextEditFault::ItemCredits,
        });
    }

    pub fn queue_key(&mut self, action: KeyAction) -> Result<(), KeyAction> {
        if let Err(action) = self.pending_keys.push_back(action) {
            self.text_fault = Some(ui_contract::TextEditFault::ItemCredits);
            return Err(action);
        }
        Ok(())
    }

    pub fn retry_key(&mut self, action: KeyAction) -> Result<(), KeyAction> {
        self.pending_keys.push_front(action)
    }

    pub fn focus_input_owned(&mut self, id: String, value: String) {
        if id.len() > 1024 {
            self.text_fault = Some(ui_contract::TextEditFault::ItemCredits);
            return;
        }
        let replacement = if value.len() <= INPUT_TEXT_PAGE_BYTES {
            self.text_buffer.replace_owned(value)
        } else {
            let result = (|| {
                let token = self.text_buffer.begin(self.text_buffer.generation(), value.len(), 0, self.text_buffer.root().len())?;
                let mut start = 0usize;
                while start < value.len() {
                    let mut end = start.saturating_add(INPUT_TEXT_PAGE_BYTES).min(value.len());
                    while !value.is_char_boundary(end) {
                        end -= 1;
                    }
                    self.text_buffer.push(token, value[start..end].to_owned())?;
                    start = end;
                }
                self.text_buffer.commit(token)
            })();
            result
        };
        if let Err(fault) = replacement {
            self.text_fault = Some(fault);
            return;
        }
        self.focused_id = Some(id);
        self.reset_text_view();
    }

    pub fn focus_id_owned(&mut self, id: String) {
        if id.len() > 1024 {
            self.text_fault = Some(ui_contract::TextEditFault::ItemCredits);
            return;
        }
        if let Err(fault) = self.text_buffer.replace_owned(String::new()) {
            self.text_fault = Some(fault);
            return;
        }
        self.focused_id = Some(id);
        self.reset_text_view();
    }

    fn reset_text_view(&mut self) {
        self.text_view.clear();
        self.text_view_start = 0;
        self.cursor_pos = 0;
    }

    pub fn blur_input(&mut self) {
        self.focused_id = None;
        self.text_fault = self.text_buffer.replace_owned(String::new()).err();
        self.reset_text_view();
    }

    pub fn insert_char(&mut self, ch: char) {
        if self.cursor_pos <= self.text_buffer.len() {
            let _ = self.text_buffer.enqueue_owned(self.text_buffer.generation(), ch.to_string(), self.cursor_pos, self.cursor_pos);
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            if let Ok(start) = self.text_buffer.root().previous_boundary(self.cursor_pos) {
                let _ = self.text_buffer.enqueue_owned(self.text_buffer.generation(), String::new(), start, self.cursor_pos);
            }
        }
    }

    pub fn delete_forward(&mut self) {
        if self.cursor_pos < self.text_buffer.len() {
            if let Ok(end) = self.text_buffer.root().next_boundary(self.cursor_pos) {
                let _ = self.text_buffer.enqueue_owned(self.text_buffer.generation(), String::new(), self.cursor_pos, end);
            }
        }
    }

    pub fn move_cursor(&mut self, delta: i32) {
        if delta < 0 {
            self.cursor_pos = self.text_buffer.root().previous_boundary(self.cursor_pos).unwrap_or(self.cursor_pos);
        } else if delta > 0 {
            self.cursor_pos = self.text_buffer.root().next_boundary(self.cursor_pos).unwrap_or(self.cursor_pos);
        }
    }

    pub fn drive_text_step(&mut self) -> Result<bool, ui_contract::TextEditFault> {
        if let Some(fault) = self.text_fault.take() {
            return Err(fault);
        }
        if self.text_projection_pending {
            if let Some(view) = self.text_buffer.step_projection(1)? {
                self.text_view = view;
                self.text_projection_pending = false;
            }
            return Ok(true);
        }
        match self.text_buffer.step(self.text_buffer.generation(), 1, false)? {
            ui_contract::TextEditProgress::Published { caret } => {
                self.cursor_pos = caret;
                let start = self.text_buffer.root().boundary_at_or_before(self.cursor_pos.saturating_sub(2048))?;
                self.text_buffer.start_projection(start, 4096)?;
                self.text_view_start = start;
                self.text_projection_pending = true;
                Ok(true)
            }
            ui_contract::TextEditProgress::Idle => Ok(false),
            _ => Ok(true),
        }
    }

    pub fn text_view(&self) -> &str {
        &self.text_view
    }

    pub fn text_view_cursor(&self) -> usize {
        self.cursor_pos.saturating_sub(self.text_view_start).min(self.text_view.len())
    }

    pub fn close_step(&mut self) -> Result<bool, ui_contract::TextEditFault> {
        self.close_step_with_receipt(|_| {})
    }

    pub fn close_step_with_receipt(&mut self, on_receipt: impl FnOnce(semio_ui_action::ActionQueueReceipt)) -> Result<bool, ui_contract::TextEditFault> {
        if self.workspace_clipboard_read.is_some() { return Ok(false); }
        if self.hits.close_step() {
            return Ok(false);
        }
        if let Some(action) = self.pending_actions.pop_back() {
            if let Some(receipt) = action.receipt() {
                on_receipt(receipt);
            }
            return Ok(false);
        }
        if let Some(action) = self.pending_actions.pop_owned_back() {
            if let Some(receipt) = action.receipt { on_receipt(receipt); }
            return Ok(false);
        }
        if let Some(action) = self.retained_action.take() {
            if let Some(receipt) = action.receipt { on_receipt(receipt); }
            return Ok(false);
        }
        if let Some(claim) = self.retained_claim.take() {
            claim.cancel.cancel();
            return Ok(false);
        }
        if !self.pending_actions.close_claim_step() {
            return Ok(false);
        }
        if self.pending_keys.pop_back().is_some() {
            return Ok(false);
        }
        if self.drag.points.pop().is_some() {
            return Ok(false);
        }
        if self.drag.target_id.take().is_some() || self.hovered_id.take().is_some() {
            return Ok(false);
        }
        if self.focused_id.take().is_some() {
            return Ok(false);
        }
        if !self.text_view.is_empty() {
            self.text_view.clear();
            return Ok(false);
        }
        self.text_projection_pending = false;
        self.text_fault = None;
        self.action_fault = None;
        self.text_buffer.close_step(1)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.hits.is_empty()
            && self.workspace_clipboard_read.is_none()
            && self.pending_actions.is_empty()
            && self.retained_action.is_none()
            && self.retained_claim.is_none()
            && self.pending_keys.is_empty()
            && self.drag.points.is_empty()
            && self.drag.target_id.is_none()
            && self.hovered_id.is_none()
            && self.focused_id.is_none()
            && self.text_view.is_empty()
            && !self.text_projection_pending
            && self.action_fault.is_none()
            && self.text_buffer.terminal_is_empty()
    }
}

#[derive(Clone)]
pub struct PointerCallbacks {
    pub on_move: Rc<dyn Fn(f32, f32, bool, i16, PointerModifiers)>,
    pub on_button: Rc<dyn Fn(f32, f32, bool, i16, PointerModifiers)>,
    pub on_wheel: Rc<dyn Fn(f32, f32, f32, PointerModifiers)>,
    pub on_key: Rc<dyn Fn(KeyAction, PointerModifiers)>,
    pub on_context_menu: Rc<dyn Fn(f32, f32)>,
}



// #endregion input
