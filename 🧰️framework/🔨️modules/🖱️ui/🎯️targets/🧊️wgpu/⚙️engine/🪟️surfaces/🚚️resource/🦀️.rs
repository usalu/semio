//! 🚚️ Paid, window-owned accumulation of verified scene resource pages.


use semio_framework_value::{SharedUtf8, retirement::controlled::ControlledRetirement};
use semio_framework_value_retained_work::work::RetainedWorkLedger;
use semio_ui_world_resources::{WorldManifestCursor, WorldResourceScanFault, WorldResourceText, WorldResourceTextCursor};
use semio_ui_retained_tree::tree::{UiDocumentTree, UiTree};
use ui_contract::window_resource::{WindowResource, WindowResourcePage, WindowResourcePageWitness, WindowResourceRefusal, WindowResourceWitness};

/// 🔑️ Recognizes only canonical World3d lane carrier keys.
pub fn is_world3d_lane_key(key: &str) -> bool { key.starts_with(semio_ui_scene::WORLD3D_SCENE_LANE_KEY_PREFIX) && semio_ui_scene::World3dSceneLane::from_body_key(key).is_some() }

/// 🔑️ Recognizes a declared scene resource lane carrier key.
pub fn is_scene_resource_lane_key(key: &str) -> bool {
    (key.starts_with(semio_ui_scene::WORLD3D_SCENE_LANE_KEY_PREFIX) || key.starts_with(semio_ui_scene::CANVAS2D_SCENE_LANE_KEY_PREFIX) || key.starts_with(semio_ui_scene::BOARD2D_SCENE_LANE_KEY_PREFIX) || key == semio_ui_scene::ICON_RENDER_REQUEST_LANE_KEY) && semio_ui_scene::SceneResourceLane::from_body_key(key).is_some()
}

/// 🗝️ Resolves a lane name to its canonical body key within the surface's own lane family.
pub fn declared_scene_lane_key(kind: ui_contract::SurfaceKind, name: &str) -> Option<&'static str> {
    let kind = resource_kind(kind)?;
    (0..).map_while(|index| kind.lane(index)).find(|lane| lane.name() == name).map(semio_ui_scene::SceneResourceLane::body_key)
}

fn resource_kind(kind: ui_contract::SurfaceKind) -> Option<semio_ui_scene::SceneResourceKind> {
    match kind { ui_contract::SurfaceKind::World3d => Some(semio_ui_scene::SceneResourceKind::World3d), ui_contract::SurfaceKind::Canvas2d => Some(semio_ui_scene::SceneResourceKind::Canvas2d), ui_contract::SurfaceKind::Board2d => Some(semio_ui_scene::SceneResourceKind::Board2d), ui_contract::SurfaceKind::IconRender => Some(semio_ui_scene::SceneResourceKind::IconRender), _ => None }
}

/// 🪪️ A resource carrier is valid only for its concrete surface family.
pub fn scene_lane_matches_surface(key: &str, kind: ui_contract::SurfaceKind) -> bool {
    matches!((semio_ui_scene::SceneResourceLane::from_body_key(key), kind), (Some(semio_ui_scene::SceneResourceLane::World3d(_)), ui_contract::SurfaceKind::World3d) | (Some(semio_ui_scene::SceneResourceLane::Canvas2d(_)), ui_contract::SurfaceKind::Canvas2d) | (Some(semio_ui_scene::SceneResourceLane::Board2d(_)), ui_contract::SurfaceKind::Board2d) | (Some(semio_ui_scene::SceneResourceLane::IconRenderRequest), ui_contract::SurfaceKind::IconRender))
}

fn scene_references(node: &semio_ui_declaration::ui::UiComponentSceneNode, kind: semio_ui_scene::SceneResourceKind) -> Option<&[semio_ui_scene::SceneLaneRef]> {
    match kind { semio_ui_scene::SceneResourceKind::World3d => node.world_3d.as_ref().map(|scene| scene.lanes.as_slice()), semio_ui_scene::SceneResourceKind::Canvas2d => node.canvas_2d.as_ref().map(|scene| scene.lanes.as_slice()), semio_ui_scene::SceneResourceKind::Board2d => node.board2d.as_ref().map(|scene| scene.lanes.as_slice()), semio_ui_scene::SceneResourceKind::IconRender => node.icon_render.as_ref().map(|scene| scene.lanes.as_slice()) }
}

/// 🧵️ A window's independent original resource operation, driven only on its UI thread.
pub struct SceneResourceAuthority {
    operation: semio_framework_job::OperationId,
    generation: semio_framework_job::Generation,
    cancel: Option<semio_framework_job::CancelToken>,
    payload: Option<semio_framework_job::JobPayloadAuthority>,
    bootstrap: semio_framework_value::AuthoringWallet,
    cancel_close: Option<ControlledRetirement<semio_framework_job::CancelToken>>,
    sequence: u64,
    grant: semio_framework_job::RetainedCloneGrant,
    closing: bool,
}

