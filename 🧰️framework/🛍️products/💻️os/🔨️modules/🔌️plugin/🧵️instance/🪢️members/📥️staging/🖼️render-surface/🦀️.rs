//! 🖼️ Render surface of the mounted artifact instance: the render of a body key, the window engagements and measures, the pending effects poll and the context menu funnel. See [`super`].

use super::*;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> MembersCtx<'ctx, A, M, X> {
    /// 📨️ A real context lends the original donor before the same retained render owner begins querying.
    pub fn receive_render_request(&mut self,body_key:&str,request:&mut Option<semio_framework::action_staging::StagedFormRequest>,view:&ViewModel,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{self.as_render().receive_render_request(body_key,request,view,cx)}
    /// 🩹️ A view the guest cannot assemble fails alone: the refusal is logged under its body key and a notice takes the view's place.
    fn refuse_view(&mut self,body_key:&str,view_state:&ViewModel,refusal:semio_plugin_ownership::sdk_fault::PluginAssemblyError,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{
        semio_plugin_abi::pure::log("error",&format!("view.refused {body_key}: {}: {}",refusal.code,refusal.message));
        let Ok(notice)=semio_plugin_window_transient::refused_view_tree(body_key,view_state.locale,&refusal) else{return self.pending.retain_render_failure(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Assembly(refusal),cx)};
        self.pending.retain_pending_render_tree(notice);
        self.pending.pending_render_tree_ready=self.pending.close_pending_render_work_on_original(cx)?==Some(true);
        Ok(self.pending.pending_render_tree_ready.then_some(()))
    }

    /// 🕰️ Framework-owned, snapshot-independent — served before any app body-key match.
    ///
    /// 🕹️ Task 5: materialized once, before either branch, then used to stamp EVERY
    /// `interaction_domain`-bound `UiTree` this render produces — see `stamp_and_cache_interaction_ui`.
    ///
    /// 🕹️ Materialized owned BEFORE the field-wise destructure below (same reasoning as
    /// `stamp_and_cache_interaction_ui`'s own comment): `interaction_hover`/`peer_presence`
    /// are only ever READ here, so a snapshot avoids an aliasing conflict against `&mut self`.
    pub async fn render(&mut self, body_key: &str, snapshot_override_json: Option<&str>, view_state: &ViewModel,cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<()>,semio_framework_job::OriginalTurnFailure> {
        if self.pending.receive_render_failure(cx)?||cx.should_yield(){return Ok(None)}
        if self.pending.pending_render_source.as_ref().is_some_and(|source| source.is_closing()) && self.pending.pending_render_tree.is_none() {
            match cx.with_original_retirement(|cx| self.pending.close_pending_render_work_on_original(cx)) {
                Ok(Some(true)) => self.pending.pending_render_tree_identity = None,
                Ok(_) => {}
                Err(failure) => return self.pending.retain_render_failure(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Original(failure), cx),
            }
            return Ok(None);
        }
        if self.pending.pending_render_source.is_none()&&self.pending.pending_render_work.is_none()&&self.pending.pending_render_tree.is_none()&&self.pending.pending_render_tree_close.is_none()&&self.pending.pending_render_tree_ready{self.pending.pending_render_tree_identity=None;self.pending.pending_render_tree_ready=false;}
        if let Some(identity)=self.pending.pending_render_tree_identity.as_mut(){identity.validate(cx)?;}else{self.pending.pending_render_tree_identity=Some(OriginalRenderTreeIdentity::capture(cx)?);}
        if self.pending.pending_render_tree.is_some(){
            if !self.pending.pending_render_tree_ready{
                match self.pending.close_pending_render_work_on_original(cx){
                    Ok(Some(true))=>self.pending.pending_render_tree_ready=true,
                    Ok(_)=>return Ok(None),
                    Err(failure)=>return self.pending.retain_render_failure(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Original(failure),cx),
                }
            }
            return Ok(self.pending.pending_render_tree_ready.then_some(()));
        }
        let original_render_result:semio_plugin_ownership::sdk_fault::OriginalRenderResult<()>=async {
        if let Some(section)=semio_framework::UiRefreshSection::from_body_key(body_key){
            let payload=match section{
                semio_framework::UiRefreshSection::Engagements=>semio_plugin_reactor_app::canonical_section_json(&self.as_render().window_engagements(view_state).await),
                semio_framework::UiRefreshSection::Measures=>semio_plugin_reactor_app::canonical_section_json(&self.as_render().window_measures(view_state).await),
                semio_framework::UiRefreshSection::Tools=>semio_plugin_reactor_app::canonical_section_json(&self.as_render().tool_measures(view_state).await),
                semio_framework::UiRefreshSection::Catalogue=>A::app_catalogue_json().await,
            };
            let tree=semio_plugin_window_transient::section_component_tree(section,&payload).map_err(|error|semio_plugin_reactor_app::plugin_internal_fault(error.to_string()))?;
            self.pending.retain_pending_render_tree(tree);
            self.pending.pending_render_tree_ready=true;
            return Ok(Some(()));
        }
        self.as_render().refresh_cache().await?;
        if body_key == FRAMEWORK_HISTORY_BODY_KEY {
            let Some((_, _, _, history)) = self.history.cache.as_ref() else {
                return Err(plugin_sdk_fault("render cache unavailable after refresh").into());
            };
            let mut time_travel = self.time_travel.panel();
            if let Some(panel) = time_travel.as_mut() {
                self.time_travel_ref().resolve_time_travel_snaps(panel, view_state);
                self.time_travel_ref().resolve_time_travel_options(panel);
                self.time_travel_ref().resolve_time_travel_reference_labels(panel);
            }
            let reprojection = self.render_ref().reprojection_status();
            let pages = self.child_composition.history_mutation_pages(&self.stores, history, time_travel.as_ref(), view_state);
            let root =
                ui_history_panel(history, time_travel.as_ref(), reprojection.as_ref(), &pages, &self.tools.registry.controller_id, view_state.locale, A::ROLE == AppRole::Viewer, self.time_travel_ref().time_travel_busy(), view_state).await?;
            self.pending.retain_pending_render_tree(built_to_component_tree(root));
            self.pending.pending_render_tree_ready=true;
            return Ok(Some(()));
        }
        if let Some(root) = X::render_body(&mut self.extension_ctx(), body_key, view_state) {
            self.pending.retain_pending_render_tree(built_to_component_tree(root?));
            self.pending.pending_render_tree_ready=true;
            return Ok(Some(()));
        }
        let interaction_state = self.interaction.interaction_state(&self.stores).await;
        let interaction_hover = self.interaction.interaction_hover.clone();
        let interaction_peers = std::sync::Arc::clone(self.roster.peer_presence.as_ref().ok_or_else(||plugin_sdk_fault("peer presence root retired before render capture"))?);
        let draft_references = self.time_travel.draft_references();
        let interaction_hover_owners = self.interaction.interaction_hover_owners.clone();
        let interaction = InteractionView::new(&interaction_state, &interaction_hover, interaction_peers.as_ref(), &draft_references).with_hover_owners(&interaction_hover_owners);
        let window_config = self.stores.window_config_store.capture(Some(view_state)).await?;
        let linked_view = A::linked_render_window(body_key, view_state).and_then(|id| view_state.scope_window_instance(id));
        let linked_window_config = if let Some(view) = linked_view.as_ref() { self.stores.window_config_store.capture(Some(view)).await? } else { None };
        let window_transient = self.stores.window_transient_store.capture(Some(view_state))?;
        let linked_target = A::render_window_transient_target(body_key, view_state);
        let linked_window_transient = if linked_target.is_some() { self.stores.window_transient_store.capture_for_render(view_state, linked_target)? } else { None };
        if let Some(json) = snapshot_override_json {
            if A::uses_render_work(body_key)&&!A::allows_direct_render_override(body_key){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained render queries require an original canonical document source").into())}
            let snapshot: A::Snapshot = semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error|plugin_sdk_fault(error.to_string()))?;
            let history = std::sync::Arc::clone(&self.history.cache.as_ref().ok_or_else(|| plugin_sdk_fault("render cache unavailable after refresh"))?.3);
            let doc = ArtifactView::new(&snapshot, history.as_ref()).with_instance(self.tools.instance_operation_owner.clone()).with_linked_window_config(linked_window_config.as_ref().map(|authority| self.stores.window_config_store.preview_or(&authority.snapshot))).with_linked_window_transient(linked_window_transient.as_ref().map(|authority| &authority.snapshot));
            let config = self.stores.config_store.snapshot().unwrap_or_else(|_| A::Config::default());
            let cfg = ConfigView { snapshot: &config, window: window_config.as_ref().map(|authority| &authority.snapshot) };
            let transient = self.stores.transient_store.current_root();
            let transient = TransientView { snapshot: transient.as_ref(), window: window_transient.as_ref().map(|authority| &authority.snapshot) };
            let Some(node) = A::render_with_peers(&self.tools.instance_operation_owner, body_key, &doc, &cfg, view_state, &transient, &interaction, &PresencePeersView::new(self.stores.presence_store.peers_root().as_ref()),cx).await? else{return Ok(None)};
            self.pending.retain_pending_render_tree(node);
            self.as_render().stamp_pending_render_interaction_ui(&interaction_state, body_key).await?;
            self.pending.pending_render_tree_ready=true;
            return Ok(Some(()));
        }
        let operation_progress = self.tools.operation_progress_snapshot();
        let render_operation = self.tools.live_render_operation(&self.mounted_policy, &self.stores);
        let parent_document_id = self.stores.store.envelope().id.clone();
        if A::uses_render_work(body_key)&&self.pending.pending_render_work.is_none(){
            if !<A::RenderWork as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported()||!<A::Snapshot as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"retained render requires controlled work and source retirement").into())}
            if cx.should_yield(){return Ok(None)}
            let Some(work)=A::begin_render_work(body_key,cx)?else{return Ok(None)};
            *self.pending.pending_render_work=Some(semio_plugin_instance_jobs::jobs_render::work::OriginalRenderWork::retain(work));
        }
        let Some(node) = ({
            let MembersCtx { app: _, history: command_history, child_composition, tool_runs, time_travel, tool_machines, .. } = self;
            let Some((_, snapshot, config, history)) = command_history.cache.as_ref() else {
                return Err(plugin_sdk_fault("render cache unavailable after refresh").into());
            };
            let source=time_travel.render_snapshot_or(tool_runs, tool_machines.overlay_or(snapshot), child_composition.child_content_generation);
            if A::uses_render_work(body_key){
                let identity=self.pending.pending_render_tree_identity.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained render source has no original identity"))?;
                if let Some(retained)=self.pending.pending_render_source.as_mut(){
                    let snapshot=retained.original(identity,cx)?.and_then(|lease|lease.0.as_ref()).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained render source alias is unavailable"))?;
                    if !std::sync::Arc::ptr_eq(snapshot, source) {
                        retained.begin_close(identity, cx)?;
                        if let Some(work) = self.pending.pending_render_work.as_mut() { work.begin_close(identity, cx)?; }
                        return Ok(None);
                    }
                }else{
                    let grant=cx.retained_grant();
                    let bytes=std::mem::size_of::<std::sync::Arc<A::Snapshot>>();
                    if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(None)}
                    *self.pending.pending_render_source=Some(semio_plugin_instance_jobs::jobs_render::work::OriginalRenderWork::retain(semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::clone(source))));
                    cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
                    cx.consume_fuel(1);
                    return Ok(None);
                }
            }
            let frontier=(self.stores.store.generation_now(),self.stores.store.content_revision_now());
            let leased=if A::uses_render_work(body_key){
                if self.ingest.poll_snapshot_read.as_ref().is_some_and(|held|!held.holds(frontier.0,frontier.1)){drop(self.ingest.poll_snapshot_read.take());}
                let Some(grant)=semio_plugin_decl_views::MountedSnapshotReadPreparation::grant(self.mounted_policy.preparation,cx)else{return Ok(None)};
                if !A::mounted_job_prepare_snapshot_read(render_operation,snapshot.as_ref(),&self.stores.window_config_store,&self.stores.window_transient_store,Some(view_state),grant).record(grant,cx)?{None}
                else if let Some(held)=self.ingest.poll_snapshot_read.take(){Some(held.into_read())}
                else{
                    if !self.ingest.snapshot_read_headroom(&mut *self.stores,&mut *self.interaction,0,cx)?{return Ok(None)}
                    Some(self.stores.store.snapshot_read().map_err(|error|error.into_fault())?)
                }
            }else{None};
            let doc = ArtifactView::with_render_context(
                source.as_ref(),
                history.as_ref(),
                ChildContentView::clone(time_travel.render_children_or(tool_runs, &child_composition.child_content_root)),
                render_operation,
                &parent_document_id,
                leased,
            )
            .await
            .with_committed_render_snapshot(std::sync::Arc::ptr_eq(source, snapshot).then_some(child_composition.document_incarnation))
            .with_original_tool_run(tool_runs.original_view_for(view_state.window_id.as_deref(), child_composition.child_content_generation))
            .with_tool_run_poll(tool_runs.poll_view_for(view_state.window_id.as_deref()))
            .with_streamed_transaction_tool(self.stores.store.open_transaction().map(|open| open.transaction.tool.as_str()))
            .with_instance(self.tools.instance_operation_owner.clone())
            .with_operations(&operation_progress)
            .with_linked_window_config(linked_window_config.as_ref().map(|authority| self.stores.window_config_store.preview_or(&authority.snapshot))).with_linked_window_transient(linked_window_transient.as_ref().map(|authority| &authority.snapshot));
            let cfg = ConfigView { snapshot: tool_machines.config_overlay_or(config).as_ref(), window: window_config.as_ref().map(|authority| self.stores.window_config_store.preview_or(&authority.snapshot)) };
            let transient = self.stores.transient_store.current_root();
            let transient = TransientView { snapshot: transient.as_ref(), window: window_transient.as_ref().map(|authority| &authority.snapshot) };
            let rendered=if A::uses_render_work(body_key){
                loop{
                let spent=cx.original_work_units_spent();
                let identity=self.pending.pending_render_tree_identity.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained render query has no original identity"))?;
                let work=self.pending.pending_render_work.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained render query has no owner"))?.original(identity,cx)?.ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained render query lost its original owner"))?;
                use semio_plugin_instance_jobs::jobs_render::work::demand::{render_readiness, render_turn_readiness, RenderReadiness};
                let remaining = cx.retained_grant();
                let readiness = if let Some(quote) = A::render_work_turn_demand(work, remaining.maximum_copy_bytes)? {
                    render_turn_readiness(
                        quote, (remaining, cx.fuel_remaining()),
                        (cx.original_source_total_grant(), cx.original_total_fuel_remaining()),
                        cx.original_turn_ceiling(), cx.is_cancelled(),
                    )
                } else {
                    let demand = A::render_work_demand(work, remaining.maximum_copy_bytes)?;
                    render_readiness(demand, remaining, cx.original_total_retained_grant(), cx.is_cancelled())
                };
                match readiness {
                    RenderReadiness::Enter => {},
                    RenderReadiness::Pending | RenderReadiness::Cancelled => return Ok(None),
                    RenderReadiness::Refused => return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"original render action exceeds its caller's independent authority").into()),
                }
                let retained=self.pending.pending_render_source.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original render source loan is missing"))?.snapshot_loan(identity,doc.snapshot,cx)?;
                let rendered=A::render_with_work_context(work,&self.tools.instance_operation_owner,body_key,retained,&doc,&cfg,view_state,&transient,&interaction,cx).await?;
                if rendered.is_some()||cx.should_yield()||cx.original_work_units_spent()==spent{break rendered}
                }
            }else{
                A::render_with_peers(&self.tools.instance_operation_owner, body_key, &doc, &cfg, view_state, &transient, &interaction, &PresencePeersView::new(self.stores.presence_store.peers_root().as_ref()),cx).await?
            };
            self.ingest.poll_snapshot_read=doc.take_snapshot_read().ok().map(|read|store::os_store::snapshot_read::FrontierRead::new(frontier.0,frontier.1,read));
            rendered
        }) else{return Ok(None)};
        if node.native_resources.is_none()&&semio_ui_runtime::surface_subtree_cost(&node.root).is_err(){return Err(semio_plugin_ownership::sdk_fault::PluginAssemblyError::new("ui.fixed-capacity",format!("fixed UI admission failed at ui-document.nodes ({UI_DOCUMENT_NODES})")).into())}
        self.pending.retain_pending_render_tree(node);
        X::after_app_render(&mut self.extension_ctx(), body_key, view_state)?;
        self.as_render().stamp_pending_render_interaction_ui(&interaction_state, body_key).await?;
        self.pending.pending_render_tree_ready=self.pending.close_pending_render_work_on_original(cx)?==Some(true);
        Ok(self.pending.pending_render_tree_ready.then_some(()))
        }.await;
        match original_render_result{Ok(tree)=>Ok(tree),Err(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Assembly(refusal)) if self.pending.pending_render_tree.is_none()=>self.refuse_view(body_key,view_state,refusal,cx),Err(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Original(failure))=>self.pending.retain_render_failure(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Original(failure), cx),Err(source)=>self.pending.retain_render_failure(source, cx)}
    }
}
