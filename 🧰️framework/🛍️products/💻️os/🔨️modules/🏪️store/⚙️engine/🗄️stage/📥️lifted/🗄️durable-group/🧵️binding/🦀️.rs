//! 🧵️ Original member candidates retain their actual issuers through planning, transfer and cancellation.
use super::*;
use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,RetainedCloneProgress,FactoryAuthority,OriginalRetirementPoll,OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkPoll};

/// 🏭️ Drives the selected original authority retirement under its actual Source action.
pub struct BindingAuthorityProducer;
impl semio_framework_value::retained_clone::OriginalEffectProducer for BindingAuthorityProducer {
    type Output=semio_framework_value::RetainedCloneStep;
    type Failure=OriginalRetirementFailure;
    type Context<'turn,'source>=(&'turn mut (dyn semio_framework_value::ErasedSnapshotRetirement+'static),usize,semio_framework_value::retained_clone::OriginalSourceTurnIdentity) where 'source:'turn;
    fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{Ok(())}
    fn source_turn<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity> where 'source:'turn{Some(context.2)}
    fn receive<'reply,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,ValueError> where 'source:'turn{context.0.close_into(context.1,effect,reply)}
    fn recover<'reply,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,ValueError> where 'source:'turn{context.0.recover_close_into(context.1,effect,reply)}
}

