//! 📤️ The original staged edit prepares causal bytes before its atomic Store publication.
//!
//! A causal payload is always the operation's `OpBinary::encode_op` bytes, the encoding persisted history and every receiver decode.
use super::*;

fn prepared_message_turn<R>(receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    demand:semio_framework_value::RetirementDemand, caller:semio_framework_value::RetainedCloneGrant,
    run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R,
) -> Result<Option<R>,ValueError> {
    if demand.capacity_bytes!=0 { return receiving.with_allocated_effect(demand,step_work(demand),|_,effect|run(effect)); }
    let grant=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth,..caller};
    receiving.with_effect(grant,step_work(demand),|_,effect|run(effect))
}

fn step_work(demand:semio_framework_value::RetirementDemand)->u64{[demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth,1].into_iter().fold(0u64,|total,part|total.saturating_add(u64::try_from(part).unwrap_or(u64::MAX)))}
pub(super) fn prepare_original_message<P,M>(store:&mut StoreParts<'_,P,M>,publication:&mut ArtifactStoreBatchPublication<P,M>,body:usize,grant:ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Option<ArtifactStoreOneItemAdvance>,VcsError>
where P: semio_os_spr::StoreState,M: semio_os_spr::StoreMutationFor<P>{
 let Some(wire)=store.log.operation_wire else{return Ok(None)};
 let Some(admit)=wire.original_message_admission else{return Ok(None)};
 let stage=publication.stage.as_mut().expect("original message owns its staged batch");
 if !stage.digest_complete||stage.message_complete||!publication.outbound{return Ok(None)}
 let refusal=|error:ValueError|VcsError::InverseRefused(error);
 let progress=if let Some(owner)=stage.message_owner.as_mut(){
  if owner.ready(){let Some((edit,bytes,receipt))=owner.take_edit_message(grant.retained_grant()).map_err(refusal)?else{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))};stage.edit=Some(edit);stage.message=Some(bytes);owner.begin_close();receipt}
  else if owner.terminal_is_empty(){let release=size_of_val(owner.as_ref());let copy=size_of::<bool>();if grant.maximum_release_bytes<release||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}stage.message_owner=None;stage.message_complete=true;RetainedCloneProgress{copied_items:1,copied_bytes:copy,released_bytes:release,..Default::default()}}
  else if stage.message.is_some(){let demand=owner.next_demand(body).map_err(refusal)?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}let Some(polled)=prepared_message_turn(receiving,demand,grant.retained_grant(),|effect|semio_os_store_one_item_publication::native_source::polled(owner.close_step(body,effect))).map_err(refusal)?else{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))};polled.map_err(refusal)?}
  else{
   let observed=stage.observed_source.map(|key|store.log.envelope.vcs.edits.get_key(key).and_then(|edit|edit.mutation_meta.last()).and_then(|meta|meta.mutation_id.as_ref()).map(|id|id.0.as_str()).ok_or_else(||VcsError::InverseRefused(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"observed original operation changed before message preparation")))).transpose()?;
   let mut spent=RetainedCloneProgress::default();
   let mut remaining=grant.retained_grant();
   while remaining.maximum_items != 0 {
       if owner.ready() { break; }
       let next=(|| -> Result<Option<RetainedCloneProgress>,ValueError> {
           let demand=owner.next_message_demand(body)?;
           if !semio_framework_value::retained_clone::retained_clone_grant_admits(remaining,demand) { return Ok(None); }
           let Some(step)=prepared_message_turn(receiving,demand,remaining,|effect|owner.advance_message(&store.log.envelope.id,&store.log.envelope.schema,observed,effect))? else { return Ok(None); };
           semio_framework_value::retained_clone::admit_retained_clone_progress(remaining,step?.progress(),"original precommit causal message").map(Some)
       })();
       let receipt=match next {
           Ok(Some(receipt))=>receipt,
           Ok(None)=>break,
           Err(error)=>{
               let progress=spent.checked_add(error.retained_progress()).map_err(refusal)?;
               return Err(refusal(error.with_retained_progress(progress)));
           },
       };
       if receipt==Default::default() { break; }
       remaining.maximum_items-=receipt.copied_items;
       remaining.maximum_copy_bytes-=receipt.copied_bytes;
       remaining.maximum_capacity_bytes-=receipt.retained_capacity_bytes;
       remaining.maximum_release_bytes-=receipt.released_bytes;
       spent=spent.checked_add(receipt).map_err(refusal)?;
   }
   spent
  }
 }else if !stage.observed_complete{
  let copy=size_of::<Option<usize>>()+size_of::<Option<ArtifactHistoryKey>>()+size_of::<bool>();if grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}
  let next=match stage.observed_source{Some(key)=>store.log.envelope.vcs.edits.previous_key(key),None=>store.log.envelope.vcs.edits.last_key()};
  if let Some(key)=next{let edit=store.log.envelope.vcs.edits.get_key(key).expect("original observed census retains its ledger key");let actor=publication.authority.as_ref().expect("original observed census retains its author").actor();stage.observed_source=Some(key);if edit.actor.as_deref().is_some_and(|author|author!=actor){if edit.mutation_meta.last().and_then(|meta|meta.mutation_id.as_ref()).is_none(){return Err(VcsError::InverseRefused(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"observed original edit lacks its canonical last mutation identity")))}stage.observed_complete=true;}}
  else{stage.observed_source=None;stage.observed_complete=true;}
  RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}
 }else{let causal=semio_os_store_one_item_publication::lifted_prepared_operation_wire::ArtifactOperationWire{source:semio_os_store_one_item_publication::lifted_prepared_operation_wire::encoded_operation_source::<M>,..wire};let Some((owner,receipt))=admit(&mut stage.edit,causal,grant.retained_grant()).map_err(refusal)?else{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))};stage.message_owner=Some(owner);receipt};
 Ok(Some(if progress==Default::default(){ArtifactStoreOneItemAdvance::Blocked}else{ArtifactStoreOneItemAdvance::PreparationProgress(publication.progress(),progress)}))
}


