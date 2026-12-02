//! 📦️ Shared original publication assembly for cloned and domain-prepared semantic candidates.
use super::*;
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetirementPollExit, RetirementDemand,retirement::arc_custody::{ArcLease,shared_retirement_allocation_bytes}};
#[path="♻️terminal-sealer/🦀️.rs"] mod terminal_sealer;
/// 🧳️ Borrows the caller's exact semantic outputs until each funded frontier transfers its custody.
pub struct OriginalPublicationInputs<'a,P,M>{
 pub forward:&'a mut Option<M>,pub post:&'a mut Option<P>,pub inverse:&'a mut Option<Vec<M>>,
 pub authority:&'a mut Option<Arc<ArtifactStoreOneItemLiveAuthority>>,
 pub mutations:&'a mut Option<Arc<dyn ArtifactOwnedValueRetirementFactory<M>>>,
 pub snapshots:&'a mut Option<Arc<dyn SnapshotRetirementFactory<P>>>,
}
/// 🧬️ Owns intermediate metadata and sealing frames without repeating a semantic edit or snapshot clone.
pub struct OriginalPublicationAssembly<P:RetireOwned+Sync,M:RetireOwned+Sync>{
 pub(super) publication_post:Option<Arc<P>>,pub(super) publication_post_close:Option<ControlledRetirement<ArcLease<P>>>,
 pub(super) publication_inverse:Option<Box<OriginalVectorCursor<M>>>,inverse_reply:ReplyStash<OriginalRetirementFailure>,
 pub(super) publication_metadata:Option<Box<NativeEditMetadata<M>>>,pub(super) publication_metadata_close:Option<ControlledRetirement<Box<NativeEditMetadata<M>>>>,
 pub(super) publication_edit:Option<Edit<M>>,pub(super) publication_edit_close:Option<ControlledRetirement<Edit<M>>>,
 pub(super) sealer:Option<ArtifactStoreOneItemSealer<P,M>>,stage:u8,
}
impl<P:RetireOwned+Sync,M:RetireOwned+Sync> Default for OriginalPublicationAssembly<P,M>{
 fn default()->Self{Self{publication_post:None,publication_post_close:None,publication_inverse:None,inverse_reply:Default::default(),publication_metadata:None,publication_metadata_close:None,publication_edit:None,publication_edit_close:None,sealer:None,stage:4}}
}
fn funds(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items!=0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
impl<P:RetireOwned+Send+Sync+'static,M:ArtifactCanonicalJsonTree+RetireOwned+Send+Sync+'static> OriginalPublicationAssembly<P,M>{
 /// ⛽️ Quotes Work for the current assembly turn and its nested inverse retirement.
 pub fn advance_work_demand(&self,body:usize)->Result<u64,ValueError>{
  if self.stage!=9{return Ok(1)}
  let owner=self.publication_inverse.as_ref().ok_or_else(||ValueError::invariant("original inverse backing is absent at close quote"))?;
  if owner.terminal_is_empty(){return Ok(1)}
  if !owner.close_started(){return Ok(owner.begin_close_work_demand())}
  owner.next_computational_work(body)
 }

 /// 📏️ Borrows the next physical frontier without scanning, allocating or transferring inputs.
 pub fn advance_demands(&self,authority:Option<&Arc<ArtifactStoreOneItemLiveAuthority>>,body:usize)->Result<RetirementDemand,ValueError>{
  Ok(match self.stage{
            4=>RetirementDemand{copy_bytes:size_of::<P>()+size_of::<Arc<P>>(),capacity_bytes:shared_retirement_allocation_bytes::<P>(),depth:1,..Default::default()},
            5=>{let mut d=OriginalVectorCursor::<M>::constructor_demand();d.copy_bytes=d.copy_bytes.checked_add(size_of::<OriginalVectorCursor<M>>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original inverse vector transfer overflow"))?;d.capacity_bytes=size_of::<OriginalVectorCursor<M>>();d},
            6=>NativeEditMetadata::<M>::constructor_demand(),
            7=>{let owner=self.publication_metadata.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original metadata frame missing"))?;owner.next_demand(authority.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original metadata authority missing"))?,self.publication_inverse.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original inverse cursor missing"))?)?},
            8=>RetirementDemand{copy_bytes:size_of::<Option<Box<NativeEditMetadata<M>>>>(),release_bytes:size_of::<NativeEditMetadata<M>>(),depth:1,..Default::default()},
            9=>{
                let owner=self.publication_inverse.as_ref().ok_or_else(||ValueError::invariant("original inverse backing missing"))?;
                if !owner.remaining().is_empty(){return Err(ValueError::invariant("original publication inverse still owns rows before backing release"));}
                if owner.terminal_is_empty(){RetirementDemand{copy_bytes:size_of::<u8>(),depth:1,..Default::default()}}else{
                    let mut demand=if owner.close_started(){owner.next_demand(body)?}else{owner.begin_close_demand()};
                    demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"original inverse backing depth overflow"))?;
                    demand
                }
            },
            10=>RetirementDemand{copy_bytes:size_of::<Option<Box<OriginalVectorCursor<M>>>>(),release_bytes:size_of::<OriginalVectorCursor<M>>(),depth:1,..Default::default()},
            11=>{let birth=ArtifactStoreOneItemSealer::<P,M>::constructor_demand();RetirementDemand{copy_bytes:ArtifactStoreOneItemSealer::<P,M>::constructor_copy_byte_demand()+size_of::<Arc<ArtifactStoreOneItemLiveAuthority>>()+size_of::<Arc<P>>()+size_of::<Arc<dyn ArtifactOwnedValueRetirementFactory<M>>>()+size_of::<Arc<dyn SnapshotRetirementFactory<P>>>(),capacity_bytes:birth.capacity_bytes,depth:birth.depth,..Default::default()}},
    _=>return Err(ValueError::invariant("original semantic assembly has no pending frontier")),
   } )
 }
 /// 🎟️ Advances one already admitted semantic frontier while retaining every refused original.
 pub fn advance(&mut self,input:OriginalPublicationInputs<'_,P,M>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let g=effect.grant();
  let OriginalPublicationInputs{forward,post,inverse,authority:authority_slot,mutations,snapshots}=input;
  let mut progress=RetainedCloneProgress::default();let before=effect.performed_work();
  let result=(||{
   let body=g.maximum_copy_bytes;
   let demand=self.advance_demands(authority_slot.as_ref(),body)?;
   if !funds(g,demand)||effect.remaining_work_units()?<self.advance_work_demand(body)?{return Ok(false);}
   let invoice=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,released_bytes:demand.release_bytes};
   match self.stage{
            4=>{
                if post.is_none(){return Err(ValueError::invariant("original exclusive post missing before shared publication birth"));}
                pay(effect,1)?;
                self.publication_post=Some(Arc::new(post.take().expect("paid exclusive post remains resident")));
                self.stage=5;
                progress=invoice;
            },
            5=>{let mut original=Some(inverse.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original inverse vector missing before publication handoff"))?);let(mut owner,mut slot)=(None,None);let admitted=OriginalVectorCursor::admit_into(&mut original,&mut owner,effect,OriginalEffectReply::borrow(&mut slot)?).map(drop);*inverse=original;admitted?;let receipt=slot.take().ok_or_else(||ValueError::invariant("original inverse vector admission left its reply pending"))??.progress();match owner{Some(owner)=>{self.publication_inverse=Some(Box::new(owner));progress=RetainedCloneProgress{copied_bytes:receipt.copied_bytes+size_of::<OriginalVectorCursor<M>>(),retained_capacity_bytes:size_of::<OriginalVectorCursor<M>>(),..receipt};self.stage=6;},None=>return Ok(false)}},
            6=>{let(owner,receipt)=NativeEditMetadata::<M>::admit(authority_slot.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original authority missing at metadata admission"))?,g)?;self.publication_metadata=Some(owner);progress=receipt;self.stage=7;},
            7=>{let owner=self.publication_metadata.as_mut().unwrap();if owner.ready(){let(original,receipt)=owner.take(g)?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original metadata take lacks grant"))?;self.publication_edit=Some(original);progress=receipt;self.stage=8;}else{progress=owner.step(authority_slot.as_ref().unwrap(),forward,self.publication_inverse.as_mut().unwrap(),effect)?;if progress==Default::default(){return Ok(false);}}},
            8=>{if !self.publication_metadata.as_ref().unwrap().terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original metadata frame still retains fields before release"));}self.publication_metadata=None;self.stage=9;progress=invoice;},
            9=>{let owner=self.publication_inverse.as_mut().ok_or_else(||ValueError::invariant("publication_inverse absent"))?;if owner.terminal_is_empty(){self.stage=10;progress=invoice;}else{let child=RetainedCloneGrant{maximum_items:1,maximum_depth:g.maximum_depth-1,..g};if !owner.close_started(){progress=owner.begin_close_paid(&mut effect.nested(child)).result?;}else{let nested=&mut effect.nested(child);let answer=self.inverse_reply.run(|reply,recover|if recover{owner.recover_close_into(g.maximum_copy_bytes,nested,reply)}else{owner.close_into(g.maximum_copy_bytes,nested,reply)}.map(drop))?;let Some(answer)=answer else{return Ok(false)};progress=answer.map_err(|failure|failure.into_value_error())?.progress();}}},
            10=>{if !self.publication_inverse.as_ref().unwrap().terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original inverse frame retains backing before release"));}self.publication_inverse=None;self.stage=11;progress=invoice;},
            11=>{if authority_slot.is_none()||self.publication_edit.is_none()||self.publication_post.is_none()||mutations.is_none()||snapshots.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original publication seal is missing an original owner"));}let authority=authority_slot.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original publication authority missing at seal"))?;let original=self.publication_edit.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original publication edit missing at seal"))?;let post=self.publication_post.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original publication post missing at seal"))?;let mutation_retirement=mutations.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original mutation factory missing at seal"))?;let snapshot_retirement=snapshots.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original snapshot factory missing at seal"))?;match ArtifactStoreOneItemSealer::admit(authority,original,post,mutation_retirement,snapshot_retirement,g){Ok((owner,receipt))=>{self.sealer=Some(owner);progress=RetainedCloneProgress{copied_bytes:demand.copy_bytes,..receipt};self.stage=12;},Err((error,authority,original,post,mutation_retirement,snapshot_retirement))=>{*authority_slot=Some(authority);self.publication_edit=Some(original);self.publication_post=Some(post);*mutations=Some(mutation_retirement);*snapshots=Some(snapshot_retirement);return Err(error);}}},
    _=>unreachable!(),
   }
   progress=admit_retained_clone_progress(g,progress,"original semantic publication assembly")?;
   Ok(true)
  })();
  let paid=if effect.performed_work()==before&&progress!=Default::default(){pay(effect,1)}else{Ok(())};
  result.and_then(|advanced|paid.map(|()|advanced.then_some(progress))).map_err(|error:ValueError|if error.retained_progress()==Default::default(){error.with_retained_progress(progress)}else{error})
 }
 /// 📐️ Quotes the exact intermediate owner selected for cancellation.
 pub fn close_demands(&self,body:usize)->Result<Option<RetirementDemand>,ValueError>{
        if let Some(owner)=self.sealer.as_ref(){return if owner.terminal_is_empty(){Ok(Some(terminal_sealer::demand::<ArtifactStoreOneItemSealer<P,M>>()))}else{owner.retirement_demands(body).map(Some)};}
        if let Some(owner)=self.publication_metadata_close.as_ref(){if owner.terminal_is_empty(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<Box<NativeEditMetadata<M>>>>>(),depth:1,..Default::default()}));}let copy=owner.next_copy_byte_demand()?;return Ok(Some(RetirementDemand{copy_bytes:copy,capacity_bytes:owner.next_capacity_byte_demand(body)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"native metadata close depth overflow"))?}));}
        if self.publication_metadata.is_some(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<Box<NativeEditMetadata<M>>>()+size_of::<ControlledRetirement<Box<NativeEditMetadata<M>>>>(),depth:1,..Default::default()}));}
        if let Some(owner)=self.publication_edit_close.as_ref(){if owner.terminal_is_empty(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<Edit<M>>>>(),depth:1,..Default::default()}));}let copy=owner.next_copy_byte_demand()?;return Ok(Some(RetirementDemand{copy_bytes:copy,capacity_bytes:owner.next_capacity_byte_demand(body)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"original assembled edit close depth overflow"))?}));}
        if self.publication_edit.is_some(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<Edit<M>>()+size_of::<ControlledRetirement<Edit<M>>>(),depth:1,..Default::default()}));}
        if let Some(owner)=self.publication_inverse.as_ref(){if owner.terminal_is_empty(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<Option<Box<OriginalVectorCursor<M>>>>(),release_bytes:size_of::<OriginalVectorCursor<M>>(),depth:1,..Default::default()}));}let mut demand=if owner.close_started(){owner.next_demand(body)?}else{owner.begin_close_demand()};demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"original inverse vector parent depth overflow"))?;return Ok(Some(demand));}
        if let Some(owner)=self.publication_post_close.as_ref(){if owner.terminal_is_empty(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<ArcLease<P>>>>(),depth:1,..Default::default()}));}let copy=owner.next_copy_byte_demand()?;return Ok(Some(RetirementDemand{copy_bytes:copy,capacity_bytes:owner.next_capacity_byte_demand(body)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"original publication post parent depth overflow"))?}));}
        if self.publication_post.is_some(){return Ok(Some(RetirementDemand{copy_bytes:size_of::<ArcLease<P>>()+size_of::<ControlledRetirement<ArcLease<P>>>(),depth:1,..Default::default()}));}
  Ok(None)
 }
 /// ⛽️ Quotes the selected pre-sealer close turn from its actual child owner.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{
  if let Some(owner)=self.sealer.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.retirement_work_demand(body)?.ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"canonical sealer selected close has no original Work quote"))};}
  if let Some(owner)=self.publication_metadata_close.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)};}
  if self.publication_metadata.is_some(){return Ok(1)}
  if let Some(owner)=self.publication_edit_close.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)};}
  if self.publication_edit.is_some(){return Ok(1)}
  if let Some(owner)=self.publication_inverse.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else if !owner.close_started(){Ok(owner.begin_close_work_demand())}else{owner.next_computational_work(body)};}
  if let Some(owner)=self.publication_post_close.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)};}
  Ok(u64::from(self.publication_post.is_some()))
 }
 /// ♻️ Closes only the intermediate custody held here; untransferred inputs remain with the parent.
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
  let g=effect.grant();
  let Some(d)=self.close_demands(g.maximum_copy_bytes)?else{return Ok(RetainedCloneStep::Complete(Default::default()));};
  if !funds(g,d){return Ok(RetainedCloneStep::Progress(Default::default()));}
  if self.sealer.as_ref().is_some_and(|owner|owner.terminal_is_empty()){return terminal_sealer::clear(&mut self.sealer,|owner|owner.terminal_is_empty(),effect);}
  if let Some(owner)=self.sealer.as_mut(){owner.begin_close();let step=RetirementPollExit::resume(owner.close_step(effect))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
  if effect.remaining_work_units()?<self.close_work_demand(g.maximum_copy_bytes)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
  let child=RetainedCloneGrant{maximum_items:1,maximum_depth:g.maximum_depth-1,..g};
  macro_rules! controlled{
   ($field:ident)=>{if let Some(owner)=self.$field.as_mut(){if owner.terminal_is_empty(){pay(effect,1)?;self.$field=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}));}let step=RetirementPollExit::resume(owner.step(g.maximum_copy_bytes,&mut effect.nested(child)))?;return Ok(RetainedCloneStep::Progress(step.progress()));}};
  }
  controlled!(publication_metadata_close);
  if self.publication_metadata.is_some(){pay(effect,1)?;let original=self.publication_metadata.take().expect("selected metadata owner");match ControlledRetirement::new(original){Ok(owner)=>self.publication_metadata_close=Some(owner),Err((error,original))=>{self.publication_metadata=Some(original);return Err(error.into());}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}));}
  controlled!(publication_edit_close);
  if self.publication_edit.is_some(){pay(effect,1)?;let original=self.publication_edit.take().expect("selected edit owner");match ControlledRetirement::new(original){Ok(owner)=>self.publication_edit_close=Some(owner),Err((error,original))=>{self.publication_edit=Some(original);return Err(error.into());}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}));}
  if let Some(owner)=self.publication_inverse.as_mut(){if owner.terminal_is_empty(){pay(effect,1)?;self.publication_inverse=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}));}if !owner.close_started(){return Ok(RetainedCloneStep::Progress(owner.begin_close_paid(&mut effect.nested(child)).result?));}let nested=&mut effect.nested(child);let answer=self.inverse_reply.run(|reply,recover|if recover{owner.recover_close_into(g.maximum_copy_bytes,nested,reply)}else{owner.close_into(g.maximum_copy_bytes,nested,reply)}.map(drop))?.ok_or(RetirementPollExit::Pending(0))?;return Ok(RetainedCloneStep::Progress(answer?.progress()));}
  controlled!(publication_post_close);
  if self.publication_post.is_some(){pay(effect,1)?;let original=self.publication_post.take().expect("selected post owner");match ControlledRetirement::new(ArcLease::new(original)){Ok(owner)=>self.publication_post_close=Some(owner),Err((error,lease))=>{self.publication_post=lease.0;return Err(error.into());}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}));}
  Err(ValueError::invariant("original semantic assembly lost its selected closing owner").into())
 }
 /// 🧵️ Borrows the common canonical sealer after all original metadata has transferred.
 pub fn sealer(&self)->Option<&ArtifactStoreOneItemSealer<P,M>>{self.sealer.as_ref()}
 /// 🪡️ Advances or takes the common canonical sealer without transferring its custody.
 pub fn sealer_mut(&mut self)->Option<&mut ArtifactStoreOneItemSealer<P,M>>{self.sealer.as_mut()}
}
impl<P:RetireOwned+Sync,M:RetireOwned+Sync> OriginalPublicationAssembly<P,M>{
 /// 📭️ Confirms every intermediate owner was transferred or retired.
 pub fn terminal_is_empty(&self)->bool{self.publication_post.is_none()&&self.publication_post_close.is_none()&&self.publication_inverse.is_none()&&!self.inverse_reply.pending()&&self.publication_metadata.is_none()&&self.publication_metadata_close.is_none()&&self.publication_edit.is_none()&&self.publication_edit_close.is_none()&&self.sealer.is_none()}
}
impl<P:RetireOwned+Sync,M:RetireOwned+Sync> Drop for OriginalPublicationAssembly<P,M>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original semantic assembly dropped before all custody transferred or retired");}}
