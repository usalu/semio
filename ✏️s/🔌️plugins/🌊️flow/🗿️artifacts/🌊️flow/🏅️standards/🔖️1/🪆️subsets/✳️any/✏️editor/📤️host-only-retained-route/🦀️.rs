//! 📤️ Host only retained route: the host only tool ids, the host effect payload, job and job factory and the scalar command and host wire views. See [`super`].

use super::*;

//#region 🧵️HostOnlyRetainedRoutes
pub const FLOW_EVALUATION_TOOL_IDS:&[&str]=&["evaluate","flowEvalTick","flowEvalResolve"];
pub const FLOW_HOST_ONLY_TOOL_IDS: &[&str] = &["contextMenuAt", "openSpotlight", "replaceImage", "flowEvalCancel"];

const FLOW_HOST_ONLY_RAW_BYTES: usize = 16_384;

pub struct FlowHostEffectPayload {
    pub(super) command: FlowCommand,
    pub(super) snapshot: Arc<FlowSnapshot>,
    pub(super) config: Arc<FlowMainWindowConfig>,
    pub(super) history: Arc<semio_plugin::HistoryView>,
    pub(super) children: Arc<semio_plugin::ChildContentView>,
    pub(super) instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    pub(super) completion: semio_plugin::ArtifactToolCompletion<semio_plugin::EditorApp<FlowPlayApp>>,
}

pub fn flow_scalar_command_view(command: &FlowCommand) -> Result<store::os_pack::record::scalar_witness::ScalarRecordView<'_>, &'static str> {
    use store::os_pack::record::scalar_witness::{ScalarRecordField as Field, ScalarRecordView};
    let ordinal = FlowCommand::TOOL_JOB_IDS.iter().position(|id| *id == command.command_id()).ok_or("Flow scalar command ordinal missing")? as u64;
    let fields = match command {
        FlowCommand::Evaluate(_) | FlowCommand::OpenSpotlight(_) | FlowCommand::FlowEvalCancel(_) => [None, None, None],
        FlowCommand::ContextMenuAt(command) => [Some(Field::Text(&command.id)), None, None],
        FlowCommand::ReplaceImage(command) => [Some(Field::Text(&command.id)), None, None],
        FlowCommand::FlowEvalTick(command) => [Some(Field::Text(&command.window_id)), Some(Field::Text(&command.window_kind_id)), None],
        FlowCommand::FlowEvalResolve(command) if command.output.is_none()=>[Some(Field::Text(&command.window_id)),Some(Field::U64(command.node_hash)),None],
        _ => return Err("Flow command does not have an admitted scalar record witness"),
    };
    Ok(ScalarRecordView { ordinal, fields })
}

fn flow_host_wire_view(payload: &FlowHostEffectPayload) -> Result<store::os_pack::record::scalar_witness::ScalarRecordView<'_>, &'static str> {
    flow_scalar_command_view(&payload.command)
}

pub struct FlowHostEffectJob {
    pub(super) payload: Option<Arc<FlowHostEffectPayload>>,
    payload_close: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::retirement::arc_custody::ArcLease<FlowHostEffectPayload>>>,
    decoder_close: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::retirement::arc_custody::ArcLease<FlowHostEffectPayload>>>,
    completion_refusal: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin::ArtifactToolCompletionRejection<semio_plugin::EditorApp<FlowPlayApp>>>>,
    pub(super) input: Option<semio_framework_action_bus::RetainedToolWireInput>,
    decoder: Option<store::os_pack::record::scalar_witness::ScalarRecordWireWitness<FlowHostEffectPayload>>,
    pub(super) page: usize,
    byte: usize,
    validated: bool,
    pub(super) completed: bool,
    pub(super) closing: bool,
}

impl FlowHostEffectJob {
    fn new(_operation: semio_framework_job::Operation, payload: FlowHostEffectPayload) -> Self {
        Self { payload: Some(Arc::new(payload)), payload_close: None, decoder_close: None, completion_refusal: None, input: None, decoder: None, page: 0, byte: 0, validated: true, completed: false, closing: false }
    }

    pub(super) fn fault() -> semio_framework_value::ValueError {
        semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original Flow host effect source refused its route")
    }
    pub(super) fn close_demands(&self,copy:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if let Some(owner)=self.completion_refusal.as_ref(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?.max(1)})}
        if let Some(input)=self.input.as_ref(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:input.next_close_copy_byte_demand()?,capacity_bytes:input.next_close_capacity_byte_demand(copy)?,release_bytes:input.next_close_release_byte_demand()?,depth:input.next_close_depth_demand()?.max(1)})}
        if self.decoder.is_some(){return Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}
        if let Some(owner)=self.decoder_close.as_ref().or(self.payload_close.as_ref()){return Ok(semio_framework_value::RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?.max(1)})}
        Ok(semio_framework_value::RetirementDemand{depth:usize::from(self.payload.is_some()),..Default::default()})
    }
}