/// 🪟️ Disjoint window fields lent to one same-thread resource turn.
pub struct WindowSceneResourceParts<'a> {
    pub tree: &'a mut UiTree,
    pub manifest: &'a mut Option<WorldManifestCursor>,
    pub resource: &'a mut Option<WindowLaneResource>,
    pub verified: &'a mut VerifiedWorldLanes,
    pub driver: &'a mut SceneResourceDriver,
    pub window_generation: u64,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SceneResourcePhase { #[default] FindSurface, SelectLane, Manifest, Segment, Store, CloseManifest, Restart, Handoff, CloseDisplaced, Reset, Discard, Done }

/// 🧭️ Window-owned selection and acquisition state across guest document revisions.
#[derive(Default)]
pub struct SceneResourceDriver { phase: SceneResourcePhase, record: usize, surface: Option<ui_contract::UiNodeId>, lane: usize, segment: usize, ready_generation: Option<u64>, ready_revision: Option<ui_contract::UiRevision>, handoff_generation: Option<u64>, handoff_revision: Option<ui_contract::UiRevision>, restart_after_discard: bool }

impl SceneResourceDriver {
    pub fn phase_name(&self) -> &'static str {
        match self.phase {
            SceneResourcePhase::FindSurface => "find-surface", SceneResourcePhase::SelectLane => "select-lane", SceneResourcePhase::Manifest => "manifest", SceneResourcePhase::Segment => "segment", SceneResourcePhase::Store => "store", SceneResourcePhase::CloseManifest => "close-manifest", SceneResourcePhase::Restart => "restart-page", SceneResourcePhase::Handoff => "handoff", SceneResourcePhase::CloseDisplaced => "close-displaced", SceneResourcePhase::Reset => "reset", SceneResourcePhase::Discard => "discard", SceneResourcePhase::Done => "done",
        }
    }
    /// 🏁️ Records a fully scanned candidate without scene resources as ready for its exact document revision.
    pub fn complete_inline_discovery(&mut self, generation: u64, revision: ui_contract::UiRevision) { *self = Self { phase: SceneResourcePhase::Done, ready_generation: Some(generation), ready_revision: Some(revision), ..Self::default() }; }
    /// 🚦️ Whether every declared lane was handed off for exactly this document revision.
    pub fn publication_ready(&self, generation: u64, revision: ui_contract::UiRevision) -> bool { self.phase == SceneResourcePhase::Done && self.ready_generation == Some(generation) && self.ready_revision == Some(revision) }
    pub fn begin_discard(&mut self) { self.phase = SceneResourcePhase::Discard; self.restart_after_discard = false; }
    pub fn candidate_reconciled(&mut self) { if matches!(self.phase, SceneResourcePhase::Handoff | SceneResourcePhase::CloseDisplaced) { self.phase = SceneResourcePhase::Reset; } }
    pub fn select_surface(&mut self, surface: ui_contract::UiNodeId) -> bool {
        if self.phase == SceneResourcePhase::Discard { self.surface = Some(surface); self.restart_after_discard = true; return true; }
        if self.phase == SceneResourcePhase::Reset { self.surface = Some(surface); return true; }
        if self.phase == SceneResourcePhase::Done { *self = Self::default(); }
        if self.surface.is_some_and(|current| current != surface) { self.surface = Some(surface); self.phase = SceneResourcePhase::Reset; return true; }
        if self.surface.is_none() { self.surface = Some(surface); self.phase = SceneResourcePhase::SelectLane; }
        true
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SceneResourceTurn { Progress, Requote, Waiting, Ready }

/// 🩺️ Bounded, payload-free view of one resource transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneResourceObservation {
    pub phase: &'static str,
    pub lane: &'static str,
    pub segment: usize,
    pub requested: Option<(usize, WindowResource, u32)>,
    pub next_page: Option<u32>,
    pub bytes: usize,
    pub total: usize,
    pub lane_hash: u64,
    pub resource: Option<WindowResource>,
}

impl WindowSceneResourceParts<'_> {
    fn selected_lane(&self, index: usize) -> Option<semio_ui_scene::SceneResourceLane> {
        let record = self.tree.document()?.record(self.driver.surface?)?;
        let ui_contract::Component::Surface(props) = &record.component else { return None };
        resource_kind(props.kind)?.lane(index)
    }

    /// 🩺️ Borrows only fixed-size identity and progress metadata for a diagnostic observer.
    pub fn observation(&self) -> Option<SceneResourceObservation> {
        let reader = self.resource.as_ref()?;
        let lane = self.manifest.as_ref()?.lane().name();
        Some(SceneResourceObservation { phase: self.driver.phase_name(), lane, segment: reader.next_segment.saturating_sub(1), requested: reader.requested, next_page: reader.next_page(), bytes: reader.source.original()?.len(), total: reader.lane_bytes, lane_hash: reader.expected_hash, resource: reader.resource })
    }

    /// ♻️ Closes the window's resource custody under its own original operation.
    pub fn close_all(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.close_manifest(cx)? { return Ok(false); }
        if !self.verified.close_step(cx)? { return Ok(false); }
        self.retire_resource(cx)
    }

    /// 🎬️ Advances one window-owned resource state transition without blocking on guest feedback.
    pub fn drive(&mut self, window: &str, capacity_limit: usize, cx: &mut semio_framework_job::StepContext<'_>, send: &mut impl FnMut(&str, u64, &str, WindowResource, u32) -> bool) -> Result<SceneResourceTurn, semio_framework_job::OriginalTurnFailure> {
        use SceneResourcePhase as Phase;
        use semio_ui_world_resources::WorldManifestStep;
        if cx.should_yield() { return Ok(SceneResourceTurn::Progress); }
        let Some(document) = self.tree.document() else { return Ok(SceneResourceTurn::Waiting) };
        if self.driver.phase == Phase::Done && (self.driver.ready_generation != Some(document.generation()) || self.driver.ready_revision != Some(document.revision())) { *self.driver = SceneResourceDriver::default(); }
        if matches!(self.driver.phase, Phase::Handoff | Phase::CloseDisplaced) && (self.driver.handoff_generation != Some(document.generation()) || self.driver.handoff_revision != Some(document.revision())) { self.driver.phase = Phase::Reset; }
        if self.driver.phase != Phase::Discard && self.driver.phase != Phase::Reset && self.manifest.as_ref().is_some_and(|cursor| !cursor.matches(document, self.window_generation)) { self.driver.phase = Phase::Restart; }
        match self.driver.phase {
            Phase::FindSurface => {
                let fuel = ui_contract::UI_DOCUMENT_NODES as u64 + 1;
                if cx.fuel_remaining() < fuel { return Ok(SceneResourceTurn::Progress); }
                cx.consume_fuel(fuel);
                let Some(record) = document.nodes.get_index(self.driver.record) else { self.driver.phase = Phase::Done; self.driver.ready_generation = Some(document.generation()); self.driver.ready_revision = Some(document.revision()); return Ok(SceneResourceTurn::Ready) };
                if matches!(&record.component, ui_contract::Component::Surface(props) if matches!(props.kind, ui_contract::SurfaceKind::World3d | ui_contract::SurfaceKind::Canvas2d | ui_contract::SurfaceKind::Board2d | ui_contract::SurfaceKind::IconRender)) {
                    let Some(node) = self.tree.document_node(record.id).and_then(|id| self.tree.node(id)) else { return Ok(SceneResourceTurn::Waiting) };
                    if matches!(&node.spec.0, semio_ui_declaration::ui::UiNode::ComponentScene(scene) if matches!(scene.component_kind, semio_ui_declaration::ui::SurfaceKind::World3d) && scene.world_3d.is_some() || matches!(scene.component_kind, semio_ui_declaration::ui::SurfaceKind::Canvas2d) && scene.canvas_2d.is_some() || matches!(scene.component_kind, semio_ui_declaration::ui::SurfaceKind::Board2d) && scene.board2d.is_some() || matches!(scene.component_kind, semio_ui_declaration::ui::SurfaceKind::IconRender) && scene.icon_render.is_some()) { self.driver.surface = Some(record.id); self.driver.phase = Phase::SelectLane; }
                }
                self.driver.record += 1;
                Ok(SceneResourceTurn::Progress)
            }
            Phase::SelectLane => {
                let fuel = (ui_contract::UI_DOCUMENT_NODES as u64).saturating_mul(3).saturating_add(64);
                if cx.fuel_remaining() < fuel { return Ok(SceneResourceTurn::Progress); }
                cx.consume_fuel(fuel);
                let Some(lane) = self.selected_lane(self.driver.lane) else { self.driver.lane = 0; self.driver.handoff_generation = Some(document.generation()); self.driver.handoff_revision = Some(document.revision()); self.driver.phase = Phase::Handoff; return Ok(SceneResourceTurn::Progress); };
                if !self.verified.matches_kind(lane.kind()) { self.driver.phase = Phase::Reset; return Ok(SceneResourceTurn::Progress); }
                let surface = self.driver.surface.ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource surface absent"))?;
                let Some(node) = self.tree.document_node(surface).and_then(|id| self.tree.node(id)) else { return Ok(SceneResourceTurn::Waiting) };
                let semio_ui_declaration::ui::UiNode::ComponentScene(node) = &node.spec.0 else { return Err(semio_framework_value::ValueError::invariant("scene resource surface changed").into()) };
                let Some(references) = scene_references(node, lane.kind()) else { return Err(semio_framework_value::ValueError::invariant("scene resource scene absent").into()) };
                if references.len() > ui_contract::UI_DOCUMENT_NODES { return Err(semio_framework_value::ValueError::invariant("scene resource lane count exceeds document bound").into()); }
                if !references.iter().any(|reference| reference.lane == lane.name()) {
                    if self.resource.is_some() || self.verified.get(lane).is_some() { self.driver.phase = Phase::Reset; } else { self.driver.lane += 1; }
                    return Ok(SceneResourceTurn::Progress);
                }
                if self.begin_manifest(window, surface, lane, cx)? { self.driver.phase = Phase::Manifest; }
                Ok(SceneResourceTurn::Progress)
            }
            Phase::Manifest => match self.step_manifest(cx)? {
                WorldManifestStep::Advanced(_) => Ok(SceneResourceTurn::Progress),
                WorldManifestStep::Pending => {
                    let grant = cx.retained_grant();
                    let work = self.manifest.as_ref().map_or(1, WorldManifestCursor::next_work);
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < WorldManifestCursor::step_copy_bytes() || cx.fuel_remaining() < work { Ok(SceneResourceTurn::Progress) } else { Ok(SceneResourceTurn::Waiting) }
                }
                WorldManifestStep::Inline => {
                    let lane = self.manifest.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource manifest absent"))?.lane();
                    self.driver.phase = if self.resource.is_some() || self.verified.get(lane).is_some() { Phase::Reset } else { Phase::CloseManifest };
                    Ok(SceneResourceTurn::Progress)
                }
                WorldManifestStep::Complete => {
                    let manifest = self.manifest.as_ref().unwrap();
                    if matches!(manifest.lane(), semio_ui_scene::SceneResourceLane::World3d(semio_ui_scene::World3dSceneLane::Annotations | semio_ui_scene::World3dSceneLane::ScalarField | semio_ui_scene::World3dSceneLane::ModellingOptions)) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "paged typed World3d lane is unsupported").into()); }
                    if self.resource.as_ref().is_some_and(|reader| !reader.matches_lane(manifest.bytes(), manifest.expected_hash())) { self.driver.phase = Phase::Reset; return Ok(SceneResourceTurn::Progress); }
                    if self.resource.as_ref().is_some_and(|reader| reader.resource().is_some_and(|resource| reader.next_segment().checked_sub(1).and_then(|index| manifest.segment(index)).is_none_or(|(page, _, _)| page.resource != resource))) { self.driver.phase = Phase::Reset; return Ok(SceneResourceTurn::Progress); }
                    if let Some(slot) = self.verified.get(manifest.lane()) {
                        if slot.window_generation != self.window_generation || slot.surface != manifest.surface_id() || slot.surface_key.as_str() != manifest.surface_key() || slot.bytes != manifest.bytes() || slot.hash != manifest.expected_hash() { self.driver.phase = Phase::Reset; return Ok(SceneResourceTurn::Progress); }
                        self.driver.phase = Phase::CloseManifest;
                    } else { self.driver.phase = Phase::Segment; }
                    Ok(SceneResourceTurn::Requote)
                }
            },
            Phase::Segment => {
                if self.resource.as_ref().is_some_and(|reader| reader.pending_action().is_some()) {
                    self.publish_action(cx, &mut *send)?; return Ok(SceneResourceTurn::Progress);
                }
                let Some(manifest) = self.manifest.as_ref() else { return Ok(SceneResourceTurn::Waiting) };
                if self.driver.segment >= manifest.len() { self.driver.phase = Phase::Store; return Ok(SceneResourceTurn::Progress); }
                if let Some(reader) = self.resource.as_ref() {
                    if reader.cursor.as_ref().is_some_and(WorldResourceTextCursor::waits_for_scene_revision) { return Ok(SceneResourceTurn::Waiting); }
                    if let Some((page, _, active)) = manifest.segment(self.driver.segment) {
                        if reader.next_segment() == self.driver.segment + 1 && !reader.segment_complete() && !reader.has_page_cursor() && (!active || reader.next_page() != Some(page.index)) { return Ok(SceneResourceTurn::Waiting); }
                    }
                }
                if self.advance_segment(self.driver.segment, capacity_limit, cx)? { self.driver.segment += 1; }
                Ok(SceneResourceTurn::Progress)
            }
            Phase::Store => {
                if self.resource.as_ref().is_some_and(|reader| reader.pending_action().is_some()) { self.publish_action(cx, &mut *send)?; return Ok(SceneResourceTurn::Progress); }
                if self.store_lane(cx)? { self.driver.phase = Phase::CloseManifest; }
                Ok(SceneResourceTurn::Progress)
            }
            Phase::CloseManifest => {
                if !self.close_manifest(cx)? { return Ok(SceneResourceTurn::Progress); }
                self.driver.lane += 1; self.driver.segment = 0; self.driver.phase = Phase::SelectLane; Ok(SceneResourceTurn::Progress)
            }
            Phase::Restart => {
                if !self.close_manifest(cx)? { return Ok(SceneResourceTurn::Progress); }
                if let Some(reader) = self.resource.as_mut() { if !reader.restart_page_step(cx)? { return Ok(SceneResourceTurn::Progress); } }
                self.driver.phase = Phase::SelectLane; Ok(SceneResourceTurn::Progress)
            }
            Phase::Handoff => {
                let fuel = ui_contract::UI_DOCUMENT_NODES as u64 + 1;
                if cx.fuel_remaining() < fuel { return Ok(SceneResourceTurn::Progress); }
                cx.consume_fuel(fuel);
                let Some(lane) = self.selected_lane(self.driver.lane) else { self.driver.phase = Phase::Done; self.driver.ready_generation = self.tree.document().map(UiDocumentTree::generation); self.driver.ready_revision = self.tree.document().map(UiDocumentTree::revision); return Ok(SceneResourceTurn::Ready); };
                if self.verified.get(lane).is_none() { self.driver.lane += 1; return Ok(SceneResourceTurn::Progress); }
                let surface = self.driver.surface.ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource surface absent"))?;
                if self.handoff_lane(surface, lane, cx)? { self.driver.phase = Phase::CloseDisplaced; }
                Ok(SceneResourceTurn::Progress)
            }
            Phase::CloseDisplaced => {
                let fuel = ui_contract::UI_DOCUMENT_NODES as u64 + 1;
                if cx.fuel_remaining() < fuel { return Ok(SceneResourceTurn::Progress); }
                cx.consume_fuel(fuel);
                let lane = self.selected_lane(self.driver.lane).ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource lane absent"))?;
                if !self.verified.close_applied_lane_step(lane, cx)? { return Ok(SceneResourceTurn::Progress); }
                self.driver.lane += 1; self.driver.phase = Phase::Handoff; Ok(SceneResourceTurn::Progress)
            }
            Phase::Reset | Phase::Discard => {
                if self.resource.as_ref().is_some_and(|reader| reader.forced_clear_action().is_some()) { self.clear_request(cx, &mut *send)?; return Ok(SceneResourceTurn::Progress); }
                if !self.retire_resource(cx)? { return Ok(SceneResourceTurn::Progress); }
                if !self.close_manifest(cx)? { return Ok(SceneResourceTurn::Progress); }
                if !self.verified.close_step(cx)? { return Ok(SceneResourceTurn::Progress); }
                if self.driver.phase == Phase::Reset || self.driver.restart_after_discard {
                    let surface = self.driver.surface;
                    *self.driver = SceneResourceDriver::default();
                    self.driver.surface = surface; self.driver.phase = Phase::SelectLane;
                    return Ok(SceneResourceTurn::Progress);
                }
                self.driver.phase = Phase::Done; self.driver.ready_generation = self.tree.document().map(UiDocumentTree::generation); self.driver.ready_revision = self.tree.document().map(UiDocumentTree::revision); Ok(SceneResourceTurn::Ready)
            }
            Phase::Done => Ok(SceneResourceTurn::Ready),
        }
    }
    pub fn manifest_current(&self) -> bool {
        let Some(document) = self.tree.document() else { return false };
        let Some(manifest) = self.manifest.as_ref() else { return false };
        if !manifest.matches(document, self.window_generation) { return false; }
        let Some(node) = self.tree.document_node(manifest.surface_id()).and_then(|id| self.tree.node(id)) else { return false };
        let semio_ui_declaration::ui::UiNode::ComponentScene(node) = &node.spec.0 else { return false };
        let Some(lanes) = scene_references(node, manifest.lane().kind()) else { return false };
        if lanes.len() > ui_contract::UI_DOCUMENT_NODES { return false; }
        let mut references = lanes.iter().filter(|reference| reference.lane == manifest.lane().name());
        let Some(reference) = references.next() else { return false };
        references.next().is_none() && reference.bytes as usize == manifest.bytes() && reference.hash.len() == 16 && reference.hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) && u64::from_str_radix(&reference.hash, 16).ok() == Some(manifest.expected_hash())
    }
    pub fn begin_manifest(&mut self, window: &str, surface: ui_contract::UiNodeId, lane: semio_ui_scene::SceneResourceLane, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() || self.manifest.is_some() { return Ok(false); }
        let fuel = (ui_contract::UI_DOCUMENT_NODES as u64).saturating_mul(3).saturating_add((ui_contract::UI_TEXT_MAX_BYTES as u64).saturating_mul(2)).saturating_add(1);
        if cx.fuel_remaining() < fuel { return Ok(false); }
        cx.consume_fuel(fuel);
        let Some(document) = self.tree.document() else { return Ok(false) };
        let Some(record) = document.record(surface) else { return Ok(false) };
        let Some(node) = self.tree.document_node(surface).and_then(|id| self.tree.node(id)) else { return Ok(false) };
        let semio_ui_declaration::ui::UiNode::ComponentScene(node) = &node.spec.0 else { return Ok(false) };
        let Some(lanes) = scene_references(node, lane.kind()) else { return Ok(false) };
        if lanes.len() > ui_contract::UI_DOCUMENT_NODES { return Err(semio_framework_value::ValueError::invariant("scene resource lane count exceeds document bound").into()); }
        let mut references = lanes.iter().filter(|reference| reference.lane == lane.name());
        let Some(reference) = references.next() else { return Ok(false) };
        if references.next().is_some() { return Err(semio_framework_value::ValueError::invariant("scene resource lane reference is ambiguous").into()); }
        let Some((cursor, progress)) = WorldManifestCursor::new(document, self.window_generation, surface, window, record.key.as_str(), lane, reference, cx.retained_grant()).map_err(|_| semio_framework_value::ValueError::invariant("scene resource manifest birth refused"))? else { return Ok(false) };
        cx.consume_retained(progress)?;
        *self.manifest = Some(cursor);
        Ok(true)
    }

    pub fn step_manifest(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_ui_world_resources::WorldManifestStep, semio_framework_job::OriginalTurnFailure> {
        use semio_ui_world_resources::WorldManifestStep;
        if cx.should_yield() { return Ok(WorldManifestStep::Pending); }
        let Some(document) = self.tree.document() else { return Ok(WorldManifestStep::Pending) };
        let Some(cursor) = self.manifest.as_mut() else { return Ok(WorldManifestStep::Pending) };
        let work = cursor.next_work();
        if cx.fuel_remaining() < work { return Ok(WorldManifestStep::Pending); }
        let step = cursor.step(document, self.window_generation, cx.retained_grant()).map_err(|_| semio_framework_value::ValueError::invariant("scene resource manifest changed"))?;
        match step {
            WorldManifestStep::Advanced(progress) => { cx.consume_retained(progress)?; cx.consume_fuel(work); }
            WorldManifestStep::Inline => { cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: WorldManifestCursor::step_copy_bytes(), ..Default::default() })?; cx.consume_fuel(work); }
            _ => {}
        }
        Ok(step)
    }

    pub fn close_manifest(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.manifest.is_none() { return Ok(true); }
        let copied = WorldManifestCursor::birth_copy_bytes(); let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        cx.consume_fuel(1); *self.manifest = None; Ok(true)
    }

    pub fn advance_segment(&mut self, ordinal: usize, capacity_limit: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() { return Ok(false); }
        let fuel = (ui_contract::UI_DOCUMENT_NODES as u64).saturating_mul(2).saturating_add(32);
        if cx.fuel_remaining() < fuel { return Ok(false); }
        cx.consume_fuel(fuel);
        if !self.manifest_current() { return Err(semio_framework_value::ValueError::invariant("scene resource candidate changed").into()); }
        let manifest = self.manifest.as_ref().unwrap();
        let Some((page, marker, active)) = manifest.segment(ordinal) else { return Ok(false) };
        if self.resource.is_none() {
            let count = manifest.len();
            if cx.fuel_remaining() < count as u64 + 1 { return Ok(false); }
            let available = capacity_limit.saturating_sub(self.verified.retained_capacity());
            let quote = WindowLaneQuote::new(manifest.bytes(), (0..count).filter_map(|index| manifest.segment(index).map(|(page, _, _)| page.resource)), available).map_err(|_| semio_framework_value::ValueError::invariant("scene resource capacity refused"))?;
            let copied = WindowLaneResource::birth_copy_bytes(); let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
            cx.consume_fuel(count as u64 + 1);
            *self.resource = Some(WindowLaneResource::new(quote, manifest.expected_hash()));
            return Ok(false);
        }
        let reader = self.resource.as_mut().unwrap();
        if !reader.matches_lane(manifest.bytes(), manifest.expected_hash()) { return Err(semio_framework_value::ValueError::invariant("scene resource lane identity changed").into()); }
        if reader.next_segment() == ordinal {
            if reader.pending_action().is_some() { return Ok(false); }
            let grant = cx.retained_grant();
            let work = (ui_contract::UI_TEXT_MAX_BYTES as u64).saturating_mul(2) + 32;
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || cx.fuel_remaining() < work { return Ok(false); }
            let started = manifest.with_owner(ordinal, |window, owner| {
                let copied = WindowLaneResource::segment_birth_copy_bytes(window, owner);
                if grant.maximum_copy_bytes < copied { return Ok(None); }
                reader.begin_segment(ordinal, page.resource, window, owner).map(|()| Some(copied))
            }).ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource segment owner missing"))?;
            let Some(copied) = started.map_err(|_| semio_framework_value::ValueError::invariant("scene resource segment refused"))? else { return Ok(false) };
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
            cx.consume_fuel(work); return Ok(false);
        }
        if reader.next_segment() != ordinal + 1 || reader.resource() != Some(page.resource) { return Err(semio_framework_value::ValueError::invariant("scene resource segment identity changed").into()); }
        if reader.segment_complete() { return Ok(true); }
        if !active || reader.next_page() != Some(page.index) { return Ok(false); }
        let document = self.tree.document().unwrap();
        if !reader.has_page_cursor() { reader.begin_page_cursor(document, marker, page, cx)?; return Ok(false); }
        reader.advance_page_cursor(document, cx)
    }

    pub fn publish_action(&mut self, cx: &mut semio_framework_job::StepContext<'_>, send: impl FnOnce(&str, u64, &str, WindowResource, u32) -> bool) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() { return Ok(false); }
        let fuel = (ui_contract::UI_DOCUMENT_NODES as u64).saturating_mul(2).saturating_add((ui_contract::UI_TEXT_MAX_BYTES as u64).saturating_mul(2)).saturating_add(32);
        let grant = cx.retained_grant();
        if cx.fuel_remaining() < fuel || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < WindowLaneResource::request_ack_copy_bytes() { return Ok(false); }
        cx.consume_fuel(fuel);
        if !self.manifest_current() { return Err(semio_framework_value::ValueError::invariant("scene resource candidate changed").into()); }
        let manifest = self.manifest.as_ref().unwrap();
        let Some(reader) = self.resource.as_mut() else { return Ok(false) };
        let Some((ordinal, resource, page)) = reader.pending_action() else { return Ok(false) };
        if manifest.segment(ordinal).is_none_or(|(marker, _, _)| marker.resource != resource) { return Err(semio_framework_value::ValueError::invariant("scene resource request identity changed").into()); }
        let sent = manifest.with_owner(ordinal, |window, owner| send(window, self.window_generation, owner, resource, page)).ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource request owner missing"))?;
        if !sent { return Ok(false); }
        let progress = reader.acknowledge_action(ordinal, resource, page, grant).ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource request acknowledgment changed"))?;
        cx.consume_retained(progress)?; Ok(true)
    }

    fn clear_request(&mut self, cx: &mut semio_framework_job::StepContext<'_>, send: impl FnOnce(&str, u64, &str, WindowResource, u32) -> bool) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let fuel = (ui_contract::UI_TEXT_MAX_BYTES as u64).saturating_mul(2).saturating_add(32);
        if cx.should_yield() || cx.fuel_remaining() < fuel || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < WindowLaneResource::request_ack_copy_bytes() { return Ok(false); }
        let reader = self.resource.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource clear source absent"))?;
        let Some((ordinal, resource, _)) = reader.forced_clear_action() else { return Ok(true) };
        let sent = reader.with_segment_owner(|window, owner| send(window, self.window_generation, owner, resource, 0)).ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource clear path absent"))?;
        cx.consume_fuel(fuel);
        if !sent { return Ok(false); }
        let progress = reader.acknowledge_forced_clear(ordinal, resource, grant).ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource clear acknowledgment changed"))?;
        cx.consume_retained(progress)?; Ok(true)
    }

    fn retire_resource(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(reader) = self.resource.as_mut() else { return Ok(true) };
        if !reader.close_cursor_step(cx)? { return Ok(false); }
        let owner = reader.retirement_mut();
        if !owner.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.selected_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            return Ok(false);
        }
        let copied = WindowLaneResource::birth_copy_bytes(); let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        cx.consume_fuel(1); *self.resource = None; Ok(true)
    }

    pub fn store_lane(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() { return Ok(false); }
        let fuel = (ui_contract::UI_DOCUMENT_NODES as u64).saturating_mul(2).saturating_add((semio_ui_scene::World3dSceneLane::ALL.len() + semio_ui_scene::Canvas2dSceneLane::ALL.len() + 1) as u64).saturating_add(32);
        if cx.fuel_remaining() < fuel { return Ok(false); }
        cx.consume_fuel(fuel);
        if !self.manifest_current() { return Err(semio_framework_value::ValueError::invariant("scene resource candidate changed").into()); }
        let manifest = self.manifest.as_ref().unwrap();
        let selection_document = if manifest.lane() == semio_ui_scene::SceneResourceLane::Board2d(semio_ui_scene::Board2dSceneLane::Selection) {
            let Some(document) = self.tree.document() else { return Ok(false) };
            if !manifest.matches(document, self.window_generation) { return Err(semio_framework_value::ValueError::invariant("Board selection document changed").into()); }
            BoardSelectionDocumentBinding::new(document)
        } else { None };
        if !self.verified.matches_owner(self.window_generation, manifest.surface_id(), manifest.surface_key()) { return Err(semio_framework_value::ValueError::invariant("scene resource bank belongs to another candidate").into()); }
        let Some(reader) = self.resource.as_mut() else { return Ok(false) };
        if !reader.matches_lane(manifest.bytes(), manifest.expected_hash()) || reader.next_segment() != manifest.len() { return Ok(false); }
        if !reader.lane_verified().map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "scene resource lane verification refused"))? { return Ok(false); }
        let grant = cx.retained_grant();
        let binding_bytes = if selection_document.is_some() { std::mem::size_of::<Option<BoardSelectionDocumentBinding>>() } else { 0 };
        let copied = WindowLaneResource::birth_copy_bytes().saturating_add(std::mem::size_of::<String>()).saturating_add(std::mem::size_of::<VerifiedWorldLane>()).saturating_add(binding_bytes);
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
        let Some(mut progress) = self.verified.store(self.window_generation, manifest.surface_id(), manifest.surface_key(), manifest.lane(), reader, grant) else { return Ok(false) };
        if let Some(binding) = selection_document {
            self.verified.get_mut(manifest.lane()).expect("stored Board selection lane").selection_document = Some(binding);
        }
        progress.copied_bytes = progress.copied_bytes.saturating_add(WindowLaneResource::birth_copy_bytes()).saturating_add(binding_bytes);
        cx.consume_retained(progress)?; *self.resource = None; Ok(true)
    }

    pub fn handoff_lane(&mut self, surface: ui_contract::UiNodeId, lane: semio_ui_scene::SceneResourceLane, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() { return Ok(false); }
        let fuel = (ui_contract::UI_DOCUMENT_NODES as u64).saturating_mul(4).saturating_add(32);
        let raster = lane == semio_ui_scene::SceneResourceLane::Canvas2d(semio_ui_scene::Canvas2dSceneLane::RasterSources);
        let shared_fuel = if raster { SharedUtf8::admission_work_demand() } else { 0 };
        let copied = 3 * std::mem::size_of::<String>() + std::mem::size_of::<VerifiedWorldLane>(); let grant = cx.retained_grant();
        if cx.fuel_remaining() < fuel + shared_fuel || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
        let Some(document) = self.tree.document() else { return Ok(false) };
        let Some(record) = document.record(surface) else { return Ok(false) };
        let Some(node_id) = self.tree.document_node(surface) else { return Ok(false) };
        let Some(slot) = self.verified.get_mut(lane) else { return Ok(false) };
        if slot.applied || slot.window_generation != self.window_generation || slot.surface != surface || slot.surface_key.as_str() != record.key.as_str() || slot.lane != lane { return Ok(false); }
        let Some(node) = self.tree.node_mut(node_id) else { return Ok(false) };
        let semio_ui_declaration::ui::UiNode::ComponentScene(scene) = &mut node.spec.0 else { return Ok(false) };
        let shared = SharedUtf8::admission_demand();
        if raster && (grant.maximum_capacity_bytes < shared.capacity_bytes || grant.maximum_copy_bytes - copied < shared.copy_bytes) {
            return Ok(false);
        }
        let Some(source) = slot.owner.take_original() else { return Ok(false) };
        let mut transfer = Some(source);
        let (result, work) = if raster {
            let mut displaced = None;
            let turn = semio_ui_retained_tree::reconcile::handoff_verified_canvas2d_raster_digest(
                scene, slot.bytes, slot.hash, &mut transfer, &mut displaced, grant,
            );
            if let Some(displaced) = displaced {
                slot.retired_raster = ControlledRetirement::retain(displaced);
            }
            (turn.result, turn.work)
        } else {
            (Ok(match lane {
                semio_ui_scene::SceneResourceLane::World3d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_world3d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
                semio_ui_scene::SceneResourceLane::Canvas2d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_canvas2d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
                semio_ui_scene::SceneResourceLane::Board2d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_board2d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
                semio_ui_scene::SceneResourceLane::IconRenderRequest => semio_ui_retained_tree::reconcile::handoff_verified_icon_request_digest(scene, slot.bytes, slot.hash, &mut transfer, grant),
            }), 0)
        };
        if let Some(displaced) = transfer.take() { slot.owner = ControlledRetirement::retain(displaced); }
        let work = u64::try_from(work).ok().filter(|work| *work <= shared_fuel).ok_or_else(|| semio_framework_value::ValueError::invariant("raster handoff work exceeded its quote"))?;
        cx.consume_fuel(fuel + work);
        let mut progress = result.as_ref().ok().and_then(|progress| *progress).unwrap_or_default();
        progress.copied_items = 1;
        progress.copied_bytes = if raster { copied + progress.copied_bytes } else { copied };
        cx.consume_retained(progress)?;
        if result?.is_none() { return Err(semio_framework_value::ValueError::invariant("scene resource handoff identity changed").into()); }
        slot.applied = true;
        self.tree.mark_dirty(node_id, semio_ui_retained_tree::tree::NodeFlags::DIRTY_PAINT);
        Ok(true)
    }
}

