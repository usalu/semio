//! 🏆️ Staged `child-group` members of the `instance-typed-ops` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! 🪆️ Private child group publication.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_child::ChildContentRetirement;
use semio_plugin_decl_emission::Emit;
use store::{MemberFactory, ReferenceSpaceMember};
use semio_plugin_composition_publication::group::private_publication_group::owner::PrivateChildGroupSource;
use semio_plugin_composition_publication::group::private_publication_group::owner::PrivateChildPublicationGroup;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::RetirementDemand;
use semio_framework_value::ValueError;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_framework::FaultFrom;
use semio_framework::ActionKind;
use semio_plugin_decl_app::tool_contract::{ArtifactBoundedToolFault, ArtifactToolCompletionValue, TypedOperationResultLane};
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_publication_mounted::mounted_child_group_receipt_group::command::CommandAppendRefusal;
use semio_plugin_composition_publication::ComposedGestureResult;
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation;
use store::Mutation;
use protocol::OpText;
use semio_plugin_composition_publication::group::private_publication_group::owner::PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use crate::typed_bundle::TypedCtx;
use semio_plugin_job::TypedOperationResultPage;
use semio_ui_contract::*;
use semio_plugin_publication_mounted::mounted_child_group_identity::MountedChildGroupIdentitySource;
use semio_plugin_decl_views::child_view::ChildContentRetainers;
use semio_plugin_publication_mounted::mounted_child_group_receipt_group;
use semio_os_kernel as store;
use semio_plugin_publication_mounted::mounted_child_group_receipt_group::receipt_members::MountedGroupMemberReceipts;
use semio_plugin_publication_mounted::mounted_child_group_receipt_group::command::entry::MountedCommandEntry;
use semio_plugin_publication_mounted::mounted_child_group_receipt_group::command::entry::MountedCommandEntrySource;
use semio_plugin_instance_docs::docs_instance_root::typed_operation_document_is_fresh;