pub(super) fn prepare_original_outgoing<P,M>(store:&mut StoreParts<'_,P,M>,publication:&mut ArtifactStoreBatchPublication<P,M>,body:usize,grant:ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Option<ArtifactStoreOneItemAdvance>,VcsError>
where P: semio_os_spr::StoreState,M: semio_os_spr::StoreMutationFor<P>{
 if let Some(step)=prepare_original_message(store,publication,body,grant,receiving)?{return Ok(Some(step))}
 let stage=publication.stage.as_mut().expect("original outgoing owns its staged batch");if !stage.message_complete{return Ok(None)}
 let refuse=VcsError::InverseRefused;
 let receipt=if stage.seed_owner.is_none(){let Some((owner,p))=store.log.dag.admit_original_seeds(grant.retained_grant()).map_err(refuse)?else{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))};stage.seed_owner=Some(owner);p}
 else if stage.seed_pending.is_some(){let Some(p)=store.log.dag.stage_original_seed(stage.seed_owner.as_ref().unwrap(),&mut stage.seed_pending,grant.retained_grant()).map_err(refuse)?else{return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))};if stage.seed_pending.is_none(){stage.seed_index+=1;}p}
 else if stage.seed_index<stage.edit.as_ref().expect("original outgoing retains its edit").mutation_meta.len(){
  let id=stage.edit.as_ref().unwrap().mutation_meta[stage.seed_index].mutation_id.as_ref().ok_or_else(||refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original outgoing operation lacks its canonical identity")))?;
  let copy=id.0.len().checked_add(size_of::<Option<MutationId>>()).ok_or_else(||refuse(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"original outgoing identity quote overflow")))?;
  let d=semio_framework_value::RetirementDemand{copy_bytes:copy,capacity_bytes:id.0.len(),depth:1,..Default::default()};if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),d){return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}
  stage.seed_pending=Some(MutationId(id.0.clone()));RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:d.capacity_bytes,..Default::default()}
 }else{let d=store.wire.original_outbox.append_demands().map_err(refuse)?;if d.capacity_bytes==0{return Ok(None)}match receiving.with_effect(grant.retained_grant(),STEP_WORK,|_,effect|store.wire.original_outbox.reserve_step(effect)).and_then(Option::transpose).map_err(refuse)?{Some(step)=>step,None=>return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}};
 Ok(Some(if receipt==Default::default(){ArtifactStoreOneItemAdvance::Blocked}else{ArtifactStoreOneItemAdvance::PreparationProgress(publication.progress(),receipt)}))
}