impl SceneResourceAuthority {
    pub fn new(grant: semio_framework_job::RetainedCloneGrant) -> Self {
        Self { operation: semio_framework_job::allocate_operation_id(), generation: semio_framework_job::Generation(1), cancel: None, payload: None, bootstrap: semio_framework_value::AuthoringWallet::new(grant, u128::from(semio_framework_job::MAINTENANCE_LANE_FUEL)), cancel_close: None, sequence: 0, grant, closing: false }
    }

    pub fn set_grant(&mut self, grant: semio_framework_job::RetainedCloneGrant) { self.grant = grant; }
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn terminal_is_empty(&self) -> bool { self.cancel.is_none() && self.payload.is_none() && self.cancel_close.is_none() }

    fn settle<T>(wallet: &mut semio_framework_value::AuthoringWallet, slot: &mut Option<T>, turn: semio_framework_value::RetainedWorkOutcome<Option<(T, semio_framework_value::RetainedCloneProgress)>>, actual: Option<usize>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let (primary, effects) = match turn.result { Ok(Some((value, effects))) => { *slot = Some(value); (None, effects) }, Ok(None) => (None, Default::default()), Err(error) => { let effects = error.retained_progress(); (Some(error), effects) } };
        let mut receipt_refusal = wallet.post(effects).err();
        let mut work_refusal = wallet.charge_work(turn.work).err();
        let context_refusal = actual.filter(|bytes| *bytes != effects.retained_capacity_bytes).map(|_| semio_framework_value::ValueError::invariant("scene resource allocation receipt mismatch"));
        if let Some(primary) = primary.or_else(|| receipt_refusal.take()).or_else(|| work_refusal.take()) { return Err(semio_framework_job::OriginalTurnFailure { effects, primary: primary.into(), receipt_refusal, context_refusal, work_refusal }); }
        if let Some(primary) = context_refusal { return Err(semio_framework_job::OriginalTurnFailure { effects, primary: primary.into(), receipt_refusal: None, context_refusal: None, work_refusal: None }); }
        Ok(slot.is_some())
    }

