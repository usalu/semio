//! 🏉️ Staged `typing` members of the `instance-typed-ops` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! ⌨️ Tool dispatch and typing commits: continuous-control arguments, typing runs and their publication.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ActionMeta;
use semio_framework_value::DslValue;
use semio_framework::{ActionKind,Fault,FaultCode,FaultOrigin};
use semio_plugin_tool_machine::{ScrubTag,ToolTag};
use semio_plugin_instance_extension::InstanceExtension;
use semio_framework_tool_machine::{ScrubPhase,ToolAbortReason,SCRUB_ABORT_ARG,SCRUB_GESTURE_ARG,TYPING_BUFFER_ARG,TYPING_COMMIT_ARG};
use store::{MemberFactory,ReferenceSpaceMember};
use crate::typed_bundle::TypedCtx;

//#region 🔖️Driver
impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> TypedCtx<'ctx, A, M, X> {
    /// 🚦️ Actual tag capture and bounded roster retirement settle before the declared command producer consumes its arguments.
    pub async fn prepare_original_tool_dispatch(&mut self,action:&str,args:Option<&DslValue>,metadata:&mut Option<ActionMeta>,typing:&mut semio_plugin_instance_original_typing::OriginalTypingDispatch<A>,typing_ready:&mut bool,tag:&mut Option<ToolTag>,ready:&mut bool,decision:&mut Option<bool>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
        if !*typing_ready{
            if !typing.complete(){if !self.advance_original_typing_dispatch(action,args,metadata,typing,identity,cx).await?{cx.note_silent_gate("scrub-dispatch#1",None);return Ok(None)}}
            typing.finish_into(typing_ready,decision,metadata,cx)?;cx.note_silent_gate("scrub-dispatch#typing-finished",None);return Ok(None)
        }
        let meta=metadata.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original dispatch metadata was not restored"))?;
        type Host<A>=semio_plugin_scrub_host::OriginalScrubDispatch<semio_plugin_tool_machine::PressLeaf<<A as ArtifactApp>::Mutation,<A as ArtifactApp>::ConfigMutation>>;
        if let Some(owner)=self.tools.original_scrub_dispatch.as_ref(){
            if owner.terminal_is_empty(){
                if owner.frozen(){
                    const CODE:&str="timeTravel.frozen";const MESSAGE:&str="a history edit freezes this original document press";
                    let mut d=Host::<A>::shell_close_demands();d.copy_bytes+=CODE.len()+MESSAGE.len()+2*std::mem::size_of::<Fault>()+std::mem::size_of::<u64>()+std::mem::size_of::<bool>();d.capacity_bytes=CODE.len()+MESSAGE.len()+std::mem::size_of::<semio_framework::FaultScope>();
                    let ready=typing.birth.built(cx,&mut typing.fault,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth},||Ok((Fault::new(FaultOrigin::Framework,FaultCode::new(CODE),MESSAGE),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes})))?;
                    if !ready{cx.note_silent_gate("scrub-dispatch#2",None);return Ok(None)}
                    self.tools.original_scrub_dispatch.take();self.as_render().follow_tool_machines(true);
                    return Err(typing.fault.take().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original frozen fault was not constructed"))?.into())
                }
                let mut demand=Host::<A>::shell_close_demands();demand.copy_bytes+=std::mem::size_of::<u64>()+std::mem::size_of::<bool>();let mut received=false;
                semio_framework_job::close_original_retained_step(cx,demand,|_|{let result:Result<_,semio_framework_value::ValueError>=(||{self.tools.original_scrub_dispatch.take();self.as_render().follow_tool_machines(true);received=true;Ok(semio_framework_value::RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))})();semio_framework_value::RetainedWorkOutcome{result,work:1}})?;
                return Ok(if received{*decision}else{None})
            }
        }else if decision.is_some(){return Ok(*decision)}
        if !self.capture_original_tool_tag(action,args,meta,cx,tag,ready,typing).await?{cx.note_silent_gate("scrub-dispatch#3",None);return Ok(None)}
        if self.tools.original_scrub_dispatch.is_none(){
            let frozen=X::freezes_document(&*self.time_travel,&*self.tool_runs)&&matches!(tag,Some(ToolTag::Scrub(ScrubTag{phase:ScrubPhase::Tick{..}|ScrubPhase::Commit{..},..})));
            Host::<A>::admit(&self.tool_machines.presses,meta.view_state.as_deref(),frozen,&mut self.tool_machines.admissions.scrub,&mut self.tools.original_scrub_dispatch,cx)?;cx.note_silent_gate("scrub-dispatch#admitted",None);return Ok(None)
        }
        if self.tools.original_tool_follow.as_ref().is_some_and(|follow|follow.reads_presses(&self.tool_machines)){self.as_render().follow_before_writer(cx,"scrub")?;return Ok(None)}
        self.tools.original_scrub_dispatch.as_mut().unwrap().advance(&mut self.tool_machines.presses,meta.view_state.as_deref(),tag,decision,cx)?;cx.note_silent_gate("scrub-dispatch#advanced",None);
        Ok(None)
    }

    /// 🧺️ The actual original source settles each typing transaction before the addressed verb resumes.
    pub async fn advance_original_typing_before(&mut self,action:&str,args:Option<&DslValue>,metadata:&mut Option<ActionMeta>,typing:&mut semio_plugin_instance_original_typing::OriginalTypingDispatch<A>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{self.advance_original_typing_pass(action,args,metadata,typing,false,identity,cx).await}
    pub async fn advance_original_typing_dispatch(&mut self,action:&str,args:Option<&DslValue>,metadata:&mut Option<ActionMeta>,typing:&mut semio_plugin_instance_original_typing::OriginalTypingDispatch<A>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{self.advance_original_typing_pass(action,args,metadata,typing,true,identity,cx).await}
    async fn advance_original_typing_pass(&mut self,action:&str,args:Option<&DslValue>,metadata:&mut Option<ActionMeta>,typing:&mut semio_plugin_instance_original_typing::OriginalTypingDispatch<A>,control:bool,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_instance_original_typing::OriginalTypingCommit;
        use semio_framework_tool_machine::OriginalToolLedgerSource;
        use semio_framework_value::{ValueError,ValueRefusalKind};
        let invalid=||ValueError::literal(ValueRefusalKind::InvariantViolated,"original typing dispatch lost its retained source");
        if !typing.pending(){
            let buffer=args.and_then(|args|args.get(TYPING_BUFFER_ARG)).and_then(DslValue::as_str).filter(|s|!s.is_empty());
            let commit=args.and_then(|args|args.get(TYPING_COMMIT_ARG)).and_then(DslValue::as_str);
            let view=self.tools.declared_action_kind(action)==Some(ActionKind::View);
            let(suppress,all)=semio_plugin_instance_original_typing::classify_typing_dispatch(buffer.is_some(),commit,view);
            let typing_control=buffer.is_some()&&(commit.is_none()||suppress);
            let gesture=args.and_then(|args|args.get(SCRUB_GESTURE_ARG)).and_then(DslValue::as_str).is_some_and(|value|!value.is_empty());
            let scrub_control=gesture&&args.and_then(|args|args.get(SCRUB_ABORT_ARG)).and_then(DslValue::as_str).is_none_or(|reason|ToolAbortReason::parse(reason).is_some());
            typing.admit_policy(&self.tool_machines.typing,control&&suppress,!control&&all,control,control&&(typing_control||scrub_control),metadata,cx)?;return Ok(false)
        }
        typing.validate_ledger(&self.tool_machines.typing,cx)?;if typing.control!=control{return Err(invalid().into())}
        if metadata.is_some(){return Err(invalid().into())}
        if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"original typing dispatch was cancelled").into())}
        match typing.phase{
            11=>{if typing.control||self.tool_machines.typing.is_empty(){typing.skip_unused_clock(&self.tool_machines.typing,cx)?;}else{typing.capture_clock(||self.tool_machines.clock().physical_ms,cx)?;}},
            10=>{typing.admit_parent(cx)?;},
            1=>{
                if !typing.retire_previous(cx)?{cx.note_silent_gate("typing-pass#retire-previous-pending",None);return Ok(false)}
                if self.tool_machines.typing.is_empty(){typing.complete_empty_ledger(&self.tool_machines.typing,cx)?;return Ok(typing.complete())}
                if let Some((window,key))=self.tool_machines.typing.next_retained_window(typing.after.as_deref()){typing.capture_window(window,key,cx)?;}else{typing.transition(9,cx)?;}
            },
            2=>{
                let meta=typing.original_metadata.as_ref().ok_or_else(invalid)?;let window=typing.after.as_ref().ok_or_else(invalid)?.as_str();let key=typing.key.ok_or_else(invalid)?;
                if !self.tool_machines.typing.original_resident_live(window,key)?{typing.transition(1,cx)?;return Ok(false)}
                let state=self.tool_machines.typing.open(window).ok_or_else(invalid)?;
                let explicit=typing.suppress&&meta.view_state.as_deref().and_then(|view|view.window_id.as_deref()).unwrap_or("")==window;
                if semio_plugin_instance_original_typing::original_typing_commit_required(typing.all,explicit,state.deadline_ms,typing.now,!typing.control,None)==Some(true){typing.transition(3,cx)?;return Ok(false)}
                if typing.retire_windows&&!window.is_empty()&&meta.view_state.as_deref().is_some_and(|view|!view.window_instances.is_empty()){
                    match typing.roster_step(cx)?{Some(false)=>{typing.transition(3,cx)?;},Some(true)=>{},None=>{}}
                }else{typing.transition(1,cx)?;}
            },
            3=>{
                if typing.transaction.is_some(){typing.transition(4,cx)?;return Ok(false)}
                let source=typing.after.as_ref().ok_or_else(invalid)?;
                if typing.row.as_ref().is_none_or(|row|row.awaits_source())&&self.tools.original_tool_follow.as_ref().is_some_and(|follow|follow.reads_typing(&self.tool_machines)){self.as_render().follow_before_writer(cx,"typing commit")?;return Ok(false)}
                if let Some(row)=typing.row.as_mut(){if row.ready(){if row.take_into(&self.tool_machines.typing,&mut typing.transaction,&mut typing.values,cx)?{typing.transition(4,cx)?;}}else{row.advance(&mut self.tool_machines.typing,source,cx)?;}}
                else{OriginalTypingCommit::admit(&self.tool_machines.typing,typing.after.as_ref().ok_or_else(invalid)?,typing.key.ok_or_else(invalid)?,cx,&mut typing.birth,&mut typing.row)?;}
                if typing.transaction.is_some(){typing.transition(4,cx)?;}
            },
            4=>{
                if !typing.close_row(cx)?{cx.note_silent_gate("typing-pass#close-row-pending",None);return Ok(false)}
                if typing.metadata.is_some(){typing.transition(5,cx)?;return Ok(false)}
                typing.original_metadata.as_ref().ok_or_else(invalid)?.admit_routing_alias(typing.birth.resident(),&mut typing.metadata,cx)?;
            },
            5=>{if typing.input.is_some()||typing.prepare_verb(cx)?{typing.make_input(cx)?;}},
            6=>{
                if typing.receipt.is_some(){typing.transition(7,cx)?;return Ok(false)}
                self.as_dispatch().dispatch_original_emission(&mut typing.input,&mut typing.receipt,cx).await?;
            },
            7=>{
                let operation=typing.receipt.as_ref().ok_or_else(invalid)?.output.get("operationId").and_then(DslValue::as_str).and_then(|value|value.parse::<u64>().ok()).ok_or_else(invalid)?;
                if let Some(mounted)=self.tools.tool_operations.get(operation){if mounted.terminal_fault.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original typing transaction publication refused").into())}if mounted.published_artifact&&!typing.published{typing.observe_publication(cx)?;return Ok(false)}self.advance_typed_operation_publication_one(identity,cx).await.map_err(semio_framework_job::OriginalTurnFailure::from)?;return Ok(false)}
                if typing.expect_artifact&&!typing.published{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original typing transaction retired without observed Store publication").into())}typing.transition(8,cx)?;
            },
            8=>{
                if !typing.close_receipt(cx)?{cx.note_silent_gate("typing-pass#close-receipt-pending",None);return Ok(false)}
                let bytes=std::mem::size_of::<u8>()+std::mem::size_of::<u64>()+std::mem::size_of::<bool>();
                if typing.unit(cx,semio_framework_value::RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()})?{self.as_render().follow_tool_machines(true);typing.phase=1;}
            },
            9=>return Ok(true),
            _=>return Err(invalid().into())
        }Ok(typing.complete())
    }
}
