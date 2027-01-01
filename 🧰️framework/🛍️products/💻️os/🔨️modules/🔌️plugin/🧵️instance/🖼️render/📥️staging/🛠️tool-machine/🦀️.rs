//! 🎵️ Staged `tool-machine` members of the `instance-render` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! 🛠️ The tool overlays: gesture, press and typing state of the continuous tools, the overlay refold and its retirement, and the test clock.
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::Emit;
use semio_framework::Fault;
use semio_plugin_decl_emission::HostEvent;
use store::Mutation;
use semio_plugin_tool_machine::PressLeaf;
use semio_plugin_tool_machine::ScrubTag;
use semio_plugin_tool_machine::ToolTag;
use semio_plugin_window_config::WindowConfigMutation;
use semio_plugin_tool_machine::gesture_host_event;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobFactory;
use pack::snapshot::ArtifactPack;
use semio_framework::FaultFrom;
use semio_framework_value_derive::FromValue;
use store::MutationDiff;
use protocol::OpBinary;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_derive::ToValue;
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use semio_plugin_window_config::WindowConfigOwner;
use semio_plugin_decl_emission::ActionMeta;
use semio_framework::kernel::ActorId;
use store::{ArtifactStore, MemberFactory, ReferenceSpaceMember};
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue;
use semio_framework::{FaultCode, FaultOrigin};
use std::future::Future;
use semio_plugin_decl_views::gesture_contract::{GestureCapture, GestureSlot};
use semio_plugin_instance_extension::InstanceExtension;
use crate::render_bundle::{RenderCtx, RenderRef};
use semio_ui_contract::*;
use semio_plugin_tool_machine::*;
use semio_plugin_tool_machine::gesture_issuer::GestureOperation;
use semio_plugin_tool_machine::gesture_issuer::{issue_live,publish_live,reserve_live};
use semio_framework_tool_machine::ToolAbortReason;
use semio_framework_tool_machine::ToolStep;
use semio_framework_tool_machine::TypingInput;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_original_aliases::OriginalAliasBatch as ToolOriginalAliasBatch;
use semio_framework_value::RetirementDemand;
use semio_framework_value::ValueError;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::RetainedWorkOutcome;
use semio_plugin_instance_jobs::jobs_close_ladder::handoff;

