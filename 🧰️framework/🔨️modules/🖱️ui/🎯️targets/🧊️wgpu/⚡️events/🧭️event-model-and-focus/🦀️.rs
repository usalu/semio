//! 🧭️ Event model and focus: the pointer, accessibility and IME events, the hit test with the tree item lookup, the capture state and the focus ring. See [`super`].

use std::collections::BTreeMap;

use semio_ui_arena::NodeId;
use semio_ui_declaration::ui::{UiNode, UiState, UiTreeItemNode, UiTreeSectionNode};
use semio_ui_retained_tree::tree::{EditState, Node, NodeFlags, NodeKey, UiTree};
use semio_ui_theme::geometry::Rect;
use semio_ui_wgpu_events_commit::{commits_on_blur, edit_commit_action, edit_refusal, editable_value, press_cancel, press_release, row_rename_action, FiredAction};
use semio_ui_wgpu_layout::layout::{tree_section_header_band, tree_section_header_height, TreeRowMetrics};
use semio_ui_wgpu_light::tree_roving::{tree_roving_stop, TreeNavRow};


// #region events
//#region 🔖️UiEvent
/// 🖱️ Mouse button identity for `UiEvent::{PointerDown,PointerUp}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
}

/// ⌨️ Modifier keys held during a keyboard OR pointer event. A minimal fresh type rather than reusing
/// `input::PointerModifiers`, so this module stays decoupled from the region it conceptually
/// replaces (see module doc comment).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// 📥️ Input events the host feeds into `EventRouter::dispatch`.
///
/// 🖱️ The POINTER variants carry `modifiers` for the same reason the key variants do: React reads
/// `event.shiftKey`/`ctrlKey`/`metaKey`/`altKey` off the DOM `PointerEvent` itself
/// (`⚙️VirtualFileSystem/🟦️.tsx:520-521`'s `additiveKey`/`rangeKey`, `marqueeModeFromModifiers` in
/// `🖱️ui/🎯️targets/⚛️react/🟦️.tsx:900`), so every merge-mode-from-modifiers decision downstream is a
/// property of the press, not of some separately tracked keyboard state.
///
/// 🩸️ They used to carry none, and the whole modifier half of selection was structurally
/// unreachable through this router: `UiCommand::Scene` handed the surface handlers an event with no
/// modifier field at all, so `vfs_selection_for_click(…, false, false)` was the only call that could
/// ever be written and shift-extend/ctrl-toggle could not be expressed on ANY list surface
/// (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, `📓️audit-w14-scenes-residual.md` C1).
#[derive(Clone, Debug, PartialEq)]
pub enum UiEvent {
    PointerCancel,
    PointerLeave,
    PointerDown {
        x: f32,
        y: f32,
        button: PointerButton,
        modifiers: EventModifiers,
    },
    PointerUp {
        x: f32,
        y: f32,
        button: PointerButton,
        modifiers: EventModifiers,
    },
    PointerMove {
        x: f32,
        y: f32,
        modifiers: EventModifiers,
    },
    Scroll {
        x: f32,
        y: f32,
        delta_x: f32,
        delta_y: f32,
        modifiers: EventModifiers,
    },
    KeyDown {
        key: String,
        modifiers: EventModifiers,
    },
    KeyUp {
        key: String,
        modifiers: EventModifiers,
    },
    TextInput {
        text: String,
    },
    /// 📋️ Host-delivered clipboard text in response to a `UiCommand::ClipboardPasteRequested` (the
    /// actual OS clipboard read is a `host`-region/renderer-integration concern; this is just the
    /// inbound half of the round trip). Routed identically to `TextInput`: inserted at the focused
    /// `EditState`'s caret, replacing any selection.
    Paste {
        text: String,
    },
    /// 🈶️ IME composition lifecycle for the focused editable node. Shapes `EditState::composition`
    /// is ready to receive; actually wiring winit's `Ime` events (native) or a hidden DOM input
    /// (web) to *produce* these is later `host`-region work, out of scope here.
    Ime(ImeEvent),
}

