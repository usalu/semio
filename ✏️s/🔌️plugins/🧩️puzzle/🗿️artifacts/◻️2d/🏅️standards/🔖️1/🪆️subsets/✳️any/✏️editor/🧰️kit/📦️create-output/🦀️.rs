//! 📦️ Prepares the actual CreateNode candidate and inverse row for original publication.

use super::typed_arc::Puzzle2dTypedArcPreparation;
use crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::{Puzzle2dCreateNodeDisposition,candidate::Puzzle2dCreateNodeCandidate};
use crate::Puzzle2dSnapshot;
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};
use std::{mem::size_of,sync::Arc};
use store::snapshot_clone_preparation::inverse_row::{inverse_row_demand,inverse_row_step};

type Inverse=PagedList<Puzzle2dMutation,{usize::MAX}>;

/// 🧳️ Borrows the exact caller-owned receiver outputs and their intermediate slots.
pub(crate) struct CreateOutputSlots<'a>{
    pub candidate:&'a mut Option<Puzzle2dCreateNodeCandidate>,
    pub paged:&'a mut Option<Inverse>,
    pub row:&'a mut Option<Puzzle2dMutation>,
    pub inverse:&'a mut Option<Vec<Puzzle2dMutation>>,
    pub typed:&'a mut Option<Arc<Puzzle2dSnapshot>>,
    pub post:&'a mut Option<Puzzle2dPlaySnapshot>,
}

#[derive(Clone,Copy)]
enum Selected{Arc,Play,ClearCandidate,Inverse,ClearPaged,Ready}

#[derive(Clone,Copy,PartialEq,Eq)]
struct SlotsIdentity{candidate:usize,paged:usize,row:usize,inverse:usize,typed:usize,post:usize}
impl CreateOutputSlots<'_>{fn identity(&self)->SlotsIdentity{SlotsIdentity{candidate:std::ptr::from_ref(&*self.candidate) as usize,paged:std::ptr::from_ref(&*self.paged) as usize,row:std::ptr::from_ref(&*self.row) as usize,inverse:std::ptr::from_ref(&*self.inverse) as usize,typed:std::ptr::from_ref(&*self.typed) as usize,post:std::ptr::from_ref(&*self.post) as usize}}}

/// 🔗️ Owns only the empty typed Arc backing; all semantic outputs stay in the caller's slots.
#[derive(Default)]
pub(crate) struct CreateOutputPreparation{typed_arc:Puzzle2dTypedArcPreparation,slots:Option<SlotsIdentity>}