//#region 🔖️Driver
impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> RenderCtx<'ctx, A, M, X> {
    /// 🧪️ Pins the continuous tools' clock (`None`: the wall clock again), so a law types, pauses and lapses deterministically
    /// however slowly its machine runs.
    #[cfg(feature = "artifact-app-testing")]
    pub fn set_tool_clock_ms(&mut self, now_ms: Option<u64>) {
        self.tool_machines.now_ms = now_ms;
    }

    /// 🧊️ `frozen`: a history edit opens, so every open press and every run still open leaves zero trace (a run normally
    /// commits before the history verb reaches here). A press or run lent to the tool follow's retained read is deferred by
    /// its ledger and ends once the follow returns the read ([`Self::settle_deferred_tool_aborts`]); the refold this
    /// requests makes the follow return it.
    pub fn freeze_tool_machines(&mut self) {
        let presses = self.tool_machines.presses.abort_all(ToolAbortReason::Frozen);
        let runs = self.tool_machines.typing.abort_all(ToolAbortReason::Frozen);
        if !presses.is_empty() || !runs.is_empty() {
            self.follow_tool_machines(true);
        }
    }

    /// 🎟️ Admits the dispatch's original window gesture into a fixed runtime slot and a strong-only capture, both born inside one original effect of the caller's turn that is charged exactly its receipt.
    /// Completed decisions retain their slot until physical maintenance; occupied slots preserve the refused admission.
    pub fn admit_gesture_slot(&mut self,operation:u64,base:&[u8;32],meta:&ActionMeta,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(GestureCapture<A::Mutation>,RetainedCloneProgress),Fault>{
        let extra=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<u64>(),..Default::default()};
        let grant=effect.grant();
        if !extra.fits(grant){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"gesture admission epoch is not funded").into_fault())}
        let next_epoch=self.tool_machines.gesture_admission_epoch.checked_add(1).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"gesture admission epoch exhausted").into_fault())?;
        let index=self.tool_machines.gesture_operations.iter().position(Option::is_none);
        let available=index.is_some()&&!self.tool_machines.gesture_operations.iter().flatten().any(|original|original.operation==operation);
        let view=meta.view_state.as_deref();
        if let Some(view)=view.filter(|view|!view.window_instances.is_empty()){
            let retired=self.tool_machines.gestures.retain_windows(|window|window.is_empty()||view.window_instances.iter().any(|instance|instance.id==window));
            if !retired.is_empty(){self.tool_machines.gesture_ended=true;self.follow_tool_machines(true);}
        }
        let window=view.and_then(|view|view.window_id.clone()).unwrap_or_default();
        let base_revision=base.iter().map(|byte|format!("{byte:02x}")).collect();
        let open=self.tool_machines.gestures.open(&window).cloned();
        let closed=self.tool_machines.gestures.closed(&window).map(str::to_string);
        let(mut birth,mut slot,mut published,mut issued)=(None,Some(GestureSlot::of(window,base_revision,open,closed)),None,None);
        let unfunded=||ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original gesture admission is not funded");
        let mut body=grant;body.maximum_items-=1;body.maximum_copy_bytes-=std::mem::size_of::<u64>();
        let work=effect.remaining_work_units().map_err(|error|error.into_fault())?;
        let mut body_effect=effect.reborrow(body,work).map_err(|error|error.into_fault())?;
        let effect=&mut body_effect;
        let ran=(||->Result<RetainedCloneProgress,ValueError>{
            let reserved=reserve_live::<A::Mutation>(available,&mut birth,effect).result?.progress();
            let backing=birth.as_mut().ok_or_else(unfunded)?;
            let published_step=publish_live(backing,&mut slot,&mut published,effect).result?.progress();
            if published.is_none(){return Err(unfunded())}
            reserved.checked_add(published_step)?.checked_add(issue_live(&mut published,operation,&mut issued,effect).result?.progress())
        })();
        if ran.is_err(){if let Some(backing)=birth.as_mut(){let _=backing.close_step(4096,effect);}}
        let progress=ran.and_then(|progress|progress.checked_add(extra)).map_err(|error|error.into_fault())?;
        let(original,capture)=issued.ok_or_else(||unfunded().into_fault())?;
        self.tool_machines.gesture_operations[index.expect("original fixed gesture slot was reserved")]=Some(original);
        self.tool_machines.gesture_admission_epoch=next_epoch;
        Ok((capture,progress))
    }

    /// 🖋️ Settlement retains the original captured slot and rejected decision until funded maintenance.
    pub fn settle_gesture_slot(&mut self,operation:u64,publishes:bool)->bool{
        let frozen=X::freezes_document(&*self.time_travel, &*self.tool_runs);
        if self.settle_deferred_tool_aborts(){self.follow_tool_machines(true);}
        let Some(original)=self.tool_machines.gesture_operations.iter_mut().flatten().find(|original|original.operation==operation&&!original.settled)else{return false};
        original.settled=true;
        if original.decision.is_none(){original.decision=original.slot.take();}
        let Some(decision)=original.decision.as_mut()else{return false};
        if publishes&&!frozen&&self.tool_machines.gestures.open(original.slot.window())==decision.admitted.as_ref(){
            if let Some(press)=decision.closing.take(){self.tool_machines.gestures.close(original.slot.window(),press);}
            if let Some(decided)=decision.decided.take(){if let Err(decided)=self.tool_machines.gestures.settle(original.slot.window(),decided){decision.decided=Some(decided);original.settled=false;self.tool_machines.refold_owed=true;return false;}self.follow_tool_machines(true);}
        }
        true
    }

    /// 🛑️ Cancellation records intent while preserving the original slot and every decided field.
    pub fn request_gesture_cancellation(&mut self,operation:u64){if let Some(original)=self.tool_machines.gesture_operations.iter_mut().flatten().find(|original|original.operation==operation){original.request_cancellation();}}

    /// 🪦️ The bounded fixed registry closes every original operation through its existing maintenance child.
    pub fn begin_gesture_retirement(&mut self){for original in self.tool_machines.gesture_operations.iter_mut().flatten(){original.request_cancellation();}}

    fn gesture_retirement_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{
        let demand=self.shared().gesture_retirement_demand(grant.maximum_copy_bytes)?;
        if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(RetainedCloneStep::Progress(Default::default()));}
        if let Some(owner)=self.tool_machines.gesture_retirement.as_mut(){
            if owner.terminal_is_empty(){drop(self.tool_machines.gesture_retirement.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
            let body=grant.maximum_copy_bytes;
            let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.step(body,effect))? else{return Ok(RetainedCloneStep::Progress(Default::default()))};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));return semio_plugin_ownership::bounded_ownership::plugin_settle_value(poll);
        }
        let Some(index)=self.tool_machines.gesture_operations.iter().position(|original|original.as_ref().is_some_and(|original|original.settled))else{return Ok(RetainedCloneStep::Complete(Default::default()));};
        let original=self.tool_machines.gesture_operations[index].take().expect("selected original settled gesture");
        match ControlledRetirement::new(original){Ok(owner)=>{self.tool_machines.gesture_retirement=Some(owner);Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))},Err((error,original))=>{self.tool_machines.gesture_operations[index]=Some(original);Err(error)}}
    }

    /// 🛑️ Cancels one gesture after its captured edit inputs changed.
    pub fn end_gesture_on_base_move(&mut self, window: &str) {
        self.end_gesture_for(window, semio_framework_tool_machine::GestureHostEvent::BaseMoved);
    }

    /// 🛎️ A host fact of one window: its open gesture ends with the fact's reason and zero trace — the ONE place a blur, a
    /// lost capture, a utility switch, a closing window, a moved base or a history edit ends a gesture; no editor maps it.
    /// A gesture lent to the tool follow's retained read is deferred by the ledger and ends once the follow returns the read
    /// ([`Self::settle_deferred_tool_aborts`]); the refold this requests makes the follow return it.
    pub fn end_window_gesture(&mut self, event: &HostEvent) {
        let Some(window) = event.window_id() else {
            let steps = self.tool_machines.gestures.host_event_all(gesture_host_event(event));
            if steps.iter().any(|(_, step)| matches!(step, ToolStep::Aborted(..))) { self.tool_machines.gesture_ended = true; }
            if !steps.is_empty() || self.tool_machines.gestures.aborts_deferred() { self.follow_tool_machines(true); }
            return;
        };
        self.end_gesture_for(window, gesture_host_event(event));
    }

    fn end_gesture_for(&mut self, window: &str, event: semio_framework_tool_machine::GestureHostEvent) {
        match self.tool_machines.gestures.host_event(window, event) {
            ToolStep::Aborted(..) => {
                self.tool_machines.gesture_ended = true;
                self.follow_tool_machines(true);
            }
            _ if self.tool_machines.gestures.abort_deferred(window) => self.follow_tool_machines(true),
            _ => {}
        }
    }

    /// 🌐️ An instance-wide host fact (a history edit froze the document, a remote edit moved the base): every window's
    /// open gesture ends with the fact's reason and zero trace, whether or not a view lists the window.
    pub fn end_every_gesture(&mut self, event: &HostEvent) {
        if !self.tool_machines.gestures.host_event_all(gesture_host_event(event)).is_empty() {
            self.tool_machines.gesture_ended = true;
            self.follow_tool_machines(true);
        } else if self.tool_machines.gestures.aborts_deferred() {
            self.follow_tool_machines(true);
        }
    }

    /// 🎨️ Whether a host fact ended a gesture since the last ask: the windows that previewed it owe a repaint.
    pub fn take_gesture_ended(&mut self) -> bool {
        std::mem::take(&mut self.tool_machines.gesture_ended)
    }

    /// ⏯️ Ends every press, gesture and run whose host abort its ledger deferred while the tool follow held its retained
    /// read and that read has since returned; answers whether any ended. A gesture that ends owes its windows a repaint.
    pub fn settle_deferred_tool_aborts(&mut self)->bool{
        let presses=!self.tool_machines.presses.settle_deferred_aborts().is_empty();
        let gestures=!self.tool_machines.gestures.settle_deferred_aborts().is_empty();
        let runs=!self.tool_machines.typing.settle_deferred_aborts().is_empty();
        if gestures{self.tool_machines.gesture_ended=true;}
        presses||gestures||runs
    }

    /// 🔁️ Marks an exact native refold request; mounted original maintenance owns preparation and common publication.
    /// Deferred host aborts whose read returned end first ([`Self::settle_deferred_tool_aborts`]).
    pub fn follow_tool_machines(&mut self,changed:bool){
        let ended=self.settle_deferred_tool_aborts();
        if changed||ended||!self.tool_machines.presses.is_empty()||!self.tool_machines.gestures.is_empty()||!self.tool_machines.typing.is_empty()||self.tool_machines.overlay.is_some()||self.tool_machines.config_overlay.is_some(){
            self.tool_machines.refold_request=self.tool_machines.refold_request.checked_add(1).expect("original tool follow request exhausted");
            self.tool_machines.refold_owed=true;
        }
    }

    /// 🪢️ Live retirement waits for the foreground caller's retained overlay sources.
    pub fn tool_overlay_waits_for_foreground(&self) -> bool {
        self.shared().tool_overlay_waits_for_foreground()
    }

    /// 🧵️ The same mounted original caller drives native preparation and retires its actual retained source before shell release.
    pub fn tool_overlay_retirement_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant,closing:bool)->Result<RetainedCloneStep,semio_framework_job::OriginalTurnFailure>{
        if closing{if let Some(owner)=self.tools.original_tool_tag_capture.as_mut(){if !owner.matches_context(cx){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original tag source close changed its receiver").into())}let before=cx.retained_progress();if owner.terminal_is_empty(){let d=owner.shell_close_demands();semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tools.original_tool_tag_capture.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;}else{cx.with_retained_loan(grant,|same|owner.close_step(same))?;}return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}}
        if closing{if let Some(owner)=self.tools.original_tool_tag_retirement.as_mut(){if !owner.matches_context(cx){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original refused tag close changed its receiver").into())}let before=cx.retained_progress();if owner.terminal_is_empty(){let d=owner.shell_close_demands();semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tools.original_tool_tag_retirement.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;}else{cx.with_retained_loan(grant,|same|owner.close_step(same))?;}return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}}
        if closing{if let Some(owner)=self.tools.original_scrub_dispatch.as_mut(){let before=cx.retained_progress();if owner.terminal_is_empty(){let d=semio_plugin_scrub_host::OriginalScrubDispatch::<PressLeaf<A::Mutation,A::ConfigMutation>>::shell_close_demands();semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tools.original_scrub_dispatch.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;}else{cx.with_retained_loan(grant,|same|owner.close_step(&mut self.tool_machines.presses,same))?;}return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}}
        if closing{if let Some(owner)=self.tools.original_press_settlement.as_mut(){
            if !owner.matches_context(cx){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original press source close changed its receiver").into())}
            let before=cx.retained_progress();
            if owner.terminal_is_empty(){let d=owner.shell_close_demands();semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tools.original_press_settlement.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;}else{cx.with_retained_loan(grant,|same|owner.close_step(&mut self.tool_machines.presses,same))?;}
            return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))
        }}
        if closing{if let Some(owner)=self.tools.original_typing_settlement.as_mut(){
            if !owner.matches_context(cx){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original typing source close changed its receiver").into())}
            let before=cx.retained_progress();
            if owner.terminal_is_empty(){let d=owner.shell_close_demands();semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tools.original_typing_settlement.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;}else{cx.with_retained_loan(grant,|same|owner.close_step(&mut self.tool_machines.typing,same))?;}
            return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))
        }}
        if let Some(owner)=self.tools.original_tool_follow.as_mut(){
            if !closing&&cx.is_cancelled(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"cancelled original maintenance must select its declared source-close lifecycle").into())}
            if owner.terminal_is_empty(){
                let d=owner.shell_close_demands();
                let step=semio_framework_job::close_original_retained_turn(cx,d,|_|{
                    self.tools.original_tool_follow.take();
                    RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}
                }).map(|step|RetainedCloneStep::Progress(step.progress()));
                if self.settle_deferred_tool_aborts(){self.follow_tool_machines(true);}
                return step;
            }
            let before=cx.retained_progress();
            let reserved_before=cx.reserved_return_progress();
            cx.with_retained_loan(grant,|same|if closing{owner.close_step(&self.stores.store,&self.stores.config_store,&mut self.stores.window_config_store,&mut self.tool_machines,same)}else{owner.advance(&self.stores.store,&self.stores.config_store,&mut self.stores.window_config_store,&mut self.tool_machines,same)})?;
            if self.settle_deferred_tool_aborts(){self.follow_tool_machines(true);}
            let after=semio_plugin_ownership::bounded_ownership::original_lifecycle_net_after(cx.retained_progress(),reserved_before,cx.reserved_return_progress());
            return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,after)?))
        }
        if self.shared().tool_overlay_action_source_pending(){return Ok(RetainedCloneStep::Progress(Default::default()))}
        if self.shared().tool_overlay_alias_retirement_pending()||self.stores.window_config_store.preview_retirement_pending(){return self.tool_overlay_alias_retirement_step(cx,grant).map_err(Into::into)}
        if self.tool_machines.refold_owed{
            if (closing||cx.is_cancelled())&&!self.tools.original_tool_follow.is_some(){
                let d=RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};
                return semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tool_machines.refold_owed=false;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})),work:1}}).map(|step|RetainedCloneStep::Progress(step.progress()))
            }
            let before=cx.retained_progress();
            let close_birth=closing||cx.is_cancelled();
            cx.with_retained_loan(grant,|same|self.tools.original_tool_follow.birth_step(&self.tool_machines,&self.stores.store,&self.stores.config_store,same,close_birth))?;
            return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }

    /// 🌈️ Original refold Vec/Arc owners wait for this actual full grant; no cold-drain fallback is admitted.
    fn tool_overlay_alias_retirement_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{
        if !self.shared().tool_overlay_retirement_pending(){return Ok(RetainedCloneStep::Complete(Default::default()));}
        if self.shared().gesture_retirement_pending(){return self.gesture_retirement_step(cx,grant);}
        if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
        let demand=self.shared().tool_overlay_retirement_demand(grant.maximum_copy_bytes,cx.fuel_remaining())?;
        if grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(RetainedCloneStep::Progress(Default::default()));}
        if let Some(owner)=self.tool_machines.overlay_alias_retirement.as_mut(){
            if owner.terminal_is_empty(){drop(self.tool_machines.overlay_alias_retirement.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
            let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.advance(ArtifactStore::<A::Snapshot,A::Mutation>::snapshot_alias_retirement_birth_bytes(),effect,|alias,child|self.stores.store.retire_snapshot_alias(alias,child)))? else{return Ok(RetainedCloneStep::Progress(Default::default()))};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));return semio_plugin_ownership::bounded_ownership::plugin_settle_value(poll);
        }
        if self.tool_machines.pending_overlay_aliases.is_some(){
            let(owner,progress)=ToolOriginalAliasBatch::admit_original(&mut self.tool_machines.pending_overlay_aliases,grant)?.expect("admitted original overlay batch");self.tool_machines.overlay_alias_retirement=Some(owner);return Ok(RetainedCloneStep::Progress(progress));
        }
        if let Some(owner)=self.tool_machines.config_alias_retirement.as_mut(){
            if owner.terminal_is_empty(){drop(self.tool_machines.config_alias_retirement.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
            let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.advance(ArtifactStore::<A::Config,A::ConfigMutation>::snapshot_alias_retirement_birth_bytes(),effect,|alias,child|self.stores.config_store.retire_snapshot_alias(alias,child)))? else{return Ok(RetainedCloneStep::Progress(Default::default()))};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));return semio_plugin_ownership::bounded_ownership::plugin_settle_value(poll);
        }
        if self.tool_machines.pending_config_aliases.is_some(){let(owner,progress)=ToolOriginalAliasBatch::admit_original(&mut self.tool_machines.pending_config_aliases,grant)?.expect("admitted original config overlay batch");self.tool_machines.config_alias_retirement=Some(owner);return Ok(RetainedCloneStep::Progress(progress));}
        let Some((step,performed))=cx.with_original_effect(grant,|_,effect|self.stores.window_config_store.preview_retirement_step(effect))? else{return Ok(RetainedCloneStep::Progress(Default::default()))};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));step
    }

    /// 🚦️ Whether a scrub operation's press slot is still held by a retained read, so its source stays busy.
    pub(crate) fn tool_source_busy(&self,operation:u64)->bool{self.tool_machines.operation_tag(operation).is_some_and(|tag|match tag{ToolTag::Scrub(tag)=>self.tool_machines.presses.retained_read_pending(&tag.window),ToolTag::Typing(_)=>false})}

    /// 🔁️ A writer whose admission waits on the tool follow's retained read drives that follow one funded step, the same step the maintenance ladder's `ToolOverlay` rung takes, so the waiting publication releases its own blocker.
    pub fn follow_before_writer(&mut self,cx:&mut semio_framework_job::StepContext<'_>,writer:&str)->Result<semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_retained_command_operation::typed_operation::{PublicationWait,ToolSettlementUnit as Unit};
        let grant=cx.retained_grant();let demand=self.shared().tool_overlay_retirement_demand(grant.maximum_copy_bytes,cx.fuel_remaining())?;
        let ceiling=cx.original_turn_ceiling().0;
        if let Some((resource,demanded,granted))=semio_plugin_ownership::bounded_ownership::plugin_grant_shortfall(demand,ceiling){return Err(ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit,format!("the tool follow retirement that precedes the {writer} writer needs {demanded} {resource} but no turn grants more than {granted}")).into())}
        if let Some((resource,demanded,granted))=semio_plugin_ownership::bounded_ownership::plugin_grant_shortfall(demand,grant){return Ok(Unit::Waiting(PublicationWait::shortfall("the tool follow retirement that precedes the tool writer is not funded","follow retirement before writer admission",resource,demanded,granted)))}
        let spent=(cx.retained_progress(),cx.original_work_units_spent());
        let at=self.tools.original_tool_follow.as_ref().map(|follow|follow.progress());
        self.tool_overlay_retirement_step(cx,grant,false)?;
        if (cx.retained_progress(),cx.original_work_units_spent())==spent{
            cx.note_silent_gate("tool-settlement:press-follow-unspent",None);
            return Ok(Unit::Waiting(follow_unspent_wait(at)))
        }
        Ok(Unit::Advanced)
    }

    /// 🎚️ Rides every lane of `emit` — its artifact leaves, its owned children's shares (design §12), its app-config and
    /// window-config mutations (§20.1) — on `tag`'s press as ONE scrub opened on the document revision `base` by `actor`. A
    /// tick holds them as the press's provisional overlay and publishes nothing; the release commits them as ONE transaction
    /// and hands every lane back to `emit` — the document lanes stamped with the press's `TransactionRef` (a ref the verb
    /// minted itself never outlives the press), the config lanes as ONE config edit that is never a history row; a late input
    /// of the press the window already closed stays silent on every lane. One ledger step decides every lane, so a refused
    /// input leaves the press, its overlays and its held config exactly as they were until a retry or a host abort decides.
    /// Answers whether `emit` publishes the press.
    pub fn settle_press<D>(&mut self,tag:&mut Option<ScrubTag>,base:&[u8;32],actor:&str,emit:&mut Emit<A::Mutation,A::ConfigMutation,D>,cx:&mut semio_framework_job::StepContext<'_>,result:&mut Option<bool>)->Result<semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_retained_command_operation::typed_operation::{PublicationWait,ToolSettlementUnit as Unit};
        if result.is_some(){return Ok(Unit::Complete)}
        if self.tools.original_press_settlement.is_none(){
            if tag.is_none(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original press requires its retained tag").into())}
            let mut admission=std::mem::take(&mut self.tool_machines.admissions.settlement);let admitted=semio_plugin_tool_machine::OriginalPressSettlement::<A>::admit(base,actor,emit,0,||(tag.take().expect("original retained press tag"),self.tool_machines.clock()),cx,&mut admission,&mut self.tools.original_press_settlement);self.tool_machines.admissions.settlement=admission;admitted?;if self.tools.original_press_settlement.is_none(){note_admission_decline::<Box<semio_plugin_tool_machine::OriginalPressSettlement<A>>>(cx,"tool-settlement:press-admission-declined",semio_plugin_tool_machine::OriginalPressSettlement::<A>::admission_demands(actor,emit,0).ok())}
            return Ok(Unit::Advanced)
        }
        let Some(owner)=self.tools.original_press_settlement.as_mut()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original press settlement was not admitted").into())};
        if !owner.matches_context(cx){return Ok(Unit::Waiting(PublicationWait::shortfall("the press settlement is held by another receiving context","receiving context","source and decoder identity",0,0)))}
        if !owner.accepts(base,actor,emit){return Ok(Unit::Waiting(PublicationWait::shortfall("the press settlement owner does not accept this emission","emission check","emission identity (actor, base, backing, lengths)",0,0)))}
        if owner.awaits_writer(&self.tool_machines.presses)&&self.tools.original_tool_follow.as_ref().is_some(){return self.follow_before_writer(cx,"press")}
        let Some(owner)=self.tools.original_press_settlement.as_mut()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original press settlement was not admitted").into())};
        if !owner.terminal_is_empty(){let spent=(cx.original_work_units_spent(),cx.retained_progress());let advanced=owner.advance(&mut self.tool_machines.presses,base,actor,emit,cx)?;let phase=owner.phase_name();return Ok(match advanced{None if (cx.original_work_units_spent(),cx.retained_progress())==spent=>{cx.note_silent_gate("tool-settlement:press-phase-unfunded",None);Unit::Waiting(PublicationWait::shortfall("the press settlement phase ran no funded step",phase,"a construction quote the turn's retained grant could not fund",0,0))},None=>Unit::Advanced,Some(wait)=>{if wait.demand==0&&wait.grant==0{cx.note_silent_gate(if self.tools.original_tool_follow.is_some(){"tool-settlement:press-writer-blocked-follow-present"}else if self.tools.original_scrub_dispatch.is_some(){"tool-settlement:press-writer-blocked-scrub-dispatch-present"}else{"tool-settlement:press-writer-blocked-no-follow"},None);Unit::Waiting(PublicationWait::shortfall("the press settlement cannot admit its writer",wait.phase,wait.resource,0,0))}else{Unit::Waiting(PublicationWait::shortfall("the press settlement step is not funded",wait.phase,wait.resource,wait.demand,wait.grant))}}})}
        let published=owner.result();let mut demand=owner.shell_close_demands();demand.copy_bytes+=std::mem::size_of::<Option<bool>>()+std::mem::size_of::<u64>()+std::mem::size_of::<bool>();
        semio_framework_job::close_original_retained_turn(cx,demand,|_|{self.tools.original_press_settlement.take();self.follow_tool_machines(true);*result=Some(published);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})),work:1}})?;
        Ok(if result.is_some(){Unit::Complete}else{Unit::Advanced})
    }

    /// 🛠️ The ONE point an operation's completion becomes its tools' publication. The gesture slot its dispatch drove follows
    /// first ([`Self::settle_gesture_slot`]); a dispatch that only advanced or ended its gesture logs no history row. A tagged
    /// operation then settles its press or run: a press settles every lane of its emit on
    /// the window's press ([`Self::settle_press`]) on the operation's document revision. A typed edit: its leaves fold into
    /// the window's run; nothing publishes while the run is open, and a run the edit ended (idle lapse, caret jump, another
    /// buffer) publishes in this emit as ONE edit stamped with its own `TransactionRef`. An emit that carries no transaction
    /// logs no history row; every other lane of the emit (effects, events, UI scope) publishes as usual.
    pub fn settle_tool_operation(&mut self,operation:u64,base:&[u8;32],actor:&str,publication:&mut ArtifactToolCompletionValue<A>,stage:&mut semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage,result:&mut Option<bool>,command_logged:&mut bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_retained_command_operation::typed_operation::{PublicationWait,ToolSettlementUnit as Unit};
        let (work,retained)=(cx.original_work_units_spent(),cx.retained_progress());
        let unit=self.settle_tool_operation_unit(operation,base,actor,publication,stage,result,command_logged,cx)?;
        Ok(match unit{
            Unit::Advanced if cx.original_work_units_spent()==work&&cx.retained_progress()==retained=>{
                cx.note_silent_gate(match *stage{semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Capture=>"tool-settlement:capture-unspent",semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Scrub=>"tool-settlement:scrub-unspent",semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Typing=>"tool-settlement:typing-unspent",_=>"tool-settlement:unspent"},Some(*stage as u64));
                Unit::Waiting(PublicationWait::shortfall("the tool settlement ran no funded step","unquoted by its phase","an admission or close quote the framework left unfunded this turn",0,0))
            },
            Unit::Waiting(wait)=>Unit::Waiting(wait.at_stage(*stage as u64)),
            unit=>unit,
        })
    }

    /// 🛠️ One unit of [`Self::settle_tool_operation`]; every return that is not `Complete` says whether it ran a step or why it ran none.
    fn settle_tool_operation_unit(&mut self,operation:u64,base:&[u8;32],actor:&str,publication:&mut ArtifactToolCompletionValue<A>,stage:&mut semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage,result:&mut Option<bool>,command_logged:&mut bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_retained_command_operation::typed_operation::{PublicationWait,OriginalToolSettlementStage as Stage,ToolSettlementUnit as Unit};
        if *stage==Stage::Complete{return Ok(Unit::Complete)}
        if *stage==Stage::Capture{
            if self.tool_machines.refold_owed&&self.tools.original_tool_follow.as_ref().is_some_and(|follow|follow.reads_gestures(&self.tool_machines)){return self.follow_before_writer(cx,"gesture")}
            let bytes=std::mem::size_of::<GestureOperation<A::Mutation>>()+std::mem::size_of::<Stage>()+2*std::mem::size_of::<bool>()+std::mem::size_of::<u64>();let p=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
            if !cx.is_cancelled()&&!cx.should_yield()&&cx.fuel_remaining()>=1&&p.fits(cx.retained_grant()){cx.consume_retained(p)?;cx.consume_fuel(1);let driven=self.settle_gesture_slot(operation,matches!(publication,ArtifactToolCompletionValue::Emit(Ok(_),_)));if let ArtifactToolCompletionValue::Emit(Ok(emit),_)=publication{if driven&&emit.transaction.is_none()&&!emit.has_artifact_mutations(){*command_logged=true}}if !self.tool_machines.gesture_operations.iter().flatten().any(|owner|owner.operation==operation&&!owner.settled){*stage=match self.tool_machines.operation_tag(operation){Some(ToolTag::Scrub(_))=>Stage::Scrub,Some(ToolTag::Typing(_))=>Stage::Typing,None=>Stage::Plain}}}else{let have=[u64::from(cx.is_cancelled()),cx.fuel_remaining(),cx.retained_grant().maximum_items as u64];return Ok(Unit::Waiting(PublicationWait{cause:"the tool settlement capture was not funded (cancelled, fuel, retained items)",phase:"capture",resource:"",have}))}return Ok(Unit::Advanced)
        }
        if *stage==Stage::Plain{return Ok(Unit::Complete)}
        let ArtifactToolCompletionValue::Emit(Ok(emit),_)=publication else{
            if let Some(owner)=self.tools.original_tool_tag_retirement.as_mut(){if owner.operation()!=operation{return Ok(Unit::Waiting(PublicationWait::shortfall("another operation's refused tag return holds the tag retirement owner","refused tag return","the owner of another operation",owner.operation(),operation)))}if !owner.matches_context(cx){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"refused operation changed its tag return receiver").into())}if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(Unit::Advanced)}let d=owner.shell_close_demands();semio_framework_job::close_original_retained_turn(cx,d,|_|{self.tools.original_tool_tag_retirement.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;return Ok(Unit::Advanced)}
            if self.tool_machines.operation_tag(operation).is_some(){semio_plugin_scrub_host::OriginalToolTagRetirement::admit(&mut self.tool_machines,operation,cx,&mut self.tools.original_tool_tag_retirement)?;return Ok(Unit::Advanced)}return Ok(Unit::Complete)
        };
        if emit.artifact_mutation_pages.is_some() {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "paged document edits require an independent mounted publication").into());
        }
        if *stage==Stage::Scrub{
            if result.is_some(){return Ok(Unit::Complete)}
            if self.tools.original_press_settlement.is_some(){let mut absent=None;return self.settle_press(&mut absent,base,actor,emit,cx,result)}
            let machines=&mut *self.tool_machines;let copied=machines.operations.len().checked_mul(std::mem::size_of::<(u64,ToolTag)>()).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original press tag transfer quote overflow"))?;
            if !matches!(machines.operation_tag(operation),Some(ToolTag::Scrub(_))){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original scrub lost its retained operation tag").into())}
            let mut admission=std::mem::take(&mut machines.admissions.settlement);let admitted=semio_plugin_tool_machine::OriginalPressSettlement::<A>::admit(base,actor,emit,copied,||{let Some(ToolTag::Scrub(tag))=machines.take_operation(operation)else{unreachable!("original scrub tag remains in its mounted registry")};let clock=machines.clock();(tag,clock)},cx,&mut admission,&mut self.tools.original_press_settlement);machines.admissions.settlement=admission;admitted?;if self.tools.original_press_settlement.is_none(){note_admission_decline::<Box<semio_plugin_tool_machine::OriginalPressSettlement<A>>>(cx,"tool-settlement:scrub-admission-declined",semio_plugin_tool_machine::OriginalPressSettlement::<A>::admission_demands(actor,emit,copied).ok())}return Ok(Unit::Advanced)
        }
        if result.is_some(){return Ok(Unit::Complete)}
        if let Some(owner)=self.tools.original_typing_settlement.as_ref(){if !owner.matches_context(cx)||!owner.accepts(operation,base,actor,emit){return Ok(Unit::Waiting(PublicationWait::shortfall("the typing settlement owner does not accept this emission","typing settlement check","receiving context or emission identity",0,0)))}}
        if self.tools.original_typing_settlement.as_ref().is_none_or(|owner|!owner.captured()){
            let machines=&mut *self.tool_machines;let copied=machines.operations.len().checked_mul(std::mem::size_of::<(u64,ToolTag)>()).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original typing tag transfer quote overflow"))?;
            if !matches!(machines.operation_tag(operation),Some(ToolTag::Typing(_))){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original typing lost its retained operation tag").into())}
            let mut admission=std::mem::take(&mut machines.admissions.settlement);let admitted=semio_plugin_typing_edit::OriginalTypingSettlement::<A>::admit(operation,base,actor,emit,copied,||{let Some(ToolTag::Typing(tag))=machines.take_operation(operation)else{unreachable!("original typing tag remains in its mounted registry")};(tag,machines.clock())},cx,&mut admission,&mut self.tools.original_typing_settlement);machines.admissions.settlement=admission;admitted?;if self.tools.original_typing_settlement.is_none(){note_admission_decline::<()>(cx,"tool-settlement:typing-admission-declined",None)}return Ok(Unit::Advanced)
        }
        let Some(owner)=self.tools.original_typing_settlement.as_mut()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original typing settlement was not admitted").into())};
        if !owner.matches_context(cx)||!owner.accepts(operation,base,actor,emit){return Ok(Unit::Waiting(PublicationWait::shortfall("the typing settlement owner does not accept this emission","typing settlement check","receiving context or emission identity",0,0)))}
        if owner.awaits_writer(&self.tool_machines.typing)&&self.tools.original_tool_follow.as_ref().is_some(){return self.follow_before_writer(cx,"typing")}
        let Some(owner)=self.tools.original_typing_settlement.as_mut()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original typing settlement was not admitted").into())};
        if !owner.terminal_is_empty(){owner.advance(&mut self.tool_machines.typing,operation,base,actor,emit,cx)?;return Ok(Unit::Advanced)}
        if !owner.received(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"original typing edit closed before publication").into())}
        let published=owner.result();let mut demand=owner.shell_close_demands();demand.copy_bytes+=std::mem::size_of::<Option<bool>>()+2*std::mem::size_of::<bool>()+std::mem::size_of::<u64>();
        semio_framework_job::close_original_retained_turn(cx,demand,|_|{self.tools.original_typing_settlement.take();self.follow_tool_machines(true);if emit.transaction.is_none(){*command_logged=true}*result=Some(published);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})),work:1}})?;Ok(if result.is_some(){Unit::Complete}else{Unit::Advanced})
    }

}

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> RenderRef<'v, A, M, X> {
    /// 📄️ The document every render seam reads now: the committed head with every open press's and typing run's provisional
    /// leaves.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn rendered_snapshot(&self) -> Arc<A::Snapshot> {
        let committed = self.stores.store.snapshot_owner();
        Arc::clone(self.tool_machines.overlay_or(&committed))
    }

    /// 📱️ The app config every render seam reads now: the committed config with every held press's config mutations.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn rendered_config(&self) -> Arc<A::Config> {
        Arc::clone(self.tool_machines.config_overlay_or(&self.stores.config_store.snapshot_owner()))
    }

    fn gesture_retirement_pending(&self)->bool{self.tool_machines.gesture_retirement.is_some()||self.tool_machines.gesture_operations.iter().flatten().any(|original|original.settled)}

    fn gesture_retirement_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(owner)=self.tool_machines.gesture_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<GestureOperation<A::Mutation>>>>(),depth:1,..Default::default()})}else{Ok(owner.next_demand(body)?)};}
        Ok(RetirementDemand{copy_bytes:size_of::<GestureOperation<A::Mutation>>(),depth:1,..Default::default()})
    }

    fn tool_overlay_alias_retirement_pending(&self)->bool{
        self.gesture_retirement_pending()||self.tool_machines.pending_overlay_aliases.is_some()||self.tool_machines.overlay_alias_retirement.is_some()||self.tool_machines.pending_config_aliases.is_some()||self.tool_machines.config_alias_retirement.is_some()
    }

    /// 🪢️ Live retirement waits for the foreground caller's retained overlay sources.
    pub fn tool_overlay_waits_for_foreground(&self) -> bool {
        self.tools.original_tool_follow.as_ref().is_none() && self.tool_overlay_action_source_pending()
    }

    fn tool_overlay_action_source_pending(&self) -> bool {
        self.tools.original_tool_tag_capture.is_some()
            || self.tools.original_tool_tag_retirement.is_some()
            || self.tools.original_scrub_dispatch.is_some()
            || self.tools.original_press_settlement.is_some()
            || self.tools.original_typing_settlement.is_some()
    }

    pub fn tool_overlay_retirement_pending(&self)->bool{
        self.tool_overlay_action_source_pending()||self.tools.original_tool_follow.is_some()||self.tool_machines.refold_owed||self.tool_overlay_alias_retirement_pending()||self.stores.window_config_store.preview_retirement_pending()
    }

    fn tool_overlay_refold_owed(&self)->bool{self.tool_machines.refold_owed}

    pub fn tool_overlay_retirement_demand(&self,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.tool_overlay_demand(body,false,Some(maximum_work_units))}
    pub fn tool_overlay_close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.tool_overlay_demand(body,true,None)}
    fn tool_overlay_demand(&self,body:usize,closing:bool,maximum_work_units:Option<u64>)->Result<RetirementDemand,ValueError>{
        if closing{if let Some(owner)=self.tools.original_tool_tag_capture.as_ref(){return if owner.terminal_is_empty(){Ok(owner.shell_close_demands())}else{owner.close_demands(body)}}}
        if closing{if let Some(owner)=self.tools.original_tool_tag_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(owner.shell_close_demands())}else{owner.close_demands(body)}}}
        if closing{if let Some(owner)=self.tools.original_scrub_dispatch.as_ref(){return if owner.terminal_is_empty(){Ok(semio_plugin_scrub_host::OriginalScrubDispatch::<PressLeaf<A::Mutation,A::ConfigMutation>>::shell_close_demands())}else{owner.close_demands(body)}}}
        if closing{if let Some(owner)=self.tools.original_press_settlement.as_ref(){return if owner.terminal_is_empty(){Ok(owner.shell_close_demands())}else{owner.close_demands(body)}}}
        if closing{if let Some(owner)=self.tools.original_typing_settlement.as_ref(){return if owner.terminal_is_empty(){Ok(owner.shell_close_demands())}else{owner.close_demands(body)}}}
        if let Some(owner)=self.tools.original_tool_follow.as_ref(){return if owner.terminal_is_empty(){Ok(owner.shell_close_demands())}else if closing{owner.close_demands(&self.stores.store,&self.stores.config_store,&self.stores.window_config_store,&self.tool_machines)}else{owner.demands(&self.stores.store,&self.stores.config_store,&self.stores.window_config_store,&self.tool_machines,maximum_work_units.ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"active tool projection requires its actual remaining work"))?)}}

        if self.tool_overlay_action_source_pending(){return Ok(Default::default())}
        if self.gesture_retirement_pending(){return self.gesture_retirement_demand(body);}
        if let Some(owner)=self.tool_machines.overlay_alias_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ToolOriginalAliasBatch<A::Snapshot>>>(),depth:1,..Default::default()})}else{owner.next_demand(ArtifactStore::<A::Snapshot,A::Mutation>::snapshot_alias_retirement_birth_bytes())};}
        if self.tool_machines.pending_overlay_aliases.is_some(){return Ok(ToolOriginalAliasBatch::<A::Snapshot>::constructor_demand());}
        if let Some(owner)=self.tool_machines.config_alias_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ToolOriginalAliasBatch<A::Config>>>(),depth:1,..Default::default()})}else{owner.next_demand(ArtifactStore::<A::Config,A::ConfigMutation>::snapshot_alias_retirement_birth_bytes())};}
        if self.tool_machines.pending_config_aliases.is_some(){return Ok(ToolOriginalAliasBatch::<A::Config>::constructor_demand());}
        if self.stores.window_config_store.preview_retirement_pending(){return self.stores.window_config_store.preview_retirement_demand(body)}
        if self.tool_machines.refold_owed{if closing&&!self.tools.original_tool_follow.is_some(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()})}else{self.tools.original_tool_follow.birth_demand(closing)}}else{Ok(Default::default())}
    }
}

