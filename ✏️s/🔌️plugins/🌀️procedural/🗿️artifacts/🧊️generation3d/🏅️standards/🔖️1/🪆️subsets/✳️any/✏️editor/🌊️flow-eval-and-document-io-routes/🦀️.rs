//! 🌊️ Flow eval and document IO routes: the flow eval job factory and the document IO contract, work, job factory and retirement. See [`super`].

use super::*;

//#region 🔖️Generation3dPlayApp
//#region 🧵️RetainedCommands
//#region ⏱️FlowEvalRoute
/// ⏱️ Flow control commands use a separate bound from the paged response commands.
pub fn generation3d_flow_eval_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GENERATION3D_FLOW_EVAL_RAW_BYTES, GENERATION3D_RETAINED_DECODED_ITEMS, GENERATION3D_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

pub struct Generation3dFlowEvalJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Generation3dFlowEvalJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: GENERATION3D_FLOW_CONTROL_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Generation3dFlowEvalJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Generation3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Generation3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GENERATION3D_FLOW_EVAL_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        generation3d_flow_eval_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GENERATION3D_FLOW_EVAL_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for Generation3dFlowEvalJobFactory {
    type Owner = EditorApp<Generation3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = GENERATION3D_FLOW_CONTROL_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "flowEvalTick", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "flowEvalRelease", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "flowTessellateCancelResolve", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}

pub(super) struct Generation3dFlowEvalJobFactoryProofs;