    pub fn run<R>(&mut self, run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>) -> Result<Option<R>, semio_framework_job::OriginalTurnFailure> {
        if self.closing { return Ok(None); }
        if self.cancel.is_none() {
            let turn = semio_framework_job::CancelToken::admit_root(self.bootstrap.remaining());
            if !Self::settle(&mut self.bootstrap, &mut self.cancel, turn, None)? { return Ok(None); }
        }
        if self.payload.is_none() {
            let mut actual = None;
            let turn = semio_framework_job::JobPayloadAuthority::admit(self.operation, self.generation, self.bootstrap.remaining(), &mut actual);
            if !Self::settle(&mut self.bootstrap, &mut self.payload, turn, actual)? { return Ok(None); }
        }
        let Some(now) = semio_framework_job::default_now_us() else { return Ok(None) };
        let Some(budget) = semio_framework_job::StepBudget::from_duration(semio_framework_job::MAINTENANCE_LANE_FUEL, now, semio_framework_job::MAINTENANCE_LANE_WALL_US, self.grant) else { return Ok(None) };
        let mut progress = semio_framework_value::RetainedCloneProgress::default();
        let mut cx = semio_framework_job::StepContext::with_payload_authority(self.operation, self.generation, budget, self.cancel.as_ref().unwrap(), semio_framework_job::default_now_us, &mut self.sequence, &mut progress, self.payload.as_ref().unwrap())?;
        run(&mut cx).map(Some)
    }

    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.closing = true;
        let grant = cx.retained_grant();
        let funded = !cx.retirement_should_yield() && grant.maximum_items != 0 && grant.maximum_depth != 0;
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if let Some(payload) = self.payload.as_mut() {
            if !payload.terminal_is_empty() {
                let demand = payload.retirement_demands();
                semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(payload.close_step(effect)))?;
                return Ok(false);
            }
            if !funded { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); self.payload = None;
            return Ok(false);
        }
        if let Some(cancel) = self.cancel.take() {
            if !funded { self.cancel = Some(cancel); return Ok(false); }
            match ControlledRetirement::new(cancel) {
                Ok(close) => self.cancel_close = Some(close),
                Err((error, cancel)) => { self.cancel = Some(cancel); return Err(error.into()); }
            }
            cx.consume_retained(progress)?; cx.consume_fuel(1);
            return Ok(false);
        }
        if let Some(close) = self.cancel_close.as_mut() {
            if !close.terminal_is_empty() {
                let body = grant.maximum_copy_bytes;
                let demand = close.selected_demand(body)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| close.step(body, effect))?;
                return Ok(false);
            }
            if !funded { return Ok(false); }
            cx.consume_retained(progress)?; cx.consume_fuel(1); self.cancel_close = None;
            return Ok(false);
        }
        Ok(self.terminal_is_empty())
    }
}