#[derive(Clone, Debug, PartialEq)]
pub enum AccessibilityUiEvent {
    Focus,
    Blur,
    Activate,
    Value(String),
}

/// 🪜️ One IME composition step — see `UiEvent::Ime`.
#[derive(Clone, Debug, PartialEq)]
pub enum ImeEvent {
    Start,
    /// 🔺️ `cursor` is the IME's own preedit-relative cursor, informational only (not routed into
    /// `EditState::caret` — the composition is still uncommitted).
    Update {
        text: String,
        cursor: usize,
    },
    /// ✔️ Finalizes the composition: clears `EditState::composition` and inserts `text` at the caret
    /// exactly like `TextInput`.
    Commit {
        text: String,
    },
    Cancel,
}
//#endregion 🔖️UiEvent

//#region 🔖️HitTest
/// 🧪️ Reverse-paint-order hit test from `root`: `paint::paint_stack` walks first_child→last_child
/// (parent background first, then children in that order, each drawn over the last), so the
/// topmost node at any point is the *last*-painted one — this walk visits children last-first to
/// match. Overlay-flagged (`NodeFlags::OVERLAY`) children are tested before normal siblings at
/// every level, so a popup always wins over base content underneath it. `CLIPS_CHILDREN` prunes
/// early: a point outside that node's own bounds skips testing its children entirely, even if a
/// child's own (unclipped) rect would nominally contain the point. `HIT_TRANSPARENT` nodes are
/// skipped for the match itself (their children are still tested — pass-through). Returns the
/// deepest/topmost matching node.
pub fn hit_test(tree: &UiTree, root: NodeId, x: f32, y: f32) -> Option<NodeId> {
    hit_test_node(tree, root, 0.0, 0.0, x, y, false, None)
}

/// 🪟️ An OPEN floating overlay is tested at the placement it was painted at, never at its in-flow
/// position — one origin rule shared with the retained paint/hit walk (`UiTree::overlay_origins`).
pub fn hit_test_node(tree: &UiTree, id: NodeId, origin_x: f32, origin_y: f32, x: f32, y: f32, reversed: bool, tree_metrics: Option<&TreeRowMetrics>) -> Option<NodeId> {
    let node = tree.node(id)?;
    let layout = tree.accepted_layout(id)?;
    let (origin_x, origin_y) = tree.overlay_walk_origin(id).unwrap_or((origin_x, origin_y));
    let abs_x = origin_x + layout.x;
    let abs_y = origin_y + layout.y;
    let inside = Rect::new(abs_x, abs_y, layout.width, layout.height).contains(x, y);
    if node.flags.contains(NodeFlags::CLIPS_CHILDREN) && !inside {
        return None;
    }
    let mut overlays: Vec<NodeId> = Vec::new();
    let mut normal: Vec<NodeId> = Vec::new();
    if tree.disclosure_open(id).unwrap_or(true) {
        for child in tree.children(id) {
            match tree.node(child) {
                Some(child_node) if child_node.flags.contains(NodeFlags::OVERLAY) => overlays.push(child),
                _ => normal.push(child),
            }
        }
    }
    for child in overlays.into_iter().rev().chain(normal.into_iter().rev()) {
        if tree.scrolling_table_clip(id, child, (origin_x, origin_y)).is_some_and(|clip| !clip.contains(x, y)) { continue; }
        if tree.table_cell_clip(id, child, (origin_x, origin_y)).is_some_and(|clip| !clip.contains(x, y)) { continue; }
        let (child_x, child_y) = tree.child_walk_origin_for(id, child, (origin_x, origin_y))?;
        if let Some(hit) = hit_test_node(tree, child, child_x, child_y, x, y, reversed, tree_metrics) {
            return Some(hit);
        }
    }
    let inside_self = if tree.disclosure_is_interactive(id) { disclosure_header_band(tree, id, Rect::new(abs_x, abs_y, layout.width, layout.height), reversed, tree_metrics).contains(x, y) } else { inside };
    let is_plain_container = is_plain_stack_container(tree, id, node);
    if inside_self && !node.flags.contains(NodeFlags::HIT_TRANSPARENT) && !is_plain_container {
        Some(id)
    } else {
        None
    }
}

