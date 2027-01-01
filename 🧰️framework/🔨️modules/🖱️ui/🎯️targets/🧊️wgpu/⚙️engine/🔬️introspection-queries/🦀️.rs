//! 🔬️ Introspection queries: the window and surface queries, the retained input draft, the presented tree sources and the scene lookups. See [`super`].

use super::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

fn resource_scene_matches(contract:ui_contract::SurfaceKind,declaration:semio_ui_declaration::ui::SurfaceKind,world:bool,canvas:bool,board:bool,icon:bool)->bool{
    match (contract,declaration) {
        (ui_contract::SurfaceKind::World3d,semio_ui_declaration::ui::SurfaceKind::World3d)=>world,
        (ui_contract::SurfaceKind::Canvas2d,semio_ui_declaration::ui::SurfaceKind::Canvas2d)=>canvas,
        (ui_contract::SurfaceKind::Board2d,semio_ui_declaration::ui::SurfaceKind::Board2d)=>board,
        (ui_contract::SurfaceKind::IconRender,semio_ui_declaration::ui::SurfaceKind::IconRender)=>icon,
        _=>false,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CarrierState { Unresolved, Inline, Resource }

fn classify_scene_carrier(count: usize, first: Option<(bool, bool)>) -> CarrierState {
    if count != 1 { return CarrierState::Unresolved; }
    match first { None => CarrierState::Unresolved, Some((true, true)) => CarrierState::Resource, Some(_) => CarrierState::Inline }
}

/// 🔎️ One bounded candidate record checked for an actual scene page carrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SceneResourceProbe { Pending, Next, Found(UiNodeId), End }

// #region engine
//#region 🔬️Introspection
/// 📖️ Read-only accessors for the wgpu↔React parity structural-dump harness (see
/// `.🧬semio/🦑️repo/🎫️tickets/26/07/11/WGPU-RENDERER-FULL-PARITY` and `framework/renderer/wgpu`'s own
/// `🔬️Introspection` region, which is the actual JSON-building caller): exposes just enough of
/// `Ui`'s private `windows`/`theme` state for a caller to walk a window's retained `UiTree` (via
/// `UiTree::node`/`UiTree::children`, both already public) and know which theme it last painted
/// with. Purely additive and read-only — no new engine behavior, nothing here is called from
/// `apply_tree`/`frame`/`dispatch_event`'s own pipeline.
impl Ui {
    /// 🩺️ Names the current bounded resource stage for terminal diagnostics.
    pub fn candidate_resource_stage(&self, window_id: &str) -> &'static str {
        self.windows.get(window_id).map_or("window-missing", |window| window.scene_resource_driver.phase_name())
    }

    /// ⚡️ Skips scene-resource probing for unmarked candidates with no retained resource custody.
    pub fn candidate_needs_scene_resource_probe(&self, window_id: &str) -> bool {
        self.windows.get(window_id).is_some_and(|window| window.candidate_scene_resource_lane || window.scene_resource.is_some() || window.scene_manifest.is_some() || !window.verified_scene_lanes.is_empty())
    }

    /// 🎯️ Binds the resource driver to the single mounted surface selected by the gate.
    pub fn select_candidate_resource_surface(&mut self, window_id: &str, surface: UiNodeId) -> bool {
        let Some(window) = self.windows.get_mut(window_id) else { return false };
        if window.tree.document().is_none() { return false; }
        window.scene_resource_driver.select_surface(surface)
    }

    /// ♻️ Requests paid cancellation of scene custody when a candidate becomes entirely inline.
    pub fn discard_candidate_scene_resources_if_present(&mut self, window_id: &str) -> bool {
        let Some(window) = self.windows.get_mut(window_id) else { return false };
        if window.scene_resource.is_none() && window.scene_manifest.is_none() && window.verified_scene_lanes.is_empty() { if let Some(document) = window.tree.document() { window.scene_resource_driver.complete_inline_discovery(document.generation(), document.revision()); } return false; }
        window.scene_resource_driver.begin_discard();
        true
    }

    /// 🔒️ Keeps an unresolved resource candidate from being sealed while preserving its prior presentation.
    pub fn set_candidate_resource_hold(&mut self, window_id: &str, hold: bool) {
        if let Some(window) = self.windows.get_mut(window_id) {
            let ready = window.candidate_scene_resources_ready();
            window.scene_resource_visibility_hold = hold || !ready;
        }
    }

    /// 🔄️ Invalidates any partial handoff when reconciliation reprojects the candidate scene.
    pub fn candidate_resource_reconciled(&mut self, window_id: &str) {
        if let Some(window) = self.windows.get_mut(window_id) { window.scene_resource_driver.candidate_reconciled(); }
    }

    /// 🔎️ Recognizes resource markers only beneath a matching mounted scene lane carrier.
    pub fn candidate_scene_resource_probe(&self, window_id: &str, generation: u64, index: usize, cx: &mut semio_framework_job::StepContext<'_>) -> SceneResourceProbe {
        if cx.should_yield() { return SceneResourceProbe::Pending; }
        let Some(window) = self.windows.get(window_id) else { return SceneResourceProbe::Pending };
        if window.closing.is_some() || generation == 0 || window.accessibility_generation != generation { return SceneResourceProbe::Pending; }
        let Some(document) = window.tree.document() else { return SceneResourceProbe::Pending };
        let Some(record) = document.nodes.get_index(index) else { return SceneResourceProbe::End };
        let ui_contract::Component::Surface(props) = &record.component else { cx.consume_fuel(1); return SceneResourceProbe::Next };
        if !matches!(props.kind, ui_contract::SurfaceKind::World3d | ui_contract::SurfaceKind::Canvas2d | ui_contract::SurfaceKind::Board2d | ui_contract::SurfaceKind::IconRender) { cx.consume_fuel(1); return SceneResourceProbe::Next; }
        let n = ui_contract::UI_DOCUMENT_NODES as u64;
        let fuel = n.saturating_mul(n).saturating_mul(2).saturating_add(n);
        if cx.fuel_remaining() < fuel { return SceneResourceProbe::Pending; }
        cx.consume_fuel(fuel);
        let Some(node) = window.tree.document_node(record.id).and_then(|id| window.tree.node(id)) else { return SceneResourceProbe::Pending };
        let UiNode::ComponentScene(scene) = &node.spec.0 else { return SceneResourceProbe::Pending };
        let references = match props.kind {
            ui_contract::SurfaceKind::World3d if resource_scene_matches(props.kind, scene.component_kind, scene.world_3d.is_some(), scene.canvas_2d.is_some(), scene.board2d.is_some(), scene.icon_render.is_some()) => scene.world_3d.as_ref().map(|value| value.lanes.as_slice()),
            ui_contract::SurfaceKind::Canvas2d if resource_scene_matches(props.kind, scene.component_kind, scene.world_3d.is_some(), scene.canvas_2d.is_some(), scene.board2d.is_some(), scene.icon_render.is_some()) => scene.canvas_2d.as_ref().map(|value| value.lanes.as_slice()),
            ui_contract::SurfaceKind::Board2d if resource_scene_matches(props.kind, scene.component_kind, scene.world_3d.is_some(), scene.canvas_2d.is_some(), scene.board2d.is_some(), scene.icon_render.is_some()) => scene.board2d.as_ref().map(|value| value.lanes.as_slice()),
            ui_contract::SurfaceKind::IconRender if resource_scene_matches(props.kind, scene.component_kind, scene.world_3d.is_some(), scene.canvas_2d.is_some(), scene.board2d.is_some(), scene.icon_render.is_some()) => scene.icon_render.as_ref().map(|value| value.lanes.as_slice()),
            _ => None,
        };
        let Some(references) = references else { return SceneResourceProbe::Pending };
        for reference in references {
            let Some(lane_key) = semio_ui_wgpu_engine_surface::declared_scene_lane_key(props.kind, &reference.lane) else { return SceneResourceProbe::Pending };
            let mut matching = record.children.iter().filter_map(|id| document.record(*id)).filter(|child| child.key.as_str() == lane_key);
            let first = matching.next();
            let count = usize::from(first.is_some()) + usize::from(matching.next().is_some());
            let child = first.and_then(|carrier| carrier.children.get(0)).and_then(|id| document.record(*id));
            let shape = child.map(|child| (matches!(&child.component, ui_contract::Component::Container(_)), child.key.as_str().starts_with("framework.resource.")));
            match classify_scene_carrier(count, shape) { CarrierState::Unresolved => return SceneResourceProbe::Pending, CarrierState::Resource => return SceneResourceProbe::Found(record.id), CarrierState::Inline => {} }
        }
        SceneResourceProbe::Next
    }

    /// 📏️ Quotes the resource turn from the validated manifest and the host's explicit ceiling.
    pub fn candidate_resource_turn_grant(&self, window_id: &str, capacity_limit: usize) -> Result<semio_framework_job::RetainedCloneGrant, semio_framework_job::OriginalTurnFailure> {
        let Some(window) = self.windows.get(window_id) else { return Err(semio_framework_value::ValueError::invariant("scene resource window absent").into()) };
        if let Some(manifest) = window.scene_manifest.as_ref().filter(|manifest| manifest.segment(0).is_some()) {
            if window.verified_scene_lanes.get(manifest.lane()).is_none() && manifest.bytes() > capacity_limit.saturating_sub(window.verified_scene_lanes.retained_capacity()) { return Err(semio_framework_value::ValueError::invariant("scene resource host capacity refused").into()); }
        }
        let capacity = window.scene_manifest.as_ref().filter(|manifest| manifest.segment(0).is_some()).map_or(64 * 1024, |manifest| manifest.bytes().max(64 * 1024));
        if capacity > capacity_limit { return Err(semio_framework_value::ValueError::invariant("scene resource host capacity refused").into()); }
        let copied = semio_ui_world_resources::WorldManifestCursor::birth_copy_bytes().max(semio_ui_wgpu_engine_surface::WindowLaneResource::birth_copy_bytes() + std::mem::size_of::<String>() + std::mem::size_of::<semio_ui_wgpu_engine_surface::VerifiedWorldLane>()).saturating_add(256 * (ui_contract::UI_TEXT_MAX_BYTES + 64));
        Ok(semio_framework_job::RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: copied, maximum_capacity_bytes: capacity, maximum_release_bytes: capacity_limit, maximum_depth: 64 })
    }

    /// 🧵️ Drives a window's independent resource authority on this thread while lending only disjoint candidate fields.
    pub fn run_candidate_resource_turn<R>(&mut self, window_id: &str, generation: u64, grant: semio_framework_job::RetainedCloneGrant, parent: &mut semio_framework_job::StepContext<'_>, run: impl FnOnce(semio_ui_wgpu_engine_surface::WindowSceneResourceParts<'_>, &mut semio_framework_job::StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>) -> Result<Option<R>, semio_framework_job::OriginalTurnFailure> {
        if parent.should_yield() { return Ok(None); }
        let Some(window) = self.windows.get_mut(window_id) else { return Ok(None) };
        if window.closing.is_some() || generation == 0 || window.accessibility_generation != generation { return Ok(None); }
        if window.scene_authority.is_none() {
            let copied = std::mem::size_of::<semio_ui_wgpu_engine_surface::SceneResourceAuthority>();
            let available = parent.retained_grant();
            if available.maximum_items == 0 || available.maximum_depth == 0 || available.maximum_copy_bytes < copied { return Ok(None); }
            parent.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
            parent.consume_fuel(1);
            window.scene_authority = Some(semio_ui_wgpu_engine_surface::SceneResourceAuthority::new(grant));
        }
        let UiWindow { tree, scene_manifest, scene_resource, verified_scene_lanes, scene_authority, scene_resource_driver, .. } = window;
        let authority = scene_authority.as_mut().unwrap();
        authority.set_grant(grant);
        authority.run(|cx| run(semio_ui_wgpu_engine_surface::WindowSceneResourceParts { tree, manifest: scene_manifest, resource: scene_resource, verified: verified_scene_lanes, driver: scene_resource_driver, window_generation: generation }, cx))
    }

    /// 🪟️ Every window id this façade currently tracks retained state for (`HashMap` iteration
    /// order — not insertion order; a caller needing a deterministic pick must sort/filter itself).
    pub fn window_ids(&self) -> impl Iterator<Item = &str> {
        self.windows.ids().map(AsRef::as_ref)
    }

    /// ⏰️ Resolves one stable registry slot for a caller-owned `0..UI_LAYOUT_SURFACE_SLOTS` cursor.
    pub fn clock_surface_at(&self, slot: usize) -> Option<(&str, UiSurfaceToken)> {
        let token = self.windows.token_at(slot)?;
        self.windows.get_token(token).filter(|window| window.closing.is_none())?;
        self.windows.id(token).map(|id| (id.as_ref(), token))
    }

    /// 📐️ `window_id`'s last `set_viewport`/`frame` viewport, if that window has any retained state.
    pub fn viewport(&self, window_id: &str) -> Option<(f32, f32)> {
        self.windows.get(window_id).map(|window| window.viewport)
    }

    /// 🌴️ Every windowed Tree container `window_id` presents, measured against the scroll viewport it paints in — the host half
    /// of the tree window observer (`mounted_layout::tree_window_measures`, the twin of React's `treeWindowContainersUnder`):
    /// `(viewport height, containers)`, or `None` when the surface presents no windowed container.
    pub fn tree_window_measures(&self, window_id: &str) -> Option<(f64, Vec<semio_ui_wgpu_light::tree_window::TreeWindowContainerMeasure>)> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none())?;
        let tree = if window.presented_ready { &window.presented_tree } else { &window.tree };
        semio_ui_wgpu_mounted_layout::tree_window_measures(tree, &self.theme, window.viewport, window.router.flow().block == ui_contract::FlowBlock::Up)
    }

    /// 🌲️ Read-only access to `window_id`'s retained tree (root + `Node` arena) for a caller to walk.
    pub fn tree(&self, window_id: &str) -> Option<&UiTree> {
        self.windows.get(window_id).map(|window| if window.presented_ready { &window.presented_tree } else { &window.tree })
    }

    /// 🧾️ Captures only an addressed input commit's current focused edit buffer.
    pub fn retained_input_draft(&self, window_id: &str, intent: &semio_ui_action::UiIntentCommand) -> Option<RetainedInputDraft> {
        if intent.trigger != ui_contract::Trigger::Commit { return None; }
        let surface = self.windows.token(window_id)?;
        let tree = self.tree(window_id)?;
        let id = tree.document_node(UiNodeId(intent.address.node))?;
        let node = tree.node(id)?;
        let UiNode::Input(input) = &node.spec.0 else { return None; };
        if node.intent.as_ref()?.address != intent.address { return None; }
        Some(RetainedInputDraft { surface, node: id, key: node.key.clone(), text: node.state.edit.as_ref()?.text.clone(), action: input.on_change.clone() })
    }

    /// 🛟️ Restores an explicitly discarded submission while preserving newer text and replacement generations.
    pub fn discard_retained_input_draft(&mut self, window_id: &str, submitted: &RetainedInputDraft) -> bool {
        if self.windows.token(window_id) != Some(submitted.surface) { return false; }
        let Some(window) = self.windows.get_mut(window_id).filter(|window| window.closing.is_none()) else { return false };
        let tree = if window.presented_ready { &mut window.presented_tree } else { &mut window.tree };
        let Some(node) = tree.node_mut(submitted.node).filter(|node| node.key == submitted.key && matches!(&node.spec.0, UiNode::Input(input) if input.on_change == submitted.action)) else { return false };
        let Some(published) = semio_ui_wgpu_events::editable_value(&node.spec.0) else { return false };
        let Some(edit) = node.state.edit.as_mut().filter(|edit| edit.text == submitted.text && edit.composition.is_none()) else { return false };
        edit.text = published;
        edit.caret = edit.text.len(); edit.anchor = edit.caret; edit.composition = None; edit.scroll_x = 0.0;
        node.state.submitted_edit = false;
        node.state.number_refusal = None;
        tree.mark_dirty(submitted.node, NodeFlags::DIRTY_PAINT);
        if window.presented_ready {
            window.advance_presented_interaction();
            mark_window_paint_dirty(window);
        }
        true
    }

    /// 💬️ The disabled row action whose reason hint `window_id` shows (audit W1E-1) — its row's document id, the action index and
    /// the reason it shows — read from the router that owns input.
    pub fn revealed_row_reason(&self, window_id: &str) -> Option<(UiNodeId, usize, String)> {
        let window = self.windows.get(window_id)?;
        let (tree, router) = if window.presented_ready { (&window.presented_tree, &window.presented_router) } else { (&window.tree, &window.router) };
        let (row, index) = router.revealed_row_reason()?;
        Some((tree.document_id(row)?, index, semio_ui_wgpu_events::disabled_row_action_reason(tree, row, index)?.to_string()))
    }

    /// 🗂️ The absolute rect of `row`'s `index`-th action icon in `window_id` — where a pointer fires or hovers it and its reason
    /// hint anchors.
    pub fn row_action_icon_rect(&self, window_id: &str, row: UiNodeId, index: usize) -> Option<semio_ui_theme::geometry::Rect> {
        let window = self.windows.get(window_id)?;
        let (tree, router) = if window.presented_ready { (&window.presented_tree, &window.presented_router) } else { (&window.tree, &window.router) };
        router.row_action_icon_rect(tree, tree.document_node(row)?, index)
    }

    /// 🥞️ Reports accepted floating content that must remain above browser external hosts.
    pub fn presented_has_overlay(&self, window_id: &str, surface: UiSurfaceToken) -> bool {
        if self.windows.id(surface).is_none_or(|id| id.as_ref() != window_id) {
            return true;
        }
        self.windows.get_token(surface).is_none_or(|window| !window.presented_ready || !window.presented_router.open_overlays().is_empty() || window.presented_tooltip.is_some())
    }

    /// 🧪️ Moves one existing fixture tree into an empty admitted accepted window; no GPU acceptance is asserted.
    #[cfg(any(test,feature="testkit"))]
    pub fn donate_original_presented_fixture_tree(&mut self,surface:UiSurfaceToken,original:&mut Option<UiTree>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
        let window=self.windows.get_token_mut(surface).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original accepted fixture surface is absent"))?;
        if window.presented_source.is_some()||window.presented_ready||window.presented_tree.root.is_some()||original.is_none(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original accepted fixture source or receiver custody refused").into())}
        window.presented_tree=original.take().unwrap();window.presented_revision=window.presented_tree.document().map_or(1,|document|document.revision().0);window.presented_accessibility_generation=1;window.presented_ready=true;
        cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(true)
    }
    /// 🧫️ Returns that same original fixture owner only after every actual accepted-source loan was returned.
    #[cfg(any(test,feature="testkit"))]
    pub fn take_original_presented_fixture_tree(&mut self,surface:UiSurfaceToken,target:&mut Option<UiTree>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
        let window=self.windows.get_token_mut(surface).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original accepted fixture surface is absent"))?;
        if window.presented_source.is_some()||target.is_some(){return Ok(false)}
        *target=Some(std::mem::replace(&mut window.presented_tree,UiTree::new()));window.presented_ready=false;
        cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(true)
    }
    /// 🎟️ Admits one exact accepted-tree alias through the initiating caller's original stock and clock.
    pub fn admit_presented_tree_source(&mut self,surface:UiSurfaceToken,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<UiPresentedTreeLoan>,semio_framework_job::OriginalTurnFailure>{
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        let Some(window)=self.windows.get_token_mut(surface).filter(|window|window.closing.is_none()&&window.presented_ready)else{return Ok(None)};
        if window.presented_source.is_some(){return Ok(None)}
        let identity=UiPresentedSourceIdentity{operation:cx.operation(),generation:cx.generation(),revision:window.presented_revision,accessibility:window.presented_accessibility_generation,interaction:window.presented_interaction_epoch,clock:cx.clock_source()as usize,deadline:cx.original_absolute_deadline_us()};
        window.presented_source=Some(identity);cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(Some(UiPresentedTreeLoan{surface,identity,active:true}))
    }
    /// 👓️ Borrows the original accepted owner without copying a tree, document or params source.
    pub fn original_presented_tree_source(&self,loan:&UiPresentedTreeLoan)->Option<&UiTree>{
        let window=self.windows.get_token(loan.surface)?;if !loan.active||window.presented_source!=Some(loan.identity)||window.presented_revision!=loan.identity.revision||window.presented_accessibility_generation!=loan.identity.accessibility||window.presented_interaction_epoch!=loan.identity.interaction{return None}Some(&window.presented_tree)
    }
    /// 🤝️ Returns the same alias before accepted-tree replacement or retirement resumes.
    pub fn return_presented_tree_source(&mut self,loan:&mut UiPresentedTreeLoan,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if !loan.active{return Ok(true)}let identity=loan.identity;
        if(identity.operation,identity.generation,identity.clock,identity.deadline)!=(cx.operation(),cx.generation(),cx.clock_source()as usize,cx.original_absolute_deadline_us()){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"accepted tree alias requires its original caller").into())}
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
        let window=self.windows.get_token_mut(loan.surface).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"accepted tree alias lost its original surface"))?;
        if window.presented_source!=Some(identity){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"accepted tree alias owner changed before return").into())}
        window.presented_source=None;loan.active=false;cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(true)
    }

    /// 🎬️ Exposes only the tree whose surface identity was acknowledged by GPU presentation.
    pub fn presented_tree(&self, window_id: &str, surface: UiSurfaceToken) -> Option<&UiTree> {
        if self.windows.id(surface).is_none_or(|id| id.as_ref() != window_id) {
            return None;
        }
        self.windows.get_token(surface).filter(|window| window.closing.is_none() && window.presented_ready).map(|window| &window.presented_tree)
    }

    /// 🖌️ Read-only candidate tree for the paint/hit-registration owner before presentation.
    pub fn candidate_tree(&self, window_id: &str) -> Option<&UiTree> {
        self.windows.get(window_id).map(|window| &window.tree)
    }

    pub fn presented_document_id(&self, window_id: &str, node: NodeId) -> Option<UiNodeId> {
        self.windows.get(window_id)?.presented_tree.document_id(node)
    }

    pub fn presented_node_at(&self, window_id: &str, surface: UiSurfaceToken, document_id: UiNodeId) -> Option<NodeId> {
        if self.windows.id(surface).is_none_or(|id| id.as_ref() != window_id) {
            return None;
        }
        let window = self.windows.get_token(surface).filter(|window| window.closing.is_none() && window.presented_ready)?;
        window.presented_tree.document_node(document_id)
    }

    pub fn retained_document_id(&self, window_id: &str, node: NodeId) -> Option<UiNodeId> {
        let window = self.windows.get(window_id)?;
        if window.presented_ready {
            window.presented_tree.document_id(node)
        } else {
            window.tree.document_id(node)
        }
    }

    pub fn candidate_document_id(&self, window_id: &str, node: NodeId) -> Option<UiNodeId> {
        self.windows.get(window_id)?.tree.document_id(node)
    }

    /// 🧬️ Returns the retained tree identity revision used to reject stale interactive intents.
    pub fn tree_revision(&self, window_id: &str) -> Option<u64> {
        self.windows.get(window_id).map(|window| if window.presented_ready { window.presented_revision } else { window.revision })
    }

    pub fn surface_generation(&self, window_id: &str) -> Option<u64> {
        self.windows.get(window_id).map(|window| if window.presented_ready { window.presented_accessibility_generation } else { window.accessibility_generation })
    }

    pub fn candidate_surface_generation(&self, window_id: &str) -> Option<u64> {
        self.windows.get(window_id).map(|window| window.accessibility_generation)
    }

    /// 🪪️ Admits resource feedback only for a live presented or candidate document owner.
    pub fn accepts_resource_generation(&self, window_id: &str, generation: u64) -> bool {
        generation != 0 && self.windows.get(window_id).is_some_and(|window| {
            window.closing.is_none() && ((window.presented_ready && window.presented_accessibility_generation == generation)
                || (window.tree.document().is_some() && window.accessibility_generation == generation))
        })
    }

    /// 📍️ The `ComponentScene` leaf under a WINDOW-LOCAL point, resolved through the same
    /// reverse-paint-order walk a real press uses (`events::hit_test`) and the same ancestor-offset
    /// accumulation `scene_slots` does — but WITHOUT mutating focus, capture, hover or the tree.
    /// This is the read-only query a right-click needs: the host has to know which surface (and with
    /// what geometry) a context menu is about to be built for before any event is dispatched, and
    /// dispatching a `PointerDown` to find out would move focus and arm a press capture.
    ///
    /// A point on chrome inside the scene's own subtree still answers that scene, because the walk
    /// climbs `parent` links until it finds one — the same rule React's `onContextMenu` gets for free
    /// from DOM event bubbling.
    /// 📖️ The text field under a point and its selected text (empty while collapsed, or before the field was focused): the read-only query a secondary press needs to offer Cut, Copy, Paste and Select all for a field, as the browser's own input menu does. Number fields count; a password field never reveals its selection.
    pub fn text_input_at(&self, window_id: &str, x: f32, y: f32) -> Option<(NodeId, String)> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none())?;
        let tree = if window.presented_ready { &window.presented_tree } else { &window.tree };
        let mut cursor = Some(semio_ui_wgpu_events::hit_test(tree, tree.root?, x, y)?);
        while let Some(id) = cursor {
            let node = tree.node(id)?;
            if let UiNode::Input(input) = &node.spec.0 {
                if !matches!(input.input_kind.as_str(), "text" | "longText" | "number" | "email" | "url" | "tel") { return None; }
                let selection = node.state.edit.as_ref().filter(|edit| edit.anchor != edit.caret).and_then(|edit| edit.text.get(edit.anchor.min(edit.caret)..edit.anchor.max(edit.caret))).unwrap_or_default();
                return Some((id, selection.to_owned()));
            }
            cursor = node.parent;
        }
        None
    }

    pub fn scene_at(&self, window_id: &str, x: f32, y: f32) -> Option<UiSceneHit> {
        let window = self.windows.get(window_id).filter(|window| window.closing.is_none())?;
        let tree = if window.presented_ready { &window.presented_tree } else { &window.tree };
        let root = tree.root?;
        let mut cursor = Some(semio_ui_wgpu_events::hit_test(tree, root, x, y)?);
        while let Some(id) = cursor {
            if let Some(slot) = scene_slot_for_node_absolute(tree, id) {
                return Some(slot);
            }
            cursor = tree.node(id)?.parent;
        }
        None
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn progressive_layout_preview(&self, window_id: &str) -> Option<MountedLayoutResult> {
        self.windows.get(window_id).and_then(|window| window.layout_preview)
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn progressive_glyph_preview(&self, window_id: &str) -> Option<RetainedGlyphPreview> {
        self.windows.get(window_id).and_then(|window| window.glyph_preview)
    }

    /// 🎨️ The theme this façade last painted every window with (`Theme` is `Copy`).
    pub fn theme(&self) -> Theme {
        self.theme
    }

    /// 🎯️ Whether `window_id`'s retained content currently has a focused node — `false` if that
    /// window has no retained state at all. Lets a host (`w2-input-wiring`,
    /// `.🧬semio/🦑️repo/🎫️tickets/26/07/11/WGPU-RENDERER-FULL-PARITY/report-w2-input-wiring.md`) decide whether real
    /// keyboard/IME events belong to this window's content (route via `dispatch_event`) or should
    /// fall back to chrome-level shortcuts. Forwards to `EventRouter::is_focused`, itself added this
    /// same pass — both purely additive reads, no change to `dispatch_event`'s own focus logic.
    pub fn window_has_focus(&self, window_id: &str) -> bool {
        self.windows.get(window_id).is_some_and(|window| window.presented_ready && window.presented_router.is_focused())
    }

    /// 🖱️ The window whose retained content currently holds pointer capture, if any — a host routes
    /// every pointer move THERE while a gesture is live, regardless of what its own flat hit
    /// registry answers for the current point.
    ///
    /// 🩸️ Without it a `Slider` (or `Ring`) drag died the instant the pointer left the control's own
    /// rect: the host resolved the point to some other target, stopped feeding the router moves, and
    /// the value froze mid-drag — while a browser keeps the gesture with the element that captured
    /// it until release (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    /// 🪟️ Returns the pointer that owns capture in this presented window.
    pub fn window_pointer_capture(&self, window_id: &str) -> Option<u64> {
        let window = self.windows.get(window_id).filter(|window| window.presented_ready)?;
        window.presented_router.capture_pointer_id()
    }

    pub fn window_with_pointer_capture(&self, pointer_id: u64) -> Option<&str> {
        self.windows.ids().map(AsRef::as_ref).find(|window_id| self.window_pointer_capture(window_id) == Some(pointer_id))
    }

    pub fn any_pointer_capture(&self) -> Option<(&str, u64)> {
        self.windows.ids().map(AsRef::as_ref).find_map(|window_id| {
            let window = self.windows.get(window_id)?;
            window.presented_ready.then(|| window.presented_router.capture_pointer_id()).flatten().map(|pointer_id| (window_id, pointer_id))
        })
    }
}
//#endregion 🔬️Introspection
// #endregion engine
