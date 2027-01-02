//! 🪟️ The window projections of the render bundle: engagements, measures, pending effects and the context menu, read off the committed document snapshot.

use std::collections::HashMap;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_plugin_decl_views::{ArtifactView, ConfigView, InteractionView};
use semio_plugin_window_transient::window_transient::TransientView;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_framework::kernel::Effect;
use semio_plugin_instance_extension::InstanceExtension;
use semio_framework::{Fault, FaultFrom, ViewModel};
use semio_ui_contract::*;
use semio_ui_layout::layout::{ContextMenuItemSpec, ContextMenuRequest, WindowEngagement, WindowMeasure};
use store::{MemberFactory, ReferenceSpaceMember};
use crate::render_bundle::RenderCtx;

#[path = "📌️scoped/🦀️.rs"]
mod scoped;
use scoped::admit_mounted_panel_refresh;

fn admit_mounted_refresh(pending: bool, outbox: &mut semio_plugin_ownership::bounded_ownership::ArtifactFixedQueue<semio_framework::kernel::UiDirtyScope>, acknowledge: impl FnOnce()) -> bool {
    if !pending { return true; }
    if outbox.items.iter().any(|scope| matches!(scope, semio_framework::kernel::UiDirtyScope::Full)) { acknowledge(); return true; }
    if outbox.push(semio_framework::kernel::UiDirtyScope::Full).is_err() { return false; }
    acknowledge();
    true
}

fn mounted_preparation_retry(demand: Option<semio_framework_value::RetirementDemand>, grant: semio_framework_value::RetainedCloneGrant, ceiling: semio_framework_value::RetainedCloneGrant) -> Result<bool, Fault> {
    let Some(demand) = demand else { return Ok(false) };
    if semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand, grant) { return Ok(false); }
    if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand, ceiling) { return Err(plugin_sdk_fault("mounted preparation demand exceeds its authored policy")); }
    Ok(true)
}

fn context_menu_window_matches(request: &ContextMenuRequest, view: &ViewModel) -> bool {
    request.window_instance_id.as_deref().is_some_and(|id| view.window_id.as_deref() == Some(id) && view.window_instances.iter().any(|window| window.id == id))
}

#[cfg(test)]
mod context_menu_window_tests {
    use super::*;

    #[test]
    fn captures_only_the_exact_scoped_rostered_window() {
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_instances = vec![semio_framework::ViewWindowInstance { id: "left".into(), window_kind_id: "board".into() }, semio_framework::ViewWindowInstance { id: "right".into(), window_kind_id: "board".into() }];
        view.window_id = Some("left".into());
        let mut request = ContextMenuRequest { menu: semio_ui_layout::layout::UiMenuRef { id: "board".into(), args: None }, surface: None, window_instance_id: Some("left".into()), point: None };
        assert!(context_menu_window_matches(&request, &view));
        request.window_instance_id = Some("right".into());
        assert!(!context_menu_window_matches(&request, &view));
        request.window_instance_id = None;
        assert!(!context_menu_window_matches(&request, &view));
        request.window_instance_id = Some("left".into());
        view.window_instances.retain(|window| window.id != "left");
        assert!(!context_menu_window_matches(&request, &view));
        view.window_id = None;
        assert!(!context_menu_window_matches(&request, &view));
    }
}

#[cfg(test)]
mod mounted_refresh_tests {
    use super::*;