/// 🗃️ The verified originals for one candidate remain resident until all lanes can be handed off.
pub struct VerifiedWorldLanes {
    slots: [Option<VerifiedWorldLane>; semio_ui_scene::World3dSceneLane::ALL.len() + semio_ui_scene::Canvas2dSceneLane::ALL.len() + semio_ui_scene::Board2dSceneLane::ALL.len() + 1],
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BoardSelectionDocumentBinding { address: usize, generation: u64, revision: ui_contract::UiRevision, source_stamp: (usize, u64) }

impl BoardSelectionDocumentBinding {
    fn new(document: &UiDocumentTree) -> Option<Self> {
        Some(Self { address: document as *const UiDocumentTree as usize, generation: document.generation(), revision: document.revision(), source_stamp: document.source_stamp()? })
    }
}

pub struct VerifiedWorldLane {
    pub window_generation: u64,
    pub surface: ui_contract::UiNodeId,
    pub surface_key: ui_contract::UiText,
    pub lane: semio_ui_scene::SceneResourceLane,
    pub bytes: usize,
    pub hash: u64,
    pub applied: bool,
    pub owner: ControlledRetirement<String>,
    retired_raster: ControlledRetirement<SharedUtf8>,
    selection_shared: ControlledRetirement<SharedUtf8>,
    selection_document: Option<BoardSelectionDocumentBinding>,
}

impl VerifiedWorldLane {
    #[cfg(test)]
    fn bind_board_selection_document(&mut self, document: &UiDocumentTree) {
        self.selection_document = BoardSelectionDocumentBinding::new(document);
    }

