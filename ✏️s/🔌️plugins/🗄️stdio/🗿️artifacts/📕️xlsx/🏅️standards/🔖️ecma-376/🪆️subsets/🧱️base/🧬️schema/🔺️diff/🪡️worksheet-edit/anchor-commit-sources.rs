//! 🪢 Retains the exact original successor and authored anchor patch across native turns.
use super::authored_insertion::compound_anchor::BoundCompoundWorksheetAnchor;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectReply,OriginalSourceTurnIssuerIdentity,RetainedCloneGrant,RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::{diff::XmlNodeDiff,snapshot::XmlNode};
use std::mem::size_of;
type ReferenceIdentity=(u64,usize,usize,usize);
fn changed()->ValueError{ValueError::invariant("worksheet anchor requires its original admitted source aliases")}

/// 🔍 Identifies the selected native alias while preserving its concrete source type.
pub enum WorksheetAnchorAlias<'a>{Patch(&'a RetainedOwnedProjectionAdmission<XmlNodeDiff>),Successor(&'a RetainedOwnedProjectionAdmission<XmlNode>)}
/// ♻️ Lends the selected native alias for its own original-loan close and recovery.
pub enum WorksheetAnchorAliasMut<'a>{Patch(&'a mut RetainedOwnedProjectionAdmission<XmlNodeDiff>),Successor(&'a mut RetainedOwnedProjectionAdmission<XmlNode>)}

/// 🚦 Reports the next real typed alias admission without opening a Store effect.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetAnchorAdmissionLane{Successor,Patch,Complete}

/// 🧳 Keeps the proved original successor and authored nested patch in separate typed aliases.
pub struct WorksheetAnchorCommitSources{issuer:OriginalSourceTurnIssuerIdentity,successor_identity:ReferenceIdentity,patch_identity:ReferenceIdentity,part:usize,sheet_data:usize,row:usize,index:usize,successor:RetainedOwnedProjectionAdmission<XmlNode>,patch:RetainedOwnedProjectionAdmission<XmlNodeDiff>,closing:bool}
impl WorksheetAnchorCommitSources{
    /// 📏 Quotes the resident original anchor and alias headers.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds only the exact successor and patch proved by the physical worksheet anchor.
    pub fn receive(sources:&BoundCompoundWorksheetAnchor<'_,'_>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if output.is_some(){return Err(changed())}let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2||!effect.performed(1)?{return Ok(None)}if effect.work_source_turn().ok_or_else(changed)?.issuer()!=sources.issuer{return Err(changed())}if !effect.performed(1)?{return Ok(None)}*output=Some(Self{issuer:sources.issuer,successor_identity:sources.successor.reference_identity(),patch_identity:sources.anchor.reference_identity(),part:sources.part_index,sheet_data:sources.sheet_data_index,row:sources.row_index,index:sources.successor_index,successor:Default::default(),patch:Default::default(),closing:false});Ok(Some(progress(demand)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    fn check(&self,sources:&BoundCompoundWorksheetAnchor<'_,'_>)->Result<(),ValueError>{if self.closing||sources.issuer!=self.issuer||sources.successor.reference_identity()!=self.successor_identity||sources.anchor.reference_identity()!=self.patch_identity||sources.part_index!=self.part||sources.sheet_data_index!=self.sheet_data||sources.row_index!=self.row||sources.successor_index!=self.index{return Err(changed())}Ok(())}
    fn check_issuer(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.work_source_turn().ok_or_else(changed)?.issuer()!=self.issuer{return Err(changed())}Ok(())}
    /// 🧭 Selects the next alias from its actual resident occupancy.
    pub fn admission_lane(&self)->WorksheetAnchorAdmissionLane{if self.successor.terminal_is_empty(){WorksheetAnchorAdmissionLane::Successor}else if self.patch.terminal_is_empty(){WorksheetAnchorAdmissionLane::Patch}else{WorksheetAnchorAdmissionLane::Complete}}
    /// 🛑 Reports whether original alias retirement has started.
    pub fn is_closing(&self)->bool{self.closing}
    /// 📏 Quotes the next exact typed original alias.
    pub fn demand(&self,sources:&BoundCompoundWorksheetAnchor<'_,'_>)->Result<Option<RetirementDemand>,ValueError>{self.check(sources)?;if self.successor.terminal_is_empty(){Ok(Some(self.successor.demand(sources.successor)?))}else if self.patch.terminal_is_empty(){Ok(Some(self.patch.demand(sources.anchor)?))}else{Ok(None)}}
    /// ⛽ Quotes native source admission and one issuer check.
    pub fn work_demand(&self,sources:&BoundCompoundWorksheetAnchor<'_,'_>)->Result<u64,ValueError>{self.check(sources)?;let work=if self.successor.terminal_is_empty(){self.successor.work_demand(sources.successor)?}else if self.patch.terminal_is_empty(){self.patch.work_demand(sources.anchor)?}else{return Ok(0)};work.checked_add(1).ok_or_else(changed)}
    /// 📥 Admits the selected successor or patch under its real typed source binding.
    pub fn admit(&mut self,sources:&BoundCompoundWorksheetAnchor<'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let Some(demand)=self.demand(sources)? else{return Ok(None)};if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<self.work_demand(sources)?||!effect.performed(1)?{return Ok(None)}self.check_issuer(effect)?;let mut answer=None;if self.successor.terminal_is_empty(){drop(self.successor.admit(sources.successor,effect,OriginalEffectReply::borrow(&mut answer)?)?)}else{drop(self.patch.admit(sources.anchor,effect,OriginalEffectReply::borrow(&mut answer)?)?)}match answer.ok_or_else(changed)??{RetainedCloneStep::Complete(p)=>Ok(Some(p)),RetainedCloneStep::Progress(p)=>Err(changed().with_retained_progress(p))}})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    fn resident(&self)->Result<(RetainedCloneRef<'_,XmlNode>,RetainedCloneRef<'_,XmlNodeDiff>),ValueError>{if self.closing{return Err(changed())}let successor=self.successor.borrow()?;let patch=self.patch.borrow()?;if successor.reference_identity()!=self.successor_identity||patch.reference_identity()!=self.patch_identity{return Err(changed())}Ok((successor,patch))}
    /// 📖 Inspects the two already admitted aliases without reopening their Store turn.
    pub fn inspect(&self)->Result<(RetainedCloneRef<'_,XmlNode>,RetainedCloneRef<'_,XmlNodeDiff>),ValueError>{self.resident()}
    /// 🪢 Reborrows the original typed aliases under their exact Store issuer.
    pub fn borrow(&self,effect:&RetainedAllocationEffect<'_>)->Result<(RetainedCloneRef<'_,XmlNode>,RetainedCloneRef<'_,XmlNodeDiff>),ValueError>{self.check_issuer(effect)?;self.resident()}
    /// 📍 Returns the exact original physical successor index.
    pub fn successor_index(&self)->usize{self.index}
    /// 📍 Returns the exact physical part, sheetData and row coordinates.
    pub fn target(&self)->(usize,usize,usize){(self.part,self.sheet_data,self.row)}
    /// 📏 Quotes sealing the aliases for ordered close.
    pub fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}
    /// 🛑 Seals the alias owner for original-source retirement.
    pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let demand=Self::begin_close_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2||!effect.performed(1)?{return Ok(None)}self.check_issuer(effect)?;if self.closing{return Err(changed())}if !effect.performed(1)?{return Ok(None)}self.closing=true;Ok(Some(progress(demand)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📏 Lends the typed patch first, then the original successor, for its close quote.
    pub fn retirement_alias(&self)->Option<WorksheetAnchorAlias<'_>>{if !self.closing{return None}if !self.patch.terminal_is_empty(){Some(WorksheetAnchorAlias::Patch(&self.patch))}else if !self.successor.terminal_is_empty(){Some(WorksheetAnchorAlias::Successor(&self.successor))}else{None}}
    /// ♻️ Lends the same typed close owner only under its original Store issuer.
    pub fn retirement(&mut self,effect:&RetainedAllocationEffect<'_>)->Result<Option<WorksheetAnchorAliasMut<'_>>,ValueError>{self.check_issuer(effect)?;if !self.closing{return Err(changed())}if !self.patch.terminal_is_empty(){Ok(Some(WorksheetAnchorAliasMut::Patch(&mut self.patch)))}else if !self.successor.terminal_is_empty(){Ok(Some(WorksheetAnchorAliasMut::Successor(&mut self.successor)))}else{Ok(None)}}
    /// 👶 Advances original retirement Birth for the selected typed alias.
    pub fn retirement_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->Option<OriginalRetirementPoll>{if !self.closing{return None}if !self.patch.terminal_is_empty(){self.patch.requires_original_birth().then(||self.patch.close_original_birth_step(original,grant))}else if !self.successor.terminal_is_empty(){self.successor.requires_original_birth().then(||self.successor.close_original_birth_step(original,grant))}else{None}}
    /// ✅ Reports return of both retained aliases.
    pub fn terminal_is_empty(&self)->bool{self.successor.terminal_is_empty()&&self.patch.terminal_is_empty()}
    /// ♻️ Returns the metadata frame only after both exact aliases have closed.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let owner=output.as_ref().ok_or_else(changed)?;owner.check_issuer(effect)?;if !owner.closing||!owner.terminal_is_empty(){return Err(changed())}let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}*output=None;Ok(Some(progress(demand)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
fn progress(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
