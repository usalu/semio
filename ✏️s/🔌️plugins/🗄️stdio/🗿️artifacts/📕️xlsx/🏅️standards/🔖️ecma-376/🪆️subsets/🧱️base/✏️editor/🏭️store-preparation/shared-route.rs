//! 🧭 Paid projection and classification of the exact SetCell source.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource, project_set_cell_replacement_sources, set_cell_replacement_source_quote};
use semio_s_artifact_stdio_xlsx_base_retained_store::{SharedCellRoute, SharedCellRouteStep};

/// 📏 Prices the exact mutation projections and the selected classification turn.
pub fn quote<M>(route: Option<&SharedCellRoute>, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
    let (a, aw) = set_cell_replacement_source_quote::<M>()?;
    let (b, bw) = match route { Some(route) => route.advance_quote(maximum)?, None => SharedCellRoute::receive_quote() };
    if bw == 0 { return Ok((RetirementDemand::default(), 0)); }
    Ok((RetirementDemand {
        copy_bytes: a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(fault)?,
        capacity_bytes: a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(fault)?,
        release_bytes: a.release_bytes.checked_add(b.release_bytes).ok_or_else(fault)?,
        depth: a.depth.max(b.depth),
    }, aw.checked_add(bw).ok_or_else(fault)?))
}

