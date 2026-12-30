from pathlib import Path
import runpy
ROOT=Path(__file__).resolve().parents[7]
APP=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️sourcing-app/🦀️.rs")
TARGET=APP.with_name("stock-import-work.rs")
worker=r"""
use super::*;
use semio_plugin::app::semio_plugin_decl_app::tool_contract::{ArtifactReservedJob,ArtifactReservedToolInput,ArtifactReservedToolJobRequest,ArtifactReservedWork,ReservedJobOutcomes,ReservedOutcomeKind};
use semio_plugin::original_media::natural_source::{NaturalFileNoticeSlot,NaturalFilePagedSource};
use semio_framework_job::{InteractiveJobCloseStep,InteractiveJobStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,OriginalJobReturnClaim};
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value::retained_clone::RetainedCloneClose;
const SOURCE_MAX:usize=semio_plugin::original_media::natural_source_gate::NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES as usize;
const ACTION:&str="importStockCsv";
const FAULT:&[u8]=b"Stock import cannot be completed.";
type App=EditorApp<SourcingCurationApp>;

pub(super) struct StockImportWork{
    source:Option<NaturalFilePagedSource>,reader:Option<NaturalPagedRead<SOURCE_MAX>>,utf8:Option<StockPagedUtf8<SOURCE_MAX>>,
    meta:Option<(String,Option<Vec<u8>>,NaturalFileNoticeSlot)>,retiring:Option<ArtifactReservedToolInput>,retirement:RetainedCloneClose,
    outcomes:ReservedJobOutcomes,pending:Option<ReservedOutcomeKind>,state:[u8;8],reported:u64,faulted:bool,closing:bool,
}
impl Default for StockImportWork{fn default()->Self{Self{source:None,reader:None,utf8:None,meta:None,retiring:None,retirement:Default::default(),outcomes:ReservedJobOutcomes::new(),pending:None,state:[0;8],reported:0,faulted:false,closing:false}}}
impl ArtifactReservedWork<App> for StockImportWork{
    fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<App>,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(self.advance(request,cx))}
    fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{self.outcomes.borrow_outcome(descriptor)}
    fn begin_close(&mut self){self.closing=true;if let Some(owner)=self.utf8.as_mut(){owner.begin_close()}}
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if !self.outcomes.terminal_is_empty(){return self.outcomes.close_demands()}
        if let Some(owner)=self.utf8.as_ref(){if self.source.is_none(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>(),depth:1,..Default::default()})}if !owner.text_terminal_is_empty(){return owner.text_close_demand(body)}return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<StockPagedUtf8<SOURCE_MAX>>>(),depth:1,..Default::default()})}
        if self.reader.is_some(){return Ok(RetirementDemand{copy_bytes:if self.source.is_none(){std::mem::size_of::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>()}else{std::mem::size_of::<Option<NaturalPagedRead<SOURCE_MAX>>>()},depth:1,..Default::default()})}
        if self.meta.is_some(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<ArtifactReservedToolInput>(),depth:1,..Default::default()})}
        self.retirement.next_owner_demands::<ArtifactReservedToolInput>(self.retiring.is_some(),&None,body)
    }
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        use InteractiveJobCloseStep as Close;
        self.begin_close();let body=cx.retained_grant().maximum_copy_bytes;
        if !self.outcomes.terminal_is_empty(){let demand=self.outcomes.close_demands()?;return semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=self.outcomes.close_step(effect).map_err(Into::into);semio_framework_value::RetirementPollExit::settle(effect,result)}).map(stock_close_pending)}
        if let Some(owner)=self.utf8.as_mut(){
            if self.source.is_none(){let moved=cx.with_original_retirement(|same|owner.return_pages(&mut self.source,same))?;return Ok(if moved{Close::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>(),..Default::default()}}}else{Close::Blocked})}
            if !owner.text_terminal_is_empty(){let demand=owner.text_close_demand(body)?;return semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_text(effect)).map(stock_close_pending)}
            let demand=self.close_demands(body)?;return semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|{if !effect.performed(1)?{return Ok::<_,ValueError>(RetainedCloneStep::Progress(Default::default()))}self.utf8.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})
        }
        if let Some(reader)=self.reader.as_mut(){
            if self.source.is_none(){let moved=cx.with_original_retirement(|same|reader.return_source(&mut self.source,same))?;return Ok(if moved{Close::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>(),..Default::default()}}}else{Close::Blocked})}
            let demand=self.close_demands(body)?;return semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|{if !effect.performed(1)?{return Ok::<_,ValueError>(RetainedCloneStep::Progress(Default::default()))}self.reader.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})
        }
        if self.meta.is_some(){let demand=self.close_demands(body)?;return semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|{if !effect.performed(1)?{return Ok::<_,ValueError>(RetainedCloneStep::Progress(Default::default()))}let(port,args,notice)=self.meta.take().unwrap();self.retiring=Some(ArtifactReservedToolInput::NaturalPaged{port,source:self.source.take().ok_or_else(||ValueError::invariant("stock original pages disappeared"))?,args,notice});Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})}
        if self.retiring.is_some()||!self.retirement.is_empty(){let demand=self.close_demands(body)?;return semio_framework_job::close_original_effect_step(cx,demand,|effect|if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.retiring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})}else{self.retirement.step_granted(body,effect)}).map(stock_close_pending)}
        Ok(Close::Complete{progress:Default::default()})
    }
    fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.reader.is_none()&&self.utf8.is_none()&&self.meta.is_none()&&self.retiring.is_none()&&self.retirement.is_empty()&&self.outcomes.terminal_is_empty()}
}
fn stock_close_pending(step:InteractiveJobCloseStep)->InteractiveJobCloseStep{match step{InteractiveJobCloseStep::Complete{progress}=>InteractiveJobCloseStep::Pending{progress},step=>step}}
impl StockImportWork{
    fn mark_fault(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
        let demand=RetirementDemand{copy_bytes:std::mem::size_of::<bool>()+std::mem::size_of::<Option<ReservedOutcomeKind>>(),depth:1,..Default::default()};
        stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}self.faulted=true;self.pending=Some(ReservedOutcomeKind::Fault);Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;Ok(())
    }
    fn advance<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<App>,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
        if self.outcomes.is_delivered(){self.outcomes.retire(cx)?;return Ok(None)}
        if let Some(kind)=self.pending{let bytes=if kind==ReservedOutcomeKind::Fault{FAULT}else{&self.state};let outcome=self.outcomes.advance(kind,bytes,cx)?;if outcome.is_some(){self.pending=None}return Ok(outcome)}
        if self.faulted{return Ok(None)}
        if self.meta.is_none(){
            let Some(ArtifactReservedToolInput::NaturalPaged{port,source,args,..})=request.input.as_ref()else{return Err(ValueError::invariant("stock import requires its original paged input").into())};
            let len=source.original().ok_or_else(||ValueError::invariant("stock original pages are absent"))?.len();
            if port!=ACTION||!request.source_binding.matches(cx)||!semio_plugin::app::semio_plugin_decl_app::tool_contract::admits_paged_natural_request(&request.tool_id,&request.payload_schema_id,request.contract,request.raw_wire.len()){return Err(ValueError::invariant("stock original request is not its declared Source").into())}
            if args.is_none()||len==0||len>semio_s_artifact_sourcing_curation_transfer::IMPORT_MAXIMUM_BYTES||!request.snapshot_read.captured_revision_is_current(request.canonical_base_revision){self.mark_fault(cx)?;return Ok(None)}
            let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<ArtifactReservedToolInput>>()+std::mem::size_of::<Option<NaturalFilePagedSource>>()+std::mem::size_of::<Option<(String,Option<Vec<u8>>,NaturalFileNoticeSlot)>>(),depth:1,..Default::default()};
            stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}let Some(ArtifactReservedToolInput::NaturalPaged{port,source,args,notice})=request.input.take()else{return Err(ValueError::invariant("stock original input changed"))};self.source=Some(source);self.meta=Some((port,args,notice));Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(None)
        }
        if self.reader.is_none()&&self.utf8.is_none(){NaturalPagedRead::admit(&mut self.source,&mut self.reader,cx)?;return Ok(None)}
        if self.utf8.is_none(){StockPagedUtf8::admit(&mut self.reader,&mut self.utf8,&request.snapshot_read,request.canonical_base_revision,cx)?;return Ok(None)}
        let owner=self.utf8.as_mut().unwrap();let done=owner.drive(&request.snapshot_read,request.canonical_base_revision,cx)?;let position=u64::try_from(owner.reader.position()).map_err(|_|ValueError::invariant("stock page progress overflow"))?;
        if position>self.reported||done{let demand=RetirementDemand{copy_bytes:std::mem::size_of::<u64>()*2+std::mem::size_of::<Option<ReservedOutcomeKind>>()+std::mem::size_of::<bool>(),depth:1,..Default::default()};stock_source_turn(cx,|effect|{if !stock_funded(effect,demand)?{return Ok(((),Default::default()))}self.reported=position;self.state=position.to_le_bytes();if done{self.faulted=true;self.pending=Some(ReservedOutcomeKind::Fault)}else{self.pending=Some(ReservedOutcomeKind::Checkpoint{applied_progress:position})}Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?}
        Ok(None)
    }
}
"""
app=(ROOT/APP).read_text();target=ROOT/TARGET
if target.exists():raise SystemExit("live worker exists; preserve and inspect")
anchor="    type Command = SourcingCurationCommand;"
patch=r"""    type Command = SourcingCurationCommand;
    const FILE_ACTIONS:&'static [semio_plugin::FileActionSpec]=&[semio_plugin::FileActionSpec{action:"importStockCsv",accept:".csv",media_type:"text/csv",maximum_bytes:semio_s_artifact_sourcing_curation_transfer::IMPORT_MAXIMUM_BYTES as u32}];
    const ORIGINAL_PAGED_FILE_ACTIONS:&'static [&'static str]=&["importStockCsv"];
    fn build_reserved_tool_job(request:&mut Option<semio_plugin::app::ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::app::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if request.as_ref().is_some_and(|request|matches!(request.input.as_ref(),Some(semio_plugin::app::ArtifactReservedToolInput::NaturalPaged{port,..}) if port=="importStockCsv")){
            return semio_plugin::app::semio_plugin_decl_app::tool_contract::admit_reserved_work::<EditorApp<Self>,stock_import_work::StockImportWork>(request,body,construction,cx)
        }
        Self::build_default_reserved_tool_job(request,body,construction,cx)
    }"""
if app.count(anchor)!=1:raise SystemExit("editor factory anchor changed")
new_app=app.replace(anchor,patch,1)
module_anchor="use super::*;"
new_app=new_app.replace(module_anchor,module_anchor+'\n#[path="stock-import-work.rs"] mod stock_import_work;',1)
staged=runpy.run_path(str(Path(__file__).with_name("stock-paged-utf8-stage.py")))
new_worker=worker+'\n'+staged['stock'].replace('semio_plugin_decl_media::','semio_plugin::app::semio_plugin_decl_media::')
if len(str(target.resolve()))>256:raise SystemExit('worker path exceeds limit')
print('Dry run: hidden Stock factory, paid reader and terminal retirement candidate staged; no source files written.')
