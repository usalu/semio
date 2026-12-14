//! 🔗 Original-issued sheet relationship and worksheet part resolution.
use super::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,receive_original_retained_work,size_of};
use super::workbook_source::WorkbookSource;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{WorksheetRelationshipCursor,WorksheetPartCursor,RelationshipTargetCursor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor,revision::{XmlNode,WorksheetInsertionView}};
const NS:[&str;2]=["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"];
/// 🚦 An entry remains held in its original workbook until this target is closed.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetTargetStep{Waiting,Progress,NeedPathBytes(usize),Ready}
/// 📍 Authenticated worksheet target in authored workbook order.
pub struct WorksheetTargetRef<'a>{pub sheet_index:usize,pub name:&'a str,pub relationship_id:&'a str,pub part_index:usize,pub path:&'a [u8],pub root:&'a XmlNode}
/// 🧷 Holds the workbook entry and caller-prepaid target path while resolving one worksheet.
pub struct WorksheetTarget<'a,'b>{
    source:&'a WorkbookSource<'b>,path:&'a mut [u8],relationship:WorksheetRelationshipCursor,target:RelationshipTargetCursor,part:WorksheetPartCursor,
    name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,phase:u8,settled:bool,
}
impl<'a,'b> WorksheetTarget<'a,'b>{
    /// 📏 Quotes fixed owner and borrowed path admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds to the exact held workbook entry and its original issuer.
    pub fn receive(source:&'a WorkbookSource<'b>,path:&'a mut [u8],output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;source.current(cx)?;if source.entry(cx)?.is_none()||source.workbook_path(cx)?.is_none()||output.is_some(){return Err(ValueError::invariant("worksheet target input changed").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{source,path,relationship:Default::default(),target:Default::default(),part:Default::default(),name:Default::default(),namespace:Default::default(),phase:0,settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn current(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled||self.source.entry(cx)?.is_none()||self.source.workbook_path(cx)?.is_none(){return Err(ValueError::invariant("worksheet target source changed"))}Ok(())}
    /// 📏 Quotes one fixed cursor transition and at most one path byte.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetRelationshipCursor>()+size_of::<RelationshipTargetCursor>()+size_of::<WorksheetPartCursor>()+size_of::<WorksheetQualifiedNameCursor>()+size_of::<WorksheetNamespaceCursor>()+size_of::<u8>()+size_of::<bool>()+1,depth:1,..Default::default()}}
    /// 📏 Quotes return of the short path and admission of a larger prepaid slice.
    pub fn path_exchange_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<&mut [u8]>>()+size_of::<&mut [u8]>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🔁 Replaces an unused undersized path without restarting ID selection.
    pub fn exchange_path(&mut self,next:&mut Option<&'a mut [u8]>,old:&mut Option<&'a mut [u8]>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.phase!=1||old.is_some(){return Err(ValueError::invariant("worksheet path exchange state changed").into())}
        let snapshot=self.source.current(cx)?;let owner=self.source.workbook_path(cx)?.ok_or_else(||ValueError::invariant("workbook path absent"))?;let target=self.relationship.target(&snapshot.opc).ok_or_else(||ValueError::invariant("worksheet relationship missing"))?;let need=RelationshipTargetCursor::required_capacity(owner,target);
        if self.path.len()>=need||next.as_ref().is_none_or(|value|value.len()<need){return Err(ValueError::invariant("worksheet replacement path is not sufficient").into())}
        let demand=Self::path_exchange_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;*old=Some(std::mem::replace(&mut self.path,next.take().expect("replacement path checked")));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📍 Borrows the exact selected worksheet root and authored entry after validation.
    pub fn target<'c>(&'c self,cx:&StepContext<'_>)->Result<Option<WorksheetTargetRef<'c>>,ValueError>{
        self.current(cx)?;if self.phase!=5{return Ok(None)}let snapshot=self.source.current(cx)?;let (sheet_index,name,relationship_id)=self.source.entry(cx)?.ok_or_else(||ValueError::invariant("workbook entry absent"))?;let part_index=self.part.part_index().ok_or_else(||ValueError::invariant("worksheet part absent"))?;let root=snapshot.xml_parts.get(part_index).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("worksheet root absent"))?;let range=self.target.result_range(self.path.len()).ok_or_else(||ValueError::invariant("worksheet path incomplete"))?;
        Ok(Some(WorksheetTargetRef{sheet_index,name,relationship_id,part_index,path:&self.path[range],root}))
    }
    /// ⏭ Performs one paid owner/ID byte, path byte, part byte or root validation unit.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<WorksheetTargetStep,OriginalTurnFailure>{
        use WorksheetTargetStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.phase==5{return Ok(S::Ready)}
        if self.phase==1{let snapshot=self.source.current(cx)?;let owner=self.source.workbook_path(cx)?.ok_or_else(||ValueError::invariant("workbook path absent"))?;let target=self.relationship.target(&snapshot.opc).ok_or_else(||ValueError::invariant("worksheet relationship missing"))?;let need=RelationshipTargetCursor::required_capacity(owner,target);if self.path.len()<need{return Ok(S::NeedPathBytes(need))}}
        let demand=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            let snapshot=self.source.current(cx).map_err(|error|error.with_retained_progress(progress))?;let owner=self.source.workbook_path(cx).map_err(|error|error.with_retained_progress(progress))?.ok_or_else(||ValueError::invariant("workbook path absent").with_retained_progress(progress))?;let (_,_,id)=self.source.entry(cx).map_err(|error|error.with_retained_progress(progress))?.ok_or_else(||ValueError::invariant("workbook entry absent").with_retained_progress(progress))?;
            match self.phase{
                0=>{if self.relationship.advance(&snapshot.opc,owner,id,1).1{if self.relationship.target(&snapshot.opc).is_none(){return Err(ValueError::invariant("worksheet relationship missing").with_retained_progress(progress))}self.phase=1}},
                1=>{let target=self.relationship.target(&snapshot.opc).ok_or_else(||ValueError::invariant("worksheet relationship missing").with_retained_progress(progress))?;let mut grant=1;if self.target.advance(owner,target,self.path,&mut grant){self.phase=2}},
                2=>{let range=self.target.result_range(self.path.len()).ok_or_else(||ValueError::invariant("worksheet path incomplete").with_retained_progress(progress))?;if self.part.advance(snapshot,&self.path[range],1).1{if self.part.part_index().is_none(){return Err(ValueError::invariant("worksheet part missing").with_retained_progress(progress))}self.phase=3}},
                3|4=>{let root=snapshot.xml_parts.get(self.part.part_index().ok_or_else(||ValueError::invariant("worksheet part absent").with_retained_progress(progress))?).and_then(|part|part.document.root.as_ref()).ok_or_else(||ValueError::invariant("worksheet root absent").with_retained_progress(progress))?;let XmlNode::Element{name,..}=root else{return Err(ValueError::invariant("worksheet root is not an element").with_retained_progress(progress))};if self.phase==3{if self.name.advance(name,1).1{self.phase=4}}else{let(prefix,local)=self.name.parts(name).ok_or_else(||ValueError::invariant("worksheet name changed").with_retained_progress(progress))?;if self.namespace.advance(&[root],prefix,1).1{let uri=self.namespace.namespace(&[root]).or_else(||prefix.is_empty().then_some("")).ok_or_else(||ValueError::invariant("worksheet namespace unbound").with_retained_progress(progress))?;if local!="worksheet"||!NS.contains(&uri){return Err(ValueError::invariant("invalid worksheet root").with_retained_progress(progress))}self.phase=5}}},
                _=>return Err(ValueError::invariant("worksheet target state invalid").with_retained_progress(progress)),
            }Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;if self.phase==5{Ok(S::Ready)}else{Ok(S::Progress)}
    }
    pub(super) fn insertion_view<'c>(&'c self,cx:&StepContext<'_>)->Result<Option<WorksheetInsertionView<'c>>,ValueError>{
        let target=self.target(cx)?.ok_or_else(||ValueError::invariant("worksheet target is not ready"))?;let (root,node,site)=self.source.insertion_tree(cx)?;
        if !std::ptr::eq(root,target.root){return Ok(None)}Ok(Some(WorksheetInsertionView::new(root,node,site).map_err(ValueError::invariant)?))
    }
    pub(super) fn matches_read(&self,read:&super::OriginalWorksheetRead,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;self.source.matches_read(read,cx)}
    pub(super) fn same_workbook(&self,authority:&super::workbook_source::WorkbookEntryAuthority<'b>,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;authority.same_workbook(self.source,cx)}
    pub(super) fn retirement_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{self.source.retirement_read(cx)}
    /// 📏 Quotes return of the worksheet frame and borrowed path.
    pub fn close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns the frame under the original stale-safe issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.source.retirement_read(cx)?;let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