/// 🧳️ Retains the selected authority action and both original receiving settlements.
#[derive(Default)]
pub struct BindingAuthorityTurn {
    authority:Option<semio_framework_value::retained_clone::OriginalEffectAuthority<BindingAuthorityProducer>>,
    effect:semio_framework_value::native_decoding::NativeReceivingEffect<OriginalRetirementFailure>,
    metadata:semio_framework_value::native_decoding::NativeReceivingEffect<ValueError>,
    outcome:Option<semio_framework_value::native_decoding::NativeReceivingEffectOutcome<OriginalRetirementFailure>>,
    failure:Option<semio_framework_value::native_decoding::NativeReceivingEffectFailure<ValueError>>,
    pending:Option<(RetirementDemand,u64,usize)>,
    metadata_quote:Option<(RetirementDemand,u64)>,
    metadata_action:u8,
    reported:bool,
    refused:bool,
}
impl BindingAuthorityTurn {
    /// 🧺️ Reports whether no original action or refusal remains owned.
    pub fn empty(&self)->bool{self.authority.is_none()&&self.effect.has_no_retained_custody()&&self.metadata.has_no_retained_custody()&&self.outcome.is_none()&&self.failure.is_none()&&self.pending.is_none()&&self.metadata_quote.is_none()&&self.metadata_action==0&&!self.reported&&!self.refused}
    /// 👁️ Reports a settled child still retained for its separately paid transfer.
    pub fn child_ready(&self)->bool{self.effect.transfer_ready()&&self.reported}
    /// 🔬️ Describes the retained receiving frontier for cancellation diagnostics.
    pub fn witness(&self)->String{format!("effect={:?} allocation={:?} metadata={:?} pending={:?} meta={}/ {:?} reported={} refused={}",self.effect.phase(),self.effect.allocation_progress().map(|state|(state.phase(),state.outcome().actual)),self.metadata.phase(),self.pending,self.metadata_action,self.metadata_quote,self.reported,self.refused)}
    /// 🧵️ Advances one selected authority turn without replacing its original Source or reply.
    pub fn advance(&mut self,owner:&mut (dyn semio_framework_value::ErasedSnapshotRetirement+'static),grant:RetainedCloneGrant,receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,ValueRefusalKind};
        use semio_framework_value::native_decoding::{NativeReceivingEffectPoll,NativeReceivingEffectState};
        use semio_framework_value::retained_clone::{OriginalEffectAuthority,OriginalEffectReply,retained_clone_grant_admits};
        let refused=||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"binding authority retains its original receiving refusal");
        if self.refused{return Err(refused())}
        if self.metadata_action==0 {
            if self.authority.is_none(){self.metadata_action=1}
            else if self.effect.transfer_ready()&&self.reported{self.metadata_action=2}
            else if self.effect.has_no_retained_custody()&&self.pending.is_none()&&owner.terminal_is_empty(){self.metadata_action=3}
        }
        if self.metadata_action!=0 {
            let action=self.metadata_action;
            let (demand,work)=if let Some(quote)=self.metadata_quote{quote}else{let demand=match action {
                1|3=>RetirementDemand{copy_bytes:size_of::<Option<OriginalEffectAuthority<BindingAuthorityProducer>>>(),depth:1,..Default::default()},
                2=>{let mut demand=self.effect.transfer_demand()?;if self.effect.resident_success_step().is_some(){demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<semio_framework_value::native_decoding::NativeReceivingEffectOutcome<OriginalRetirementFailure>>>()+size_of::<Option<(RetirementDemand,u64,usize)>>()+size_of::<bool>()).ok_or_else(||ValueError::invariant("binding transfer extent overflow"))?;}demand},
                _=>return Err(ValueError::invariant("unknown binding authority metadata action")),
            };let work=if action==2&&self.effect.resident_success_step().is_some(){2}else{1};self.metadata_quote=Some((demand,work));(demand,work)};
            if self.metadata.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&!retained_clone_grant_admits(grant,demand){return Ok(None)}
            let (metadata,authority,effect,outcome,pending,reported)=(&mut self.metadata,&mut self.authority,&mut self.effect,&mut self.outcome,&mut self.pending,&mut self.reported);
            let poll=receiving.receive_effect(demand,work,metadata,|_,loan|{
                let result=(||->Result<RetainedCloneStep,ValueError>{
                    if action==2 {
                        let success=effect.resident_success_step().is_some();let mut reply=None;
                        drop(effect.transfer_into(outcome,loan,OriginalEffectReply::<RetainedCloneStep,ValueError>::borrow(&mut reply)?)?);
                        let step=reply.ok_or_else(||ValueError::invariant("binding authority transfer omitted reply"))??;
                        if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(step)}
                        if success{if outcome.as_ref().is_none_or(|value|value.result.is_err())||!loan.performed(1)?{return Err(ValueError::invariant("binding authority success transfer changed"))}outcome.take();*pending=None;*reported=false;}
                    }else{
                        if action==3&&authority.as_ref().is_none_or(|owner|owner.has_pending_action()){return Err(ValueError::invariant("binding authority producer still active"))}
                        if !loan.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                        if action==1{*authority=Some(OriginalEffectAuthority::new(BindingAuthorityProducer));}else{let original=authority.take().ok_or_else(||ValueError::invariant("binding authority producer absent"))?;if let Err(original)=original.into_producer(){*authority=Some(original);return Err(ValueError::invariant("binding authority producer still active"))}}
                    }
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
                })();RetainedWorkOutcome{result,work:loan.performed_work()}
            })?;
            return match poll{NativeReceivingEffectPoll::Pending{..}=>Ok(None),NativeReceivingEffectPoll::Complete(turn)=>{self.metadata_action=0;self.metadata_quote=None;match turn.result{Ok(step)=>{if self.outcome.as_ref().is_some_and(|value|value.result.is_err()){self.refused=true;Err(refused().with_retained_progress(step.progress()))}else{Ok(Some(step.progress()))}},Err(failure)=>{let progress=failure.retained_progress();self.failure=Some(failure);self.refused=true;Err(refused().with_retained_progress(progress))}}}};
        }
        if self.effect.transfer_ready(){if !self.reported{self.reported=true;return Ok(self.effect.settled_progress())}return Ok(None)}
        let (demand,work,body)=match self.pending{Some(pending)=>pending,None=>{let body=grant.maximum_copy_bytes;let demand=owner.next_demand(body)?;let work=owner.next_computational_work(body)?;if !retained_clone_grant_admits(grant,demand){return Ok(None)}let selected=(demand,work,body);self.pending=Some(selected);selected}};
        let authority=self.authority.as_mut().ok_or_else(||ValueError::invariant("binding authority producer absent"))?;
        let state=receiving.receive_original_effect_retained_with(demand,work,&mut self.effect,authority,|_,effect,authority,action|{
            let source=effect.work_source_turn().ok_or_else(||ValueError::invariant("binding retirement requires its original Source"))?;
            authority.drive(&mut (owner,body,source),effect,action)
        })?;
        match state{NativeReceivingEffectState::Pending{..}=>Ok(None),NativeReceivingEffectState::Ready{..}=>{self.reported=true;Ok(self.effect.settled_progress())}}
    }
}

