//! 👶️ Converts exact encoded child sources through installed native decoders before the common private group ladder.
use super::*;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleFailure,plugin_grant_funds};
use semio_framework_value::{RetirementDemand,ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_plugin_decl_emission::{ChildEmit,child_emit_preparation::OwnedChildEmit};
use semio_plugin_decl_views::child_view::MemberKeyRef;
fn original_failure(detail:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,detail)}
fn original_header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn mutation_recipient_is_occupied<T>(mutations:&Vec<T>,pages:bool)->bool{!mutations.is_empty()||pages||(size_of::<T>()!=0&&mutations.capacity()!=0)}
fn release_empty_recipient<T>(recipient:&mut Vec<T>,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,ValueError>{
    if !recipient.is_empty()||recipient.capacity()==0{return Ok(None)}
    let released=recipient.capacity().checked_mul(size_of::<T>()).ok_or_else(||original_failure("original child recipient capacity overflow"))?;
    let demand=RetirementDemand{release_bytes:released,..original_header::<Vec<T>>()};
    if !plugin_grant_funds(demand,grant){return Ok(None)}
    drop(std::mem::take(recipient));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:released,..Default::default()}))
}
/// ⛽️ Bounded work of one child receiving turn: the nested receiver quotes its own ceiling inside the widened scope, so a ceiling near half the fuel can never be funded twice (see `nested_work_ceiling`); every receiver action spends a handful of units, so one turn still batches many actions and yields in bounded time.
const CHILD_RECEIVING_TURN_WORK:u64=262_144;
fn child_receiving_quote(cx:&StepContext<'_>,demand:RetirementDemand,work:u64)->Result<(semio_framework_value::RetainedCloneGrant,u64),ValueError>{
    let grant=cx.retained_grant();
    let mut quote=semio_framework_job::original_receiving_scope_quote(demand);
    quote.maximum_copy_bytes=quote.maximum_copy_bytes.max(grant.maximum_copy_bytes/2);
    semio_framework_value::invocation_extent(quote,work)
}
fn settled_original(cx:&mut StepContext<'_>,outcome:Option<semio_framework_job::OriginalNativeReceivingOutcome>,stepped:Option<Result<RetainedCloneProgress,ValueError>>)->Result<RetainedCloneProgress,OriginalTurnFailure>{
    let outcome=outcome.ok_or_else(||original_failure("original child receiving scope produced no outcome"))?;cx.settle_receiving_scope()?;let progress=outcome.retained_progress();
    if outcome.source_refusal.is_some()||outcome.call.is_err(){return Err(OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::NativeSource(outcome)))}
    Ok(stepped.ok_or_else(||original_failure("original child receiving scope lost its step result").with_retained_progress(progress))??)
}
fn retire_poll(cx:&mut StepContext<'_>,polled:Option<(semio_framework_value::OriginalRetirementPoll,u128)>)->Result<(),OriginalTurnFailure>{
    let Some((poll,performed))=polled else{return Ok(())};
    cx.consume_work(performed);
    let result=semio_plugin_ownership::bounded_ownership::plugin_settle_value(poll);let p=result.as_ref().map(|step|step.progress()).unwrap_or_else(|e|e.retained_progress());
    cx.consume_retained(p)?;result?;Ok(())
}

/// 🎟️ Whether a child receiving unit still fits into the turn: a fresh turn always tries, a partly spent one keeps the receiving scope and one step in reserve.
pub(super) fn child_receiving_unit_fits(spent:RetainedCloneProgress,remaining:RetainedCloneGrant,scope_items:usize)->bool{
    spent==RetainedCloneProgress::default()||remaining.maximum_items>scope_items.saturating_add(4)
}