fn disclosure_header_band(tree: &UiTree, id: NodeId, rect: Rect, reversed: bool, tree_metrics: Option<&TreeRowMetrics>) -> Rect {
    let tree_section = tree.node(id).and_then(|node| Some((tree.node(node.parent?)?, &node.key))).and_then(|(parent, key)| match (&parent.spec.0, key) {
        (UiNode::Tree(owner), NodeKey::Explicit(key)) => owner.sections.iter().find(|section| &section.id == key),
        _ => None,
    });
    let scoped_metrics = tree_metrics.map(|metrics| semio_ui_wgpu_mounted_layout::retained_tree_row_metrics(tree, id, metrics));
    match (tree_section, scoped_metrics.as_ref()) {
        (Some(section), Some(metrics)) => tree_section_header_band(rect, tree_section_header_height(section, metrics), reversed),
        (None, Some(metrics)) if tree.authored_tree_item(id).is_some() => tree_section_header_band(rect, metrics.row_height, reversed),
        _ if matches!(tree.node(id).map(|node| &node.spec.0), Some(UiNode::Section(_))) => Rect::new(rect.x, rect.y, rect.w, semio_ui_wgpu_mounted_layout::retained_section_title_height(tree, id).min(rect.h)),
        _ => Rect::new(rect.x, rect.y, rect.w, scoped_metrics.map_or(0.0, |metrics| metrics.row_height).min(rect.h)),
    }
}

/// 🥞️🌳️ W2 wiring: a `Stack` (`node.spec.0`) stops being a plain pass-through container the moment
/// it carries `activate`/`drop_action` of its own, or is a registered `NodeFlags::DRAG_SOURCE`
/// (`paint::sync_interactive_state` keeps that flag synced with `Tree` rows' `draggable` field, and
/// `dispatch`'s `PointerDown` handling can only ever register a drag payload on a node that's
/// actually reachable as a hit-test target in the first place — see `find_tree_item_spec`'s own
/// caller in `dispatch`). ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM W3a: a `Tree`
/// row's per-item `hover_action`/`unhover_action` exception is deleted — hover on a tree row is now
/// dispatched through the row's `UiTreeNode.interaction_domain` binding (`interactionHover`),
/// never an ad hoc per-item action. A tree or table row carrying Row-placed actions is a target too:
/// its action slots resolve in `EventRouter::pointer_row_action`.
fn is_plain_stack_container(tree: &UiTree, id: NodeId, node: &Node) -> bool {
    let UiNode::Stack(stack) = &node.spec.0 else { return false };
    stack.activate.is_none()
        && stack.drop_action.is_none()
        && !node.flags.contains(NodeFlags::DRAG_SOURCE)
        && !node.flags.contains(NodeFlags::DROP_TARGET)
        && !node.flags.contains(NodeFlags::SCROLLABLE)
        && !tree.disclosure_is_interactive(id)
        && tree_row_owner(tree, id).is_none()
        && semio_ui_wgpu_mounted_layout::document_table_row(tree, id).is_none()
        && !tree.authored_tree_item(id).and_then(|item| item.actions.as_deref()).is_some_and(|actions| actions.iter().any(|action| action.placement() == semio_ui_declaration::ui::UiTreeActionPlacement::Row))
}