/// 🎟️ Quotes one child publication step within the live turn and receiving scope setup.
fn child_publication_receiving_quote(
    requested: RetainedCloneGrant,
    live: RetainedCloneGrant,
    (scope_items, scope_copy, scope_work): (usize, usize, u64),
    fuel: u64,
) -> (RetainedCloneGrant, u64) {
    let grant = requested.restricted_by(live);
    let quote = RetainedCloneGrant {
        maximum_items: grant.maximum_items.min(live.maximum_items.saturating_sub(scope_items)).min(1),
        maximum_copy_bytes: grant.maximum_copy_bytes.min(live.maximum_copy_bytes.saturating_sub(scope_copy)),
        ..grant
    };
    (quote, fuel.div_ceil(2).min(fuel.saturating_sub(scope_work)))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

impl<'ctx, A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+'static, X: InstanceExtension> TypedCtx<'ctx, A, M, X> {
    fn advance_private_child_group(&mut self,mounted:&mut MountedTypedCommandFullOperation<A>,cx:&mut semio_framework_job::StepContext<'_>,loan:RetainedCloneGrant)->Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        use semio_plugin_ownership::bounded_ownership::{original_lifecycle_delta, original_lifecycle_net_after, original_lifecycle_step};
        if self.child_composition.private_child_groups.get(mounted.operation.operation.0).is_some_and(|owner|owner.phase>=9){return Ok(RetainedCloneStep::Complete(Default::default()))}
        let step=cx.with_retained_loan(loan, |cx| original_lifecycle_step(cx,loan,RetirementDemand{depth:1,..Default::default()},|same,grant|{
            let before=same.retained_progress();
            let reserved=same.reserved_return_progress();
            let progress=self.advance_private_child_group_granted(mounted,same,grant)?.progress();
            let after=original_lifecycle_net_after(same.retained_progress(),reserved,same.reserved_return_progress());
            let posted=original_lifecycle_delta(before,after)?;
            let whole=RetainedCloneProgress{
                copied_items:progress.copied_items.max(posted.copied_items),
                copied_bytes:progress.copied_bytes.max(posted.copied_bytes),
                retained_capacity_bytes:progress.retained_capacity_bytes.max(posted.retained_capacity_bytes),
                released_bytes:progress.released_bytes.max(posted.released_bytes),
            };
            Ok((PluginLifecycleStep::Progress(whole),false))
        }).map_err(Into::into))?;
        let ready=self.child_composition.private_child_groups.get(mounted.operation.operation.0).is_some_and(|owner|owner.phase>=9);
        Ok(if ready{RetainedCloneStep::Complete(step.progress().unwrap_or_default())}else{RetainedCloneStep::Progress(step.progress().unwrap_or_default())})
    }

    fn advance_private_child_group_granted(&mut self,mounted:&mut MountedTypedCommandFullOperation<A>,cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        use semio_framework_value::retained_clone::{RetainedCloneProgress,RetainedCloneStep};
        let step=(||->Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let operation=mounted.operation.operation.0;
        let kind=self.tools.declared_dispatch_kind(&*self.host_events, &mounted.verb).unwrap_or(ActionKind::Mutation);
        let publishing=self.child_composition.private_child_groups.get(operation).and_then(|owner|owner.publication.as_ref()).is_some_and(|group|group.openings_ready()&&!group.publications_ready());
        if publishing{
            let before=cx.retained_progress();
            if !self.child_composition.reclaim_child_snapshot_read_returns(cx)?||cx.retained_progress()!=before{return Ok(RetainedCloneStep::Progress(Default::default()));}
        }
        let owner=self.child_composition.private_child_groups.get_mut(operation).ok_or_else(||plugin_sdk_fault("mounted publication lost its original admitted group frame"))?;
        if owner.closing{return Err(plugin_sdk_fault("mounted private publication requires bounded retirement after cancellation").into());}
        if owner.phase>=9{return Ok(RetainedCloneStep::Complete(Default::default()));}
        let structural=||RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()});
        let error=semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from;
        if owner.phase==0{
            if owner.identity.ready(){*owner.group_id=owner.identity.take_ready(grant);owner.phase=1;return Ok(structural());}
            let source=MountedChildGroupIdentitySource{parent:&self.stores.store.envelope().id,actor:&mounted.meta.actor,revision:mounted.canonical_revision,instance:mounted.meta.instance_id,operation};
            return owner.identity.advance(source,grant).map_err(error);
        }
        if owner.phase==1{
            if owner.parent_issuer.ready(){owner.parent_handle=owner.parent_issuer.take(grant);owner.parent_issuer_closed=true;owner.phase=2;return Ok(structural());}
            return owner.parent_issuer.advance(&self.stores.store.envelope().id,grant).map_err(error);
        }
        if owner.phase==2{
            let _birth=A::owned_mutation_batch_birth_bytes().ok_or_else(||plugin_sdk_fault("owned child publication requires the parent app's exact retained mutation factory"))?;
            
            let Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=mounted.publication.as_mut()else{return Err(plugin_sdk_fault("mounted group lost its original typed emission").into());};
            if emit.artifact_mutation_pages.is_some() { return Err(plugin_sdk_fault("paged document mutations require their local mounted edit owner").into()); }
            owner.parent_touched=!emit.artifact_mutations.is_empty();
            let mut original=Some(std::mem::take(&mut emit.artifact_mutations));
            match A::admit_owned_mutation_batch(&mut original,grant){
                Ok(Some((batch,progress)))=>{assert!(original.is_none(),"admitted parent batch owns its original vector");*owner.parent_batch=Some(batch);owner.phase=3;return Ok(RetainedCloneStep::Progress(progress));},
                Ok(None)=>{emit.artifact_mutations=original.take().expect("refused parent birth retains its exact original vector");return Ok(RetainedCloneStep::Progress(Default::default()));},
                Err(reason)=>{emit.artifact_mutations=original.take().expect("rejected parent birth retains its exact original vector");return Err(error(reason));}
            }
        }
        if owner.phase==3{
            let Some(ArtifactToolCompletionValue::Emit(Ok(emit),_))=mounted.publication.as_mut()else{return Err(plugin_sdk_fault("mounted group lost its original typed emission").into());};
            if emit.owned_child_emits.is_empty()||emit.owned_child_emits.len()>PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN{return Err(plugin_sdk_fault("mounted group exceeds its original declared child admission").into());}
            let source=PrivateChildGroupSource{origins:None,parent:owner.parent_batch.take().unwrap(),parent_touched:owner.parent_touched,children:std::mem::take(&mut emit.owned_child_emits),transaction:emit.transaction.take(),group_id:owner.group_id.take().unwrap()};
            match PrivateChildPublicationGroup::try_new(source){Ok(group)=>{*owner.publication=Some(group);owner.phase=4;return Ok(structural());},Err(source)=>{*owner.parent_batch=Some(source.parent);*owner.group_id=Some(source.group_id);emit.owned_child_emits=source.children;emit.transaction=source.transaction;return Err(plugin_sdk_fault("mounted private group refused its exact original child source").into());}}
        }
        let group=owner.publication.as_mut().expect("admitted private publication retains its original group");
        if !group.inputs_ready(){let envelope=self.stores.store.envelope();let dialect=envelope.dialect.as_ref().ok_or_else(||plugin_sdk_fault("private group requires its parent's original declared dialect"))?;let _capacity=group.next_input_capacity_byte_demand(&self.child_composition.children,&envelope.id,dialect,&mounted.meta.actor).map_err(error)?;let now=cx.now_us().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"private child source requires the incoming caller clock"))?;return semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|group.advance_inputs(&self.child_composition.children,&envelope.id,dialect,&mounted.meta.actor,mounted.operation.operation,mounted.operation.generation,owner.expires_at_us,now,effect)).map_err(error);}
        if !group.openings_ready(){
            let grant=RetainedCloneGrant{maximum_items:cx.retained_grant().maximum_items,..grant};let demand=group.next_open_retirement_demands(grant.maximum_copy_bytes)?;let birth=group.next_open_birth_demand()?;if demand.depth>grant.maximum_depth||birth.depth>grant.maximum_depth{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"private member opening exceeds its original caller depth").into())}return group.advance_openings(cx,grant);
        }
        if owner.receipts.is_none(){let birth=MountedGroupMemberReceipts::frame_birth_bytes();if grant.maximum_capacity_bytes<birth{return Ok(RetainedCloneStep::Progress(Default::default()))}let receipts=MountedGroupMemberReceipts::new(group,&mounted.meta.actor,owner.parent_handle.unwrap()).map_err(error)?;*owner.receipts=Some(Box::new(receipts));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:grant.maximum_items,retained_capacity_bytes:birth,..Default::default()}));}
        let receipts=owner.receipts.as_mut().unwrap();
        if let Some(index)=receipts.receipt_index(){if group.prepared_publication(index).is_some()||group.genesis_only(index){let _capacity=receipts.next_capacity_byte_demand(group,&mounted.meta.actor).map_err(error)?;let _release=receipts.next_release_byte_demand(group,&mounted.meta.actor).map_err(error)?;return semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|receipts.advance_receipt(group,&self.child_composition.children,&mounted.meta.actor,effect)).map_err(error);}}
        if !group.publications_ready() {
            group.next_publication_capacity_byte_demand(&*self.stores.store, &self.child_composition.children)?;
            let headroom = if cx.original_receiving_scope_held() {
                (0, 0, 0)
            } else {
                semio_framework_job::original_receiving_scope_headroom()
            };
            let (quote, work) = child_publication_receiving_quote(
                grant, cx.retained_grant(), headroom, cx.fuel_remaining(),
            );
            if quote.maximum_items == 0 || quote.maximum_depth == 0 || work == 0 {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let mut scope = None;
            let mut stepped = None;
            let mut work_refusal = None;
            if !cx.with_native_receiving_adaptive_work(&mut scope, (quote, work), &mut work_refusal, |receiving, issued, _| {
                let funded = quote.restricted_by(issued);
                let result = group.advance_publications(
                    &mut *self.stores.store, &mut self.child_composition.children,
                    mounted.operation.operation, funded.maximum_copy_bytes, funded, receiving,
                );
                stepped = Some((funded, result));
                Ok(())
            })? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let scope = scope.ok_or_else(|| ValueError::invariant("original receiving scope vanished"))?;
            let (funded, result) = stepped.ok_or_else(|| ValueError::invariant("original receiving step did not run"))?;
            let progress = match &result {
                Ok(step) => step.progress(),
                Err(fault) => fault.retained_progress(),
            };
            let receipt = cx.consume_receiving_retained(funded, progress);
            if scope.source_refusal.is_some() || scope.call.is_err() {
                let mut failure = semio_framework_job::OriginalTurnFailure::from(
                    semio_framework_job::OriginalTurnPrimary::NativeSource(scope),
                );
                failure.receipt_refusal = receipt.err();
                return Err(failure.into());
            }
            receipt?;
            return result.map_err(Into::into);
        }
        if !group.projection_ready(){return group.advance_projection(&*self.stores.store,grant).map_err(Into::into);}
        if !group.entries_ready(){return group.advance_entries(&mut self.child_composition.children,&self.child_composition.child_content_root,grant).map_err(Into::into);}
        let step=group.close_displaced_view_step(&self.child_composition.child_content_root,grant)?;semio_framework_value::retained_clone::admit_retained_clone_progress(grant,step.progress(),"mounted private displaced view")?;if step.progress()!=Default::default()||!matches!(step,RetainedCloneStep::Complete(_)){return Ok(RetainedCloneStep::Progress(step.progress()));}
        let graph=self.child_composition.composition.ownership_graph_mut();if !group.ready(graph){let demand=group.next_graph_demands(graph,&self.child_composition.children)?;if demand.copy_bytes>4096{return Err(plugin_sdk_fault("mounted graph source words exceed the admitted per-turn work frontier").into());}return group.advance_graph(graph,&self.child_composition.children,grant).map_err(Into::into);}
        if !receipts.final_ready(){let _capacity=receipts.next_final_capacity_byte_demand(group.group_id()).map_err(error)?;let _release=receipts.next_final_release_byte_demand();return receipts.advance_final(group.group_id(),grant).map_err(error);}
        if receipts.final_mutation_count()>0{
            if owner.witness.is_none(){let size=std::mem::size_of::<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>();let copy=size+std::mem::size_of::<Option<Box<semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness>>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<size{return Ok(RetainedCloneStep::Progress(Default::default()))}*owner.witness=Some(Box::new(semio_plugin_publication_mounted::provisional_witness::ProvisionalCommitWitness::new()));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:size,..Default::default()}));}
            let witness=owner.witness.as_mut().unwrap();
            if owner.witness_cursor<receipts.final_mutation_count(){let mutation=receipts.final_mutation_id(owner.witness_cursor).ok_or_else(||plugin_sdk_fault("mounted group lost its original mutation identity before its witness record"))?;let step=witness.capture_step(&self.stores.store.envelope().id,&mounted.meta.actor,mutation,grant).map_err(error)?;if matches!(step,RetainedCloneStep::Complete(_)){owner.witness_cursor+=1;}return Ok(RetainedCloneStep::Progress(step.progress()));}
            if !witness.ready_to_commit(){return semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|witness.prepare_step(operation,mounted.admission_generation,effect)).map_err(error);}
        }
        let label=self.tools.registry.get(&mounted.verb).map(|definition|&definition.label).or_else(||self.tools.registry.get_command(&mounted.verb).map(|definition|&definition.label));
        let source=MountedCommandEntrySource{action_id:&mounted.verb,label,captured_millis:owner.captured_millis,kind,count:1,parent_touched:group.parent_touched(),child_edit_count:group.child_edit_count()};
        if owner.command.is_none(){owner.command=Some(MountedCommandEntry::new(source).map_err(|_|plugin_sdk_fault("mounted command entry refused its original timestamp authority"))?);return Ok(structural());}
        let command=owner.command.as_mut().unwrap();if !command.ready(){let _capacity=command.next_capacity_byte_demand(source).map_err(|_|plugin_sdk_fault("mounted command entry source changed before prestage"))?;return command.advance(source,grant).map_err(|_|semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from(plugin_sdk_fault("mounted command entry lost its original borrowed label source")));}
        if owner.append.is_none(){owner.append=Some(self.history.command_log.prepare_append().map_err(|_|plugin_sdk_fault("mounted command history refused its next original page"))?);return Ok(structural());}
        let append=owner.append.as_mut().unwrap();match self.history.command_log.validate_append(append){Ok(())=>{},Err(mounted_child_group_receipt_group::CommandAppendRefusal::Unfunded)=>{return Ok(append.admit_step(grant));},Err(mounted_child_group_receipt_group::CommandAppendRefusal::Stale)=>{let step=append.close_step(grant);owner.append=None;return Ok(step);},Err(_)=>return Err(plugin_sdk_fault("mounted command append lost its exact original history authority").into())}
        owner.phase=9;Ok(RetainedCloneStep::Complete(Default::default()))
        })()?;
        let ready=self.child_composition.private_child_groups.get(mounted.operation.operation.0).is_some_and(|owner|owner.phase>=9);
        Ok(if ready{step}else{RetainedCloneStep::Progress(step.progress())})
    }

    pub async fn publish_mounted_owned_child_operation_unit(&mut self,mounted:&mut MountedTypedCommandFullOperation<A>,cx:&mut semio_framework_job::StepContext<'_>,remaining:RetainedCloneGrant)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let operation=mounted.owned_child_group.ok_or_else(||plugin_sdk_fault("mounted private publication lost its exact operation identity"))?;
        let Some(owner)=self.child_composition.private_child_groups.get(operation)else{mounted.owned_child_group=None;return Ok(());};
        let lease=mounted.cancellation_lease.as_ref().ok_or_else(||plugin_sdk_fault("mounted private publication requires its original cancellation lease"))?;
        let cancelled=lease.token.is_cancelled_now()||lease.publication_claim.is_cancelled()||lease.handle.publication_scope.is_cancelled()||lease.document_claim.as_ref().is_some_and(|claim|claim.is_cancelled());
        if cancelled||(owner.closing&&!mounted.owned_child_result_pending)||(mounted.owned_child_committed&&!mounted.owned_child_result_pending){
            let close = self.mounted_policy.close.restricted_by(remaining);
            let grant=semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx,close);
            let demand=self.child_composition.private_child_group_operation_close_demands(operation, grant.maximum_copy_bytes)?;
            if !semio_plugin_ownership::bounded_ownership::plugin_grant_funds(demand,grant){return Ok(());}
            let progressed = cx.with_retained_loan(close, |cx| {
                self.child_composition.close_private_child_group_operation_step(&mut *self.stores, operation, cx, grant)
                    .map(|step| step.progress() != RetainedCloneProgress::default()).map_err(Into::into)
            })?;
            if progressed { mounted.publication_progress = mounted.publication_progress.saturating_add(1); }
            if self.child_composition.private_child_groups.get(operation).is_none(){mounted.owned_child_group=None;if !mounted.owned_child_committed{mounted.reject_cancelled_publication()?;}}
            return Ok(());
        }
        if mounted.owned_child_committed{return Ok(());}
        let Some(_permit)=lease.try_claim_publication()else{return Ok(());};
        let captured=mounted.captured_child_content.as_ref().ok_or_else(||plugin_sdk_fault("mounted child group lost its captured immutable child frontier"))?;
        let fresh=typed_operation_document_is_fresh(&mounted.operation,mounted.canonical_revision,self.stores.store.content_revision_now(),self.stores.store.generation_now())&&mounted.captured_child_content_generation==self.child_composition.child_content_generation&&captured.identity_digest()==self.child_composition.child_content_root.identity_digest();
        if !fresh{let fault=plugin_sdk_fault("mounted private group rejected its stale original parent or child frontier");self.child_composition.private_child_groups.get_mut(operation).unwrap().closing=true;mounted.terminal_fault=Some(ArtifactBoundedToolFault::from_fault(&fault));lease.cancel();return Err(fault.into());}
        let step=match self.advance_private_child_group(mounted,cx,remaining){Ok(step)=>step,Err(failure)=>{self.child_composition.private_child_groups.get_mut(operation).unwrap().closing=true;mounted.cancellation_lease.as_ref().unwrap().cancel();return Err(failure);}};
        if step.progress()!=Default::default(){mounted.publication_progress=mounted.publication_progress.saturating_add(1);}
        if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(());}
        if cx.should_yield()||!ComposedGestureResult::publication_ready(mounted.retain_composed_result,self.tools.typed_composed_outbox.can_push()){return Ok(());}
        let grant=semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx,remaining);if grant.maximum_items==0||grant.maximum_depth==0{return Ok(())}
        let generation=self.child_composition.child_content_generation.checked_add(1).ok_or_else(||plugin_sdk_fault("private child frontier generation exhausted"))?;
        if !self.child_composition.child_content_root.is_empty()&&!self.child_composition.child_content_retirements.can_insert(generation){return Ok(());}
        let sequence=self.history.next_command_seq.checked_add(1).ok_or_else(||plugin_sdk_fault("private command history sequence exhausted"))?;
        let log_generation=self.history.log_generation.checked_add(1).ok_or_else(||plugin_sdk_fault("private command history generation exhausted"))?;
        let picker=self.media.original_picker.as_ref().is_some_and(|owner|owner.mount_id==Some(mounted.operation.operation)&&owner.source.matches(cx));
        let coordination=std::mem::size_of::<Option<semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationPagePlan>>()+7*std::mem::size_of::<bool>()+3*std::mem::size_of::<u64>()+2*std::mem::size_of::<[u8;32]>()+if picker{std::mem::size_of_val(&self.media.original_picker.as_ref().unwrap().committed)}else{0};
        if grant.maximum_copy_bytes<coordination{return Ok(())}
        let owner=self.child_composition.private_child_groups.get_mut(operation).unwrap();
        let append=owner.append.as_mut().unwrap();if self.history.command_log.validate_append(append).is_err(){owner.phase=8;return Ok(());}
        let group=owner.publication.as_mut().unwrap();let graph=self.child_composition.composition.ownership_graph_mut();if !group.ready(graph){return Ok(());}
        if owner.witness.as_ref().is_some_and(|witness|!witness.ready_to_commit()){return Ok(());}
        if owner.output.is_none(){*owner.output=owner.receipts.as_mut().unwrap().take_final(grant);}
        let output=owner.output.as_mut().ok_or_else(||plugin_sdk_fault("preborn private receipt refused its exact original handoff"))?;
        if owner.record.is_none(){*owner.record=owner.command.as_mut().unwrap().take(&mut output.command_edit_id,&mut output.command_child_edit_ids,sequence,grant);}
        owner.record.as_mut().ok_or_else(||plugin_sdk_fault("preborn private command row refused its original receipt cardinality"))?.seq=sequence;
        let Some(next)=group.commit(&mut *self.stores.store,&mut self.child_composition.children,graph,store::os_store::one_item::ArtifactStoreOneItemGrant{maximum_items:grant.maximum_items,maximum_copy_bytes:grant.maximum_copy_bytes,maximum_capacity_bytes:grant.maximum_capacity_bytes,maximum_release_bytes:grant.maximum_release_bytes,maximum_depth:grant.maximum_depth})?else{return Ok(());};
        if let Some(witness)=owner.witness.as_mut(){assert!(matches!(witness.commit_step(grant),RetainedCloneStep::Complete(_)),"funded private commit retains its exact witness publication");}
        let previous=std::mem::replace(&mut*self.child_composition.child_content_root,next);if !previous.is_empty(){self.child_composition.child_content_retirements.insert_admitted(generation,ChildContentRetirement::new(previous,false));}
        self.child_composition.child_content_generation=generation;
        self.history.command_log.commit_append(append,&mut owner.record).expect("common private decision retains the validated original command prefix");self.history.next_command_seq=sequence;self.history.log_generation=log_generation;*owner.displaced_shell_redo=std::mem::take(&mut self.history.shell_redo);
        let output=owner.output.take().unwrap();if mounted.retain_composed_result{self.tools.typed_composed_outbox.push(ComposedGestureResult{operation,mutations:output.mutations,inverse_group:output.inverse_group}).unwrap_or_else(|_|unreachable!("validated fixed private receiver retains its exact original free slot"));}
        if picker{self.media.original_picker.as_mut().unwrap().mark_committed(mounted.operation.operation.0,u64::from_be_bytes(self.stores.store.content_revision_now()[..8].try_into().expect("revision lane width")));}
        mounted.committed_witness=owner.witness.take();owner.closing=true;mounted.owned_child_committed=true;mounted.owned_child_result_pending=true;mounted.command_logged=true;mounted.published_artifact=true;mounted.artifact_generation=self.stores.store.generation_now();mounted.canonical_revision=self.stores.store.content_revision_now();mounted.operation.base_revision=semio_framework_job::RevisionId(u64::from_be_bytes(mounted.canonical_revision[..8].try_into().unwrap()));mounted.operation.generation=semio_framework_job::Generation(mounted.artifact_generation);mounted.page_publication.plan=Some(semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationPagePlan{token:mounted.next_token(),intent:semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationPageIntent::Raw{lane:TypedOperationResultLane::Child,reason:semio_plugin_retained_command_operation::typed_operation::pending_result_page::PublicationRawReason::Empty}});cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:coordination,..Default::default()})?;cx.consume_fuel(1);
        let members=self.child_composition.private_child_groups.get(operation).and_then(|owner|owner.publication.as_ref()).map(|group|group.member_shares()).unwrap_or_default();
        if let Err(error)=self.child_composition.publish_member_events(&mut *self.stores,members).await{
            semio_plugin_reactor_app::debug_runtime_line(format_args!("[plugin-runtime] composed member events not recorded: {}",error.message));
        }
        if let Some(publication)=self.child_composition.private_child_groups.get_mut(operation).and_then(|owner|owner.publication.as_mut()).and_then(|group|group.parent_publication_mut()){
            if let Err(error)=store::announce_member_publication(&mut *self.stores.store,publication).await{
                semio_plugin_reactor_app::debug_runtime_line(format_args!("[plugin-runtime] group announcement stays queued: {error}"));
            }
        }
        let _queued=self.stores.store.flush_outbound().await;
        Ok(())
    }
}
