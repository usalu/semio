//! 🆔️ Surface ids and registry: the node graph engine and sync cache, the engine surface, the close page helpers, the surface id, token, identity, snapshot and freshness and the surface registry. See [`super`].

use super::*;
use flow::infinite::board::schema::dag_input::DagChannelDirection;

//#region Registry
pub enum NodeGraphEngine {
    Dag(GraphHost),
    Flow(FlowHost),
}

#[derive(Default)]
pub struct FlowPortAddresses(Vec<FlowPortAddress>);

struct FlowPortAddress {
    widget: String,
    port: String,
    semantic: String,
    direction: DagChannelDirection,
}

impl FlowPortAddresses {
    pub fn sync(&mut self, nodes: &[semio_ui_declaration::ui::NodeGraphNodeRecord]) -> bool {
        use DagChannelDirection::{In, Out};
        let entries = || nodes.iter().flat_map(|node| {
            [(In, &node.inputs), (Out, &node.outputs)].into_iter().flat_map(move |(direction, ports)| {
                ports.iter().map(move |port| (node.id.as_str(), port.code.as_deref().unwrap_or(&port.id), port.id.as_str(), direction))
            })
        });
        if entries().eq(self.0.iter().map(|entry| (entry.widget.as_str(), entry.port.as_str(), entry.semantic.as_str(), entry.direction))) {
            return false;
        }
        self.0 = entries().map(|(widget, port, semantic, direction)| FlowPortAddress { widget: widget.to_owned(), port: port.to_owned(), semantic: semantic.to_owned(), direction }).collect();
        true
    }

    pub fn semantic(&self, widget: &str, port: &str, direction: DagChannelDirection) -> Option<&str> {
        self.0.iter().find(|entry| entry.widget == widget && entry.port == port && entry.direction == direction).map(|entry| entry.semantic.as_str())
    }

    pub fn raw(&self, widget: &str, semantic: &str) -> Option<(&str, DagChannelDirection)> {
        self.0.iter().find(|entry| entry.widget == widget && entry.semantic == semantic).map(|entry| (entry.port.as_str(), entry.direction))
    }

    pub(super) fn close_step(&mut self) -> bool {
        let Some(entry) = self.0.last_mut() else { return false };
        retire_string_page(&mut entry.widget) || retire_string_page(&mut entry.port) || retire_string_page(&mut entry.semantic) || self.0.pop().is_some()
    }

    pub(super) fn is_empty(&self) -> bool { self.0.is_empty() }
}

/// 🛬️ One eased camera move under way: the shared shift, when it began and the camera it last set, so that any other
/// camera change ends it.
pub struct NodeGraphViewMove {
    pub shift: infinite_canvas::directed_dag::DagViewShift,
    pub started_ms: f64,
    pub at: [f64; 3],
    pub over: bool,
}

#[derive(Default)]
pub struct NodeGraphSyncCache {
    pub window_id: Option<EngineSurfaceId>,
    pub snapshot_json: Option<String>,
    pub selection: Option<Vec<String>>,
    pub selection_granularity: Option<&'static str>,
    pub flow_ports: FlowPortAddresses,
    pub preview_off_json: Option<String>,
    pub computing_json: Option<String>,
    pub status_json: Option<String>,
    pub eval_json: Option<String>,
    pub lod_json: Option<String>,
    pub viewport: Option<semio_os_kernel::Viewport2d>,
    pub viewport_pixels: Option<(u32, u32)>,
    pub operator_ids: Option<Vec<String>>,
    pub hover: Option<(String, String, String)>,
    pub hover_port_ids: Vec<String>,
    pub hover_source_window_id: Option<Option<EngineSurfaceId>>,
    pub local_owns_hover: bool,
    /// 🖱️ Whether removing the scene hover should also clear the live graph mark.
    pub scene_owns_hover: bool,
    pub scene_pack: Option<Vec<u8>>,
    pub interaction_domain: Option<Arc<semio_ui_declaration::ui::NodeGraphInteractionDomain>>,
    /// 🫳️ Whether a new selection still has to be moved out from under whatever floats over it.
    pub view_due: bool,
    /// 🛬️ The eased camera move under way.
    pub view_move: Option<NodeGraphViewMove>,
    /// ✏️ Whether the published graph may be edited here.
    pub editable: bool,
    /// ⏳️ How far the published graph is computed, when its scene offers to stop or repeat that.
    pub evaluation: Option<semio_os_node_graph::GraphEvaluation>,
    /// 🫳️ The nodes the published graph names as resting on a held control.
    pub provisional: Vec<String>,
}