//#region 🔖️TreeItemLookup
/// 🌳️ Re-derives a `Tree` row's *original* `UiTreeItemNode` spec — `draggable`/`drag_data`, fields
/// `UiStackNode` (the row's synthesized retained shape, see
/// `reconcile::children_of`'s `Tree` arm) has no room for at all — by walking up from `row` to the
/// nearest ancestor `UiNode::Tree` and searching its still-fully-intact spec (`reconcile` never
/// drops fields, only clones them into `WidgetSpec` — see that module's own doc comment) for the
/// item whose `id` matches this row's own stable key (`NodeKey::Explicit(item.id)`, exactly what
/// `reconcile::tree_item_row` keys the row with). `None` for anything that isn't a keyed descendant
/// of a `Tree` (ordinary `Stack`s, a `Tree`'s section rows, which are keyed by `section.id` instead).
pub fn find_tree_item_spec(tree: &UiTree, row: NodeId) -> Option<&UiTreeItemNode> {
    if !matches!(tree.node(row)?.spec.0, UiNode::Stack(_)) {
        return None;
    }
    let NodeKey::Explicit(row_id) = &tree.node(row)?.key else { return None };
    let mut ancestor = tree.node(row)?.parent;
    while let Some(candidate) = ancestor {
        let candidate_node = tree.node(candidate)?;
        if let UiNode::Tree(tree_node) = &candidate_node.spec.0 {
            return find_item_in_sections(&tree_node.sections, row_id);
        }
        ancestor = candidate_node.parent;
    }
    None
}

fn find_item_in_sections<'a>(sections: &'a [UiTreeSectionNode], id: &str) -> Option<&'a UiTreeItemNode> {
    sections.iter().find_map(|section| find_item_in_items(&section.items, id))
}

fn find_item_in_items<'a>(items: &'a [UiTreeItemNode], id: &str) -> Option<&'a UiTreeItemNode> {
    for item in items {
        if item.id == id {
            return Some(item);
        }
        if let Some(nested) = &item.items {
            if let Some(found) = find_item_in_items(nested, id) {
                return Some(found);
            }
        }
    }
    None
}
//#endregion 🔖️TreeItemLookup

/// 📐️ Uses the same scroll and overlay placement as the retained paint walk.
pub fn node_abs_rect(tree: &UiTree, id: NodeId) -> Option<Rect> {
    tree.absolute_rect(id)
}

/// 📎️ Tests a placed subtree in window coordinates, including open overlays outside ancestor clips.
pub fn hit_test_subtree(tree: &UiTree, subtree_root: NodeId, x: f32, y: f32) -> Option<NodeId> {
    let rect = tree.absolute_rect(subtree_root)?;
    let layout = tree.accepted_layout(subtree_root)?;
    hit_test_node(tree, subtree_root, rect.x - layout.x, rect.y - layout.y, x, y, false, None)
}
//#endregion 🔖️HitTest

//#region 🔖️Capture
/// ↕️ Which axis a `CaptureKind::ScrollThumb` drag maps pointer delta onto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAxis {
    Horizontal,
    Vertical,
}

/// 🫳️ What kind of interaction currently holds pointer capture. A coarser-grained, retained-mode
/// replacement for the old `input::DragState`/`TreeDragState` pair. `Drag` is a generic
/// `DragSession` (see 🔖️DragDrop below) promoted from `Press` once pointer movement past a small
/// threshold is observed on a node with a registered `DragPayload`. `ScrollThumb` is a scrollbar
/// thumb (painted by `paint`, registered via `EventRouter::register_scroll_thumb`) dragging its
/// owning `NodeFlags::SCROLLABLE` node's `WidgetState::scroll_offset` along one axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureKind {
    Press,
    Drag,
    ScrollThumb(ScrollAxis),
}

/// 🔒️ Once a node captures, subsequent pointer-move/up events route directly to it regardless of
/// what's actually under the pointer, until released on `PointerUp` (or explicit `release`).
#[derive(Clone, Copy, Debug, Default)]
pub struct CaptureState {
    pub target: Option<(u64, NodeId, CaptureKind)>,
}

impl CaptureState {
    pub fn release(&mut self, pointer_id: u64) -> Option<(NodeId, CaptureKind)> {
        if !self.target.is_some_and(|(owner, _, _)| owner == pointer_id) {
            return None;
        }
        self.target.take().map(|(_, node, kind)| (node, kind))
    }

    pub fn release_any(&mut self) -> Option<(NodeId, CaptureKind)> {
        self.target.take().map(|(_, node, kind)| (node, kind))
    }
}
//#endregion 🔖️Capture