    #[test]
    fn scoped_mounted_refresh_matches_the_shared_cases() {
        use semio_framework::kernel::UiDirtyScope;
        for line in include_str!("🧪️tests/📌️scoped.csv").lines().skip(1) {
            let row: Vec<_> = line.split(',').collect();
            let pending = (row[0] == "true").then_some("raster.play.layers");
            let acknowledgements = std::cell::Cell::new(0);
            let mut outbox = semio_plugin_ownership::bounded_ownership::ArtifactFixedQueue::new(row[2].parse().unwrap());
            let panel = |key: &str| UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![key.into()], utilities: false, tools: false, engagements: false, measures: false, labels: false };
            match row[3] { "panel" => outbox.push(panel("raster.play.layers")).unwrap(), "other" => outbox.push(panel("other")).unwrap(), "full" => outbox.push(UiDirtyScope::Full).unwrap(), "empty" => {}, _ => panic!("invalid fixture") }
            let admitted = admit_mounted_panel_refresh(pending, row[1] == "true", &mut outbox, |_| acknowledgements.set(acknowledgements.get() + 1));
            assert_eq!(admitted, row[4] == "true", "{line}");
            assert_eq!(acknowledgements.get(), usize::from(row[5] == "true"), "{line}");
            let output = match outbox.pop() { None => "empty", Some(UiDirtyScope::Full) => "full", Some(UiDirtyScope::Partial { panel_bodies, .. }) if panel_bodies == ["raster.play.layers"] => "panel", Some(UiDirtyScope::Partial { .. }) => "other", _ => panic!("unexpected scope") };
            assert_eq!(output, row[6], "{line}");
            assert!(outbox.pop().is_none(), "{line}");
        }
    }

    #[test]
    fn scoped_refresh_retries_without_losing_or_reacknowledging_the_debt() {
        use semio_framework::kernel::UiDirtyScope;
        let pending = std::cell::Cell::new(Some("raster.play.layers"));
        let acknowledgements = std::cell::Cell::new(0);
        let mut outbox = semio_plugin_ownership::bounded_ownership::ArtifactFixedQueue::new(1);
        outbox.push(UiDirtyScope::None).unwrap();
        let acknowledge = |key| { assert_eq!(pending.replace(None), Some(key)); acknowledgements.set(acknowledgements.get() + 1); };
        assert!(!admit_mounted_panel_refresh(pending.get(), false, &mut outbox, acknowledge));
        assert_eq!(pending.get(), Some("raster.play.layers"));
        assert_eq!(outbox.pop(), Some(UiDirtyScope::None));
        assert!(!admit_mounted_panel_refresh(pending.get(), true, &mut outbox, acknowledge));
        assert!(outbox.pop().is_none());
        assert!(admit_mounted_panel_refresh(pending.get(), false, &mut outbox, acknowledge));
        assert!(outbox.pop().unwrap().wants_panel_body("raster.play.layers"));
        assert!(admit_mounted_panel_refresh(pending.get(), false, &mut outbox, acknowledge));
        assert_eq!(acknowledgements.get(), 1);
        assert!(outbox.pop().is_none());
    }

    #[test]
    fn a_full_outbox_keeps_the_refresh_until_it_can_be_admitted() {
        use semio_framework::kernel::UiDirtyScope;
        let pending = std::cell::Cell::new(true);
        let mut outbox = semio_plugin_ownership::bounded_ownership::ArtifactFixedQueue::new(1);
        outbox.push(UiDirtyScope::None).unwrap();
        assert!(!admit_mounted_refresh(pending.get(), &mut outbox, || pending.set(false)));
        assert!(pending.get());
        assert_eq!(outbox.pop(), Some(UiDirtyScope::None));
        assert!(admit_mounted_refresh(pending.get(), &mut outbox, || pending.set(false)));
        assert!(!pending.get());
        assert_eq!(outbox.pop(), Some(UiDirtyScope::Full));
        assert!(admit_mounted_refresh(pending.get(), &mut outbox, || panic!("a cleared debt is not acknowledged twice")));
        assert!(outbox.pop().is_none());
        outbox.push(UiDirtyScope::Full).unwrap();
        pending.set(true);
        assert!(admit_mounted_refresh(pending.get(), &mut outbox, || pending.set(false)));
        assert!(!pending.get());
        assert_eq!(outbox.len(), 1, "an already-admitted full refresh coalesces the debt");
    }

    #[test]
    fn mounted_refresh_admission_matches_the_shared_cases() {
        use semio_framework::kernel::UiDirtyScope;
        for line in include_str!("🧪️tests/🔣️.csv").lines().skip(1) {
            let row: Vec<_> = line.split(',').collect();
            let pending = std::cell::Cell::new(row[0] == "true");
            let mut outbox = semio_plugin_ownership::bounded_ownership::ArtifactFixedQueue::new(row[1].parse().unwrap());
            match row[2] { "none" => outbox.push(UiDirtyScope::None).unwrap(), "full" => outbox.push(UiDirtyScope::Full).unwrap(), "empty" => {}, _ => panic!("invalid fixture") }
            let admitted = admit_mounted_refresh(pending.get(), &mut outbox, || pending.set(false));
            assert_eq!(admitted, row[3] == "true");
            assert_eq!(pending.get(), row[4] == "true");
            let output = match outbox.pop() { None => "empty", Some(UiDirtyScope::None) => "none", Some(UiDirtyScope::Full) => "full", _ => panic!("unexpected scope") };
            assert_eq!(output, row[5]);
        }
    }

    #[test]
    fn preparation_retry_distinguishes_transient_grants_from_an_unfundable_policy() {
        use semio_framework_value::{RetainedCloneGrant, RetirementDemand};
        for line in include_str!("🧪️tests/📏️retry.csv").lines().skip(1) {
            let row: Vec<_> = line.split(',').collect();
            let grant = |offset: usize| RetainedCloneGrant { maximum_items: row[offset].parse().unwrap(), maximum_copy_bytes: row[offset + 1].parse().unwrap(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: row[offset + 2].parse().unwrap() };
            let demand = (row[0] == "some").then_some(RetirementDemand { copy_bytes: 100, depth: 1, ..Default::default() });
            let result = match mounted_preparation_retry(demand, grant(1), grant(4)) { Ok(true) => "retry", Ok(false) => "idle", Err(_) => "fault" };
            assert_eq!(result, row[7], "{line}");
        }
    }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> RenderCtx<'ctx, A, M, X> {
    /// 🕹️ Snapshots read-only interaction state before borrowing the mutable render components.
    pub async fn window_engagements(&mut self, view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        if self.refresh_cache().await.is_err() {
            return HashMap::new();
        }
        let interaction_state = self.interaction.interaction_state(&self.stores).await;
        let interaction_hover = self.interaction.interaction_hover.clone();
        let Some(interaction_peers) = self.roster.peer_presence.as_ref() else { return HashMap::new(); };
        let interaction_peers = std::sync::Arc::clone(interaction_peers);
        let draft_references = self.time_travel.draft_references();
        let interaction_hover_owners = self.interaction.interaction_hover_owners.clone();
        let interaction = InteractionView::new(&interaction_state, &interaction_hover, interaction_peers.as_ref(), &draft_references).with_hover_owners(&interaction_hover_owners);
        let operation_progress = self.tools.operation_progress_snapshot();
        let render_operation = self.tools.live_render_operation(&self.mounted_policy, &self.stores);
        let parent_document_id = self.stores.store.envelope().id.clone();
        let RenderCtx { stores, history: command_history, child_composition, tool_runs, time_travel, tool_machines, .. } = self;
        let (_, snapshot, config, history) = command_history.cache.as_ref().expect("cache refreshed above");
        let doc = ArtifactView::with_render_context(
            time_travel.render_snapshot_or(tool_runs, tool_machines.overlay_or(snapshot), child_composition.child_content_generation).as_ref(),
            history.as_ref(),
            ChildContentView::clone(time_travel.render_children_or(tool_runs, &child_composition.child_content_root)),
            render_operation,
            &parent_document_id,
            None,
        )
        .await
        .with_original_tool_run(tool_runs.original_view_for(view_state.window_id.as_deref(), child_composition.child_content_generation))
        .with_tool_run_poll(tool_runs.poll_view_for(view_state.window_id.as_deref()))
        .with_instance(self.tools.instance_operation_owner.clone())
        .with_operations(&operation_progress);
        let mut engagements = HashMap::new();
        for window in view_state.window_instances.iter().take(UI_RESIDENT_SLOTS) {
            let Some(window_view_state) = view_state.scope_window_instance(&window.id) else { continue };
            let window_config = match stores.window_config_store.capture(Some(&window_view_state)).await {
                Ok(snapshot) => snapshot,
                Err(_) => continue,
            };
            let window_transient = match stores.window_transient_store.capture(Some(&window_view_state)) {
                Ok(snapshot) => snapshot,
                Err(_) => continue,
            };
            let cfg = ConfigView { snapshot: tool_machines.config_overlay_or(config).as_ref(), window: window_config.as_ref().map(|authority| stores.window_config_store.preview_or(&authority.snapshot)) };
            let transient_root = stores.transient_store.current_root();
            let transient = TransientView { snapshot: transient_root.as_ref(), window: window_transient.as_ref().map(|authority| &authority.snapshot) };
            let mut projected = A::window_engagements_with_request_context(&doc, &cfg, &window_view_state, &transient, &interaction).await;
            if let Some(engagement) = projected.remove(&window.id).or_else(|| projected.remove(&window.window_kind_id)) {
                engagements.insert(window.id.clone(), engagement);
            }
        }
        engagements
    }

    pub async fn window_measures(&mut self, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        if self.refresh_cache().await.is_err() {
            return HashMap::new();
        }
        let interaction_state = self.interaction.interaction_state(&self.stores).await;
        let interaction_hover = self.interaction.interaction_hover.clone();
        let Some(interaction_peers) = self.roster.peer_presence.as_ref() else { return HashMap::new(); };
        let interaction_peers = std::sync::Arc::clone(interaction_peers);
        let draft_references = self.time_travel.draft_references();
        let interaction_hover_owners = self.interaction.interaction_hover_owners.clone();
        let interaction = InteractionView::new(&interaction_state, &interaction_hover, interaction_peers.as_ref(), &draft_references).with_hover_owners(&interaction_hover_owners);
        let render_operation = self.tools.live_render_operation(&self.mounted_policy, &self.stores);
        let parent_document_id = self.stores.store.envelope().id.clone();
        let RenderCtx { stores, history: command_history, child_composition, tool_runs, time_travel, tool_machines, .. } = self;
        let (_, snapshot, config, history) = command_history.cache.as_ref().expect("cache refreshed above");
        let doc = ArtifactView::with_render_context(
            time_travel.render_snapshot_or(tool_runs, tool_machines.overlay_or(snapshot), child_composition.child_content_generation).as_ref(),
            history.as_ref(),
            ChildContentView::clone(time_travel.render_children_or(tool_runs, &child_composition.child_content_root)),
            render_operation,
            &parent_document_id,
            None,
        )
        .await
        .with_original_tool_run(tool_runs.original_view_for(view_state.window_id.as_deref(), child_composition.child_content_generation))
        .with_tool_run_poll(tool_runs.poll_view_for(view_state.window_id.as_deref()))
        .with_instance(self.tools.instance_operation_owner.clone());
        let mut measures = HashMap::new();
        for window in view_state.window_instances.iter().take(UI_RESIDENT_SLOTS) {
            let Some(window_view_state) = view_state.scope_window_instance(&window.id) else { continue };
            let window_config = match stores.window_config_store.capture(Some(&window_view_state)).await {
                Ok(snapshot) => snapshot,
                Err(_) => continue,
            };
            let window_transient = match stores.window_transient_store.capture(Some(&window_view_state)) {
                Ok(snapshot) => snapshot,
                Err(_) => continue,
            };
            let cfg = ConfigView { snapshot: tool_machines.config_overlay_or(config).as_ref(), window: window_config.as_ref().map(|authority| stores.window_config_store.preview_or(&authority.snapshot)) };
            let transient_root = stores.transient_store.current_root();
            let transient = TransientView { snapshot: transient_root.as_ref(), window: window_transient.as_ref().map(|authority| &authority.snapshot) };
            let mut projected = A::window_measures_with_request_context(&doc, &cfg, &window_view_state, &transient, &interaction).await;
            if let Some(window_measures) = projected.remove(&window.id).or_else(|| projected.remove(&window.window_kind_id)) {
                measures.insert(window.id.clone(), window_measures);
            }
        }
        measures
    }

    pub async fn tool_measures(&mut self, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        if self.refresh_cache().await.is_err() {
            return HashMap::new();
        }
        let window_config = match self.stores.window_config_store.capture(Some(view_state)).await {
            Ok(snapshot) => snapshot,
            Err(_) => return HashMap::new(),
        };
        let render_operation = self.tools.live_render_operation(&self.mounted_policy, &self.stores);
        let parent_document_id = self.stores.store.envelope().id.clone();
        let RenderCtx { app: _, history: command_history, child_composition, tool_runs, time_travel, tool_machines, .. } = self;
        let (_, snapshot, config, history) = command_history.cache.as_ref().expect("cache refreshed above");
        let doc = ArtifactView::with_render_context(
            time_travel.render_snapshot_or(tool_runs, tool_machines.overlay_or(snapshot), child_composition.child_content_generation).as_ref(),
            history.as_ref(),
            ChildContentView::clone(time_travel.render_children_or(tool_runs, &child_composition.child_content_root)),
            render_operation,
            &parent_document_id,
            None,
        )
        .await
        .with_original_tool_run(tool_runs.original_view_for(view_state.window_id.as_deref(), child_composition.child_content_generation))
        .with_tool_run_poll(tool_runs.poll_view_for(view_state.window_id.as_deref()))
        .with_instance(self.tools.instance_operation_owner.clone());
        let cfg = ConfigView { snapshot: tool_machines.config_overlay_or(config).as_ref(), window: window_config.as_ref().map(|authority| self.stores.window_config_store.preview_or(&authority.snapshot)) };
        A::tool_measures(&doc, &cfg, view_state).await
    }

    /// 🔒️ Polls the retained operation owner and live run against the committed document snapshot, after every mounted Window owns its config partition.
    pub async fn pending_effects(&mut self,view:Option<&ViewModel>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Vec<Effect>>,semio_framework_job::OriginalTurnFailure>{
        let frontier = (self.stores.store.generation_now(), self.stores.store.content_revision_now());
        if self.ingest.document_blocks_pending_effects() || self.ingest.poll_snapshot_read.as_ref().is_some_and(|held| !held.holds(frontier.0, frontier.1)) { drop(self.ingest.poll_snapshot_read.take()); }
        if self.ingest.document_blocks_pending_effects() || cx.should_yield() { return Ok(None); }
        if !self.stores.window_config_store.ensure_for_roster(view, cx)? { return Ok(None); }
        self.refresh_cache().await?;
        let render_operation=self.tools.live_render_operation(&self.mounted_policy, &self.stores);
        let Some(grant)=semio_plugin_decl_views::MountedSnapshotReadPreparation::grant(self.mounted_policy.preparation,cx)else{return Ok(None)};
        let (_, snapshot, _, _) = self.history.cache.as_ref().ok_or_else(|| plugin_sdk_fault("pending poll cache unavailable"))?;
        let before = cx.retained_progress();
        let ready = cx.with_retained_loan(grant, |cx| A::mounted_job_prepare_snapshot_read_with_owner(&self.tools.instance_operation_owner, render_operation, snapshot.as_ref(), &self.stores.window_config_store, &self.stores.window_transient_store, view, self.child_composition.document_incarnation, grant, cx))?;
        let prepared = cx.retained_progress() != before;
        let refresh_pending = A::mounted_ui_refresh_pending(render_operation.app_instance_id);
        if !admit_mounted_refresh(refresh_pending, &mut self.tools.typed_ui_outbox, || { A::take_mounted_ui_refresh(render_operation.app_instance_id); }) || refresh_pending { return Ok(None); }
        let owner = &self.tools.instance_operation_owner;
        let panel = A::mounted_ui_refresh_panel(owner, render_operation.app_instance_id);
        if !admit_mounted_panel_refresh(panel, cx.is_cancelled(), &mut self.tools.typed_ui_outbox, |panel| { A::take_mounted_ui_refresh_panel(owner, render_operation.app_instance_id, panel); }) || panel.is_some() { return Ok(None); }
        if !ready && prepared { return Ok(None); }
        if !ready && mounted_preparation_retry(A::mounted_job_preparation_retry_demand(render_operation, snapshot.as_ref()), grant, self.mounted_policy.preparation)? { return Ok(None); }
        if !ready { drop(self.ingest.poll_snapshot_read.take()); }
        let snapshot_read = if !ready { None } else if let Some(held) = self.ingest.poll_snapshot_read.take() { Some(held.into_read()) } else {
            if !self.ingest.snapshot_read_headroom(&mut *self.stores,&mut *self.interaction,0,cx)? { return Ok(None); }
            Some(self.stores.store.snapshot_read().map_err(|error| error.into_fault())?)
        };
        let effects={
            let(_,snapshot,config,_)=self.history.cache.as_ref().ok_or_else(||plugin_sdk_fault("pending poll cache unavailable"))?;
            let incarnation=snapshot_read.as_ref().and_then(|read|read.try_get()).filter(|source|std::ptr::eq(*source,snapshot.as_ref())).map(|_|self.child_composition.document_incarnation);
            let doc=semio_plugin_decl_views::ArtifactPendingView::new(snapshot.as_ref(),&self.child_composition.child_content_root,render_operation,&self.stores.store.envelope().id,snapshot_read,self.tool_runs.poll_view_for(view.and_then(|view|view.window_id.as_deref())),self.tool_machines.provisional_generation(),&self.tools.instance_operation_owner).with_committed_incarnation(incarnation).with_peer_overlay(A::peer_overlay_fingerprint(&semio_plugin_decl_views::PresencePeersView::new(self.stores.presence_store.peers_root().as_ref())));
            let cfg=ConfigView{snapshot:config.as_ref(),window:None};
            let effects=A::pending_effects(&self.tools.instance_operation_owner,&doc,&cfg,view).await;
            (effects,doc.take_snapshot_read().ok())
        };
        let (effects,recovered)=effects;
        self.ingest.poll_snapshot_read=recovered.map(|read|store::os_store::snapshot_read::FrontierRead::new(frontier.0,frontier.1,read));
        Ok(Some(self.child_composition.keep_polled_load_effects(&*self.stores,effects).await))
    }

    /// 🗂️ Applies the idempotent context-menu organizer at the common emission boundary; a focused window that already left the roster contributes no window config instead of silencing the menu.
    pub async fn context_menu(&mut self, request: &ContextMenuRequest, view_state: &ViewModel) -> Vec<ContextMenuItemSpec> {
        if self.refresh_cache().await.is_err() {
            return Vec::new();
        }
        let interaction_state = self.interaction.interaction_state(&self.stores).await;
        let interaction_hover = self.interaction.interaction_hover.clone();
        let Some(interaction_peers) = self.roster.peer_presence.as_ref() else { return Vec::new(); };
        let interaction_peers = std::sync::Arc::clone(interaction_peers);
        let draft_references = self.time_travel.draft_references();
        let interaction_hover_owners = self.interaction.interaction_hover_owners.clone();
        let interaction = InteractionView::new(&interaction_state, &interaction_hover, interaction_peers.as_ref(), &draft_references).with_hover_owners(&interaction_hover_owners);
        let window_config = self.stores.window_config_store.capture(Some(view_state)).await.unwrap_or(None);
        let window_transient = if context_menu_window_matches(request, view_state) { self.stores.window_transient_store.capture(Some(view_state)).ok().flatten() } else { None };
        let render_operation = self.tools.live_render_operation(&self.mounted_policy, &self.stores);
        let parent_document_id = self.stores.store.envelope().id.clone();
        let current_snapshot = self.stores.store.snapshot_owner();
        let RenderCtx { app: _, history: command_history, child_composition, tools, .. } = self;
        let (_, snapshot, config, history) = command_history.cache.as_ref().expect("cache refreshed above");
        let committed_incarnation = std::sync::Arc::ptr_eq(&current_snapshot, snapshot).then_some(child_composition.document_incarnation);
        let doc = ArtifactView::with_render_context(snapshot.as_ref(), history.as_ref(), ChildContentView::clone(&child_composition.child_content_root), render_operation, &parent_document_id, None).await.with_committed_render_snapshot(committed_incarnation).with_instance(tools.instance_operation_owner.clone()).with_linked_window_transient(window_transient.as_ref().map(|authority| &authority.snapshot));
        let cfg = ConfigView { snapshot: config.as_ref(), window: window_config.as_ref().map(|authority| &authority.snapshot) };
        let items = A::context_menu_with_request_context(request, &doc, &cfg, view_state, &interaction, &tools.registry).await;
        semio_ui_layout::layout::organize_context_menu(items, &|id| tools.registry.category_of(id))
    }
}