/// 🧾️ A pending poll keeps its owner and reports no copied progress; a complete poll settles to its step progress.
fn settled(poll:OriginalRetirementPoll)->Result<RetainedCloneProgress,semio_framework_value::ValueError>{match poll{RetainedWorkPoll::Pending{..}=>Ok(Default::default()),RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(OriginalRetirementFailure::into_value_error)}}

fn permits(grant:RetainedCloneGrant,copy:usize,capacity:usize,release:usize)->bool{grant.maximum_items!=0&&grant.maximum_depth!=0&&grant.maximum_copy_bytes>=copy&&grant.maximum_capacity_bytes>=capacity&&grant.maximum_release_bytes>=release}

impl<P:Send+Sync+'static,M> DurableStorePreparedOwnerV1<P,M>{
    pub fn prepared(&self)->Option<&ArtifactStoreOneItemPrepared<P,M>>{self.prepared.as_ref()}
    pub fn unbound_ready(&self)->bool{self.unbound.is_some()}
    pub fn plan_ready(&self)->bool{self.plan.is_some()}
    pub fn bound(&self)->Option<&DurableStoreBoundOutcomeV1<P,M>>{self.bound.as_ref()}
    pub fn take_bound(&mut self)->Option<DurableStoreBoundOutcomeV1<P,M>>{self.bound.take()}
    pub fn restore_bound(&mut self,original:DurableStoreBoundOutcomeV1<P,M>)->Result<(),(DurableOwnedGroupDecisionError,DurableStoreBoundOutcomeV1<P,M>)>{if self.bound.is_some(){return Err((DurableOwnedGroupDecisionError::InvalidOutcome,original));}self.bound=Some(original);Ok(())}

    pub fn capture_issuers(&mut self,store:&StorePartsRef<'_,P,M>,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,DurableOwnedGroupDecisionError> where P:ValueToValue,M:StoreMutation<P>+ValueToValue{
        let mutation=store.owners.mutation_retirement_factory.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let snapshot=store.owners.snapshot_retirement_factory.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        if self.mutation_retirement.as_ref().is_some_and(|owner|!Arc::ptr_eq(owner,mutation))||self.snapshot_retirement.as_ref().is_some_and(|owner|!Arc::ptr_eq(owner,snapshot)){return Err(DurableOwnedGroupDecisionError::InvalidOutcome);}
        let copy=usize::from(self.mutation_retirement.is_none())*size_of::<Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<M>>>()+usize::from(self.snapshot_retirement.is_none())*size_of::<Arc<dyn semio_framework_value::SnapshotRetirementFactory<P>>>();
        if copy==0{return Ok(Some(Default::default()));}
        if !permits(grant,copy,0,0){return Ok(None);}
        if self.mutation_retirement.is_none(){self.mutation_retirement=Some(Arc::clone(mutation));}
        if self.snapshot_retirement.is_none(){self.snapshot_retirement=Some(Arc::clone(snapshot));}
        Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
    }

    pub fn prepared_member_from_store(&self,role:&str,store:&StorePartsRef<'_,P,M>,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<Option<(DurableOwnedGroupMemberV1,RetainedCloneProgress)>,DurableOwnedGroupDecisionError> where P:ValueToValue,M:StoreMutation<P>+ValueToValue{
        let envelope=&store.log.envelope;
        let dialect=envelope.dialect.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidIdentity)?;
        let unbound=self.unbound.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let mut capacity=identity_text_bytes(&envelope.id,dialect)+role.len()+unbound.recovery_schema.len()+unbound.sha256.len();
        if let Some(owner)=envelope.owner.as_ref(){capacity=capacity.checked_add(identity_text_bytes(&owner.parent.artifact_id,&owner.parent.dialect)+owner.slot.len()+owner.child_id.len()).ok_or(DurableOwnedGroupDecisionError::InvalidIdentity)?;}
        if capacity>DURABLE_OWNED_GROUP_STRUCTURAL_MAX_BYTES{return Err(DurableOwnedGroupDecisionError::InvalidIdentity);}
        let copy=capacity+size_of::<DurableOwnedGroupMemberV1>();
        if !permits(grant,copy,capacity,0){return Ok(None);}
        native.admit_turn_capacity(grant.maximum_capacity_bytes).map_err(DurableOwnedGroupDecisionError::Retirement)?;
        let reference=copy_identity(&envelope.id,dialect,native)?;
        let owner=copy_owner(envelope.owner.as_ref(),native)?;
        let member=prepared_member(role,reference,owner,self,native)?;
        Ok(Some((member,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()})))
    }
}