impl Generation3dFlowEvalJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation3d@1/*#editor",
        artifact_schema: "generation.3d",
        factory: "Generation3dFlowEvalJobFactory",
        factory_type: Generation3dFlowEvalJobFactory,
        contract: generation3d_flow_eval_contract(),
        tools: ["flowEvalTick", "flowEvalRelease", "flowTessellateCancelResolve"]
    }
}

/// 📬️ Response payloads use the paged command wire's independent ingress bound.
pub struct Generation3dFlowResponseJobFactory { keys: Vec<ToolFactoryKey> }
impl Generation3dFlowResponseJobFactory {
    pub(super) fn new(controller: &str) -> Self { Self { keys: GENERATION3D_FLOW_RESPONSE_TOOL_IDS.iter().map(|id| ToolFactoryKey::new(controller, *id)).collect() } }
}
pub fn generation3d_flow_response_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(preview_eval::response_wire::MAXIMUM_WIRE_BYTES, GENERATION3D_RETAINED_DECODED_ITEMS, GENERATION3D_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}
impl semio_framework::ToolJobFactory for Generation3dFlowResponseJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Generation3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Generation3dPlayApp>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { GENERATION3D_FLOW_EVAL_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { generation3d_flow_response_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: preview_eval::response_wire::MAXIMUM_WIRE_BYTES, checkpoint_resume: false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for Generation3dFlowResponseJobFactory {
    type Owner = EditorApp<Generation3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = GENERATION3D_FLOW_RESPONSE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "flowEvalResolve", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "flowTessellateResolve", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ];
}
pub(super) struct Generation3dFlowResponseJobFactoryProofs;
impl Generation3dFlowResponseJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation3d@1/*#editor",
        artifact_schema: "generation.3d",
        factory: "Generation3dFlowResponseJobFactory",
        factory_type: Generation3dFlowResponseJobFactory,
        contract: generation3d_flow_response_contract(),
        tools: ["flowEvalResolve", "flowTessellateResolve"]
    }
}
//#endregion ⏱️FlowEvalRoute

//#region 📄️DocumentIoRoute
pub const GENERATION3D_DOCUMENT_SOURCE_ALLOCATION_BYTES: usize = 1_048_576;

pub const GENERATION3D_DOCUMENT_OWNERSHIP_SOURCE_MULTIPLES: usize = 32;

pub const GENERATION3D_DOCUMENT_SCAFFOLD_BYTES: usize = 16_384;

const GENERATION3D_DOCUMENT_DOWNLOAD_BYTES: usize = 33_554_432;

/// 📄️ The user's import/export route. Its three tools are the whole UI surface of this artifact's
/// nine `🚪️io` leaves, which ticket 26/09/09/PROCEDURAL-3D-END-TO-END found round-trip tested and
/// reachable by nothing at all (`📓️audit-user-journey-gaps-2026-09-13.md` §6, P0 #1).
pub fn generation3d_document_io_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GENERATION3D_DOCUMENT_IO_RAW_BYTES, GENERATION3D_RETAINED_DECODED_ITEMS, GENERATION3D_RETAINED_WORK_ITEMS as u64, GENERATION3D_DOCUMENT_DOWNLOAD_BYTES, 7_500)
}

/// 📄️ Runs one import/export hop against the app instance's RETAINED owner — the export reads its
/// retained preview, and a completed import re-arms every attached preview through the same
/// per-window latch an example switch uses.
#[derive(semio_framework_value::RetireOwned)]
enum Generation3dDocumentRetirement {
    Projection(semio_framework_dsl_record::native_encoding::RetainedFieldProjection),
    Projected(semio_framework_dsl_record::FieldValue),
    Writer(semio_framework_dsl_record::RetainedRecordWriter),
    Text(store::semio_format::RetainedTextEnvelope),
    Envelope(semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope),
    Export(semio_s_artifact_procedural_3d_io::Generation3dDocumentExport),
}

pub struct Generation3dDocumentIoWork {
    pub(super) tool_id: &'static str,
    pub(super) instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    pub(super) consumed: bool,
    pub(super) closing: bool,
    document: Generation3dDocumentEncoding,
    stl: Option<crate::stl_export_work::StlWork>,
    obj: Option<crate::obj_export_work::ObjWork>,
}

struct Generation3dDocumentEncoding {
    source_identity: Option<usize>,
    source_demand: Option<usize>,
    expand_admission: bool,
    pub(super) projection: Option<semio_framework_dsl_record::native_encoding::RetainedFieldProjection>,
    projected: Option<semio_framework_dsl_record::FieldValue>,
    writer: Option<semio_framework_dsl_record::RetainedRecordWriter>,
    pub(super) text: Option<store::semio_format::RetainedTextEnvelope>,
    pub(super) envelope: Option<semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope>,
    candidate: Option<semio_s_artifact_procedural_3d_io::Generation3dDocumentExport>,
    pub(super) retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Generation3dDocumentRetirement>>,
    encoding: Option<semio_framework_value::native_encoding::NativeEncodeContinuation>,
    pub(super) phase: u8,
}

impl Default for Generation3dDocumentEncoding {
    fn default() -> Self { Self { source_identity:None, source_demand:None, expand_admission:false, projection:None, projected:None, writer:None, text:None, envelope:None, candidate:None, retirement:None, encoding:None, phase:0 } }
}

impl Generation3dDocumentEncoding {
    fn park_retirement(&mut self,value:Generation3dDocumentRetirement)->Result<(),semio_framework_value::ValueError>{
        match semio_framework_value::retirement::controlled::ControlledRetirement::new(value){
            Ok(owner)=>{self.retirement=Some(owner);Ok(())},
            Err((error,value))=>{match value{Generation3dDocumentRetirement::Projection(value)=>self.projection=Some(value),Generation3dDocumentRetirement::Projected(value)=>self.projected=Some(value),Generation3dDocumentRetirement::Writer(value)=>self.writer=Some(value),Generation3dDocumentRetirement::Text(value)=>self.text=Some(value),Generation3dDocumentRetirement::Envelope(value)=>self.envelope=Some(value),Generation3dDocumentRetirement::Export(value)=>self.candidate=Some(value)}Err(error)},
        }
    }
    fn owns_retirement_source(&self)->bool{self.projection.is_some()||self.projected.is_some()||self.writer.is_some()||self.text.is_some()||self.envelope.is_some()||self.candidate.is_some()}
    pub(super) fn retirement_demands(&self,copy:usize)->Result<semio_framework_value::retained_clone::RetainedCloneGrant,semio_framework_value::ValueError>{
        use semio_framework_value::retained_clone::RetainedCloneGrant;
        if let Some(owner)=self.retirement.as_ref(){let d=owner.selected_demand(copy)?;return Ok(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth})}
        if !self.owns_retirement_source(){return Ok(RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0})}
        let frontier=semio_framework_value_persistent::list::PagedList::<Box<dyn semio_framework_value::retirement::RetirementCursor>,{usize::MAX}>::default();
        Ok(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:frontier.next_capacity_allocation_bytes(1).map_err(semio_framework_value::ValueError::from)?.unwrap_or(0),maximum_release_bytes:0,maximum_depth:1})
    }

    fn text_step(&mut self,consumed:&mut bool,input:&ArtifactCommandInputs<'_,EditorApp<Generation3dPlayApp>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<EditorApp<Generation3dPlayApp>>,Fault>{
        use semio_framework_value::NativeEncodeControl;
        let identity=input.snapshot as*const Generation3dSnapshot as usize;
        if self.source_identity.is_some_and(|source|source!=identity){return Err(Fault::from("generation3d-document-source-changed"))}
        if cx.is_cancelled(){return Err(Fault::from("generation3d-document-canceled"))}
        let stage=match self.phase{0|1 if self.source_demand.is_none()=>"document-measure",0|1=>"document-project",2=>"document-physical",3=>"document-envelope",4=>"document-base64",_=>"document-retirement"};
        cx.set_stage(stage);
        while !cx.should_yield(){
            let cancelled=cx.is_cancelled();let mut accepted=|_|!cancelled;
            let mut control=match self.encoding.take(){Some(receipt)=>NativeEncodeControl::resume(receipt,&mut accepted),None=>{self.expand_admission=self.phase==0;Ok(NativeEncodeControl::new(GENERATION3D_DOCUMENT_SCAFFOLD_BYTES,&mut accepted))}}.map_err(|(error,_)|Fault::from(error.to_string()))?;
            if self.retirement.is_some(){
                let charged=(||->Result<(),semio_framework_value::ValueError>{
                    control.checkpoint()?;
                    let grant=self.retirement_demands(8)?;
                    control.charge(grant.maximum_capacity_bytes)
                })();
                self.encoding=Some(control.pause().map_err(|(error,_)|Fault::from(error.to_string()))?);
                charged.map_err(|error|Fault::from(error.to_string()))?;
                let grant=cx.retained_grant();
                let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|self.retirement.as_mut().unwrap().step(8,effect)).map_err(|failure|Fault::from(format!("{failure:?}")))?else{break};
                cx.consume_work(performed);
                if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll{
                    let step=turn.result.map_err(|failure|Fault::from(failure.into_value_error().to_string()))?;
                    cx.consume_retained(step.progress()).map_err(|failure|Fault::from(format!("{failure:?}")))?;
                    if matches!(step,semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)){self.retirement.take();}
                }
                cx.consume_fuel(1);continue;
            }
            if self.phase==1&&self.source_demand.is_none(){
                let measured=self.projection.as_mut().unwrap().measure_step(input.snapshot,1,GENERATION3D_DOCUMENT_SOURCE_ALLOCATION_BYTES,&mut control);
                match measured{
                    Ok(Some(bytes))=>{
                        self.source_demand=Some(bytes);
                        if self.expand_admission{control=match control.admit_capacity(bytes,GENERATION3D_DOCUMENT_OWNERSHIP_SOURCE_MULTIPLES,GENERATION3D_DOCUMENT_SCAFFOLD_BYTES){Ok(control)=>control,Err((control,error))=>{self.encoding=Some(control.pause().map_err(|(error,_)|Fault::from(error.to_string()))?);return Err(Fault::from(error.to_string()))}};self.expand_admission=false;}
                    },
                    Ok(None)=>{},
                    Err(error)=>{self.encoding=Some(control.pause().map_err(|(error,_)|Fault::from(error.to_string()))?);return Err(Fault::from(error.to_string()))},
                }
                self.encoding=Some(control.pause().map_err(|(error,_)|Fault::from(error.to_string()))?);cx.consume_fuel(1);continue;
            }
            if self.phase==3{
                let grant=cx.retained_grant();
                let funded=cx.with_original_effect(grant,|_,effect|self.text.as_mut().unwrap().step(1,8,&mut control,effect));
                self.encoding=Some(control.pause().map_err(|(error,_)|Fault::from(error.to_string()))?);
                let Some((stepped,performed))=funded.map_err(|failure|Fault::from(format!("{failure:?}")))? else{break};
                cx.consume_work(performed);
                if let Some(text)=stepped.map_err(|error|Fault::from(error.to_string()))?{
                    let row=semio_s_artifact_procedural_3d_io::document_io::EXPORT_FORMATS.iter().find(|row|row.id=="txt").unwrap();
                    self.envelope=Some(semio_s_artifact_procedural_3d_io::document_io::Generation3dDocumentEnvelope::new(row,text.into_bytes()));
                    let retired=self.text.take().unwrap();self.park_retirement(Generation3dDocumentRetirement::Text(retired)).map_err(|error|Fault::from(error.to_string()))?;self.phase=4;
                }
                cx.consume_fuel(1);continue;
            }
            let result=(||->Result<(),semio_framework_value::ValueError>{
                match self.phase{
                    0=>{self.source_identity=Some(identity);self.projection=Some(semio_framework_dsl_record::native_encoding::RetainedFieldProjection::new(input.snapshot));self.phase=1;},
                    1=>if let Some(value)=self.projection.as_mut().unwrap().step(input.snapshot,1,&mut control)?{
                        self.projected=Some(value);
                        let spec=semio_s_artifact_procedural_3d_io_text::snapshot::generation3d_document_spec_controlled(&mut control)?;
                        if !matches!(self.projected,Some(semio_framework_dsl_record::FieldValue::Record(_))){return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,"generation3d projection root is not a record"))}
                        let Some(semio_framework_dsl_record::FieldValue::Record(record))=self.projected.take()else{unreachable!()};
                        self.writer=Some(semio_framework_dsl_record::RetainedRecordWriter::new(record,spec,semio_framework_dsl_record::JoinMode::Document,GENERATION3D_DOCUMENT_DOWNLOAD_BYTES));
                        let retired=self.projection.take().unwrap();self.park_retirement(Generation3dDocumentRetirement::Projection(retired))?;self.phase=2;
                    },
                    2=>if let Some(body)=self.writer.as_mut().unwrap().step(1,&mut control)?{
                        self.text=Some(store::semio_format::RetainedTextEnvelope::new("procedural.generation3d".into(),store::semio_format::Component::Dsl,1,body,cx.retained_grant()));
                        let retired=self.writer.take().unwrap();self.park_retirement(Generation3dDocumentRetirement::Writer(retired))?;self.phase=3;
                    },
                    4=>if let Some(export)=self.envelope.as_mut().unwrap().step(1,&mut control).map_err(|error|semio_framework_value::ValueError::new(error.kind,error.message))?{
                        self.candidate=Some(export);let retired=self.envelope.take().unwrap();self.park_retirement(Generation3dDocumentRetirement::Envelope(retired))?;self.phase=5;
                    },
                    _=>{},
                }
                Ok(())
            })();
            self.encoding=Some(control.pause().map_err(|(error,_)|Fault::from(error.to_string()))?);
            result.map_err(|error|Fault::from(error.to_string()))?;
            cx.consume_fuel(1);
            if self.phase==5&&self.retirement.is_none(){
                let export=self.candidate.take().ok_or_else(||Fault::from("generation3d-document-output-missing"))?;
                *consumed=true;
                return Ok(ArtifactCommandWorkStep::Complete(Emit::effect(Effect::DownloadMediaExport{filename:export.filename,mime_type:export.mime_type,data:export.data,encoding:export.encoding})));
            }
        }
        Ok(ArtifactCommandWorkStep::Progress{stage,preview:b"{}"})
    }
}

/// 🔬️ Which owned stage of one document work is live, for the continuation laws.
#[cfg(feature = "testkit")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Generation3dDocumentIoStages {
    pub phase: u8,
    pub source_demand: Option<usize>,
    pub projected: bool,
    pub writer: bool,
    pub text: bool,
    pub envelope: bool,
    pub candidate: bool,
}

#[cfg(feature = "testkit")]
impl Generation3dDocumentIoWork {
    /// 🔬️ The stages the work owns right now.
    pub fn stages(&self) -> Generation3dDocumentIoStages {
        Generation3dDocumentIoStages { phase: self.document.phase, source_demand: self.document.source_demand, projected: self.document.projected.is_some(), writer: self.document.writer.is_some(), text: self.document.text.is_some(), envelope: self.document.envelope.is_some(), candidate: self.document.candidate.is_some() }
    }

    /// 🔬️ The paused encoder the work resumes from, lent to a law that seeds or inspects it.
    pub fn encoding_mut(&mut self) -> &mut Option<semio_framework_value::native_encoding::NativeEncodeContinuation> {
        &mut self.document.encoding
    }
}

impl Generation3dDocumentIoWork {
    pub fn new(tool_id: &'static str, instance_owner: semio_plugin::ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { tool_id, instance_owner, consumed: false, closing:false, document:Generation3dDocumentEncoding::default(), stl:None, obj:None }
    }


}

impl ArtifactCommandWork<EditorApp<Generation3dPlayApp>> for Generation3dDocumentIoWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    /// 🧮️ An import replaces the whole graph: it removes every widget the document holds and plants
    /// the three-widget import fixture, so its extent is the document's own width plus that fixture —
    /// exactly the accounting `Generation3dPreviewCommandWork` does for an example switch. A request
    /// and an export author no durable row at all and declare the one-item extent.
    fn extent(
        &self,
        command: &Generation3dCommand,
        snapshot: &Generation3dSnapshot,
        interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Generation3dPlayApp>>>,
    ) -> Option<usize> {
        if matches!(command, Generation3dCommand::ImportDocument(_)) {
            return GENERATION3D_RETAINED_CAPACITY.rows_for_items(snapshot.host_snapshot.widgets.len().checked_add(3)?);
        }
        generation3d_bounded_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if matches!(input.command, Generation3dCommand::ExportDocument(payload) if payload.format == "stl") && self.document.phase < 4 {
            if let Some(stl) = self.stl.as_ref() { if !stl.fallback() { return stl.demand(); } }
            else if input.snapshot_read.source.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<crate::stl_export_work::StlWork>>(), depth: 1, ..Default::default() }); }
        }
        if matches!(input.command, Generation3dCommand::ExportDocument(payload) if payload.format == "obj") && self.document.phase < 4 {
            if let Some(obj) = self.obj.as_ref() { if !obj.fallback() { return obj.demand(); } }
            else if input.snapshot_read.source.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<crate::obj_export_work::ObjWork>>(), depth: 1, ..Default::default() }); }
        }
        command_work_step_demands::<EditorApp<Generation3dPlayApp>>()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Generation3dPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Generation3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if self.consumed || self.closing { return Err(Fault::from("generation3d-document-io-work-repeated").into()); }
        if matches!(input.command, Generation3dCommand::ExportDocument(payload) if payload.format == "stl")
            && (self.stl.is_some() || input.snapshot_read.source.is_some()) && !self.stl.as_ref().is_some_and(|stl| stl.fallback()) {
            use crate::stl_export_source::EvaluationTurn;
            use crate::stl_export_work::{StlTurn, StlWork};
            if self.stl.is_none() {
                let bytes = size_of::<Option<StlWork>>();
                let demand = semio_framework_value::RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
                if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(ArtifactCommandWorkStep::Progress { stage: "stl-source", preview: b"{}" }); }
                self.stl = Some(StlWork::default()); cx.consume_work(1);
                cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "stl-source", preview: b"{}" });
            }
            if self.document.phase >= 4 {
                let document = &mut self.document; let consumed = &mut self.consumed;
                let before_fuel = cx.fuel_remaining(); let before_receipt = cx.retained_progress();
                let result = self.stl.as_ref().unwrap().with_live(input, &self.instance_owner, cx, |cx| document.text_step(consumed, input, cx).map_err(semio_framework_job::OriginalTurnFailure::from))?;
                return match result {
                    EvaluationTurn::Pending => Ok(ArtifactCommandWorkStep::Pending { stage: "stl-envelope", preview: b"{}" }),
                    EvaluationTurn::Ready(ArtifactCommandWorkStep::Progress { .. }) if before_receipt == cx.retained_progress() && before_fuel.saturating_sub(cx.fuel_remaining()) <= 1 => Ok(ArtifactCommandWorkStep::Pending { stage: "stl-envelope", preview: b"{}" }),
                    EvaluationTurn::Ready(step) => Ok(step),
                    EvaluationTurn::Failed => Err(semio_framework_value::ValueError::invariant("STL evaluation failed").into()),
                };
            }
            let before = cx.retained_progress();
            match self.stl.as_mut().unwrap().advance(input, &self.instance_owner, cx)? {
                StlTurn::Pending if cx.retained_progress() == before => return Ok(ArtifactCommandWorkStep::Pending { stage: "stl-source", preview: b"{}" }),
                StlTurn::Pending | StlTurn::Fallback => return Ok(ArtifactCommandWorkStep::Progress { stage: "stl-source", preview: b"{}" }),
                StlTurn::Output(envelope) => { self.document.envelope = Some(envelope); self.document.phase = 4; return Ok(ArtifactCommandWorkStep::Progress { stage: "stl-envelope", preview: b"{}" }); }
            }
        }
        if matches!(input.command, Generation3dCommand::ExportDocument(payload) if payload.format == "obj")
            && (self.obj.is_some() || input.snapshot_read.source.is_some()) && !self.obj.as_ref().is_some_and(|obj| obj.fallback()) {
            use crate::stl_export_source::EvaluationTurn;
            use crate::obj_export_work::{ObjTurn, ObjWork};
            if self.obj.is_none() {
                let bytes = size_of::<Option<ObjWork>>();
                let demand = semio_framework_value::RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
                if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(ArtifactCommandWorkStep::Progress { stage: "obj-source", preview: b"{}" }); }
                self.obj = Some(ObjWork::default()); cx.consume_work(1);
                cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "obj-source", preview: b"{}" });
            }
            if self.document.phase >= 4 {
                let document = &mut self.document; let consumed = &mut self.consumed;
                let before_fuel = cx.fuel_remaining(); let before_receipt = cx.retained_progress();
                let result = self.obj.as_ref().unwrap().with_live(input, &self.instance_owner, cx, |cx| document.text_step(consumed, input, cx).map_err(semio_framework_job::OriginalTurnFailure::from))?;
                return match result {
                    EvaluationTurn::Pending => Ok(ArtifactCommandWorkStep::Pending { stage: "obj-envelope", preview: b"{}" }),
                    EvaluationTurn::Ready(ArtifactCommandWorkStep::Progress { .. }) if before_receipt == cx.retained_progress() && before_fuel.saturating_sub(cx.fuel_remaining()) <= 1 => Ok(ArtifactCommandWorkStep::Pending { stage: "obj-envelope", preview: b"{}" }),
                    EvaluationTurn::Ready(step) => Ok(step),
                    EvaluationTurn::Failed => Err(semio_framework_value::ValueError::invariant("OBJ evaluation failed").into()),
                };
            }
            let before = cx.retained_progress();
            match self.obj.as_mut().unwrap().advance(input, &self.instance_owner, cx)? {
                ObjTurn::Pending if cx.retained_progress() == before => return Ok(ArtifactCommandWorkStep::Pending { stage: "obj-source", preview: b"{}" }),
                ObjTurn::Pending | ObjTurn::Fallback => return Ok(ArtifactCommandWorkStep::Progress { stage: "obj-source", preview: b"{}" }),
                ObjTurn::Output(envelope) => { self.document.envelope = Some(envelope); self.document.phase = 4; return Ok(ArtifactCommandWorkStep::Progress { stage: "obj-envelope", preview: b"{}" }); }
            }
        }
        let original: Result<_, Fault> = (|| {
        if matches!(input.command,Generation3dCommand::ExportDocument(payload) if payload.format=="txt"){return self.document.text_step(&mut self.consumed,input,cx)}
        self.consumed = true;
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let cfg = ConfigView { snapshot: input.config, window: None };
        let emit = match input.command {
            Generation3dCommand::ImportDocumentRequest(payload) => import_document_request::emit(payload, &doc.snapshot.host_snapshot)?,
            Generation3dCommand::ExportDocument(payload) => {
                let meshes = if semio_s_artifact_procedural_3d_io::document_io::is_document_format(&payload.format) { None } else {
                    self.instance_owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| owner.with_session(|session| export_document::retained_meshes(&doc, &cfg, session, payload.widget_id.as_deref())))??
                };
                export_document::emit(payload, &doc, meshes.as_deref())?
            }
            Generation3dCommand::ImportDocument(payload) => {
                let windows = generation3d_preview_windows(input.context.and_then(|context| context.view_state.as_deref()));
                self.instance_owner.with_mut::<Generation3dInstanceOperationOwner, _>(|owner| {
                    let (mut emit, replacement_unserved) = import_document::emit_with_replacement_unserved(
                        payload, &doc, &cfg, |imported| flow_eval_tick::unserved_kinds(&imported.host_snapshot),
                    )?;
                    let unserved = replacement_unserved.or_else(|| {
                        (!emit.artifact_mutations.is_empty()).then(|| flow_eval_tick::unserved_kinds(&input.snapshot.host_snapshot))
                    });
                    if let Some(unserved) = unserved.filter(|_| !windows.is_empty()) {
                        owner.owe_attached_previews_carrying(&windows, &unserved, &mut emit, input.operation.retained)?;
                    }
                    emit.effects.extend(import_document::notices(payload, input.context.and_then(|context| context.view_state.as_deref())));
                    Ok(emit)
                })?
            }
            _ => return Err(Fault::from("generation3d-document-io-route-rejected")),
        };
        Ok(ArtifactCommandWorkStep::Complete(emit))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn begin_close(&mut self){self.closing=true; if let Some(obj)=self.obj.as_mut(){obj.begin_close();} if let Some(stl)=self.stl.as_mut(){stl.begin_close();}}

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
        if !self.closing{return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked)}
        if let Some(obj)=self.obj.as_mut().filter(|obj| !obj.terminal_is_empty()) { let step=obj.close_step(cx)?; return Ok(match step { semio_framework_job::InteractiveJobCloseStep::Blocked => step, _ => semio_framework_job::InteractiveJobCloseStep::Pending { progress:step.progress() } }); }
        if let Some(stl)=self.stl.as_mut().filter(|stl| !stl.terminal_is_empty()) { let step=stl.close_step(cx)?; return Ok(match step { semio_framework_job::InteractiveJobCloseStep::Blocked => step, _ => semio_framework_job::InteractiveJobCloseStep::Pending { progress:step.progress() } }); }
        if self.terminal_is_empty(){return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
        let demand={let d=self.document.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_value::RetirementDemand{copy_bytes:d.maximum_copy_bytes,capacity_bytes:d.maximum_capacity_bytes,release_bytes:d.maximum_release_bytes,depth:d.maximum_depth}};
        let body=cx.retained_grant().maximum_copy_bytes;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{let grant=effect.grant();let result=(
            ||->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_value::ValueError>{
        use semio_framework_job::InteractiveJobCloseStep;
        use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep};
        if !self.closing{return Ok(InteractiveJobCloseStep::Blocked)}
        if grant.maximum_items==0{return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress::default()})}
        if self.document.retirement.is_none(){
            let source=if let Some(value)=self.document.projection.take(){Some(Generation3dDocumentRetirement::Projection(value))}
            else if let Some(value)=self.document.projected.take(){Some(Generation3dDocumentRetirement::Projected(value))}
            else if let Some(value)=self.document.writer.take(){Some(Generation3dDocumentRetirement::Writer(value))}
            else if let Some(value)=self.document.text.take(){Some(Generation3dDocumentRetirement::Text(value))}
            else if let Some(value)=self.document.envelope.take(){Some(Generation3dDocumentRetirement::Envelope(value))}
            else{self.document.candidate.take().map(Generation3dDocumentRetirement::Export)};
            if let Some(value)=source{if let Err(error)=self.document.park_retirement(value){return Err(error)}}
            else{self.document.encoding.take();return Ok(InteractiveJobCloseStep::Complete{progress:RetainedCloneProgress::default()})}
        }
        match self.document.retirement.as_mut().unwrap().step(body,effect){
            semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress::default()}),
            semio_framework_value::RetainedWorkPoll::Complete(turn)=>match turn.result.map_err(|failure|failure.into_value_error())?{
                RetainedCloneStep::Complete(progress)=>{self.document.retirement.take();Ok(InteractiveJobCloseStep::Pending{progress})},
                RetainedCloneStep::Progress(progress)=>Ok(InteractiveJobCloseStep::Pending{progress}),
            },
        }
    })().map(|step|semio_framework_value::RetainedCloneStep::Progress(step.progress()));semio_framework_value::RetirementPollExit::settle(effect,result.map_err(semio_framework_value::RetirementPollExit::from))})?;
        Ok(if self.terminal_is_empty(){semio_framework_job::InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
    }

    fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{if let Some(obj)=self.obj.as_ref().filter(|obj| !obj.terminal_is_empty()){return Ok(obj.close_demand(0)?.copy_bytes)} if let Some(stl)=self.stl.as_ref().filter(|stl| !stl.terminal_is_empty()){return Ok(stl.close_demand(0)?.copy_bytes)} self.document.retirement_demands(0).map(|grant|grant.maximum_copy_bytes)}
    fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,semio_framework_value::ValueError>{if let Some(obj)=self.obj.as_ref().filter(|obj| !obj.terminal_is_empty()){return Ok(obj.close_demand(copy)?.capacity_bytes)} if let Some(stl)=self.stl.as_ref().filter(|stl| !stl.terminal_is_empty()){return Ok(stl.close_demand(copy)?.capacity_bytes)} self.document.retirement_demands(copy).map(|grant|grant.maximum_capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{if let Some(obj)=self.obj.as_ref().filter(|obj| !obj.terminal_is_empty()){return Ok(obj.close_demand(0)?.release_bytes)} if let Some(stl)=self.stl.as_ref().filter(|stl| !stl.terminal_is_empty()){return Ok(stl.close_demand(0)?.release_bytes)} self.document.retirement_demands(0).map(|grant|grant.maximum_release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{if let Some(obj)=self.obj.as_ref().filter(|obj| !obj.terminal_is_empty()){return Ok(obj.close_demand(0)?.depth)} if let Some(stl)=self.stl.as_ref().filter(|stl| !stl.terminal_is_empty()){return Ok(stl.close_demand(0)?.depth)} self.document.retirement_demands(0).map(|grant|grant.maximum_depth)}

    fn terminal_is_empty(&self)->bool{self.closing&&self.obj.as_ref().is_none_or(|obj| obj.terminal_is_empty())&&self.stl.as_ref().is_none_or(|stl| stl.terminal_is_empty())&&self.document.projection.is_none()&&self.document.projected.is_none()&&self.document.writer.is_none()&&self.document.text.is_none()&&self.document.envelope.is_none()&&self.document.candidate.is_none()&&self.document.retirement.is_none()&&self.document.encoding.is_none()}
}

pub struct Generation3dDocumentIoJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Generation3dDocumentIoJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: GENERATION3D_DOCUMENT_IO_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Generation3dDocumentIoJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Generation3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Generation3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GENERATION3D_DOCUMENT_IO_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        generation3d_document_io_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GENERATION3D_DOCUMENT_IO_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for Generation3dDocumentIoJobFactory {
    type Owner = EditorApp<Generation3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = GENERATION3D_DOCUMENT_IO_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_3D_SCHEMA;
    /// 📄️ `importDocumentRequest` and `exportDocument` author no store row at all — one asks the
    /// shell for a file, the other hands it a download — so both are `HostOnly`. `importDocument`
    /// replaces the graph on the Artifact lane and carries the fresh fixture's camera on the Config
    /// lane, exactly as `setActiveExample` does.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "importDocumentRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importDocument", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "exportDocument", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}

pub(super) struct Generation3dDocumentIoJobFactoryProofs;

impl Generation3dDocumentIoJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Generation3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.procedural.generation3d@1/*#editor",
        artifact_schema: "generation.3d",
        factory: "Generation3dDocumentIoJobFactory",
        factory_type: Generation3dDocumentIoJobFactory,
        contract: generation3d_document_io_contract(),
        tools: ["importDocumentRequest", "importDocument", "exportDocument"]
    }
}
//#endregion 📄️DocumentIoRoute
//#endregion 🧵️RetainedCommands
//#endregion 🔖️Generation3dPlayApp

/// 🧾️ The flow-evaluation and document-io factories' first-step proofs, in registration order.
pub(super) fn generation3d_flow_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    let mut proofs = Generation3dFlowEvalJobFactoryProofs::bounded_first_step_tool_proofs();
    proofs.extend(Generation3dFlowResponseJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs.extend(Generation3dDocumentIoJobFactoryProofs::bounded_first_step_tool_proofs());
    proofs
}