/// 🩺️ Names an admission that declined unfunded: the gate lands in the silent-unit trace and, with diagnostics armed, one `[TRACE]` line carries the settled quote it needed beside the grant the turn had left, so a starved admission is proven by its own numbers.
fn note_admission_decline<O>(cx:&semio_framework_job::StepContext<'_>,gate:&'static str,demand:Option<RetirementDemand>){
    cx.note_silent_gate(gate,None);
    let quote=demand.and_then(|d|semio_framework_job::original_construction_settled_quote::<O>(semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth},1).ok()).map(|(q,fuel)|(q.items,q.copy_bytes,q.capacity_bytes,q.release_bytes,q.depth,fuel));
    semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] {gate} quote(items,copy,capacity,release,depth,fuel)={quote:?} grant={:?} fuel={}",cx.retained_grant(),cx.fuel_remaining()));
}

//#endregion 🔖️Driver

/// 🧭️ The named wait of a tool follow whose step ran before a writer admission and spent nothing: its phase rides as the demand and its lane as the grant, so a trace names the stuck step instead of reporting progress.
fn follow_unspent_wait(at:Option<(u8,u8,usize,u32,bool,bool)>)->semio_plugin_retained_command_operation::typed_operation::PublicationWait{
    let (phase,lane)=at.map_or((u64::MAX,u64::MAX),|(phase,lane,..)|(u64::from(phase),u64::from(lane)));
    semio_plugin_retained_command_operation::typed_operation::PublicationWait::shortfall("the tool follow ran no funded step before the writer admission","follow phase (demand) and lane (grant)","an unfunded follow step, a held read or a missing receiving scope",phase,lane)
}

#[cfg(test)]
mod follow_wait_tests{
    use super::follow_unspent_wait;

    #[test]
    fn an_unspent_follow_step_names_its_phase_and_lane_instead_of_advancing(){
        let wait=follow_unspent_wait(Some((1,3,0,7,false,false)));
        assert_eq!((wait.have[1],wait.have[2]),(1,3));
        assert!(wait.cause.contains("no funded step")&&wait.phase.contains("phase"));
        let absent=follow_unspent_wait(None);
        assert_eq!((absent.have[1],absent.have[2]),(u64::MAX,u64::MAX));
    }
}