pub struct EngineSurface {
    pub surface_id: Option<EngineSurfaceId>,
    pub node_graph: Option<NodeGraphEngine>,
    pub sync_cache: NodeGraphSyncCache,
    pub map_host: Option<MapHost>,
    pub map_sync_cache: MapSyncCache,
    pub map_interaction_owner: Option<ScenePointerTarget>,
    pub board_host: Option<ManuallyDrop<infinite_canvas::BoardHost>>,
    pub board_sync_cache: BoardSyncCache,
    pub board_pending_events: infinite_canvas::BoardEventQueue,
    pub board_retiring_events: Option<infinite_canvas::BoardEventQueue>,
    pub board_pointer_inside: bool,
    pub board_pointer_claim: Option<semio_ui_action::BoundedActionClaim>,
    pub board_pointer_owned_claim: Option<semio_ui_action::OwnedStringActionClaim>,
    pub board_pointer_controller_id: Option<String>,
    /// 🐁️ The hover target last published on this board's `interactionHover` lane — outer `None` is
    /// "never published", `Some(None)` the explicit clear. React's `createCoalescingActionDispatcher`
    /// keeps the same witness, so an unchanged hover costs no guest round trip.
    pub board_hover_published: Option<Option<String>>,
    /// ⏯️ The board's resident tool run trace (`Board2dScene.tool_run_trace`), its placement footprints by kind index and
    /// the theme verdict palette it paints with. Every column is plain data, so retirement drops it in O(batches).
    pub board_trace: tool_run_trace::ToolRunTraceLayer,
    pub board_trace_shapes: Vec<tool_run_trace::ToolRunTraceShape2d>,
    pub board_trace_palette: Option<tool_run_trace::ToolRunTracePalette>,
    pub editor: Option<EditorHost>,
    pub editor_scene_pack: Option<Vec<u8>>,
    pub editor_sync_cache: EditorSyncCache,
    pub editor_delivery: TextEditorDeliveryState,
    pub raster_host: Option<RasterHost>,
    pub raster_sync_cache: RasterSyncCache,
    pub width: u32,
    pub height: u32,
    pub metrics_generation: u64,
    pub document_generation: u64,
    pub scene_revision: u64,
    pub(super) last_note_click: Option<(String, f64)>,
    pub published_graph_interaction: PublishedGraphInteraction,
    pub published_graph_hit: u64,
    pub published_graph_geometry: u64,
}

pub const ENGINE_SURFACE_CAPACITY: usize = 256;

pub const ENGINE_SURFACE_ID_BYTE_CAPACITY: usize = 256;

/// ♻️ The bytes one close grant releases from a retained buffer — a page, as the prepared raster owners and the store's paged
/// retirement do: a large document costs its size over the page in grants, never a grant per scalar.
const ENGINE_CLOSE_PAGE_BYTES: usize = 64 * 1024;

/// ♻️ Releases up to one page of `text` from its end, cutting on a char boundary; `false` once it is empty.
pub fn retire_string_page(text: &mut String) -> bool {
    if text.is_empty() {
        return false;
    }
    let mut cut = text.len().saturating_sub(ENGINE_CLOSE_PAGE_BYTES);
    while !text.is_char_boundary(cut) {
        cut += 1;
    }
    text.truncate(cut);
    true
}