#[cfg(feature="deflate")]
impl<P:Send+Sync+'static,M> DurableStorePreparedOwnerV1<P,M>
where P:ArtifactPack+semio_os_store_text_io::ArtifactStoreSnapshot,
      M:ArtifactCanonicalJsonTree,
{
    pub fn advance_unbound(&mut self,schema:&str,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<Option<RetainedCloneProgress>,DurableOwnedGroupDecisionError>{
        if self.unbound.is_some(){return Ok(Some(Default::default()));}
        let original=self.prepared.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let (output,receipt)=self.member_encoding.advance(original,schema,grant,native)?;
        if let Some(output)=output{self.unbound=Some(output);}
        Ok((receipt!=Default::default()).then_some(receipt))
    }
}

#[cfg(feature="deflate")]
impl<P:Send+Sync+'static,M> DurableStorePreparedOwnerV1<P,M>
where P:Send+Sync+'static+Clone+ValueToValue+ValueFromValue,M:Clone+StoreMutation<P>+ArtifactCanonicalJsonTree+ValueToValue+ValueFromValue+semio_os_spr::ColdMutation<P>+semio_os_spr::OpBinary+semio_os_spr::OpText,
{
    pub fn advance_bound(&mut self,store:&StorePartsRef<'_,P,M>,group:&str,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<Option<RetainedCloneProgress>,DurableOwnedGroupDecisionError>{
        if self.plan.is_some(){return Ok(Some(Default::default()));}
        let original=self.prepared.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let wire=self.member_encoding.wire.as_deref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let (plan,receipt)=self.bound_encoding.advance(original,wire,store,group,grant,native)?;
        if let Some(plan)=plan{self.plan=Some(plan);}
        Ok((receipt!=Default::default()).then_some(receipt))
    }
}

impl<P:Send+Sync+'static,M> DurableStorePreparedOwnerV1<P,M>{
    pub fn transfer_bound(&mut self,grant:RetainedCloneGrant)->Result<Option<RetainedCloneProgress>,DurableOwnedGroupDecisionError>{
        let mut group=[0u8;64];
        let identity=self.plan.as_ref().and_then(|plan|plan.group_id.as_deref()).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        if identity.len()!=group.len(){return Err(DurableOwnedGroupDecisionError::InvalidHash);}
        group.copy_from_slice(identity.as_bytes());
        self.transfer(std::str::from_utf8(&group).map_err(|_|DurableOwnedGroupDecisionError::InvalidHash)?,grant)
    }
}

pub fn prepare_staged_diagnostics<P:Send+Sync+'static,M>(store:&mut StoreParts<'_,P,M>,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),DurableOwnedGroupDecisionError>
where P:Send+Sync+'static+Clone+ValueToValue+ValueFromValue,M:Clone+StoreMutation<P>+ValueToValue+ValueFromValue+semio_os_spr::ColdMutation<P>+semio_os_spr::OpBinary+semio_os_spr::OpText,
{
    let root=store.wire.durable_group_root.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)?;
    if root.diagnostics.row_count()==0||root.diagnostics.prepared(){return Ok((true,Default::default()));}
    let identity=root.tail_undo_cache.as_ref().map(|(identity,_)|identity.as_str()).ok_or(DurableOwnedGroupDecisionError::InvalidIdentity)?;
    let receipt=root.diagnostics.advance(identity,effect).map_err(DurableOwnedGroupDecisionError::Retirement)?.progress();
    if root.diagnostics.prepared(){
        let bytes=root.diagnostics.measured_bytes(identity).map_err(DurableOwnedGroupDecisionError::Retirement)?;
        if !store.log.envelope.edit_messages.admits_measured(identity,bytes){return Err(DurableOwnedGroupDecisionError::InvalidOutcome);}
    }
    Ok((root.diagnostics.prepared(),receipt))
}

