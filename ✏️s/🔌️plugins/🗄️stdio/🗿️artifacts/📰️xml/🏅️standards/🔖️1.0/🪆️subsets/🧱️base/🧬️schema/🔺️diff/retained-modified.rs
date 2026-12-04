//! 🧭 Original child and authored nested-diff projection custody.
use super::{XmlChildrenDiff,XmlNode,XmlNodeDiff};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::size_of;

/// 🪢 Binds one authored nested child edit to its original base and diff.
pub struct RetainedXmlModifiedTarget{base:(u64,usize,usize,usize),diff:(u64,usize,usize,usize),ordinal:usize,index:usize}
impl RetainedXmlModifiedTarget{
    /// 📏 Quotes placement of a source-bound target frame.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Admits one existing authored ordinal and its original base child.
    pub fn receive(base:RetainedCloneRef<'_,Vec<XmlNode>>,diff:RetainedCloneRef<'_,XmlChildrenDiff>,ordinal:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some(){return Err(ValueError::invariant("XML modified target output occupied"));}
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<3{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            let index=diff.get().modified.get(ordinal).ok_or_else(||ValueError::invariant("XML authored modification absent"))?.index;
            if !effect.performed(1)?{return Ok(None);}
            if base.get().get(index).is_none(){return Err(ValueError::invariant("XML modified original child absent"));}
            if !effect.performed(1)?{return Ok(None);}
            *output=Some(Self{base:base.reference_identity(),diff:diff.reference_identity(),ordinal,index});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🔢 Returns the original child index captured by admission.
    pub fn index(&self)->usize{self.index}
    /// 📏 Quotes one borrowed projected reference.
    pub fn projection_demand<T:'static>()->RetirementDemand{RetainedCloneRef::<XmlChildrenDiff>::projection_demand::<T>()}
    /// ⛽ Quotes a source check and the original indexed projection.
    pub fn projection_work()->Result<u64,ValueError>{RetainedCloneRef::<XmlChildrenDiff>::projection_work_demand(1)?.checked_add(1).ok_or_else(||ValueError::invariant("XML target projection work overflow"))}
    /// 🔎 Projects the authored nested diff from the exact original diff.
    pub fn authored<'a>(&self,diff:RetainedCloneRef<'a,XmlChildrenDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNodeDiff>,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::projection_demand::<XmlNodeDiff>();let work=Self::projection_work()?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            if diff.reference_identity()!=self.diff||diff.get().modified.get(self.ordinal).is_none_or(|entry|entry.index!=self.index){return Err(ValueError::invariant("XML authored modification source changed"));}
            if !effect.performed(work-1)?{return Ok(None);}
            let turn=diff.project_paid(self.ordinal,1,work-1,effect.grant(),|value|RetainedWorkOutcome{result:Ok(&value.modified[self.ordinal].diff),work:1});
            if turn.work!=u128::from(work-1){return Err(ValueError::invariant("XML authored projection work changed"));}turn.result
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🔎 Projects the exact original child before any structural edits.
    pub fn original<'a>(&self,base:RetainedCloneRef<'a,Vec<XmlNode>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::projection_demand::<XmlNode>();let work=Self::projection_work()?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            if base.reference_identity()!=self.base||base.get().get(self.index).is_none(){return Err(ValueError::invariant("XML original child source changed"));}
            if !effect.performed(work-1)?{return Ok(None);}
            let turn=base.project_paid(self.index,1,work-1,effect.grant(),|value|RetainedWorkOutcome{result:Ok(&value[self.index]),work:1});
            if turn.work!=u128::from(work-1){return Err(ValueError::invariant("XML original projection work changed"));}turn.result
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns the metadata frame after its projections are no longer in use.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_none(){return Ok(None);}let demand=Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}*output=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