impl FlowHostEffectJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_value::ValueError> {
        if context.is_cancelled() {
            return semio_framework_job::JobOutcomeBorrow::admit_cancelled(context);
        }
        if context.should_yield() || context.fuel_remaining() == 0 {
            return Ok(None);
        }
        if !self.validated {
            let grant=context.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes==0{return Ok(None)}
            let Some(input) = self.input.as_ref() else { return Err(Self::fault()) };
            let page = input.page(self.page);
            if page.is_some_and(|page| self.byte == page.len()) {
                self.page += 1;
                self.byte = 0;
                context.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;
                return Ok(None);
            }
            let Some(decoder) = self.decoder.as_mut() else { return Err(Self::fault()) };
            let compared_bytes=match decoder.advance(page.and_then(|page| page.get(self.byte)).copied()) {
                Ok(store::os_pack::record::scalar_witness::ScalarRecordWireStep::Consumed { compared_bytes }) => {self.byte += 1;compared_bytes},
                Ok(store::os_pack::record::scalar_witness::ScalarRecordWireStep::Progress { compared_bytes }) => compared_bytes,
                Ok(store::os_pack::record::scalar_witness::ScalarRecordWireStep::Complete) => {self.validated = true;0},
                Err(_) => return Err(Self::fault()),
            };
            context.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:compared_bytes,..Default::default()})?;
            return Ok(None);
        }
        if !self.completed {
            let Some(payload) = self.payload.as_ref() else { return Err(Self::fault()) };
            let view = ArtifactView::with_children(payload.snapshot.as_ref(), &payload.history, (*payload.children).clone());
            let emit = payload.instance_owner.with_mut::<FlowInstanceOperationOwner, _>(|owner| {
                owner.with_session(|session| match &payload.command {
                    
                    FlowCommand::FlowEvalCancel(_) => crate::editor::flow::commands::flow_eval_cancel::cancel_evaluation(&crate::flow_composed_snapshot(payload.snapshot.as_ref(), &payload.children)?, &payload.config, session),
                    FlowCommand::ContextMenuAt(_) | FlowCommand::OpenSpotlight(_) | FlowCommand::ReplaceImage(_) => Ok(Emit::default()),
                    _ => Err(Fault::from("flow-host-effect-route-mismatch")),
                })?
            });
            if let Err(original)=payload.completion.complete(emit, semio_plugin::EphemeralEmit::default()) {
                self.completion_refusal=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(original).unwrap_or_else(|_|unreachable!("original completion refusal defines full source retirement")));
                return Err(Self::fault());
            }
            self.completed = true;
            context.consume_fuel(1);
        }
        semio_framework_job::JobOutcomeBorrow::admit_complete(context,None,None)
    }
}

impl semio_framework_job::InteractiveJob for FlowHostEffectJob {
    fn step<'a>(&'a mut self,context:&mut semio_framework_job::StepContext<'_>,_return_claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(context).map_err(semio_framework_job::OriginalTurnFailure::from))}