impl CreateOutputPreparation{
    fn select(&self,slots:&CreateOutputSlots<'_>)->Result<Selected,ValueError>{
        if (slots.post.is_some()||slots.candidate.is_none()||slots.typed.is_some())&&!self.typed_arc.terminal_is_empty(){return Err(ValueError::invariant("CreateNode retains an unpublished Arc backing"));}
        if let Some(candidate)=slots.candidate.as_ref(){
            if candidate.plan.disposition!=Puzzle2dCreateNodeDisposition::Changed{return Err(ValueError::invariant("unchanged CreateNode requires its original post authority"));}
            if slots.post.is_some(){if candidate.snapshot.is_some()||slots.typed.is_some(){return Err(ValueError::invariant("candidate post owns duplicate typed roots"));}return Ok(Selected::ClearCandidate);}
            if slots.typed.is_some(){if candidate.snapshot.is_some(){return Err(ValueError::invariant("candidate typed Arc duplicates its original snapshot"));}return Ok(Selected::Play);}
            if candidate.snapshot.is_some(){return Ok(Selected::Arc);}
            return Err(ValueError::invariant("changed CreateNode lost its typed snapshot"));
        }
        if slots.post.is_none(){return Err(ValueError::invariant("CreateNode post is absent"));}
        if slots.typed.is_some(){return Err(ValueError::invariant("CreateNode typed Arc remains beside its post"));}
        if let Some(paged)=slots.paged.as_ref(){
            if paged.terminal_is_empty()&&slots.row.is_none()&&slots.inverse.is_some(){return Ok(Selected::ClearPaged);}
            return Ok(Selected::Inverse);
        }
        if slots.row.is_some()||slots.inverse.as_ref().is_none_or(|rows|rows.len()!=1){return Err(ValueError::invariant("CreateNode inverse ownership is incomplete"));}
        Ok(Selected::Ready)
    }
    /// 📏️ Quotes the selected native output owner without moving any caller slot.
    pub(crate) fn advance_demand(&self,slots:&CreateOutputSlots<'_>)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        let selected=self.select(slots)?;let identity=slots.identity();
        if self.slots.is_some_and(|bound|bound!=identity){return Err(ValueError::invariant("CreateNode output slots changed"));}
        if self.slots.is_none(){if matches!(selected,Selected::Ready){return Err(ValueError::invariant("CreateNode output was not prepared by this owner"));}return Ok(Some((Self::binding_demand(),1)));}
        Ok(match selected{
            Selected::Arc=>Some(self.typed_arc.advance_demand(&slots.candidate.as_ref().expect("selected candidate").snapshot,slots.typed)?),
            Selected::Play=>Some(Puzzle2dPlaySnapshot::publish_typed_demand()),
            Selected::ClearCandidate=>Some((RetirementDemand{copy_bytes:size_of::<Option<Puzzle2dCreateNodeCandidate>>(),depth:1,..Default::default()},1)),
            Selected::Inverse=>Some(inverse_row_demand(slots.paged.as_ref().expect("selected inverse"),slots.row,slots.inverse)?),
            Selected::ClearPaged=>Some((RetirementDemand{copy_bytes:size_of::<Option<Inverse>>(),depth:1,..Default::default()},1)),
            Selected::Ready=>None,
        })
    }
    fn binding_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<SlotsIdentity>>(),depth:1,..Default::default()}}
    /// 📥️ Advances only the selected real native owner under its own grant and receipt.
    pub(crate) fn advance(&mut self,slots:CreateOutputSlots<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_boundary();let result=(||{
            let selected=self.select(&slots)?;
            let Some((demand,work))=self.advance_demand(&slots)? else{return Ok(RetainedCloneStep::Complete(Default::default()))};
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if effect.work_source_turn().is_none(){return Err(ValueError::invariant("CreateNode output requires original Work"));}
            if self.slots.is_none(){if !effect.performed(1)?{return Err(ValueError::invariant("CreateNode output binding exceeded Work"));}self.slots=Some(slots.identity());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
            match selected{
                Selected::Arc=>self.typed_arc.advance(&mut slots.candidate.as_mut().expect("selected candidate").snapshot,slots.typed,effect).result.map(|step|RetainedCloneStep::Progress(step.progress())),
                Selected::Play=>Puzzle2dPlaySnapshot::publish_typed_from(slots.typed,slots.post,effect).result.map(|step|RetainedCloneStep::Progress(step.progress())),
                Selected::Inverse=>inverse_row_step(slots.paged.as_mut().expect("selected inverse"),slots.row,slots.inverse,effect).result.map(|step|RetainedCloneStep::Progress(step.progress())),
                Selected::ClearCandidate|Selected::ClearPaged=>{
                    if effect.work_source_turn().is_none(){return Err(ValueError::invariant("CreateNode output clear requires original Work"));}
                    if !effect.performed(work)?{return Err(ValueError::invariant("CreateNode output clear exceeded Work"));}
                    match selected{Selected::ClearCandidate=>{slots.candidate.take();},Selected::ClearPaged=>{slots.paged.take();},_=>unreachable!()}
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
                }
                Selected::Ready=>unreachable!(),
            }
        })();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("CreateNode output retains original Work")}
    }
    /// 📦️ Borrows the completed owners and caller-selected authorities for the common assembly.
    pub(crate) fn publication_inputs<'a>(&self,slots:CreateOutputSlots<'a>,forward:&'a mut Option<Puzzle2dMutation>,authority:&'a mut Option<Arc<store::one_item_publication::ArtifactStoreOneItemLiveAuthority>>,mutations:&'a mut Option<Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Puzzle2dMutation>>>,snapshots:&'a mut Option<Arc<dyn semio_framework_value::SnapshotRetirementFactory<Puzzle2dPlaySnapshot>>>)->Result<store::snapshot_clone_preparation::OriginalPublicationInputs<'a,Puzzle2dPlaySnapshot,Puzzle2dMutation>,ValueError>{
        if !self.typed_arc.terminal_is_empty()||self.slots!=Some(slots.identity())||!matches!(self.select(&slots)?,Selected::Ready)||forward.is_none()||authority.is_none()||mutations.is_none()||snapshots.is_none(){return Err(ValueError::invariant("CreateNode publication owners are not ready"));}
        Ok(store::snapshot_clone_preparation::OriginalPublicationInputs{forward,post:slots.post,inverse:slots.inverse,authority,mutations,snapshots})
    }
    /// 📏️ Quotes paid release of this owner's empty Arc backing; caller slots remain caller-owned.
    pub(crate) fn cancel_demand(&self)->(RetirementDemand,u64){if !self.typed_arc.terminal_is_empty(){self.typed_arc.release_demand()}else if self.slots.is_some(){(Self::binding_demand(),1)}else{(RetirementDemand::default(),0)}}
    pub(crate) fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        if !self.typed_arc.terminal_is_empty(){return self.typed_arc.release(effect)}
        let before=effect.performed_boundary();let result=(||{let(demand,work)=self.cancel_demand();if work==0{return Ok(RetainedCloneStep::Complete(Default::default()));}if effect.work_source_turn().is_none(){return Err(ValueError::invariant("CreateNode output cancellation requires original Work"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(RetainedCloneStep::Progress(Default::default()));}if !effect.performed(work)?{return Err(ValueError::invariant("CreateNode output cancellation exceeded Work"));}self.slots=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("CreateNode output cancellation retains Work")}
    }
    pub(crate) fn terminal_is_empty(&self)->bool{self.typed_arc.terminal_is_empty()&&self.slots.is_none()}
}

impl Drop for CreateOutputPreparation{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"CreateNode output retains its bound slots or Arc backing");}}

#[cfg(test)]
#[path="🧪️tests.rs"]
mod tests;