/// 🧭️ An unfunded child receiving step leaves its owners in place and records the exact demand it waits on, so no operation parks silently.
fn unfunded(operation:u64,demand:RetirementDemand,grant:RetainedCloneGrant)->Result<(),PluginLifecycleFailure>{
    semio_plugin_retained_command_operation::typed_operation::note_publication_wait(operation,"the child receiving step demand exceeds the turn grant (copy bytes, capacity bytes, items)",[demand.copy_bytes as u64,demand.capacity_bytes as u64,grant.maximum_items as u64]);
    Ok(())
}
impl<'ctx,A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+'static,X:InstanceExtension> TypedCtx<'ctx,A,M,X>{
    /// 🧳️ Native parsing keeps the original child vectors and hands the resulting typed owners to the installed group pipeline.
    pub(super) async fn publish_mounted_typed_child_operation_unit(&mut self,mounted:&mut MountedTypedCommandFullOperation<A>,remaining:RetainedCloneGrant,cx:&mut StepContext<'_>)->Result<(),PluginLifecycleFailure>{
        if cx.should_yield(){return Ok(())}
        let mut pending=mounted.pending_child_publication.take().ok_or_else(||original_failure("mounted child receiving lost its original owner"))?;
        let (before,fuel)=(cx.retained_progress(),cx.fuel_remaining());
        let result=cx.with_retained_loan(remaining,|cx|self.advance_original_child_receiving(mounted,&mut pending,cx).map_err(OriginalTurnFailure::from)).map_err(PluginLifecycleFailure::from);
        if result.is_ok()&&cx.retained_progress()==before&&cx.fuel_remaining()==fuel&&semio_plugin_retained_command_operation::typed_operation::last_publication_wait(mounted.operation.operation.0).is_none(){semio_plugin_retained_command_operation::typed_operation::note_publication_wait(mounted.operation.operation.0,"the child receiving unit ran no funded step (reserved, receiver held, child index)",[u64::from(pending.native_reserved),u64::from(pending.native_receiver.is_some())|u64::from(pending.native_batch.is_some())<<1|u64::from(pending.native_wires.is_some())<<2,pending.native_child_index as u64]);}
        if pending.terminal_is_empty(){drop(pending);}else{mounted.pending_child_publication=Some(pending);}
        result
    }
    fn advance_original_child_receiving(&mut self,mounted:&mut MountedTypedCommandFullOperation<A>,pending:&mut PendingChildGroupPublication<A>,cx:&mut StepContext<'_>)->Result<(),PluginLifecycleFailure>{
        let grant=cx.retained_grant();
        if pending.phase==PendingChildGroupPublicationPhase::Closing{
            let d=pending.retirement_demands(grant.maximum_copy_bytes)?;
            if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
            if pending.requires_original_control(){cx.with_original_retirement(|cx|{let step=semio_plugin_ownership::bounded_ownership::plugin_controlled_effect_close::<PluginLifecycleFailure>(cx,grant,|effect,control|pending.close_step_controlled(effect,control))?;let p=step.progress();if p!=Default::default(){cx.consume_retained(p)?;}Ok(())})?;}else{let result=pending.close_step(cx,grant);let p=result.as_ref().ok().and_then(|step|step.progress()).unwrap_or_default();cx.consume_retained(p)?;cx.consume_fuel(p.copied_items as u64);result?;}
            return Ok(())
        }
        if pending.phase!=PendingChildGroupPublicationPhase::Ready{return Err(original_failure("encoded child source cannot reenter a committed publication").into())}
        if !pending.native_reserved{
            let count=pending.child_emits.len();if count==0||count>PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN{return Err(original_failure("encoded child source exceeds the native group member bound").into())}
            let d=RetirementDemand{capacity_bytes:count.checked_mul(size_of::<OwnedChildEmit>()).ok_or_else(||original_failure("native child source capacity overflow"))?,..original_header::<(Vec<OwnedChildEmit>,bool)>()};if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
            pending.native_children.try_reserve_exact(count).map_err(|_|original_failure("original typed child vector allocation failed"))?;pending.native_reserved=true;
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
        }
        if let Some(receiver)=pending.native_receiver.as_mut(){
            if pending.native_batch.is_some(){
                let d=if receiver.terminal_is_empty(){RetirementDemand{release_bytes:receiver.allocation_bytes(),depth:1,..Default::default()}}else{receiver.close_demands(grant.maximum_copy_bytes)?};if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
                if receiver.terminal_is_empty(){pending.native_receiver=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()})?;cx.consume_fuel(1);}else{cx.with_original_retirement(|cx|{let polled=cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|control|Ok(receiver.close_step(control,effect))))?;let polled=match polled{Some((result,performed))=>Some((result?,performed)),None=>None};retire_poll(cx,polled)})?;}
                return Ok(())
            }
            if receiver.ready(){let d=receiver.take_demands();if !plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}let quote=child_receiving_quote(cx,d,1)?;let mut out=None;let mut stepped=None;if !cx.with_native_receiving_quoted(&mut out,quote,|control,grant|{stepped=Some(receiver.take(&mut pending.native_batch,&mut pending.native_wires,control,grant).map(|step|step.progress()));Ok(())})?{return Ok(())}let p=settled_original(cx,out,stepped)?;cx.consume_fuel(p.copied_items as u64);return Ok(())}
            let d=receiver.demands(grant.maximum_copy_bytes)?;if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
            if receiver.settling(){cx.with_original_retirement(|cx|{let polled=cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|control|Ok(receiver.settle(control,effect))))?;let polled=match polled{Some((result,performed))=>Some((result?,performed)),None=>None};retire_poll(cx,polled)})?;}else{
                let maximum_work=semio_framework_value::nested_work_ceiling(cx.fuel_remaining(),CHILD_RECEIVING_TURN_WORK);
                let quote=child_receiving_quote(cx,d,maximum_work)?;
                let mut out=None;let mut stepped=None;let mut committed=0;
                if !cx.with_native_receiving_exact(&mut out,quote,|control,grant|{
                    let before=control.actual_work();
                    stepped=Some(match receiver.advance(control,maximum_work,grant){
                        semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneProgress::default()),
                        semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(|failure|{let progress=failure.progress;failure.primary.or(failure.quote_refusal).or(failure.allocation_refusal).unwrap_or_else(||original_failure("original child receiving failed without a cause")).with_retained_progress(progress)})
                    });
                    committed=control.actual_work().saturating_sub(before);Ok(())
                })?{return Ok(())}
                cx.consume_fuel(u64::try_from(committed).unwrap_or(u64::MAX));
                settled_original(cx,out,stepped)?;
            }
            return Ok(())
        }
        if pending.native_batch.is_some(){
            if pending.native_wires.is_some(){let d=original_header::<Vec<Vec<u8>>>();if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}let child=pending.child_emits.get_mut(pending.native_child_index).ok_or_else(||original_failure("original child wire metadata slot is absent"))?;if !child.ops.is_empty()||child.ops.capacity()!=0{return Err(original_failure("original child wire metadata slot is occupied").into())}child.ops=pending.native_wires.take().unwrap();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())}
            let d=original_header::<(ChildEmit,OwnedChildEmit,usize)>();if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
            let empty=ChildEmit{genesis:None,owner:String::new(),slot:String::new(),child_id:String::new(),ops:Vec::new(),op_schema:protocol::SchemaId(String::new()),labels:Vec::new()};
            let metadata=std::mem::replace(&mut pending.child_emits[pending.native_child_index],empty);pending.native_children.push(OwnedChildEmit::new(metadata,pending.native_batch.take().unwrap()));pending.native_child_index+=1;
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
        }
        if pending.native_child_index==pending.child_emits.len(){
            let d=original_header::<(Vec<A::Mutation>,Vec<OwnedChildEmit>,Option<protocol::TransactionRef>)>();if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
            let Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=mounted.publication.as_mut()else{return Err(original_failure("original child conversion lost its same emission recipient").into())};
            if emit.owned_child_emits.is_empty()&&emit.owned_child_emits.capacity()!=0{
                let released=emit.owned_child_emits.capacity().checked_mul(size_of::<OwnedChildEmit>()).ok_or_else(||original_failure("original child recipient capacity overflow"))?;
                let d=RetirementDemand{release_bytes:released,..original_header::<Vec<OwnedChildEmit>>()};
                let Some(progress)=release_empty_recipient(&mut emit.owned_child_emits,grant)?else{return unfunded(mounted.operation.operation.0,d,grant)};
                cx.consume_retained(progress)?;cx.consume_fuel(1);return Ok(())
            }
            if mutation_recipient_is_occupied(&emit.artifact_mutations,emit.artifact_mutation_pages.is_some()){return Err(original_failure("original child conversion mutation recipient is occupied").into())}
            if !emit.owned_child_emits.is_empty()||emit.owned_child_emits.capacity()!=0{return Err(original_failure("original child conversion owned recipient is occupied").into())}
            if emit.transaction.is_some(){return Err(original_failure("original child conversion transaction recipient is occupied").into())}
            emit.artifact_mutations=std::mem::take(&mut*pending.artifact_mutations);emit.owned_child_emits=std::mem::take(&mut pending.native_children);emit.transaction=pending.transaction.take();pending.begin_close();
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
        }
        let child=&mut pending.child_emits[pending.native_child_index];
        if pending.native_wires.is_none(){let d=original_header::<Vec<Vec<u8>>>();if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}pending.native_wires=Some(std::mem::take(&mut child.ops));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())}
        let member=self.child_composition.children.member(MemberKeyRef{owner:&child.owner,slot:&child.slot,child_id:&child.child_id}).ok_or_else(||original_failure("encoded child publication requires its exact live member; declared genesis uses typed child preparation"))?;
        let d=member.member.original_batch_receiving_demands()?;if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(d,grant){return unfunded(mounted.operation.operation.0,d,grant)}
        let quote=child_receiving_quote(cx,d,1)?;
        let mut out=None;let mut stepped=None;if !cx.with_native_receiving_quoted(&mut out,quote,|control,grant|{stepped=Some(member.member.admit_original_batch_receiving(&mut pending.native_wires,control,grant).map(|admitted|match admitted{Some((owner,p))=>{pending.native_receiver=Some(owner);p},None=>Default::default()}));Ok(())})?{return Ok(())}let p=settled_original(cx,out,stepped)?;cx.consume_fuel(p.copied_items as u64);Ok(())
    }
}