impl<P:Send+Sync+'static,M:Send+'static> DurableStorePreparedOwnerV1<P,M>{
    /// 🎟️ Quotes the selected resident binding cleanup child.
    pub fn next_close_binding_residue_work(&self,body:usize)->Result<u64,DurableOwnedGroupDecisionError>{
        let error=DurableOwnedGroupDecisionError::Retirement;
        #[cfg(feature="deflate")]
        {
            if !self.bound_encoding.terminal_is_empty(){return self.bound_encoding.next_close_work(body).map_err(error)}
            if !self.member_encoding.terminal_is_empty(){return self.member_encoding.next_close_work(body).map_err(error)}
        }
        if let Some(owner)=self.previous_authority.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map_err(error)}}
        if let Some(owner)=self.discarded_pack.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map_err(error)}}
        Ok(0)
    }
    pub fn close_binding_witness(&self)->&'static str{
        #[cfg(feature="deflate")]
        {if !self.bound_encoding.terminal_is_empty(){return self.bound_encoding.close_witness()}if !self.member_encoding.terminal_is_empty(){return "member"}}
        if self.previous_authority.is_some(){"authority"}else if self.discarded_pack.is_some(){"pack"}else{"empty"}
    }
    /// 🔬️ Describes the selected original prepared retirement frontier.
    pub fn prepared_retirement_witness(&self,body:usize)->String{self.original_retirement.as_ref().map_or_else(||"absent".to_owned(),|owner|format!("{} empty={} demand={:?} work={:?} birth={} control={}",owner.witness(),owner.terminal_is_empty(),owner.next_demand(body),owner.next_computational_work(body),owner.requires_original_birth(),owner.requires_original_control()))}
    /// 🪢️ Borrows the selected original authority without moving its retirement owner.
    pub fn selected_previous_authority(&mut self)->Option<&mut canonical_edit::ArtifactStoreOneItemAuthorityRetirement>{
        #[cfg(feature="deflate")]
        if !self.bound_encoding.terminal_is_empty()||!self.member_encoding.terminal_is_empty(){return None}
        self.previous_authority.as_mut()
    }
    /// 🪢️ Borrows the selected original prepared owner while its reply remains resident.
    pub fn selected_prepared_retirement(&mut self)->Option<&mut dyn semio_framework_value::ErasedSnapshotRetirement>{
        #[cfg(feature="deflate")]
        if !self.bound_encoding.terminal_is_empty()||!self.member_encoding.terminal_is_empty(){return None}
        if self.previous_authority.is_some()||self.discarded_pack.is_some(){return None}
        self.original_retirement.as_deref_mut().map(|owner|owner as &mut dyn semio_framework_value::ErasedSnapshotRetirement)
    }
    /// 🎟️ Quotes the exact original retirement child, including prior binding residue.
    pub fn next_retire_originals_work(&self,body:usize)->Result<u64,DurableOwnedGroupDecisionError>{
        let error=DurableOwnedGroupDecisionError::Retirement;
        #[cfg(feature="deflate")]
        if !self.bound_encoding.terminal_is_empty()||!self.member_encoding.terminal_is_empty(){return self.next_close_binding_residue_work(body)}
        if self.previous_authority.is_some()||self.discarded_pack.is_some(){return self.next_close_binding_residue_work(body)}
        if let Some(owner)=self.original_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map_err(error)}}
        if let Some(owner)=self.issuer_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map_err(error)}}
        Ok(1)
    }
    /// 🎟️ Quotes issuer capture or the selected original retirement child.
    pub fn next_retire_binding_member_work(&self,body:usize)->Result<u64,DurableOwnedGroupDecisionError>{
        if self.prepared.is_some()&&(self.mutation_retirement.is_none()||self.snapshot_retirement.is_none()){return Ok(1)}
        self.next_retire_originals_work(body)
    }
    pub fn close_binding_residue(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),DurableOwnedGroupDecisionError>{
        let grant=effect.grant();
        self.retirement_progress=Default::default();
        let error=DurableOwnedGroupDecisionError::Retirement;
        #[cfg(feature="deflate")]
        {
            if !self.bound_encoding.terminal_is_empty(){self.retirement_progress=self.bound_encoding.close(effect).map_err(error)?;return Ok((false,self.retirement_progress));}
            if !self.member_encoding.terminal_is_empty(){self.retirement_progress=self.member_encoding.close(effect).map_err(error)?;return Ok((false,self.retirement_progress));}
        }
        if let Some(owner)=self.previous_authority.as_mut(){
            if owner.terminal_is_empty(){let copy=size_of::<canonical_edit::ArtifactStoreOneItemAuthorityRetirement>();if permits(grant,copy,0,0)&&effect.performed(1).map_err(error)?{self.previous_authority=None;self.retirement_progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};}}
            else{let demand=owner.next_demand(grant.maximum_copy_bytes).map_err(error)?;if demand.depth<=grant.maximum_depth&&permits(grant,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes){self.retirement_progress=settled(owner.close_step(effect.grant().maximum_copy_bytes,effect)).map_err(error)?;}}
            return Ok((false,self.retirement_progress));
        }
        if let Some(owner)=self.discarded_pack.as_mut(){
            if owner.terminal_is_empty(){let copy=size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<DurablePlanningOutputV1>>();if permits(grant,copy,0,0)&&effect.performed(1).map_err(error)?{self.discarded_pack=None;self.retirement_progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};}}
            else{let demand=owner.next_demand(grant.maximum_copy_bytes).map_err(error)?;if demand.depth<=grant.maximum_depth&&permits(grant,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes){self.retirement_progress=settled(owner.step(effect.grant().maximum_copy_bytes,effect)).map_err(error)?;}}
            return Ok((false,self.retirement_progress));
        }
        Ok((true,Default::default()))
    }
    pub fn retire_originals_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DurableOwnedGroupDecisionError>{
        let grant=effect.grant();
        self.retirement_progress=Default::default();
        let error=DurableOwnedGroupDecisionError::Retirement;
        let (empty,receipt)=self.close_binding_residue(effect)?;
        self.retirement_progress=receipt;
        if !empty||receipt!=Default::default(){return Ok(false);}
        if let Some(owner)=self.original_retirement.as_mut(){
            if owner.terminal_is_empty(){let release=size_of::<ArtifactStorePreparedRetirement<P,M>>();if permits(grant,size_of::<Option<Box<ArtifactStorePreparedRetirement<P,M>>>>(),0,release)&&effect.performed(1).map_err(error)?{self.original_retirement=None;self.retirement_progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Box<ArtifactStorePreparedRetirement<P,M>>>>(),released_bytes:release,..Default::default()};}}
            else{let demand=owner.next_demand(grant.maximum_copy_bytes).map_err(error)?;if demand.depth<=grant.maximum_depth&&permits(grant,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes){self.retirement_progress=settled(semio_framework_value::close_factory_ticket(&mut self.original_retirement,grant.maximum_copy_bytes,effect)).map_err(error)?;}}
            return Ok(false);
        }
        if let Some(owner)=self.issuer_retirement.as_mut(){
            let demand=owner.demands(grant.maximum_copy_bytes).map_err(error)?;
            if demand.depth<=grant.maximum_depth&&permits(grant,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes){if owner.terminal_is_empty()&&!effect.performed(1).map_err(error)?{return Ok(false)}self.retirement_progress=settled(owner.step(effect.grant().maximum_copy_bytes,effect)).map_err(error)?;if owner.terminal_is_empty(){self.issuer_retirement=None;}}
            return Ok(false);
        }
        let copy=size_of::<Self>()+size_of::<DurablePlanningOutputV1>()+size_of::<canonical_edit::ArtifactStoreOneItemAuthorityRetirement>();
        if self.plan.is_some(){
            if !permits(grant,copy,0,0)||!effect.performed(1).map_err(error)?{return Ok(false);}
            let plan=self.plan.take().unwrap();
            self.previous_authority=Some(canonical_edit::ArtifactStoreOneItemAuthorityRetirement::new(plan.authority));
            self.discarded_pack=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(DurablePlanningOutputV1::Binding{group:plan.group_id,pack:plan.recovery_pack,sha256:plan.recovery_pack_sha256}).unwrap_or_else(|_|unreachable!("native planning fields retain controlled retirement")));
        }else if self.unbound.is_some(){
            if !permits(grant,copy,0,0)||!effect.performed(1).map_err(error)?{return Ok(false);}
            self.discarded_pack=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(DurablePlanningOutputV1::Unbound(self.unbound.take().unwrap())).unwrap_or_else(|_|unreachable!("native unbound fields retain controlled retirement")));
        }else if self.bound.is_some(){
            if !permits(grant,copy,0,0)||!effect.performed(1).map_err(error)?{return Ok(false);}
            if self.prepared.is_some()||self.mutation_retirement.is_some()||self.snapshot_retirement.is_some(){return Err(DurableOwnedGroupDecisionError::InvalidOutcome);}
            let bound=self.bound.take().unwrap();
            self.prepared=Some(bound.prepared);self.mutation_retirement=Some(bound.mutation_retirement);self.snapshot_retirement=Some(bound.snapshot_retirement);
            self.discarded_pack=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(DurablePlanningOutputV1::Bound{unbound_sha256:bound.unbound_sha256,recovery_schema:bound.recovery_schema,recovery_pack:bound.recovery_pack,recovery_pack_sha256:bound.recovery_pack_sha256}).unwrap_or_else(|_|unreachable!("native bound fields retain controlled retirement")));
        }else if self.prepared.is_some(){
            let demand=ArtifactStoreOneItemPrepared::<P,M>::retirement_birth_demand();
            if !permits(grant,copy,demand.capacity_bytes,0)||grant.maximum_depth<demand.depth{return Ok(false);}
            if self.snapshot_retirement.is_none()||self.mutation_retirement.is_none(){return Err(DurableOwnedGroupDecisionError::InvalidOutcome);}
            if !effect.performed(1).map_err(error)?{return Ok(false);}
            let original=self.prepared.take().unwrap();
            let mutation=self.mutation_retirement.take().unwrap();
            let snapshot=self.snapshot_retirement.take().unwrap();
            match original.admit_fold_retirement(mutation,snapshot,grant){
                Ok((owner,mut receipt))=>{self.original_retirement=Some(owner);receipt.copied_bytes+=copy;self.retirement_progress=receipt;}
                Err((reason,original,mutation,snapshot))=>{self.prepared=Some(original);self.mutation_retirement=Some(mutation);self.snapshot_retirement=Some(snapshot);return Err(error(reason));}
            }
            return Ok(false);
        }else if self.mutation_retirement.is_some()||self.snapshot_retirement.is_some(){
            let copy=size_of::<FactoryAuthority>()+size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>();
            if !permits(grant,copy,0,0)||!effect.performed(1).map_err(error)?{return Ok(false);}
            let factory:Arc<dyn semio_framework_value::FactoryRetirement>=if let Some(factory)=self.mutation_retirement.take(){factory}else{self.snapshot_retirement.take().unwrap()};
            self.issuer_retirement=Some(FactoryAuthority::new(factory));
            self.retirement_progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
            return Ok(false);
        }else{return Ok(self.originals_empty());}
        self.retirement_progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
        Ok(false)
    }
}

pub fn retire_binding_member<P:ValueToValue+Send+Sync+'static,M:StoreMutation<P>+ValueToValue+Send+'static>(owner:&mut DurableStorePreparedOwnerV1<P,M>,store:&mut StoreParts<'_,P,M>,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DurableOwnedGroupDecisionError>{
    if owner.prepared.is_some()&&(owner.mutation_retirement.is_none()||owner.snapshot_retirement.is_none()){
        let copy=usize::from(owner.mutation_retirement.is_none())*size_of::<Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<M>>>()+usize::from(owner.snapshot_retirement.is_none())*size_of::<Arc<dyn semio_framework_value::SnapshotRetirementFactory<P>>>();
        if !permits(effect.grant(),copy,0,0)||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(false)}
        owner.retirement_progress=owner.capture_issuers(&store.shared(),effect.grant())?.unwrap_or_default();
        return Ok(false);
    }
    owner.retire_originals_step(effect)
}

#[cfg(all(test,feature="deflate"))]
#[path="🧪️tests/🦀️.rs"]
mod tests;
