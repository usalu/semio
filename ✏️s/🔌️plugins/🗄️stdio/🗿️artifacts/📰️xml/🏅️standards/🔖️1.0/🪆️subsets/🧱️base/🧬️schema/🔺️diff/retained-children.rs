//! 🧭 Allocation-free authored-order XML child-coordinate preflight.
use super::{XmlChildrenDiff,XmlNodeDiff};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::size_of;

/// 🚦 One coordinate decision or an authored modification awaiting its real nested preflight.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedXmlCoordinateStatus{Pending,Progress,Nested{ordinal:usize,index:usize},Complete,Refused(RetainedXmlCoordinateFault)}
/// 🛡️ Static diagnostic authority in the same authored order as cold XML validation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedXmlCoordinateFault{MissingRemoval,DuplicateRemoval,MissingModification,RemovedModification,DuplicateModification,EmptyReplacement,InvalidAddition}
impl RetainedXmlCoordinateFault{
    /// 🏷️ Returns the cold XML mutation diagnostic code.
    pub fn code(self)->&'static str{match self{Self::MissingRemoval|Self::MissingModification=>"mutation.apply.missing-target",Self::DuplicateRemoval|Self::DuplicateModification=>"mutation.apply.duplicate-target",Self::RemovedModification=>"mutation.apply.conflicting-target",Self::EmptyReplacement=>"mutation.apply.invalid-replacement",Self::InvalidAddition=>"mutation.apply.invalid-index"}}
    /// 📃 Returns the exact cold XML diagnostic detail without allocating.
    pub fn detail(self)->&'static str{match self{Self::MissingRemoval=>"child removal target does not exist",Self::DuplicateRemoval=>"child removal target is repeated",Self::MissingModification=>"child modification target does not exist",Self::RemovedModification=>"child modification targets a removed node",Self::DuplicateModification=>"child modification target is repeated",Self::EmptyReplacement=>"child replacement requires a node; removal uses the removed collection",Self::InvalidAddition=>"child addition position is invalid or repeated"}}
}
/// 🧾 Preserves the actual funded state writes with the coordinate status.
pub struct RetainedXmlCoordinateAdvance{pub status:RetainedXmlCoordinateStatus,pub progress:RetainedCloneProgress}
#[derive(Clone,Copy)]
enum Phase{Removal,RemovalPrior,Modification,ModificationRemoved,ModificationPrior,ModificationKind,Nested,Addition,AdditionPrior,Complete,Refused}
/// 🧷 Holds only indices and the exact issued diff projection; it owns no cloned XML nodes.
#[derive(Clone,Copy)]
pub struct RetainedXmlCoordinateCursor{identity:(u64,usize,usize,usize),base_len:usize,phase:Phase,ordinal:usize,scan:usize,fault:Option<RetainedXmlCoordinateFault>}
impl RetainedXmlCoordinateCursor{
    /// 📏 Quotes fixed cursor admission; the caller retains the original issued source binding.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Captures the exact original diff projection without cloning its contents.
    pub fn receive(diff:RetainedCloneRef<'_,XmlChildrenDiff>,base_len:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some(){return Err(ValueError::invariant("XML coordinate output occupied"));}
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            *output=Some(Self{identity:diff.reference_identity(),base_len,phase:Phase::Removal,ordinal:0,scan:0,fault:None});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes one fixed cursor transition or one prior-coordinate comparison.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
    fn refuse(&mut self,fault:RetainedXmlCoordinateFault)->RetainedXmlCoordinateStatus{self.fault=Some(fault);self.phase=Phase::Refused;RetainedXmlCoordinateStatus::Refused(fault)}
    /// ⏭️ Checks at most one authored coordinate or one duplicate comparison.
    pub fn step(&mut self,diff:RetainedCloneRef<'_,XmlChildrenDiff>,base_len:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedXmlCoordinateAdvance>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(RetainedXmlCoordinateAdvance{status:RetainedXmlCoordinateStatus::Pending,progress:Default::default()});}
            if !effect.performed(1)?{return Ok(RetainedXmlCoordinateAdvance{status:RetainedXmlCoordinateStatus::Pending,progress:Default::default()});}
            if diff.reference_identity()!=self.identity||base_len!=self.base_len{return Err(ValueError::invariant("XML coordinate source changed"));}
            let diff=diff.get();use Phase as P;use RetainedXmlCoordinateStatus as S;use RetainedXmlCoordinateFault as F;
            let mut next=*self;
            let status=match next.phase{
                P::Removal=>if next.ordinal==diff.removed.len(){next.phase=P::Modification;next.ordinal=0;S::Progress}else if diff.removed[next.ordinal]>=base_len{next.refuse(F::MissingRemoval)}else{next.scan=0;next.phase=P::RemovalPrior;S::Progress},
                P::RemovalPrior=>if next.scan==next.ordinal{next.ordinal+=1;next.phase=P::Removal;S::Progress}else if diff.removed[next.scan]==diff.removed[next.ordinal]{next.refuse(F::DuplicateRemoval)}else{next.scan+=1;S::Progress},
                P::Modification=>if next.ordinal==diff.modified.len(){next.phase=P::Addition;next.ordinal=0;S::Progress}else if diff.modified[next.ordinal].index>=base_len{next.refuse(F::MissingModification)}else{next.scan=0;next.phase=P::ModificationRemoved;S::Progress},
                P::ModificationRemoved=>if next.scan==diff.removed.len(){next.scan=0;next.phase=P::ModificationPrior;S::Progress}else if diff.removed[next.scan]==diff.modified[next.ordinal].index{next.refuse(F::RemovedModification)}else{next.scan+=1;S::Progress},
                P::ModificationPrior=>if next.scan==next.ordinal{next.phase=P::ModificationKind;S::Progress}else if diff.modified[next.scan].index==diff.modified[next.ordinal].index{next.refuse(F::DuplicateModification)}else{next.scan+=1;S::Progress},
                P::ModificationKind=>if matches!(&diff.modified[next.ordinal].diff,XmlNodeDiff::Replace{node:None}){next.refuse(F::EmptyReplacement)}else{next.phase=P::Nested;S::Nested{ordinal:next.ordinal,index:diff.modified[next.ordinal].index}},
                P::Nested=>S::Nested{ordinal:next.ordinal,index:diff.modified[next.ordinal].index},
                P::Addition=>if next.ordinal==diff.added.len(){next.phase=P::Complete;S::Complete}else{let len=base_len.checked_sub(diff.removed.len()).and_then(|n|n.checked_add(diff.added.len())).ok_or_else(||ValueError::invariant("XML child final length overflow"))?;if diff.added[next.ordinal].index>=len{next.refuse(F::InvalidAddition)}else{next.scan=0;next.phase=P::AdditionPrior;S::Progress}},
                P::AdditionPrior=>if next.scan==next.ordinal{next.ordinal+=1;next.phase=P::Addition;S::Progress}else if diff.added[next.scan].index==diff.added[next.ordinal].index{next.refuse(F::InvalidAddition)}else{next.scan+=1;S::Progress},
                P::Complete=>S::Complete,P::Refused=>S::Refused(next.fault.expect("refusal")),
            };
            *self=next;
            Ok(RetainedXmlCoordinateAdvance{status,progress:RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}})
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes release of the allocation-free coordinate owner.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns cursor metadata without touching either original source.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_none(){return Ok(None);}
            let demand=Self::retirement_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            *output=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Accepts exactly the nested modification that a caller has already preflighted.
    pub fn accept_nested(&mut self,diff:RetainedCloneRef<'_,XmlChildrenDiff>,ordinal:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            if diff.reference_identity()!=self.identity||!matches!(self.phase,Phase::Nested)||self.ordinal!=ordinal{return Err(ValueError::invariant("XML nested preflight source changed"));}
            let mut next=*self;next.ordinal+=1;next.phase=Phase::Modification;*self=next;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