    fn matches_board_selection(&self, document: &UiDocumentTree, generation: u64, surface: ui_contract::UiNodeId, key: &str) -> bool {
        self.selection_document.is_some() && self.selection_document == BoardSelectionDocumentBinding::new(document)
            && generation != 0 && self.window_generation == generation && self.surface == surface && self.surface_key.as_str() == key
            && self.lane == semio_ui_scene::SceneResourceLane::Board2d(semio_ui_scene::Board2dSceneLane::Selection) && !self.applied
    }

    /// 🫴️ Adopts the verified selection owner into a stable shared source without copying its bytes.
    pub(crate) fn begin_board_selection_read(&mut self, document: &UiDocumentTree, generation: u64, surface: ui_contract::UiNodeId, key: &str, grant: semio_framework_value::RetainedCloneGrant, actual: &mut Option<usize>) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>> {
        use semio_framework_value::RetainedWorkOutcome;
        let moved = std::mem::size_of::<String>() + std::mem::size_of::<SharedUtf8>();
        if !self.matches_board_selection(document, generation, surface, key) || !self.selection_shared.terminal_is_empty()
            || !self.owner.original_is_untouched() || self.owner.original().is_none_or(|source| source.len() != self.bytes)
            || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < moved {
            return RetainedWorkOutcome { result: Ok(None), work: 0 };
        }
        let mut inner = grant;
        inner.maximum_copy_bytes -= moved;
        let source = self.owner.take_original().expect("verified Board selection owner");
        let turn = SharedUtf8::admit(source, inner, actual);
        let result = match turn.result {
            Ok((source, mut progress)) => {
                self.selection_shared = ControlledRetirement::retain(source);
                progress.copied_bytes += moved;
                Ok(Some(progress))
            }
            Err((error, source)) => {
                self.owner = ControlledRetirement::retain(source);
                Err(error)
            }
        };
        RetainedWorkOutcome { result, work: turn.work }
    }

    /// 👁️ Borrows only the immutable lease belonging to the exact verified Board surface.
    pub(crate) fn board_selection_source<'a>(&'a self, document: &'a UiDocumentTree, generation: u64, surface: ui_contract::UiNodeId, key: &str) -> Option<(&'a str, u64)> {
        if !self.matches_board_selection(document, generation, surface, key) || !self.selection_shared.original_is_untouched() { return None; }
        let source = self.selection_shared.original()?;
        Some((source.as_str(), source.lease_id()?))
    }

    /// ↩️ Returns the unchanged source allocation when no outstanding shared aliases remain.
    pub(crate) fn end_board_selection_read(&mut self, document: &UiDocumentTree, generation: u64, surface: ui_contract::UiNodeId, key: &str, lease_id: u64, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if !self.matches_board_selection(document, generation, surface, key) || !self.owner.terminal_is_empty()
            || self.selection_shared.original().and_then(SharedUtf8::lease_id) != Some(lease_id) { return Ok(None); }
        let moved = std::mem::size_of::<String>() + std::mem::size_of::<SharedUtf8>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < moved { return Ok(None); }
        let Some(source) = self.selection_shared.take_original() else { return Ok(None) };
        match source.try_take_original(grant) {
            Ok((source, mut progress)) => {
                self.owner = ControlledRetirement::retain(source);
                progress.copied_bytes += moved;
                Ok(Some(progress))
            }
            Err((error, source)) => {
                self.selection_shared = ControlledRetirement::retain(source);
                Err(error)
            }
        }
    }
}

impl Default for VerifiedWorldLanes {
    fn default() -> Self { Self { slots: std::array::from_fn(|_| None) } }
}

impl VerifiedWorldLanes {
    pub fn is_empty(&self) -> bool { self.slots.iter().all(Option::is_none) }
    pub fn retained_capacity(&self) -> usize {
        self.slots.iter().flatten().fold(0usize, |total, slot| {
            total.saturating_add(slot.owner.original().map_or(0, String::capacity))
                .saturating_add(slot.retired_raster.original().map_or(0, SharedUtf8::original_allocation_bytes))
                .saturating_add(slot.selection_shared.original().map_or(0, SharedUtf8::original_allocation_bytes))
        })
    }
    pub fn matches_owner(&self, generation: u64, surface: ui_contract::UiNodeId, key: &str) -> bool { self.slots.iter().flatten().all(|slot| slot.window_generation == generation && slot.surface == surface && slot.surface_key.as_str() == key) }
    pub fn matches_kind(&self, kind: semio_ui_scene::SceneResourceKind) -> bool { self.slots.iter().flatten().all(|slot| slot.lane.kind() == kind) }
    fn index(lane: semio_ui_scene::SceneResourceLane) -> Option<usize> { match lane { semio_ui_scene::SceneResourceLane::World3d(lane) => semio_ui_scene::World3dSceneLane::ALL.iter().position(|candidate| *candidate == lane), semio_ui_scene::SceneResourceLane::Canvas2d(lane) => semio_ui_scene::Canvas2dSceneLane::ALL.iter().position(|candidate| *candidate == lane).map(|index| index + semio_ui_scene::World3dSceneLane::ALL.len()), semio_ui_scene::SceneResourceLane::Board2d(lane) => semio_ui_scene::Board2dSceneLane::ALL.iter().position(|candidate| *candidate == lane).map(|index| index + semio_ui_scene::World3dSceneLane::ALL.len() + semio_ui_scene::Canvas2dSceneLane::ALL.len()), semio_ui_scene::SceneResourceLane::IconRenderRequest => Some(semio_ui_scene::World3dSceneLane::ALL.len() + semio_ui_scene::Canvas2dSceneLane::ALL.len() + semio_ui_scene::Board2dSceneLane::ALL.len()) } }
    pub fn get(&self, lane: impl Into<semio_ui_scene::SceneResourceLane>) -> Option<&VerifiedWorldLane> { self.slots[Self::index(lane.into())?].as_ref() }
    pub fn get_mut(&mut self, lane: impl Into<semio_ui_scene::SceneResourceLane>) -> Option<&mut VerifiedWorldLane> { self.slots[Self::index(lane.into())?].as_mut() }

    pub fn store(&mut self, generation: u64, surface: ui_contract::UiNodeId, key: &str, lane: impl Into<semio_ui_scene::SceneResourceLane>, reader: &mut WindowLaneResource, grant: semio_framework_job::RetainedCloneGrant) -> Option<semio_framework_value::RetainedCloneProgress> {
        let lane = lane.into();
        let index = Self::index(lane)?;
        let copied = std::mem::size_of::<String>().checked_add(std::mem::size_of::<VerifiedWorldLane>())?;
        if generation == 0 || self.slots[index].is_some() || !self.matches_owner(generation, surface, key) || !self.matches_kind(lane.kind()) || grant.maximum_items == 0 || grant.maximum_copy_bytes < copied || grant.maximum_depth == 0 { return None; }
        let surface_key = ui_contract::UiText::try_from_str(key)?;
        let (source, _) = reader.take(grant)?;
        self.slots[index] = Some(VerifiedWorldLane { window_generation: generation, surface, surface_key, lane, bytes: reader.lane_bytes, hash: reader.expected_hash, applied: false, owner: ControlledRetirement::retain(source), retired_raster: ControlledRetirement::empty(), selection_shared: ControlledRetirement::empty(), selection_document: None });
        Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })
    }

    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.is_some()) else { return Ok(true) };
        let closed = Self::close_slot(slot, cx)?;
        Ok(closed && self.is_empty())
    }

    pub fn close_applied_lane_step(&mut self, lane: semio_ui_scene::SceneResourceLane, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(index) = Self::index(lane) else { return Ok(true) };
        let slot = &mut self.slots[index];
        if slot.is_none() { return Ok(true); }
        if !slot.as_ref().unwrap().applied { return Ok(false); }
        Self::close_slot(slot, cx)
    }

    fn close_slot(slot: &mut Option<VerifiedWorldLane>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let original = slot.as_mut().unwrap();
        let owner = &mut original.owner;
        if !owner.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.selected_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            return Ok(false);
        }
        let owner = &mut original.selection_shared;
        if !owner.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.selected_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            return Ok(false);
        }
        let owner = &mut original.retired_raster;
        if !owner.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.selected_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let copied = std::mem::size_of::<VerifiedWorldLane>();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        cx.consume_fuel(1);
        *slot = None;
        Ok(true)
    }
}