    fn borrow_outcome<'a>(&'a self,descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,semio_framework_value::ValueError>{
        match descriptor.kind(){semio_framework_job::JobOutcomeKind::Yield=>descriptor.yielded(),semio_framework_job::JobOutcomeKind::Cancelled=>descriptor.cancelled(),semio_framework_job::JobOutcomeKind::Complete if self.completed=>descriptor.complete(None,None),_=>Err(Self::fault())}
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(input) = self.input.as_mut() {
            input.begin_close();
        }
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::InteractiveJobCloseStep as Close;use semio_plugin::PluginLifecycleStep as Step;use semio_framework_value::RetainedCloneProgress as Progress;
        use semio_framework_value::retirement::{arc_custody::ArcLease,controlled::ControlledRetirement};
        if !self.closing{return Ok(Close::Blocked)}
        let grant=cx.retained_grant();let demand=self.close_demands(grant.maximum_copy_bytes)?;
        let local=Progress{copied_items:1,..Default::default()};
        let step=semio_plugin::app::original_lifecycle_effect_step(cx,grant,demand,|_,effect|{
            let body=effect.grant().maximum_copy_bytes;
            if let Some(owner)=self.completion_refusal.as_mut(){
                if owner.terminal_is_empty(){semio_plugin::app::plugin_pay_unit(effect)?;self.completion_refusal=None;return Ok((Step::Progress(local),false))}
                return Ok((Step::Progress(semio_plugin::app::plugin_settle_poll(owner.step(body,effect))?.progress()),false))
            }
            if let Some(input)=self.input.as_mut(){
                let step=semio_plugin::app::plugin_unit_step(effect,|grant|input.close_step(grant))?;
                if input.terminal_is_empty(){self.input=None;}
                return Ok((match step{Close::Complete{progress}=>Step::Progress(Progress{copied_items:progress.copied_items.max(1),..progress}),Close::Pending{progress}=>Step::Progress(progress),Close::Blocked=>Step::Progress(Default::default())},false))
            }
            if let Some(decoder)=self.decoder.as_mut(){
                semio_plugin::app::plugin_pay_unit(effect)?;
                decoder.begin_close();let root=decoder.take_root().expect("original decoder owns its original payload Arc");assert!(self.payload.as_ref().is_some_and(|payload|Arc::ptr_eq(payload,&root)));assert!(decoder.terminal_is_empty());self.decoder=None;self.decoder_close=Some(ControlledRetirement::retain(ArcLease::new(root)));
                return Ok((Step::Progress(local),false))
            }
            let owner=if self.decoder_close.is_some(){&mut self.decoder_close}else{&mut self.payload_close};
            if let Some(cursor)=owner.as_mut(){
                if cursor.terminal_is_empty(){semio_plugin::app::plugin_pay_unit(effect)?;*owner=None;return Ok((Step::Progress(local),false))}
                return Ok((Step::Progress(semio_plugin::app::plugin_settle_poll(cursor.step(body,effect))?.progress()),false))
            }
            if let Some(payload)=self.payload.take(){semio_plugin::app::plugin_pay_unit(effect)?;self.payload_close=Some(ControlledRetirement::retain(ArcLease::new(payload)));return Ok((Step::Progress(local),false))}
            Ok((Step::Complete(Default::default()),self.terminal_is_empty()))
        })?;
        Ok(match step{Step::Progress(progress)=>Close::Pending{progress},Step::Complete(progress)=>Close::Complete{progress},_=>Close::Blocked})
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(0)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(copy)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(0)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.close_demands(0)?.depth)}

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.payload.is_none() && self.payload_close.is_none() && self.decoder_close.is_none() && self.completion_refusal.is_none() && self.input.is_none() && self.decoder.is_none()
    }
}

pub struct FlowHostEffectJobFactory {
    pub(super) keys: Vec<semio_framework::ToolFactoryKey>,
}

impl FlowHostEffectJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: FLOW_HOST_ONLY_TOOL_IDS.iter().map(|tool_id| semio_framework::ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for FlowHostEffectJobFactory {
    type Payload = FlowHostEffectPayload;
    type Job = FlowHostEffectJob;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        FLOW_DOCUMENT_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::resumable(FLOW_HOST_ONLY_RAW_BYTES, 256, 1, 16_384, 7_500, 1, 1)
    }

    semio_plugin::retained_command::typed_tool_job_factory_admission!(|operation, payload| Ok::<_, String>(FlowHostEffectJob::new(operation, payload)));
}

impl semio_plugin::ArtifactOwnedToolJobFactory for FlowHostEffectJobFactory {
    type Owner = semio_plugin::EditorApp<FlowPlayApp>;
    const TOOL_IDS: &'static [&'static str] = FLOW_HOST_ONLY_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = FLOW_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "contextMenuAt", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "openSpotlight", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "replaceImage", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "flowEvalCancel", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    ];
}