/// 🪜 Projects the original address under Work and advances its authenticated locator.
pub fn advance<M: SetCellReplacementSource>(route: &mut Option<SharedCellRoute>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, mutation: RetainedCloneRef<'_, M>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<SharedCellRouteStep>> {
    let before = effect.performed_work();
    let mut progress = RetainedCloneProgress::default();
    let result = (|| {
        let (demand, work) = quote::<M>(route.as_ref(), maximum)?;
        if work == 0 { return Ok(Some(SharedCellRouteStep::NeedWork(progress, 4))); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
        let Some((fields, paid)) = project_set_cell_replacement_sources(mutation, effect).result? else { return Ok(None); };
        progress = progress.checked_add(paid)?;
        if let Some(owner) = route.as_mut() {
            let step = owner.advance(snapshot, fields.address(), maximum, effect).result?;
            Ok(Some(match step {
                SharedCellRouteStep::Progress(p) => SharedCellRouteStep::Progress(progress.checked_add(p)?),
                SharedCellRouteStep::NeedWork(p, n) => SharedCellRouteStep::NeedWork(progress.checked_add(p)?, n),
                SharedCellRouteStep::Shared(p) => SharedCellRouteStep::Shared(progress.checked_add(p)?),
                SharedCellRouteStep::Other(p) => SharedCellRouteStep::Other(progress.checked_add(p)?),
                SharedCellRouteStep::Stale(p) => SharedCellRouteStep::Stale(progress.checked_add(p)?),
                SharedCellRouteStep::UnsupportedDepth(p) => SharedCellRouteStep::UnsupportedDepth(progress.checked_add(p)?),
            }))
        } else {
            let Some(paid) = SharedCellRoute::receive(snapshot, fields.address(), route, effect).result? else { return Ok(None); };
            Ok(Some(SharedCellRouteStep::Progress(progress.checked_add(paid)?)))
        }
    })().map_err(|error: ValueError| { let total = progress.saturating_add(error.retained_progress()); error.with_retained_progress(total) });
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}
fn fault() -> ValueError { ValueError::invariant("shared SetCell routing quote overflow") }

/// 🚦 Preserves the selected original-cell route, including explicit refusals.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SharedCellSelectionChoice { Shared, Other, Stale, UnsupportedDepth }
/// 🧷️ Owns one authenticated, paid SetCell classification until close.
pub struct SharedCellSelection {
 snapshot:(u64,usize,usize,usize),mutation:(u64,usize,usize,usize),
 issuer:semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity,
 route:Option<SharedCellRoute>,choice:Option<SharedCellSelectionChoice>,required:usize,closing:bool,
}
impl SharedCellSelection {
 /// 📏 Quotes the fixed source binding before any locator work.
 pub fn receive_demand()->RetirementDemand { RetirementDemand{copy_bytes:std::mem::size_of::<Option<Self>>(),depth:1,..Default::default()} }
 /// 📥 Binds the exact original snapshot, mutation and Source issuer.
 pub fn receive<M>(snapshot:RetainedCloneRef<'_,XlsxSnapshot>,mutation:RetainedCloneRef<'_,M>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
  let before=effect.performed_work();let result=(||{if out.is_some(){return Err(selection_fault())}let issuer=effect.work_source_turn().ok_or_else(selection_fault)?.issuer();let d=Self::receive_demand();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}*out=Some(Self{snapshot:snapshot.reference_identity(),mutation:mutation.reference_identity(),issuer,route:None,choice:None,required:0,closing:false});Ok(Some(selection_progress(d.copy_bytes)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn check<M>(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,mutation:RetainedCloneRef<'_,M>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.snapshot!=snapshot.reference_identity()||self.mutation!=mutation.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(selection_fault())}Ok(())}
 /// 🪪 Verifies the two original issued roots without moving either owner.
 pub fn matches_sources<M>(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,mutation:RetainedCloneRef<'_,M>)->bool{self.snapshot==snapshot.reference_identity()&&self.mutation==mutation.reference_identity()}
 /// 📍 Borrows the settled classification without selecting an alternate owner.
 pub fn choice(&self)->Option<SharedCellSelectionChoice>{self.choice}
 fn projection_overhead<M>()->Result<usize,ValueError>{usize::try_from(set_cell_replacement_source_quote::<M>()?.1).map_err(|_|selection_fault())?.checked_add(1).ok_or_else(selection_fault)}
 /// ⛽ Quotes the minimum initial source-admission turn including projection and marker work.
 pub fn minimum_advance_work<M>()->Result<usize,ValueError>{Self::projection_overhead::<M>()?.checked_add(2).ok_or_else(selection_fault)}
 pub fn required_advance_work<M>(&self)->Result<usize,ValueError>{let minimum=Self::projection_overhead::<M>()?.checked_add(if self.route.is_some(){4}else{2}).ok_or_else(selection_fault)?;Ok(self.required.max(minimum))}
 /// 📏 Quotes projection, locator work, and the retained choice write.
 pub fn advance_quote<M>(&self,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{
  if self.closing||self.choice.is_some(){return Err(selection_fault())}if maximum<self.required{return Ok((RetirementDemand::default(),0))}let overhead=Self::projection_overhead::<M>()?;let(mut d,w)=quote::<M>(self.route.as_ref(),maximum.saturating_sub(overhead))?;let total=w.checked_add(1).ok_or_else(selection_fault)?;if w==0||total>u64::try_from(maximum).unwrap_or(u64::MAX){return Ok((RetirementDemand::default(),0))}d.copy_bytes=d.copy_bytes.checked_add(std::mem::size_of::<Option<SharedCellSelectionChoice>>()+std::mem::size_of::<usize>()).ok_or_else(selection_fault)?;Ok((d,total))
 }
 /// 📨 Performs and atomically deposits one bounded native classification turn.
 pub fn advance_into<'r,M:SetCellReplacementSource>(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,mutation:RetainedCloneRef<'_,M>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,semio_framework_value::RetainedCloneStep,ValueError>,recover:bool)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,semio_framework_value::RetainedCloneStep,ValueError>,ValueError>{
  use semio_framework_value::RetainedCloneStep;use semio_framework_value::retained_clone::OriginalEffectCallbackMode;
  self.check(snapshot,mutation,effect)?;let invocation=effect.invocation().ok_or_else(selection_fault)?;if recover||invocation.mode()!=OriginalEffectCallbackMode::Receive{return Err(selection_fault())}
  let(d,w)=self.advance_quote::<M>(maximum)?;if w==0||!retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<w{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  let mut paid=RetainedCloneProgress::default();let result=(||{let Some(step)=advance(&mut self.route,snapshot,mutation,maximum.saturating_sub(Self::projection_overhead::<M>()?),effect).result? else{return Ok(RetainedCloneStep::Progress(paid))};let(choice,required,progress)=match step{
   SharedCellRouteStep::Progress(p)=>(None,0,p),SharedCellRouteStep::NeedWork(p,n)=>(None,n.checked_add(Self::projection_overhead::<M>()?).ok_or_else(selection_fault)?,p),
   SharedCellRouteStep::Shared(p)=>(Some(SharedCellSelectionChoice::Shared),0,p),SharedCellRouteStep::Other(p)=>(Some(SharedCellSelectionChoice::Other),0,p),
   SharedCellRouteStep::Stale(p)=>(Some(SharedCellSelectionChoice::Stale),0,p),SharedCellRouteStep::UnsupportedDepth(p)=>(Some(SharedCellSelectionChoice::UnsupportedDepth),0,p),
  };paid=progress;if !effect.performed(1)?{return Err(selection_fault())}paid.copied_bytes=paid.copied_bytes.checked_add(std::mem::size_of::<Option<SharedCellSelectionChoice>>()+std::mem::size_of::<usize>()).ok_or_else(selection_fault)?;self.choice=choice;self.required=required;Ok(if choice.is_some(){RetainedCloneStep::Complete(paid)}else{RetainedCloneStep::Progress(paid)})})().map_err(|error:ValueError|{let retained=paid.saturating_add(error.retained_progress());error.with_retained_progress(retained)});Ok(reply.complete(result))
 }
 /// 📏 Quotes cancellation of the real locator or final header.
 pub fn close_quote(&self)->(RetirementDemand,u64){if !self.closing{(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()},1)}else if let Some(route)=self.route.as_ref(){route.close_quote()}else{(Self::receive_demand(),1)}}
 /// ♻️ Returns the locator before the paid classification header.
 pub fn close(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome {
  use semio_framework_value::RetainedCloneStep;let before=effect.performed_work();let result=(||{let Some(owner)=out.as_mut()else{return Ok(RetainedCloneStep::Complete(Default::default()))};if effect.work_source_turn().map(|t|t.issuer())!=Some(owner.issuer){return Err(selection_fault())}if !owner.closing{let(d,w)=owner.close_quote();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<w||!effect.performed(w)?{return Ok(RetainedCloneStep::Progress(Default::default()))}owner.closing=true;return Ok(RetainedCloneStep::Progress(selection_progress(d.copy_bytes)))}if owner.route.is_some(){return SharedCellRoute::close(&mut owner.route,effect).result.map(|step|RetainedCloneStep::Progress(step.progress()))}let(d,w)=owner.close_quote();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<w||!effect.performed(w)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*out=None;Ok(RetainedCloneStep::Complete(selection_progress(d.copy_bytes)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
impl Drop for SharedCellSelection{fn drop(&mut self){assert!(std::thread::panicking()||self.closing&&self.route.is_none(),"shared SetCell selection retains original locator")}}
fn selection_progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn selection_fault()->ValueError{ValueError::invariant("shared SetCell selection changed its original source or phase")}