#[cfg(test)]
mod recipient_tests{
    use super::*;
    #[test]
    fn a_partly_spent_turn_keeps_a_reserve_for_the_receiving_scope(){
        let grant=|maximum_items|RetainedCloneGrant{maximum_items,maximum_copy_bytes:1,maximum_capacity_bytes:1,maximum_release_bytes:1,maximum_depth:1};
        let spent=RetainedCloneProgress{copied_items:63,..Default::default()};
        assert!(child_receiving_unit_fits(Default::default(),grant(1),2));
        for (items,fits) in [(1,false),(6,false),(7,true)]{assert_eq!(child_receiving_unit_fits(spent,grant(items),2),fits);}
    }
    #[test]
    fn empty_recipient_releases_only_with_a_complete_original_grant(){
        let mut recipient=Vec::<u64>::with_capacity(3);let capacity=recipient.capacity();let released=capacity*size_of::<u64>();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<Vec<u64>>(),maximum_capacity_bytes:0,maximum_release_bytes:released,maximum_depth:1};let pointer=recipient.as_ptr();
        for short in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant},RetainedCloneGrant{maximum_release_bytes:released-1,..grant}]{assert!(release_empty_recipient(&mut recipient,short).unwrap().is_none());assert_eq!(recipient.capacity(),capacity);assert_eq!(recipient.as_ptr(),pointer);}
        let progress=release_empty_recipient(&mut recipient,grant).unwrap().unwrap();assert_eq!(progress,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<u64>>(),released_bytes:released,..Default::default()});assert_eq!(recipient.capacity(),0);
        let mut occupied=vec![7u64];let pointer=occupied.as_ptr();assert!(release_empty_recipient(&mut occupied,grant).unwrap().is_none());assert_eq!(occupied,[7]);assert_eq!(occupied.as_ptr(),pointer);
    }
}