/// 🧳️ Builds the host-only job from the original request, taking its wire owner into the decoder when the command arrived over the wire.
pub(super) fn flow_build_host_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<FlowPlayApp>>>, output: &mut Option<semio_plugin::ErasedToolJob>, construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    use semio_plugin::__value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
    let original = request.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original Flow host-only request is absent"))?;
    if original.tool_id.as_str()!=original.command.command_id(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Flow job changed its declared command route").into())}
    if original.command.command_id()=="flowEvalResolve"{
        let bytes=2*std::mem::size_of::<semio_plugin::ArtifactInstanceOperationOwnerHandle>();
        return semio_plugin::retained_command::producer::admit_retained_tool_producer_measured(request,output,cx,FlowCommand::command_id,FLOW_HOST_ONLY_RAW_BYTES,1,false,semio_framework_value::RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},|request,_|Ok((super::retained::FlowResolveJobWork::new(request.instance_operation_owner.clone()),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})));
    }
    if FLOW_EVALUATION_TOOL_IDS.contains(&original.command.command_id()){
        let tool=original.command.command_id();let bytes=2*std::mem::size_of::<semio_plugin::ArtifactInstanceOperationOwnerHandle>();
        return semio_plugin::retained_command::producer::admit_retained_tool_producer_measured(request,output,cx,FlowCommand::command_id,FLOW_HOST_ONLY_RAW_BYTES,1,false,semio_framework_value::RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},|request,_|Ok((super::retained::FlowEvaluationJobWork::new(tool,request.instance_operation_owner.clone()),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})));
    }
    if !FLOW_HOST_ONLY_TOOL_IDS.contains(&original.command.command_id()){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original Flow host job has no declared route").into())}
    if original.checkpoint.is_some() || original.input.as_ref().is_some_and(|input| input.declared_bytes() > FLOW_HOST_ONLY_RAW_BYTES) {
        return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Flow host-only job rejects checkpoint or oversized wire owner").into());
    }
    let demand = semio_framework::action_bus::ToolJobAdmissionDemand { items: 1, copy_bytes: 0, capacity_bytes: std::mem::size_of::<FlowHostEffectJob>() + std::mem::size_of::<FlowHostEffectPayload>(), release_bytes: 0, depth: 1 };
    semio_framework::action_bus::admit_original_tool_construction_settled(cx, construction, output, demand, |_| {
        let mut taken = request.take().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original Flow host-only request is absent"))?.into_inputs();
        let input = taken.input.take();
        let payload = FlowHostEffectPayload { command: FlowCommand::clone(&taken.command), snapshot: taken.snapshot, config: Arc::new(main::config::from_snapshot(taken.window_config.as_ref())), history: taken.history, children: taken.context.children.clone(), instance_owner: taken.instance_operation_owner, completion: taken.completion };
        let mut job = FlowHostEffectJob::new(taken.operation, payload);
        if let Some(input) = input {
            job.decoder = Some(store::os_pack::record::scalar_witness::ScalarRecordWireWitness::new(job.payload.as_ref().expect("fresh Flow host-only payload").clone(), flow_host_wire_view));
            job.input = Some(input);
            job.validated = false;
        }
        Ok((semio_plugin::ErasedToolJob::from_owned(Box::new(job)), RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: std::mem::size_of::<FlowHostEffectJob>(), ..Default::default() }))
    })
}
//#endregion 🧵️HostOnlyRetainedRoutes

/// 🧮️ Evaluation has its concrete retained command factory, source intake and same original execution contract.
pub struct FlowEvaluationJobFactory{keys:Vec<semio_framework::ToolFactoryKey>}
impl FlowEvaluationJobFactory{pub(super) fn new(controller:&str)->Self{Self{keys:FLOW_EVALUATION_TOOL_IDS.iter().map(|tool|semio_framework::ToolFactoryKey::new(controller,*tool)).collect()}}}
pub fn flow_evaluation_contract()->semio_framework::ToolExecutionContract{semio_framework::ToolExecutionContract::resumable(FLOW_HOST_ONLY_RAW_BYTES,256,1,16_384,7_500,1,1)}
impl semio_framework::ToolJobFactory for FlowEvaluationJobFactory{
 type Payload=ArtifactRetainedCommandPayload<semio_plugin::EditorApp<FlowPlayApp>>;
 type Job=ArtifactRetainedCommandJob<semio_plugin::EditorApp<FlowPlayApp>>;
 fn keys(&self)->&[semio_framework::ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{FLOW_DOCUMENT_SCHEMA}
 fn classification(&self)->semio_framework::InteractiveJobClassification{semio_framework::InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->semio_framework::ToolExecutionContract{flow_evaluation_contract()}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:FLOW_HOST_ONLY_RAW_BYTES,checkpoint_resume:false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for FlowEvaluationJobFactory{
 type Owner=semio_plugin::EditorApp<FlowPlayApp>;
 const TOOL_IDS:&'static[&'static str]=FLOW_EVALUATION_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=FLOW_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=&[
  semio_plugin::ArtifactToolPublicationContract{tool_id:"evaluate",lanes:&[semio_plugin::ArtifactToolPublicationLane::HostOnly]},
  semio_plugin::ArtifactToolPublicationContract{tool_id:"flowEvalTick",lanes:&[semio_plugin::ArtifactToolPublicationLane::Presence]},
  semio_plugin::ArtifactToolPublicationContract{tool_id:"flowEvalResolve",lanes:&[semio_plugin::ArtifactToolPublicationLane::HostOnly]},
 ];
}
pub(super) struct FlowEvaluationJobFactoryProofs;
impl FlowEvaluationJobFactoryProofs{
 semio_plugin::bounded_first_step_tool_proofs!{
  owner:semio_plugin::EditorApp<FlowPlayApp>,
  owner_file:"✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
  controller:"s.flow.flow@1/*#editor",artifact_schema:"s.flow.flow",factory:"FlowEvaluationJobFactory",factory_type:FlowEvaluationJobFactory,contract:flow_evaluation_contract(),tools:["evaluate","flowEvalTick","flowEvalResolve"]
 }
 pub(super) fn proofs()->Vec<semio_plugin::ArtifactBoundedFirstStepProof>{Self::bounded_first_step_tool_proofs()}
}