//#region 🔖️Focus
/// 🔄️ Which `UiNode` variants participate in Tab-order focus cycling — every interactive kind but `Ring`, whose React twin is an unfocusable SVG.
fn is_focusable(node: &UiNode) -> bool {
    (is_interactive_kind(node) && !matches!(node, UiNode::Ring(_)) || is_media_transport_slot(node) || is_keyboard_surface(node) || semio_ui_wgpu_events_commit::is_point_plot(node)) && node.presence().state != UiState::Disabled
}

/// ⌨️ A paint-2d surface owns a keyboard of its own (tools, handles, Tab, Escape), so a press or Tab focuses it.
fn is_keyboard_surface(node: &UiNode) -> bool {
    matches!(node, UiNode::ComponentScene(scene) if scene.paint_2d.is_some())
}

/// 🎞️ The reserved media transport slot: one Tab stop of the page, as the browser overlay's controls are reached in DOM order; the host that paints its rows takes the focus from there.
fn is_media_transport_slot(node: &UiNode) -> bool {
    matches!(node, UiNode::ExternalSlot(slot) if slot.body_key == semio_ui_retained_tree::reconcile::MEDIA_TRANSPORT_EXTENSION_ID)
}

fn is_interactive_kind(node: &UiNode) -> bool {
    matches!(node, UiNode::Input(_) | UiNode::Button(_) | UiNode::Select(_) | UiNode::Toggle(_) | UiNode::Slider(_) | UiNode::NumberStepper(_) | UiNode::Ring(_))
}

/// 📦️ The node as a box of the state tree: interactive when it is a control, an activatable stack or an interactive disclosure, disabled by its own presence.
pub fn node_state_box(tree: &UiTree, id: NodeId) -> Option<semio_ui_border_presentation::BoxStateInput<NodeId>> {
    let node = tree.node(id)?;
    let interactive = is_interactive_kind(&node.spec.0) || matches!(&node.spec.0, UiNode::Stack(stack) if stack.activate.is_some()) || tree.disclosure_is_interactive(id);
    let hover_within = matches!(&node.spec.0, UiNode::OverviewCard(_));
    Some(semio_ui_border_presentation::BoxStateInput { id, parent: node.parent, interactive, hover_within, disabled: node.spec.0.presence().state == UiState::Disabled, marks: semio_ui_border_presentation::BoxStateMarks::NONE })
}

pub fn node_is_focusable(tree: &UiTree, id: NodeId) -> bool {
    tree.node(id).is_some_and(|node| (is_focusable(&node.spec.0) || tree.disclosure_is_interactive(id) || tree_row_owner(tree, id).is_some()) && node.spec.0.presence().state != UiState::Disabled)
}

/// 🌳️ Whether `id` is a tab stop: every focusable node but a tree row, of which only the tree's roving stop is — one Tab stop per tree, as React's `applyRovingTabindexV1` leaves it.
fn is_tab_stop(tree: &UiTree, id: NodeId, roving: &BTreeMap<NodeId, String>, stops: &mut BTreeMap<NodeId, Option<NodeId>>) -> bool {
    let Some(owner) = tree_row_owner(tree, id) else { return true };
    *stops.entry(owner).or_insert_with(|| FocusState::roving_stop(tree, owner, roving)) == Some(id)
}

fn collect_focusable(tree: &UiTree, id: NodeId, roving: &BTreeMap<NodeId, String>, stops: &mut BTreeMap<NodeId, Option<NodeId>>, out: &mut Vec<NodeId>) {
    if let Some(_node) = tree.node(id) {
        if node_is_focusable(tree, id) && is_tab_stop(tree, id, roving, stops) {
            out.push(id);
        }
    }
    if !tree.disclosure_open(id).unwrap_or(true) {
        return;
    }
    for child in tree.children(id) {
        collect_focusable(tree, child, roving, stops, out);
    }
}

/// 🔦️ Currently-focused node plus a lazily-rebuilt document-order Tab cycle over focusable nodes.
pub struct FocusState {
    pub focused: Option<NodeId>,
    pub tab_order: Vec<NodeId>,
    /// 🎯️ Per mounted `Tree`, the key of the row that last held focus — its roving tab stop while it stays reachable.
    pub tree_roving: BTreeMap<NodeId, String>,
    /// ⚓️ Per mounted `Tree`, the key of the row a range selection extends from.
    pub tree_anchor: BTreeMap<NodeId, String>,
    /// 📊️ Per mounted table, the logical cell where pointer range selection began.
    pub table_anchor: BTreeMap<NodeId, (u32, u32)>,
}

