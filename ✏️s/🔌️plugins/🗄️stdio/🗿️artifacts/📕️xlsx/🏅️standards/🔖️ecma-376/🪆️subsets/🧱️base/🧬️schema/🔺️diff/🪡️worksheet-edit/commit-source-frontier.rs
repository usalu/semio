//! 🪢 Original worksheet commit aliases financed one bounded frontier at a time.
use super::{authored_insertion::{WorksheetEditShape,WorksheetPartBinding,WorksheetPartStorage,WorksheetPatchStorage},commit_sources::WorksheetCommitSources};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneBinding,RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use semio_framework_value_edit::IndexedEditKind;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::{mem::size_of,ptr::NonNull};
fn fault()->ValueError{ValueError::invariant("worksheet commit source frontier changed")}
/// 🧳 Keeps a single original commit source owner and its ordered alias-admission stage.
#[derive(Default)]
pub struct WorksheetCommitSourceFrontier{owner:Option<WorksheetCommitSources>,stage:u8,closing:bool}
impl WorksheetCommitSourceFrontier{
    /// 📏 Quotes physical source projections and the next actual original alias or owner birth.
    pub fn demand<S:WorksheetPartStorage,D:WorksheetPatchStorage>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,shape:WorksheetEditShape)->Result<RetirementDemand,ValueError>{
        if self.closing{return Err(fault())}if self.stage>=3{return Ok(Default::default())}let mut demand=if shape.successor_anchor{WorksheetPartBinding::compound_anchor_demand()}else{match shape.kind{IndexedEditKind::Added=>WorksheetPartBinding::sources_demand::<S,D>(),IndexedEditKind::Removed=>WorksheetPartBinding::removal_sources_demand::<S,D>(),IndexedEditKind::Modified=>WorksheetPartBinding::cell_replacement_demand()}};let child=if self.stage==0{WorksheetCommitSources::birth_demand()}else{let mut child=if self.stage==1||shape.kind==IndexedEditKind::Removed{snapshot.binding_demand(&None::<RetainedCloneBinding>)?}else{diff.binding_demand(&None::<RetainedCloneBinding>)?}.ok_or_else(fault)?;child.copy_bytes=child.copy_bytes.checked_add(size_of::<Option<NonNull<XmlNode>>>()).ok_or_else(fault)?;child};demand.copy_bytes=demand.copy_bytes.checked_add(child.copy_bytes).and_then(|n|n.checked_add(size_of::<u8>())).ok_or_else(fault)?;demand.capacity_bytes=demand.capacity_bytes.checked_add(child.capacity_bytes).ok_or_else(fault)?;demand.release_bytes=demand.release_bytes.checked_add(child.release_bytes).ok_or_else(fault)?;demand.depth=demand.depth.max(child.depth);Ok(demand)
    }
    /// ⛽ Quotes actual projection and alias work from the same original issuers.
    pub fn work<S:WorksheetPartStorage,D:WorksheetPatchStorage>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,shape:WorksheetEditShape)->Result<u64,ValueError>{if self.stage>=3{return Ok(0)}let child=if self.stage==0{2}else if self.stage==1||shape.kind==IndexedEditKind::Removed{snapshot.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(1).ok_or_else(fault)?}else{diff.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(1).ok_or_else(fault)?};let work=if shape.successor_anchor{WorksheetPartBinding::compound_anchor_work::<S,D>()?}else{match shape.kind{IndexedEditKind::Added=>WorksheetPartBinding::sources_work::<S,D>()?,IndexedEditKind::Removed=>WorksheetPartBinding::removal_sources_work::<S,D>()?,IndexedEditKind::Modified=>WorksheetPartBinding::cell_replacement_work::<S,D>()?}};work.checked_add(child).and_then(|n|n.checked_add(1)).ok_or_else(fault)}
    /// ⏭️ Reprojects the proved worksheet edit and admits exactly one original owner or alias.
    pub fn advance<S:WorksheetPartStorage,D:WorksheetPatchStorage>(&mut self,binding:&WorksheetPartBinding,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,shape:WorksheetEditShape,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if self.stage>=3{return Ok(None)}let demand=self.demand(snapshot,diff,shape)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<self.work(snapshot,diff,shape)?{return Ok(None)}
        let compound=if shape.successor_anchor{binding.project_compound_anchor(snapshot,diff,effect).result?}else{None};
        let (sources,progress)=match compound.as_ref(){
            Some((bound,progress))=>(bound.structural_sources(),*progress),
            None if shape.successor_anchor=>return Ok(None),
            None=>{
                let Some(sources)=(match shape.kind{
                    IndexedEditKind::Added=>binding.project_sources(snapshot,diff,effect).result?,
                    IndexedEditKind::Removed=>binding.project_removal_sources(snapshot,diff,effect).result?,
                    IndexedEditKind::Modified=>binding.project_cell_replacement(snapshot,diff,effect).result?.map(|bound|bound.edit),
                }) else{return Ok(None)};
                let progress=sources.progress;
                (sources,progress)
            }
        };
        let child=if self.stage==0{WorksheetCommitSources::receive(&sources,&mut self.owner,effect).result}else{self.owner.as_mut().ok_or_else(fault)?.admit(&sources,effect).result}.map_err(|error|{let actual=progress.saturating_add(error.retained_progress());error.with_retained_progress(actual)})?.ok_or_else(||fault().with_retained_progress(progress))?;let mut total=progress.checked_add(child)?;if !effect.performed(1).map_err(|error|error.with_retained_progress(total))?{return Err(fault().with_retained_progress(total))}self.stage+=1;total.copied_bytes=total.copied_bytes.checked_add(size_of::<u8>()).ok_or_else(||fault().with_retained_progress(total))?;Ok(Some(total))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📖 Lends both resident source aliases only after their original admissions complete.
    pub fn ready(&self)->Option<&WorksheetCommitSources>{(self.stage==3&&!self.closing).then_some(self.owner.as_ref()).flatten()}
    /// 📏 Quotes sealing the original alias owner for ordered closure.
    pub fn begin_close_demand(&self)->RetirementDemand{if self.owner.is_some()&&!self.closing{let mut demand=WorksheetCommitSources::begin_close_demand();demand.copy_bytes=demand.copy_bytes.saturating_add(size_of::<bool>());demand}else{Default::default()}}
    /// ⛽ Quotes sealing the owner and the parent closure state.
    pub fn begin_close_work(&self)->u64{if self.owner.is_some()&&!self.closing{3}else{0}}
    /// 🛑 Begins original-source closure; an absent child needs no synthetic owner.
    pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.closing||self.owner.is_none(){return Ok(None)}let demand=self.begin_close_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<3{return Ok(None)}let Some(mut progress)=self.owner.as_mut().ok_or_else(fault)?.begin_close(effect).result? else{return Ok(None)};if !effect.performed(1).map_err(|error|error.with_retained_progress(progress))?{return Err(fault().with_retained_progress(progress))}self.closing=true;progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(||fault().with_retained_progress(progress))?;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// ♻️ Returns addition then parent alias for their native original-source retirement.
    pub fn retirement(&mut self,effect:&RetainedAllocationEffect<'_>)->Result<Option<&mut RetainedOwnedProjectionAdmission<XmlNode>>,ValueError>{if !self.closing{return Err(fault())}match self.owner.as_mut(){Some(owner)=>owner.retirement(effect),None=>Ok(None)}}
    /// 📏 Lends the selected original close child so its quote matches the next action.
    pub fn retirement_alias(&self)->Option<&RetainedOwnedProjectionAdmission<XmlNode>>{self.owner.as_ref()?.retirement_alias()}
    /// 👶 Lends the original retirement loan to the same selected alias.
    pub fn retirement_birth(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Option<semio_framework_value::OriginalRetirementPoll>{
        self.owner.as_mut()?.retirement_birth(original,grant)
    }
    /// 📏 Quotes the final empty source owner and stage handback.
    pub fn finish_demand(&self)->RetirementDemand{let copy_bytes=if self.owner.is_some(){size_of::<Option<WorksheetCommitSources>>()+size_of::<u8>()}else{0};RetirementDemand{copy_bytes,depth:usize::from(copy_bytes!=0),..Default::default()}}
    /// ♻️ Returns metadata only after both native aliases have closed.
    pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if !self.closing{return Err(fault())}let Some(owner)=self.owner.as_mut() else{return Ok(None)};if !owner.terminal_is_empty(){return Err(fault())}owner.retirement(effect)?;let demand=self.finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}self.owner=None;self.stage=0;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Reports the alias frontier has no owned payloads or metadata.
    pub fn terminal_is_empty(&self)->bool{self.owner.is_none()&&self.stage==0}
}