/// ♻️ Releases up to one page of `bytes` from its end; `false` once it is empty.
pub(super) fn retire_bytes_page(bytes: &mut Vec<u8>) -> bool {
    if bytes.is_empty() {
        return false;
    }
    bytes.truncate(bytes.len().saturating_sub(ENGINE_CLOSE_PAGE_BYTES));
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineSurfaceId {
    pub(in super::super) bytes: [u8; ENGINE_SURFACE_ID_BYTE_CAPACITY],
    pub len: u16,
}

impl EngineSurfaceId {
    pub fn try_from_str(id: &str) -> Result<Self, ()> {
        if id.is_empty() || id.len() > ENGINE_SURFACE_ID_BYTE_CAPACITY {
            return Err(());
        }
        let mut bytes = [0; ENGINE_SURFACE_ID_BYTE_CAPACITY];
        bytes[..id.len()].copy_from_slice(id.as_bytes());
        Ok(Self { bytes, len: id.len() as u16 })
    }

    pub fn as_str(&self) -> &str {
        unsafe { std::str::from_utf8_unchecked(&self.bytes[..usize::from(self.len)]) }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn close_step(&mut self) -> bool {
        self.len = 0;
        true
    }

    pub fn with_raster_key<R>(&self, apply: impl FnOnce(&str) -> R) -> R {
        const PREFIX: &[u8] = b"engine:";
        let mut bytes = [0; ENGINE_SURFACE_ID_BYTE_CAPACITY + 7];
        bytes[..PREFIX.len()].copy_from_slice(PREFIX);
        let end = PREFIX.len() + usize::from(self.len);
        bytes[PREFIX.len()..end].copy_from_slice(&self.bytes[..usize::from(self.len)]);
        apply(unsafe { std::str::from_utf8_unchecked(&bytes[..end]) })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineSurfaceToken {
    pub slot: u16,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineSurfaceIdentity {
    pub token: EngineSurfaceToken,
    pub id: EngineSurfaceId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineSurfaceSnapshot {
    pub identity: EngineSurfaceIdentity,
    pub metrics_generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineSurfaceLiveFreshness {
    pub identity: EngineSurfaceIdentity,
    pub metrics_generation: u64,
    pub document_generation: u64,
    pub scene_revision: u64,
}

pub struct EngineSurfaceSlot {
    pub id: Option<EngineSurfaceId>,
    pub generation: u64,
    pub exhausted: bool,
    pub value: Option<Box<EngineSurface>>,
    pub retirement: Option<Box<EngineSurfaceRetirement>>,
    pub board_selection_receipt: Option<(std::num::NonZeroU64, bool)>,
    pub board_selection_recovery: bool,
    pub board_selection_recovery_revision: Option<u64>,
    pub board_selection_recovery_faulted: bool,
}

pub struct EngineSurfaceRegistry {
    pub slots: Box<[EngineSurfaceSlot; ENGINE_SURFACE_CAPACITY]>,
    pub next_text_editor_receipt: u64,
    pub next_board_selection_receipt: u64,
    pub text_editor_outbox_cursor: usize,
    pub faulted: bool,
}

impl Default for EngineSurfaceRegistry {
    fn default() -> Self {
        Self { slots: semio_framework_async_slots::boxed_fixed_slots(|| EngineSurfaceSlot { id: None, generation: 0, exhausted: false, value: None, retirement: None, board_selection_receipt: None, board_selection_recovery: false, board_selection_recovery_revision: None, board_selection_recovery_faulted: false }), next_text_editor_receipt: 1, next_board_selection_receipt: 1, text_editor_outbox_cursor: 0, faulted: false }
    }
}

impl EngineSurfaceRegistry {
    /// 🚦️ Reports retained Board claims while live or owned by surface retirement.
    pub fn board_pointer_owned_claims_pending(&self) -> bool {
        self.slots.iter().any(|slot| {
            slot.value.as_deref().is_some_and(|surface| surface.board_pointer_owned_claim.is_some())
                || slot.retirement.as_deref().is_some_and(|retirement| retirement.board_pointer_owned_claim.is_some())
        })
    }

    /// 🚦️ Reports retained Board claims transferred to surface retirement.
    pub fn board_pointer_owned_claims_retiring(&self) -> bool {
        self.slots.iter().any(|slot| slot.retirement.as_deref().is_some_and(|retirement| retirement.board_pointer_owned_claim.is_some()))
    }

    /// 🚦️ Reports a retained Board claim for the exact live or retiring surface.
    pub fn board_pointer_owned_claim_pending(&self, id: &str) -> bool {
        self.slot_index(id).is_some_and(|index| {
            let slot = &self.slots[index];
            slot.value.as_deref().is_some_and(|surface| surface.board_pointer_owned_claim.is_some())
                || slot.retirement.as_deref().is_some_and(|retirement| retirement.board_pointer_owned_claim.is_some())
        })
    }

    /// 🎫️ Reserves a unique receipt identity for an accepted live Board surface.
    pub fn reserve_board_selection_receipt(&mut self, id: &str) -> Option<std::num::NonZeroU64> {
        let index = self.slot_index(id)?;
        if self.slots[index].value.is_none() || self.slots[index].board_selection_receipt.is_some() { return None; }
        let token = std::num::NonZeroU64::new(self.next_board_selection_receipt)?;
        self.next_board_selection_receipt = self.next_board_selection_receipt.checked_add(1)?;
        self.slots[index].board_selection_receipt = Some((token, false));
        Some(token)
    }

    /// 🎫️ Returns the receipt associated with this exact surface.
    pub fn board_selection_receipt(&self, id: &str) -> Option<(std::num::NonZeroU64, bool)> {
        self.slots.get(self.slot_index(id)?)?.board_selection_receipt
    }

    /// 📤️ Keeps the input gate after a reserved action is published.
    pub fn publish_board_selection_receipt(&mut self, token: std::num::NonZeroU64) -> bool {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.board_selection_receipt == Some((token, false))) else { return false };
        slot.board_selection_receipt = Some((token, true));
        true
    }

    /// 🛑️ Releases a receipt whose action has not been published.
    pub fn cancel_board_selection_receipt(&mut self, id: &str) {
        if let Some(index) = self.slot_index(id) {
            if self.slots[index].board_selection_receipt.is_some_and(|(_, published)| !published) {
                self.slots[index].board_selection_receipt = None;
            }
        }
    }

    /// ✅️ Releases the matching receipt, ignoring stale or duplicate settlement.
    pub fn settle_board_selection_receipt(&mut self, token: std::num::NonZeroU64) -> bool {
        let Some(slot) = self.slots.iter_mut().find(|slot| !slot.board_selection_recovery && slot.board_selection_receipt == Some((token, true))) else { return false };
        slot.board_selection_receipt = None;
        slot.board_selection_recovery = false;
        true
    }

    /// 🛠️ Marks a refused live Board action for paid reconciliation.
    pub fn refuse_board_selection_receipt(&mut self, token: std::num::NonZeroU64) -> bool {
        let Some(slot) = self.slots.iter_mut().find(|slot| !slot.board_selection_recovery && slot.board_selection_receipt == Some((token, true))) else { return false };
        if slot.value.is_some() || slot.retirement.is_some() {
            slot.board_selection_recovery = true;
            slot.board_selection_recovery_revision = None;
            slot.board_selection_recovery_faulted = false;
        } else {
            slot.board_selection_receipt = None;
            slot.board_selection_recovery = false;
        }
        true
    }

    /// 🛠️ Returns the rejected receipt requiring reconciliation on this live surface.
    pub fn board_selection_recovery(&self, id: &str) -> Option<std::num::NonZeroU64> {
        let slot = self.slots.get(self.slot_index(id)?)?;
        (slot.board_selection_recovery && !slot.board_selection_recovery_faulted).then_some(slot.board_selection_receipt?.0)
    }

    /// ✅️ Releases only an exact receipt whose reconciliation has completed.
    pub fn finish_board_selection_recovery(&mut self, token: std::num::NonZeroU64) -> bool {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.board_selection_recovery && slot.board_selection_receipt == Some((token, true))) else { return false };
        slot.board_selection_receipt = None;
        slot.board_selection_recovery = false;
        true
    }

    /// 🛠️ Returns the revision currently being reconciled.
    pub fn board_selection_recovery_revision(&self, id: &str) -> Option<u64> {
        self.slots.get(self.slot_index(id)?)?.board_selection_recovery_revision
    }

    /// 🛠️ Records or restarts a paid reconciliation.
    pub fn set_board_selection_recovery_revision(&mut self, id: &str, revision: Option<u64>) {
        if let Some(index) = self.slot_index(id) { self.slots[index].board_selection_recovery_revision = revision; }
    }

    /// 🚫️ Holds the gate without retry-spinning after a failed reconciliation.
    pub fn fault_board_selection_recovery(&mut self, id: &str) {
        if let Some(index) = self.slot_index(id) { self.slots[index].board_selection_recovery_faulted = true; }
    }

    /// 🚦️ Reports all live rejected actions, including faulted reconciliation.
    pub fn board_selection_recovery_exists(&self) -> bool {
        self.slots.iter().any(|slot| slot.board_selection_recovery)
    }

    /// 🚦️ Reports a refused action whose Board surface is closing.
    pub fn board_selection_recovery_retiring(&self) -> bool {
        self.slots.iter().any(|slot| slot.retirement.is_some() && slot.board_selection_recovery)
    }

    /// 🚦️ Reports live rejected actions awaiting reconciliation.
    pub fn board_selection_rollback_pending(&self) -> bool {
        self.slots.iter().any(|slot| slot.value.is_some() && slot.board_selection_recovery && !slot.board_selection_recovery_faulted)
    }

    /// 🚦️ Reports published selection actions awaiting guest settlement.
    pub fn board_selection_gate_pending(&self) -> bool {
        self.slots.iter().any(|slot| slot.board_selection_receipt.is_some_and(|(_, published)| published))
    }

    fn slot_index(&self, id: &str) -> Option<usize> {
        self.slots.iter().position(|slot| slot.id.as_ref().is_some_and(|stored| stored.as_str() == id))
    }

    pub fn contains_key(&self, id: &str) -> bool {
        self.slot_index(id).is_some()
    }

    pub fn get(&self, id: &str) -> Option<&EngineSurface> {
        self.slots.get(self.slot_index(id)?)?.value.as_deref()
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut EngineSurface> {
        let index = self.slot_index(id)?;
        self.slots[index].value.as_deref_mut()
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn token(&self, id: &str) -> Option<EngineSurfaceToken> {
        let index = self.slot_index(id)?;
        Some(EngineSurfaceToken { slot: index as u16, generation: self.slots[index].generation })
    }

    pub fn identity(&self, id: &str) -> Option<EngineSurfaceIdentity> {
        let index = self.slot_index(id)?;
        Some(EngineSurfaceIdentity { token: EngineSurfaceToken { slot: index as u16, generation: self.slots[index].generation }, id: self.slots[index].id? })
    }

    pub(super) fn identity_for_token(&self, token: EngineSurfaceToken) -> Option<EngineSurfaceIdentity> {
        let slot = self.slots.get(usize::from(token.slot))?;
        (slot.generation == token.generation).then_some(EngineSurfaceIdentity { token, id: slot.id? })
    }

    pub fn reserve(&mut self, id: &str) -> Option<EngineSurfaceToken> {
        let Ok(id) = EngineSurfaceId::try_from_str(id) else {
            self.faulted = true;
            return None;
        };
        if self.contains_key(id.as_str()) {
            self.faulted = true;
            return None;
        }
        let Some(index) = self.slots.iter().position(|slot| !slot.exhausted && slot.value.is_none() && slot.retirement.is_none() && slot.id.is_none() && slot.board_selection_receipt.is_none()) else {
            self.faulted = true;
            return None;
        };
        let slot = &mut self.slots[index];
        let Some(generation) = slot.generation.checked_add(1).filter(|generation| *generation != 0) else {
            slot.exhausted = true;
            self.faulted = true;
            return None;
        };
        slot.generation = generation;
        slot.id = Some(id);
        Some(EngineSurfaceToken { slot: index as u16, generation: slot.generation })
    }

    pub fn publish_reserved(&mut self, token: EngineSurfaceToken, value: EngineSurface) -> Result<(), EngineSurface> {
        let Some(slot) = self.slots.get_mut(usize::from(token.slot)) else {
            return Err(value);
        };
        if slot.generation != token.generation || slot.id.is_none() || slot.value.is_some() || slot.retirement.is_some() {
            return Err(value);
        }
        slot.value = Some(Box::new(value));
        Ok(())
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn remove(&mut self, id: &str) -> Option<EngineSurface> {
        let index = self.slot_index(id)?;
        let slot = &mut self.slots[index];
        slot.generation = slot.generation.checked_add(1).unwrap_or_else(|| {
            slot.exhausted = true;
            u64::MAX
        });
        slot.id = None;
        slot.value.take().map(|surface| *surface)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&str, &mut EngineSurface)> {
        self.slots.iter_mut().filter_map(|slot| Some((slot.id.as_ref()?.as_str(), slot.value.as_deref_mut()?)))
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut EngineSurface> {
        self.slots.iter_mut().filter_map(|slot| slot.value.as_deref_mut())
    }

    pub fn begin_close(&mut self, token: EngineSurfaceToken) -> bool {
        let Some(slot) = self.slots.get_mut(usize::from(token.slot)) else {
            return false;
        };
        if slot.generation != token.generation {
            return false;
        }
        if slot.retirement.is_some() {
            return true;
        }
        let host_id = slot.id;
        let surface = match slot.value.take() {
            Some(surface) => surface,
            None if host_id.is_some() => Box::new(empty_engine_surface(1, 1)),
            None => return false,
        };
        slot.retirement = Some(Box::new(EngineSurfaceRetirement::new(*surface, host_id)));
        true
    }

    pub fn close_step(&mut self, token: EngineSurfaceToken, context: &mut semio_framework_job::StepContext<'_>, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> bool {
        let Some(slot) = self.slots.get_mut(usize::from(token.slot)) else {
            return false;
        };
        if slot.generation != token.generation {
            return false;
        }
        let Some(retirement) = slot.retirement.as_mut() else {
            return false;
        };
        if !retirement.close_step(context, input) {
            return false;
        }
        if !retirement.terminal_nonopaque_is_empty() {
            self.faulted = true;
            return false;
        }
        slot.retirement = None;
        if slot.board_selection_recovery { slot.board_selection_receipt = None; slot.board_selection_recovery = false; }
        if slot.board_selection_receipt.is_some_and(|(_, published)| !published) { slot.board_selection_receipt = None; }
        slot.id = None;
        let Some(generation) = slot.generation.checked_add(1) else {
            slot.exhausted = true;
            return true;
        };
        slot.generation = generation;
        true
    }

    pub fn terminal_nonopaque_is_empty(&self, token: EngineSurfaceToken) -> bool {
        match self.slots.get(usize::from(token.slot)) {
            None => true,
            Some(slot) => slot.generation != token.generation || (slot.value.is_none() && slot.retirement.is_none() && slot.id.is_none()),
        }
    }
}
//#endregion Registry