impl FocusState {
    pub fn new() -> Self {
        Self { focused: None, tab_order: Vec::new(), tree_roving: BTreeMap::new(), tree_anchor: BTreeMap::new(), table_anchor: BTreeMap::new() }
    }

    /// 🎯️ Sets/clears focus, flipping `NodeFlags::FOCUSED` on the old and new targets and marking
    /// both `DIRTY_PAINT` (a focus ring likely needs repainting) via `UiTree::mark_dirty`. A no-operation
    /// (no flag churn) when `node` already matches the current focus. Also owns `EditState`'s
    /// lifecycle: blurring a node clears its `WidgetState::edit` (the buffer relinquishes control,
    /// so the node's declarative `value` governs again on the next `apply_tree`); focusing a
    /// editable node for the first time seeds `edit` from that declarative `value` with the caret
    /// at the end — see `tree::WidgetState`'s own doc comment for why reconcile never clobbers this.
    ///
    /// 🎬️ Returns the BLURRED node — its id alongside its commit action — when that node commits on
    /// blur (`commits_on_blur` — React's `commitOnBlur`), so the caller can address the intent at the
    /// node that actually fired it rather than at whatever now holds focus. Losing focus is the only
    /// moment such a node's typed value is ever dispatched, and this is the one place blur happens.
    pub fn set_focus(&mut self, tree: &mut UiTree, node: Option<NodeId>, focus_visible: bool) -> Option<(NodeId, FiredAction)> {
        if self.focused == node {
            return None;
        }
        let mut committed = None;
        if let Some(previous) = self.focused {
            if let Some(previous_node) = tree.node_mut(previous) {
                previous_node.flags.set(NodeFlags::FOCUSED, false);
                previous_node.flags.set(NodeFlags::FOCUS_VISIBLE, false);
                previous_node.state.caret_visible = false;
                previous_node.state.slider_readout_click_at = None;
                if previous_node.state.plot.dragging() {
                    previous_node.state.plot.cancel();
                }
                let refusal = if matches!(previous_node.spec.0, UiNode::Slider(_)) { previous_node.state.number_refusal.clone() } else { edit_refusal(previous_node) };
                previous_node.state.number_refusal = refusal.clone();
                if refusal.is_some() && matches!(&previous_node.spec.0, UiNode::Input(input) if input.commit.as_deref() == Some(ui_contract::UI_EXPECTED_VALUE_COMMIT)) { previous_node.state.edit = None; }
                let submitted = std::mem::take(&mut previous_node.state.submitted_edit);
                let buffer = if refusal.is_some() { None } else { previous_node.state.edit.take() };
                let press = matches!(previous_node.spec.0, UiNode::Input(_) | UiNode::NumberStepper(_) | UiNode::ExternalSlot(_)).then(|| previous_node.state.scrub_gesture.take()).flatten();
                let offered = previous_node.state.scrub_offered.take();
                if matches!(previous_node.spec.0, UiNode::Stack(_)) {
                    committed = buffer.as_ref().and_then(|edit| row_rename_action(previous_node, &edit.text)).map(|fired| (previous, fired));
                } else if let Some(edit) = buffer.as_ref().filter(|_| commits_on_blur(&previous_node.spec.0)) {
                    if !submitted {
                        committed = edit_commit_action(previous_node, &edit.text).map(|fired| (previous, fired));
                    }
                } else if let Some(gesture) = press {
                    let value = buffer.and_then(|edit| edit_commit_action(previous_node, &edit.text)).and_then(|mut fired| fired.input.take()).or(offered);
                    committed = match value {
                        Some(value) => press_release(&previous_node.spec.0, gesture, value),
                        None => press_cancel(&previous_node.spec.0, gesture, "blur"),
                    }
                    .map(|fired| (previous, fired));
                }
                previous_node.state.expected_edit_value = None;
                previous_node.state.expected_submitted_value = None;
            }
            tree.mark_dirty(previous, NodeFlags::DIRTY_PAINT);
        }
        if let Some(next) = node {
            if let (Some(owner), Some(item)) = (tree_row_owner(tree, next), tree.authored_tree_item(next)) {
                let key = item.id.clone();
                self.tree_roving.insert(owner, key);
            }
            if let Some(next_node) = tree.node_mut(next) {
                next_node.state.expected_submitted_value = None;
                semio_ui_wgpu_events_commit::capture_expected_edit_value(next_node);
                next_node.flags.set(NodeFlags::FOCUSED, true);
                next_node.flags.set(NodeFlags::FOCUS_VISIBLE, focus_visible);
                if next_node.state.edit.is_none() {
                    next_node.state.submitted_edit = matches!(&next_node.spec.0, UiNode::Input(input) if (input.input_kind == "number" && commits_on_blur(&next_node.spec.0)) || input.commit.as_deref() == Some(ui_contract::UI_EXPECTED_VALUE_COMMIT));
                    if let Some(value) = editable_value(&next_node.spec.0) {
                        let value = next_node.state.date_display.clone().filter(|_| matches!(&next_node.spec.0, UiNode::Input(input) if input.input_kind == "date")).unwrap_or(value);
                        let caret = value.len();
                        next_node.state.edit = Some(EditState { text: value.to_string(), caret, anchor: caret, composition: None, scroll_x: 0.0 });
                    }
                }
                next_node.state.caret_visible = next_node.state.edit.is_some();
            }
            tree.mark_dirty(next, NodeFlags::DIRTY_PAINT);
        }
        self.focused = node;
        committed
    }