/// 🧮️ Exact, structurally bounded lane allocation admitted by the host's resource budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowLaneQuote { bytes: usize }

impl WindowLaneQuote {
    pub fn new(lane_bytes: usize, segments: impl IntoIterator<Item = WindowResource>, capacity_limit: usize) -> Result<Self, WindowResourceRefusal> {
        let mut bytes = 0usize;
        let mut count = 0usize;
        for segment in segments {
            count += 1;
            if count > ui_contract::UI_BUILT_CHILDREN_MAX || count > ui_contract::TREE_WINDOW_BODY_NODE_BUDGET { return Err(WindowResourceRefusal::Extent); }
            let size = segment.bytes as usize;
            if size == 0 || size > ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES { return Err(WindowResourceRefusal::Extent); }
            bytes = bytes.checked_add(size).ok_or(WindowResourceRefusal::Extent)?;
        }
        if count == 0 || bytes != lane_bytes { return Err(WindowResourceRefusal::Extent); }
        if bytes > capacity_limit { return Err(WindowResourceRefusal::Capacity); }
        Ok(Self { bytes })
    }

    pub fn bytes(self) -> usize { self.bytes }

    pub fn turn_grant(self) -> semio_framework_job::RetainedCloneGrant {
        semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096usize.max(WindowLaneResource::birth_copy_bytes() + std::mem::size_of::<String>() + std::mem::size_of::<VerifiedWorldLane>() + std::mem::size_of::<Option<BoardSelectionDocumentBinding>>()).max(WorldResourceTextCursor::marker_scan_bytes()), maximum_capacity_bytes: self.bytes, maximum_release_bytes: self.bytes, maximum_depth: 64 }
    }
}

/// 📥️ Holds the original lane allocation until its owner transfers or retires it.
pub struct WindowLaneResource {
    source: ControlledRetirement<String>,
    witness: Option<WindowResourceWitness>,
    resource: Option<WindowResource>,
    page: Option<WindowResourcePageWitness>,
    segment_end: usize,
    lane_bytes: usize,
    expected_hash: u64,
    hash: u64,
    poisoned: bool,
    cursor: Option<WorldResourceTextCursor>,
    chunk_copied: bool,
    page_start: usize,
    page_hash: u64,
    restarting: bool,
    page_ready: bool,
    next_segment: usize,
    requested: Option<(usize, WindowResource, u32)>,
    window_bytes: [u8; ui_contract::UI_TEXT_MAX_BYTES],
    window_len: usize,
    owner_bytes: [u8; 2 * ui_contract::UI_TEXT_MAX_BYTES + 32],
    owner_len: usize,
}

impl WindowLaneResource {
    pub const fn birth_copy_bytes() -> usize { std::mem::size_of::<Self>() }
    pub fn segment_birth_copy_bytes(window: &str, owner: &str) -> usize { std::mem::size_of::<WindowResourceWitness>() + std::mem::size_of::<WindowResource>() + window.len() + owner.len() + 4 * std::mem::size_of::<usize>() }
    pub const fn request_ack_copy_bytes() -> usize { std::mem::size_of::<Option<(usize, WindowResource, u32)>>() }
    pub fn new(quote: WindowLaneQuote, expected_hash: u64) -> Self {
        Self { source: ControlledRetirement::new(String::new()).unwrap_or_else(|_| unreachable!()), witness: None, resource: None, page: None, segment_end: 0, lane_bytes: quote.bytes, expected_hash, hash: 0xcbf2_9ce4_8422_2325, poisoned: false, cursor: None, chunk_copied: false, page_start: 0, page_hash: 0, restarting: false, page_ready: false, next_segment: 0, requested: None, window_bytes: [0; ui_contract::UI_TEXT_MAX_BYTES], window_len: 0, owner_bytes: [0; 2 * ui_contract::UI_TEXT_MAX_BYTES + 32], owner_len: 0 }
    }

    pub fn begin_segment(&mut self, ordinal: usize, resource: WindowResource, window: &str, owner: &str) -> Result<(), WindowResourceRefusal> {
        if ordinal != self.next_segment || self.poisoned || self.requested.is_some() || self.page.is_some() || self.witness.as_ref().is_some_and(|w| w.next().is_some()) { return Err(WindowResourceRefusal::Sequence); }
        if !resource.matches_owner(window, owner) { return Err(WindowResourceRefusal::Authority); }
        if window.len() > self.window_bytes.len() || owner.len() > self.owner_bytes.len() { return Err(WindowResourceRefusal::Extent); }
        let source = self.source.original().ok_or(WindowResourceRefusal::Sequence)?;
        self.segment_end = source.len().checked_add(resource.bytes as usize).ok_or(WindowResourceRefusal::Extent)?;
        if self.segment_end > self.lane_bytes { return Err(WindowResourceRefusal::Extent); }
        self.witness = Some(WindowResourceWitness::new(resource));
        self.resource = Some(resource);
        self.window_bytes[..window.len()].copy_from_slice(window.as_bytes()); self.window_len = window.len();
        self.owner_bytes[..owner.len()].copy_from_slice(owner.as_bytes()); self.owner_len = owner.len();
        self.next_segment += 1;
        Ok(())
    }

    pub fn begin_page(&mut self, page: WindowResourcePage) -> Result<(), WindowResourceRefusal> {
        if self.poisoned || self.page.is_some() { return Err(WindowResourceRefusal::Sequence); }
        let pending = self.witness.as_ref().ok_or(WindowResourceRefusal::Sequence)?.begin(page)?;
        self.page_start = self.source.original().ok_or(WindowResourceRefusal::Sequence)?.len();
        self.page_hash = self.hash;
        self.page = Some(pending);
        Ok(())
    }

    pub fn append_demand(&self, chunk: &str) -> Result<semio_framework_value::RetirementDemand, WindowResourceRefusal> {
        if self.poisoned || self.page.is_none() { return Err(WindowResourceRefusal::Sequence); }
        let source = self.source.original().ok_or(WindowResourceRefusal::Sequence)?;
        if chunk.len() > 4096 || source.len().checked_add(chunk.len()).ok_or(WindowResourceRefusal::Extent)? > self.segment_end { return Err(WindowResourceRefusal::Extent); }
        Ok(if source.capacity() < self.lane_bytes {
            semio_framework_value::RetirementDemand { copy_bytes: source.len(), capacity_bytes: self.lane_bytes, release_bytes: source.capacity(), depth: 1 }
        } else {
            semio_framework_value::RetirementDemand { copy_bytes: chunk.len(), depth: 1, ..Default::default() }
        })
    }

    pub fn append(&mut self, chunk: &str, work: &mut RetainedWorkLedger, actual: &mut Option<usize>) -> Result<bool, WindowResourceRefusal> {
        if self.poisoned { return Err(WindowResourceRefusal::Sequence); }
        let page = self.page.as_mut().ok_or(WindowResourceRefusal::Sequence)?;
        let source = self.source.original_mut().ok_or(WindowResourceRefusal::Sequence)?;
        if chunk.len() > 4096 { return Err(WindowResourceRefusal::Extent); }
        if source.len().checked_add(chunk.len()).ok_or(WindowResourceRefusal::Extent)? > self.segment_end { return Err(WindowResourceRefusal::Extent); }
        if source.capacity() < self.lane_bytes && !work.reserve_string(source, self.lane_bytes, actual).map_err(|_| WindowResourceRefusal::Capacity)? { return Ok(false); }
        if !work.string_push(source, chunk).map_err(|_| WindowResourceRefusal::Capacity)? { return Ok(false); }
        if let Err(error) = page.append(chunk) { self.poisoned = true; return Err(error); }
        for byte in chunk.bytes() { self.hash = (self.hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3); }
        Ok(true)
    }

