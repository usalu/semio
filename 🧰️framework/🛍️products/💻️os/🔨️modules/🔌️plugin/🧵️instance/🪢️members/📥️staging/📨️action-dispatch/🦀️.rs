//! 📨️ Action dispatch of the mounted artifact instance: the invocation of one action address and the resumption of a task emit. See [`super`].

use super::*;

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> MembersCtx<'ctx, A, M, X> {
    pub async fn handle_action_invocation(&mut self, address: &semio_framework::manifest::ActionAddress, source_args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, window_selection: bool, picker_custody: bool, mounted_origin: Option<semio_framework::kernel::MountedUiActionOrigin>, meta: &mut Option<ActionMeta>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure> {
        if matches!(address.action_id.as_str(), "undo" | "redo") {
            return Err(plugin_sdk_fault("history commands are not window actions").into());
        }
        if matches!(address.action_id.as_str(), "copy" | "cut" | "paste") {
            return Err(plugin_sdk_fault("clipboard commands are not window actions").into());
        }
        let owner_app_id = self.app.instance_id().await;
        if address.app_id != owner_app_id {
            return Err((plugin_sdk_fault(format!("action app owner {} does not match {}", address.app_id, owner_app_id))).into());
        }
        if address.window_instance_id.trim().is_empty() {
            return Err((plugin_sdk_fault("action window instance id must be non-empty")).into());
        }
        let example_command_kind = (address.action_id == semio_plugin_command::CATALOGUE_EXAMPLE_ACTION_ID && self.tools.registry.get(&address.action_id).is_none()).then(|| self.tools.registry.get_command(&address.action_id).map(|command| command.kind)).flatten();
        let reserved_kind = framework_reserved_action_kind(&address.action_id).or_else(|| (address.action_id == semio_plugin_command::CATALOGUE_EXAMPLE_ACTION_ID && self.tools.registry.get(&address.action_id).is_none() && example_command_kind.is_none()).then_some(ActionKind::Mutation));
        if reserved_kind.is_none() {
            if !self.tools.registry.has_mode(&address.mode_id).await {
                return Err((plugin_sdk_fault(format!("unknown action mode owner {}", address.mode_id))).into());
            }
            if active_mode_id != Some(address.mode_id.as_str()) {
                return Err((plugin_sdk_fault(format!("action {} belongs to inactive mode {}", address.action_id, address.mode_id))).into());
            }
        }
        let kind = match self.tools.registry.window_action(&address.window_kind_id, &address.action_id).await {
            Some(definition) => definition.kind,
            None => example_command_kind.or(reserved_kind).ok_or_else(|| plugin_sdk_fault(format!("window kind {} does not own action {}", address.window_kind_id, address.action_id)))?,
        };
        if !self.ingress.action_source_capture_ready(&address.action_id, cx){cx.note_silent_gate("action-invocation#source-capture-pending",None);return Ok(None)}
        let log_generation_before = self.history.log_generation;
        let previous_kind = self.host_events.invocation_kind.replace(kind);
        let result = self.as_command().dispatch_action(&address.action_id, source_args, original_fault, false, window_selection, picker_custody, mounted_origin, meta, identity, cx).await;
        self.host_events.invocation_kind = previous_kind;
        let Some(result) = result? else{cx.note_silent_gate("action-invocation#dispatch-pending",None);return Ok(None)};
        Ok(Some(self.as_render().finish_recorded(log_generation_before, &address.action_id, result).await))
    }

    /// 🪟️ Applies one committed agent verb's previewed view lanes: the config and draft operations and, under the ticket
    /// `held` (zero for none), the selection, window configuration, presence and transient state its preview kept. The
    /// document lane stays empty.
    pub async fn apply_view_ops(&mut self, held: u64, config_ops: Vec<u8>, draft_ops: Vec<u8>, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        use semio_plugin_reactor_app::app_runtime_helpers::decode_task_emission_lane;
        let log_generation_before = self.history.log_generation;
        let config_mutations = decode_task_emission_lane::<A::ConfigMutation>(&config_ops)?;
        let draft_mutations = decode_task_emission_lane::<A::DraftMutation>(&draft_ops)?;
        let kept = match held {
            0 => None,
            ticket => Some(self.tools.held_view_lanes.iter().position(|lanes| lanes.ticket == ticket).and_then(|index| self.tools.held_view_lanes.remove(index)).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("view-lanes.expired"), format!("the held view lanes {ticket} of this verb are gone; run the verb again")))?),
        };
        let mut meta = meta.clone();
        let mut emit = Emit { config_mutations, draft_mutations, ..Default::default() };
        let mut ephemeral = None;
        let mut interaction_verbs = Vec::new();
        if let Some(kept) = kept {
            meta.view_state = kept.view_state;
            emit.window_config_mutations = kept.window_config;
            emit.interaction_writes = kept.interaction_writes;
            interaction_verbs = kept.interaction_verbs;
            ephemeral = Some((kept.presence, kept.transient, kept.window_transient));
        }
        let result = self.as_dispatch().dispatch_emit("agent-view-ops", emit, &meta, identity).await?;
        let fold = self.as_render().fold_inline_interaction_verbs("agent-view-ops", interaction_verbs, &meta, result.ui_scope.clone(), identity).await;
        if let Some(diagnostic) = fold.diagnostics.first() {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("view-lanes.refused"), diagnostic.message.clone()));
        }
        if let Some((presence, transient, window_transient)) = ephemeral {
            let refused = |reason: String| Fault::new(FaultOrigin::Framework, FaultCode::new("view-lanes.refused"), reason);
            for mutation in presence {
                let generation = self.stores.presence_store.generation_now();
                self.stores.presence_store.apply_one(generation, mutation).map_err(|(reason, _)| refused(reason))?;
            }
            for mutation in transient {
                let generation = self.stores.transient_store.generation_now();
                self.stores.transient_store.apply_one(generation, mutation).map_err(|(reason, _)| refused(reason))?;
            }
            if !window_transient.is_empty() {
                let authority = self.stores.window_transient_store.capture(meta.view_state.as_deref())?.ok_or_else(|| refused("window transient state needs one exact window of the caller's view".to_string()))?;
                for write in &window_transient {
                    self.stores.window_transient_store.write_latest(&authority, write)?;
                }
            }
        }
        self.as_render().finish_recorded(log_generation_before, "agent-view-ops", result).await;
        Ok(())
    }

    /// 🧵️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME: decodes each lane's wire ops back into this
    /// app's concrete `A::Mutation`/`A::ConfigMutation`/`A::DraftMutation` via `OpBinary::
    /// decode_op` (the SAME decode idiom `dispatch_typed_command` uses for `A::Command`) and
    /// dispatches them directly — see the trait method's own doc for why this skips `handle`.
    pub async fn resume_task_emit(&mut self, artifact_ops: Vec<u8>, config_ops: Vec<u8>, draft_ops: Vec<u8>, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<InvocationResult, Fault> {
        use semio_plugin_reactor_app::app_runtime_helpers::decode_task_emission_lane;
        let log_generation_before = self.history.log_generation;
        let artifact_mutations = decode_task_emission_lane::<A::Mutation>(&artifact_ops)?;
        let config_mutations = decode_task_emission_lane::<A::ConfigMutation>(&config_ops)?;
        let draft_mutations = decode_task_emission_lane::<A::DraftMutation>(&draft_ops)?;
        let result = self.as_dispatch().dispatch_emit("task-resume-emit", Emit { artifact_mutations, config_mutations, draft_mutations, ..Default::default() }, meta, identity).await?;
        Ok(self.as_render().finish_recorded(log_generation_before, "task-resume-emit", result).await)
    }
}