    pub fn clear_focus(&mut self, tree: &mut UiTree) -> Option<(NodeId, FiredAction)> {
        self.set_focus(tree, None, false)
    }

    fn rebuild_tab_order(&mut self, tree: &UiTree, root: NodeId) {
        self.tab_order.clear();
        collect_focusable(tree, root, &self.tree_roving, &mut BTreeMap::new(), &mut self.tab_order);
    }

    /// 🥇️ The first tab stop under `root`, what an opening Dialog or Popover moves focus to.
    pub fn first_tab_stop(&mut self, tree: &UiTree, root: NodeId) -> Option<NodeId> {
        self.rebuild_tab_order(tree, root);
        self.tab_order.first().copied()
    }

    pub fn focus_next(&mut self, tree: &mut UiTree, root: NodeId) -> Option<(NodeId, FiredAction)> {
        self.rebuild_tab_order(tree, root);
        if self.tab_order.is_empty() {
            return self.set_focus(tree, None, true);
        }
        let next_index = match self.focused.and_then(|id| self.tab_order.iter().position(|&candidate| candidate == id)) {
            Some(index) => (index + 1) % self.tab_order.len(),
            None => 0,
        };
        self.set_focus(tree, Some(self.tab_order[next_index]), true)
    }

    pub fn focus_prev(&mut self, tree: &mut UiTree, root: NodeId) -> Option<(NodeId, FiredAction)> {
        self.rebuild_tab_order(tree, root);
        if self.tab_order.is_empty() {
            return self.set_focus(tree, None, true);
        }
        let previous_index = match self.focused.and_then(|id| self.tab_order.iter().position(|&candidate| candidate == id)) {
            Some(index) => (index + self.tab_order.len() - 1) % self.tab_order.len(),
            None => self.tab_order.len() - 1,
        };
        self.set_focus(tree, Some(self.tab_order[previous_index]), true)
    }
}
//#endregion 🔖️Focus
//#region 🔖️TreeRows
pub const TREE_NAV_ROW_CAP: usize = 4096;

pub const TREE_NAV_DEPTH_CAP: usize = 64;

/// 🌳️ The mounted `Tree` that owns `id` when `id` is one of its item rows and the tree is not a document table.
pub fn tree_row_owner(tree: &UiTree, id: NodeId) -> Option<NodeId> {
    tree.authored_tree_item(id)?;
    let owner = semio_ui_wgpu_mounted_layout::owning_tree_node(tree, id)?;
    semio_ui_wgpu_mounted_layout::document_table(tree, owner).is_none().then_some(owner)
}