    pub fn append_paid(&mut self, chunk: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let demand = self.append_demand(chunk).map_err(|_| semio_framework_value::ValueError::invariant("scene resource chunk refused"))?;
        if cx.should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let grant = cx.retained_grant();
        let units = if demand.capacity_bytes != 0 { 1 } else { (chunk.len() as u64).saturating_mul(2).saturating_add(1) };
        let Some((result, _)) = cx.with_original_effect(grant, |_, effect| {
            if !effect.performed(units)? { return Ok(None); }
            let mut work = RetainedWorkLedger::new(grant);
            let result = self.append(chunk, &mut work, effect.actual());
            let progress = work.receipt();
            if effect.actual().is_some_and(|actual| actual != progress.retained_capacity_bytes) { return Err(semio_framework_value::ValueError::invariant("scene resource allocation receipt mismatch").with_retained_progress(progress)); }
            match result {
                Ok(done) => Ok(Some((done, progress))),
                Err(_) => Err(semio_framework_value::ValueError::invariant("scene resource chunk refused").with_retained_progress(progress)),
            }
        })? else { return Ok(false) };
        match result {
            Ok(Some((done, progress))) => { cx.consume_retained(progress)?; Ok(done) }
            Ok(None) => Ok(false),
            Err(error) => { cx.consume_retained(error.retained_progress())?; Err(error.into()) }
        }
    }

    pub fn begin_page_cursor(&mut self, document: &UiDocumentTree, marker: ui_contract::UiNodeId, page: WindowResourcePage, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.cursor.is_some() || cx.should_yield() { return Ok(false); }
        let grant = cx.retained_grant();
        let copied = WorldResourceTextCursor::birth_copy_bytes().saturating_add(std::mem::size_of::<WindowResourcePageWitness>());
        if grant.maximum_copy_bytes < copied { return Ok(false); }
        let Some((cursor, mut progress)) = WorldResourceTextCursor::new_scene(document, marker, page, grant).map_err(|_| semio_framework_value::ValueError::invariant("scene resource page cursor refused"))? else { return Ok(false) };
        progress.copied_bytes = copied;
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        self.begin_page(cursor.page().ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource page cursor missing page"))?).map_err(|_| semio_framework_value::ValueError::invariant("scene resource page identity refused"))?;
        self.cursor = Some(cursor);
        Ok(true)
    }

    pub fn advance_page_cursor(&mut self, document: &UiDocumentTree, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() { return Ok(false); }
        if self.restarting { self.restart_page_step(cx)?; return Ok(false); }
        if self.page_ready {
            let copied = std::mem::size_of::<WindowResourceWitness>();
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return Ok(false); }
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
            cx.consume_fuel(1);
            self.page_ready = false;
            self.finish_page().map_err(|_| semio_framework_value::ValueError::invariant("scene resource page verification refused"))?;
            return Ok(true);
        }
        let grant = cx.retained_grant();
        if self.chunk_copied {
            let result = self.cursor.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource cursor absent"))?.commit_chunk(document, grant);
            let result = match result { Err(WorldResourceScanFault::Identity) => { self.restarting = true; self.restart_page_step(cx)?; return Ok(false); }, other => other.map_err(|_| semio_framework_value::ValueError::invariant("scene resource cursor commit refused"))? };
            let Some(progress) = result else { return Ok(false) };
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            self.chunk_copied = false;
            return Ok(false);
        }
        let cursor = self.cursor.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource cursor absent"))?;
        let work = cursor.next_work();
        if cx.fuel_remaining() < work { return Ok(false); }
        let result = cursor.step(document, grant);
        let step = match result { Err(WorldResourceScanFault::Identity) => { self.restarting = true; self.restart_page_step(cx)?; return Ok(false); }, other => other.map_err(|_| semio_framework_value::ValueError::invariant("scene resource cursor refused"))? };
        match step {
            WorldResourceText::Advanced(progress) => { cx.consume_retained(progress)?; cx.consume_fuel(work); Ok(false) }
            WorldResourceText::Chunk(chunk) => {
                cx.consume_fuel(work);
                if self.append_paid(chunk, cx)? { self.chunk_copied = true; } Ok(false)
            }
            WorldResourceText::Pending => Ok(false),
            WorldResourceText::End => { if !self.close_cursor_step(cx)? { return Ok(false); } self.page_ready = true; Ok(false) }
        }
    }

    pub fn close_cursor_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.cursor.is_none() { return Ok(true); }
        let grant = cx.retained_grant();
        let copied = WorldResourceTextCursor::birth_copy_bytes();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copied || grant.maximum_depth == 0 { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        cx.consume_fuel(1);
        self.cursor = None;
        self.chunk_copied = false;
        Ok(true)
    }

    pub fn restart_page_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.poisoned { return Err(semio_framework_value::ValueError::invariant("scene resource page is poisoned").into()); }
        if !self.close_cursor_step(cx)? { return Ok(false); }
        if self.page.is_none() { self.restarting = false; return Ok(true); }
        let grant = cx.retained_grant();
        let copied = std::mem::size_of::<String>();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copied || grant.maximum_depth == 0 { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        cx.consume_fuel(1);
        self.source.original_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("scene resource owner absent"))?.truncate(self.page_start);
        self.hash = self.page_hash;
        self.page = None;
        self.restarting = false;
        self.page_ready = false;
        Ok(true)
    }

    pub fn finish_page(&mut self) -> Result<(), WindowResourceRefusal> {
        let page = self.page.take().ok_or(WindowResourceRefusal::Sequence)?;
        let result = page.finish(self.witness.as_mut().ok_or(WindowResourceRefusal::Sequence)?);
        if result.is_err() { self.poisoned = true; }
        result
    }

    pub fn segment_complete(&self) -> bool { !self.poisoned && self.page.is_none() && self.witness.as_ref().is_some_and(|w| w.next().is_none()) }

    pub fn lane_verified(&self) -> Result<bool, WindowResourceRefusal> {
        if self.poisoned { return Err(WindowResourceRefusal::Digest); }
        if self.requested.is_some() || !self.segment_complete() { return Ok(false); }
        let length = self.source.original().ok_or(WindowResourceRefusal::Sequence)?.len();
        if length != self.lane_bytes { return Err(WindowResourceRefusal::Extent); }
        if self.hash != self.expected_hash { return Err(WindowResourceRefusal::Digest); }
        Ok(true)
    }

    pub fn next_page(&self) -> Option<u32> { self.witness.as_ref()?.next() }

    pub fn next_segment(&self) -> usize { self.next_segment }
    pub fn resource(&self) -> Option<WindowResource> { self.resource }
    pub fn with_segment_owner<R>(&self, f: impl FnOnce(&str, &str) -> R) -> Option<R> {
        let window = std::str::from_utf8(self.window_bytes.get(..self.window_len)?).ok()?;
        let owner = std::str::from_utf8(self.owner_bytes.get(..self.owner_len)?).ok()?;
        Some(f(window, owner))
    }
    pub fn matches_lane(&self, bytes: usize, hash: u64) -> bool { self.lane_bytes == bytes && self.expected_hash == hash }
    pub fn has_page_cursor(&self) -> bool { self.cursor.is_some() || self.restarting || self.page_ready }

    pub fn pending_request(&self) -> Option<(WindowResource, u32)> { if self.poisoned { None } else { Some((self.resource?, self.next_page()?)) } }

    pub fn pending_action(&self) -> Option<(usize, WindowResource, u32)> {
        let desired = self.pending_request().and_then(|(resource, page)| Some((self.next_segment.checked_sub(1)?, resource, page)));
        match (self.requested, desired) {
            (Some(current), desired) if Some(current) != desired => Some((current.0, current.1, 0)),
            (None, Some(desired)) => Some(desired),
            _ => None,
        }
    }

    pub fn forced_clear_action(&self) -> Option<(usize, WindowResource, u32)> { self.requested.map(|(ordinal, resource, _)| (ordinal, resource, 0)) }

    pub fn acknowledge_forced_clear(&mut self, ordinal: usize, resource: WindowResource, grant: semio_framework_job::RetainedCloneGrant) -> Option<semio_framework_value::RetainedCloneProgress> {
        if self.forced_clear_action() != Some((ordinal, resource, 0)) || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < Self::request_ack_copy_bytes() { return None; }
        self.requested = None;
        Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: Self::request_ack_copy_bytes(), ..Default::default() })
    }

    pub fn acknowledge_action(&mut self, ordinal: usize, resource: WindowResource, page: u32, grant: semio_framework_job::RetainedCloneGrant) -> Option<semio_framework_value::RetainedCloneProgress> {
        if self.pending_action() != Some((ordinal, resource, page)) || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < Self::request_ack_copy_bytes() { return None; }
        self.requested = if page == 0 { None } else { Some((ordinal, resource, page)) };
        Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: Self::request_ack_copy_bytes(), ..Default::default() })
    }

    pub fn take(&mut self, grant: semio_framework_job::RetainedCloneGrant) -> Option<(String, semio_framework_value::RetainedCloneProgress)> {
        if !self.lane_verified().ok()? { return None; }
        let copied = std::mem::size_of::<String>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copied || grant.maximum_depth == 0 { return None; }
        self.source.take_original().map(|source| (source, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }

    pub fn retirement_mut(&mut self) -> &mut ControlledRetirement<String> { &mut self.source }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