fn collect_visible_rows(tree: &UiTree, parent: NodeId, depth: usize, out: &mut Vec<(NodeId, TreeNavRow)>) {
    if depth >= TREE_NAV_DEPTH_CAP {
        return;
    }
    for child in tree.children(parent) {
        let Some(item) = tree.authored_tree_item(child) else { continue };
        if !item.presence.visible() || out.len() >= TREE_NAV_ROW_CAP {
            continue;
        }
        let expanded = if tree.disclosure_is_interactive(child) { tree.disclosure_open(child) } else { None };
        out.push((child, TreeNavRow { id: item.id.clone(), level: tree.tree_item_depth(child).unwrap_or(depth + 1), expanded, label: item.label.as_str().to_owned() }));
        if expanded == Some(true) {
            collect_visible_rows(tree, child, depth + 1, out);
        }
    }
}

/// 🌳️ The rows of `owner` a keyboard can reach, in order: the items of every open section, descending only into open rows.
pub fn tree_visible_rows(tree: &UiTree, owner: NodeId) -> Vec<(NodeId, TreeNavRow)> {
    let mut rows = Vec::new();
    for section in tree.children(owner) {
        if tree.authored_tree_section(section).is_some() && tree.disclosure_open(section).unwrap_or(true) {
            collect_visible_rows(tree, section, 0, &mut rows);
        }
    }
    rows
}


impl FocusState {
    /// 🎯️ The row of `owner` that is its one tab stop: the remembered focus while it is still reachable, else the first selected row, else the first row.
    pub fn roving_stop(tree: &UiTree, owner: NodeId, roving: &BTreeMap<NodeId, String>) -> Option<NodeId> {
        let rows = tree_visible_rows(tree, owner);
        let nav: Vec<TreeNavRow> = rows.iter().map(|(_, row)| row.clone()).collect();
        let selected: Vec<String> = rows.iter().filter(|(id, _)| tree.authored_tree_item(*id).is_some_and(|item| item.presence.selected)).map(|(_, row)| row.id.clone()).collect();
        tree_roving_stop(&nav, roving.get(&owner).map(String::as_str), &selected).map(|index| rows[index].0)
    }
}

//#endregion 🔖️TreeRows

//#region 🔖️TextKey
/// 🧬️ The contract kind a retained input's kind name spells (`reconcile::input_kind`).
fn text_input_kind(kind: &str) -> ui_contract::InputKind {
    match kind {
        "longText" => ui_contract::InputKind::LongText,
        "number" => ui_contract::InputKind::Number,
        "date" => ui_contract::InputKind::Date,
        "color" => ui_contract::InputKind::Color,
        "file" => ui_contract::InputKind::File,
        "email" => ui_contract::InputKind::Email,
        "url" => ui_contract::InputKind::Url,
        "tel" => ui_contract::InputKind::Tel,
        "time" => ui_contract::InputKind::Time,
        "dateTime" => ui_contract::InputKind::DateTime,
        _ => ui_contract::InputKind::Text,
    }
}

/// 🖊️ What the shared text keyboard law (`ui_contract::text_input_key`, pinned by `🧫️text-controls`) makes of `key` on a
/// retained text field of `kind`: `primary` is Ctrl or ⌘. `None` for a key that is not the field's.
pub fn text_field_key(kind: &str, key: &str, modifiers: EventModifiers) -> Option<ui_contract::TextInputKeyAction> {
    let key = match key {
        "Enter" | "NumpadEnter" => ui_contract::TextInputKey::Enter,
        "Escape" => ui_contract::TextInputKey::Escape,
        _ => return None,
    };
    ui_contract::text_input_key(text_input_kind(kind), key, ui_contract::TextInputModifiers { primary: modifiers.ctrl || modifiers.meta, shift: modifiers.shift, alt: modifiers.alt })
}

//#endregion 🔖️TextKey
// #endregion events
