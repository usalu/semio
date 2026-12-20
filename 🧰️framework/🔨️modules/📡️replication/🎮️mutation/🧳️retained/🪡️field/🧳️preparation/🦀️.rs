//! 🪡️ Paid original field preparation and producer custody.
use semio_framework_value_retained_clone::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_retained_clone::retained_clone::{RetainedClone, RetainedCloneClose, RetainedCloneCursor, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneStep, RetainedFieldCursor, admit_retained_clone_close, admit_retained_clone_progress};

/// 📦️ A staged authored field exchanges ownership once and closes its displaced child explicitly.
pub struct RetainedFieldPreparation<T: RetainedClone> {
    cursor: RetainedFieldCursor<T>,
    value: std::mem::ManuallyDrop<Option<T>>,
    retirement: RetainedCloneClose,
    ready: bool,
    advance_route: Option<(semio_framework_value_retained_clone::retained_clone::OriginalEffectInvocationIdentity,u8,usize,u64,(u64,usize,usize,usize),semio_framework_value_retained_clone::retained_clone::OriginalWorkActionBoundary)>,
    take_reply: std::mem::ManuallyDrop<Option<Result<RetainedCloneStep,ValueError>>>,
    close_route: Option<(semio_framework_value_retained_clone::retained_clone::OriginalEffectInvocationIdentity,u8,usize)>,
    consumed: bool,
    closing: bool,
}

impl<T: RetainedClone> Default for RetainedFieldPreparation<T> {
    fn default() -> Self { Self { cursor: Default::default(), value: std::mem::ManuallyDrop::new(None), retirement: Default::default(), ready: false, advance_route:None, take_reply:std::mem::ManuallyDrop::new(None), close_route:None, consumed: false, closing: false } }
}

impl<T: RetainedClone> RetainedFieldPreparation<T> {
    /// 🌱️ Reports an untouched field with no original custody.
    pub fn is_pristine(&self)->bool{!self.closing&&!self.consumed&&!self.ready&&self.value.is_none()&&self.retirement.is_empty()&&self.advance_route.is_none()&&self.take_reply.is_none()&&self.close_route.is_none()&&self.cursor.is_pristine()}

    /// 🏗️ Quotes the initialized lazy cursor, empty value and close owner, and local flags.
    pub fn embedded_birth_work()->Result<u64,ValueError>{RetainedFieldCursor::<T>::embedded_birth_work()?.checked_add(1).and_then(|n|n.checked_add(1)).and_then(|n|n.checked_add(6)).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"retained field embedded birth work overflow"))}

    /// 📏️ Quotes the selected original field action without moving its owner.
    pub fn demand(&self,source:RetainedCloneRef<'_,T>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
        if self.closing||self.consumed{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"retained field cannot quote after transfer or closure"))}
        if self.advance_route.is_some()||self.take_reply.is_some(){return Err(ValueError::invariant("retained field original action requires recovery"))}
        if self.ready||self.value.is_some()||self.cursor.output_ready(){self.cursor.authenticate_source(source)?;if self.ready{return Ok(Default::default())}if self.value.is_some(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()})}return self.cursor.take_demand()}
        self.cursor.advance_demands(source,body,maximum_work_units)
    }
    /// ⛽️ Quotes the same selected Source, native transfer or publication action.
    pub fn advance_work_demand(&self,source:RetainedCloneRef<'_,T>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.demand(source,body,maximum_work_units)?;if maximum_work_units==0||self.ready{return Ok(0)}if self.value.is_some(){return Ok(1)}if self.cursor.output_ready(){return self.cursor.take_work_demand()}self.cursor.advance_work_demand(source,body,maximum_work_units)}
    /// 📥️ Records one selected original child reply or paid resident publication.
    pub fn advance_into<'r>(&mut self,source:RetainedCloneRef<'_,T>,body:usize,maximum_work_units:u64,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{
        use semio_framework_value_retained_clone::retained_clone::{OriginalEffectCallbackMode,OriginalEffectReply,forward_original_value_reply,retained_clone_grant_admits};
        let invocation=effect.invocation().ok_or_else(||ValueError::invariant("retained field lacks original invocation"))?;if invocation.mode()!=OriginalEffectCallbackMode::Receive||invocation.source_turn().is_none()||invocation.source_turn()!=effect.work_source_turn(){return Err(ValueError::invariant("retained field changed original Source or Work"))}
        let demand=match self.demand(source,body,maximum_work_units){Ok(d)=>d,Err(error)=>return Ok(reply.complete(Err(error.into())))};let work=match self.advance_work_demand(source,body,maximum_work_units){Ok(w)=>w,Err(error)=>return Ok(reply.complete(Err(error.into())))};if self.ready{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}let remaining=match effect.remaining_work_units(){Ok(w)=>w,Err(error)=>return Ok(reply.complete(Err(error.into())))};if work==0||remaining<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
        if self.value.is_some(){match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retained field publication exceeded original Work").into()))),Err(error)=>return Ok(reply.complete(Err(error.into())))}self.ready=true;return Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
        let route=if self.cursor.output_ready(){2}else{1};let key=(invocation.identity(),route,body,maximum_work_units,source.reference_identity(),effect.action_boundary());let remaining=remaining.min(maximum_work_units);let grant=effect.grant();let mut child=match effect.reborrow(grant,remaining){Ok(child)=>child,Err(error)=>return Ok(reply.complete(Err(error.into())))};let state=self;let mut scope=reply.progress().scope(&mut state.advance_route,key)?;if route==1{let done=state.cursor.advance_into(source,body,maximum_work_units,&mut child,scope.borrow()?)?;drop(done)}else{let inner=OriginalEffectReply::borrow(&mut *state.take_reply)?;let done=state.cursor.take(&mut *state.value,&mut child,inner)?;drop(done);let done=forward_original_value_reply(&mut *state.take_reply,scope.borrow()?)?;drop(done)}Ok(scope.forwarded())
    }
    /// 🔁️ Recovers only the same recorded Source action and its resident output.
    pub fn recover_advance_into<'r>(&mut self,source:RetainedCloneRef<'_,T>,body:usize,maximum_work_units:u64,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{
        use semio_framework_value_retained_clone::retained_clone::{OriginalEffectCallbackMode,OriginalEffectReply,forward_original_value_reply};
        let(identity,route,selected_body,selected_maximum,selected_source,boundary)=self.advance_route.ok_or_else(||ValueError::invariant("retained field has no original action"))?;let invocation=effect.invocation().ok_or_else(||ValueError::invariant("retained field recovery lacks original invocation"))?;if invocation.identity()!=identity||invocation.mode()!=OriginalEffectCallbackMode::Recover||invocation.source_turn().is_none()||invocation.source_turn()!=effect.work_source_turn()||(body,maximum_work_units,source.reference_identity())!=(selected_body,selected_maximum,selected_source){return Err(ValueError::invariant("retained field recovery changed original action"))}
        let spent=effect.performed_since_action(boundary)?;let remaining=u128::from(selected_maximum).checked_sub(spent).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"field child exceeded its original Work ceiling"))?;let remaining=u64::try_from(remaining).map_err(|_|ValueError::invariant("field Work remainder overflow"))?.min(effect.remaining_work_units()?);let grant=effect.grant();let mut child=effect.reborrow(grant,remaining)?;let state=self;let mut scope=reply.progress().scope(&mut state.advance_route,(identity,route,selected_body,selected_maximum,selected_source,boundary))?;if route==1{let done=state.cursor.recover_advance_into(source,body,maximum_work_units,&mut child,scope.borrow()?)?;drop(done)}else if route==2{if state.take_reply.is_none(){let inner=OriginalEffectReply::borrow(&mut *state.take_reply)?;let done=state.cursor.recover_take(&mut *state.value,&mut child,inner)?;drop(done)}let done=forward_original_value_reply(&mut *state.take_reply,scope.borrow()?)?;drop(done)}else{return Err(ValueError::invariant("retained field original route changed"))}Ok(scope.forwarded())
    }

    /// 👁️ Borrows a prepared field during atomic preflight without constructing a candidate row.
    pub fn value(&self) -> Option<&T> { if self.ready && !self.consumed { self.value.as_ref() } else { None } }

    /// 📐️ Quotes the actual field, resident owner and consumed flag headers.
    pub fn exchange_demand(&self)->Result<RetirementDemand,ValueError>{if !self.ready||self.consumed||self.closing||self.value.is_none(){return Err(ValueError::invariant("retained field is not ready for exchange"))}let copy_bytes=std::mem::size_of::<T>().checked_mul(2).and_then(|n|n.checked_add(std::mem::size_of::<Option<T>>() * 2)).and_then(|n|n.checked_add(std::mem::size_of::<bool>())).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"retained field exchange layout overflow"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})}
    /// 📤️ Publishes the authored field directly into the caller resident slot.
    pub fn take_into<'r>(&mut self,output:&mut Option<T>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if output.is_some(){return Err(ValueError::invariant("field output is occupied"))}let demand=self.exchange_demand()?;if effect.remaining_work_units()?<1||!semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"field output exceeded original Work"))))}*output=self.value.take();self.consumed=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}

    /// 🚦️ Quotes the local field flag before touching the nested clone cursor.
    pub fn begin_close_demand(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()}}}
    pub fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    pub fn close_started(&self)->bool{self.closing}
    pub fn begin_close_paid(&mut self,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>)->semio_framework_value_retained_clone::RetainedWorkOutcome<RetainedCloneProgress,ValueError>{if self.advance_route.is_some()||self.take_reply.is_some(){return semio_framework_value_retained_clone::RetainedWorkOutcome{result:Err(ValueError::invariant("field original action must settle before close")),work:0}}semio_framework_value_retained_clone::retained_clone::start_retained_close(&mut self.closing,effect)}

    /// 🧶️ Quotes closing a consumed field while the caller can still borrow its original source.
    pub fn close_consumed_source_quote(&self, source: RetainedCloneRef<'_, T>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.consumed || !self.closing || self.value.is_some() || !self.retirement.is_empty() || self.advance_route.is_some() || self.take_reply.is_some() || self.close_route.is_some() {
            return Err(ValueError::invariant("consumed field source is not ready to close"));
        }
        if !self.cursor.close_started() {
            return Ok((self.cursor.begin_close_demand()?, self.cursor.begin_close_work_demand()?));
        }
        Ok((self.cursor.close_bound_demands(source, body)?, self.cursor.close_bound_work_demand(source, body)?))
    }

    /// 🔓️ Closes the consumed field cursor through the still-borrowed original source.
    pub fn close_consumed_source_into<'r>(
        &mut self,
        source: RetainedCloneRef<'_, T>,
        body: usize,
        effect: &mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,
        reply: semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r, RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>,
        recover: bool,
    ) -> Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r, RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>, ValueError> {
        if recover {
            if self.close_route.is_some() {
                self.recover_close_into(body, effect, reply)
            } else {
                self.cursor.recover_close_bound_into(source, body, effect, reply)
            }
        } else {
            self.close_consumed_source_quote(source, body)?;
            if self.cursor.close_started() {
                self.cursor.close_bound_into(source, body, effect, reply)
            } else {
                self.close_into(body, effect, reply)
            }
        }
    }

    /// ♻️ Quotes the next original field or source alias retirement without an eager drop.
    pub fn close_demand(&self, maximum_body_bytes: usize) -> Result<RetirementDemand, ValueError> {
        if !self.retirement.is_empty() || self.value.is_some() { return self.retirement.next_owner_demands::<T>(self.value.is_some(), &None, maximum_body_bytes); }
        if !self.cursor.close_started(){return self.cursor.begin_close_demand()}
        self.cursor.close_demands(maximum_body_bytes)
    }

    /// ⛽️ Quotes the selected field owner or source-alias close work.
    pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"retained field closure was not started"))}self.close_demand(body)?;if !self.retirement.is_empty()||self.value.is_some(){self.retirement.next_owner_work::<T>(self.value.is_some(),&None,body)}else if !self.cursor.close_started(){self.cursor.begin_close_work_demand()}else{self.cursor.close_work_demand(body)}}

    /// 👶️ Selects an original child Birth before opening an ordinary effect.
    pub fn requires_original_birth(&self)->bool{if self.close_route.is_some(){return false}if !self.retirement.is_empty(){self.retirement.requires_original_birth()}else if self.value.is_some(){false}else{self.cursor.requires_original_birth()}}
    /// 🪢️ Reports whether the selected child needs its original close controller.
    pub fn requires_original_control(&self)->bool{if let Some((_,route,_))=self.close_route{return matches!(route,3|4)}if !self.retirement.is_empty(){self.retirement.requires_original_control()}else if self.value.is_some(){false}else{self.cursor.requires_original_control()}}
    /// 👶️ Continues the selected child Birth on the original controller.
    pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value_retained_clone::retained_clone::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value_retained_clone::OriginalRetirementPoll{if !self.retirement.is_empty(){self.retirement.step_original_birth(original,grant)}else if self.value.is_none(){self.cursor.close_original_birth_step(original,grant)}else{semio_framework_value_retained_clone::retained_clone::RetainedWorkPoll::Complete(semio_framework_value_retained_clone::RetainedWorkOutcome{result:Err(ValueError::invariant("field original Birth is not selected").into()),work:0})}}
    /// ♻️ Records the selected child reply in the caller resident slot.
    pub fn close_into<'r>(&mut self,body:usize,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{self.close_reply(None,body,effect,reply,false)}
    /// 🔁️ Recovers the exact selected ordinary close action.
    pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{self.close_reply(None,body,effect,reply,true)}
    /// 🪢️ Records the selected close under its original controller.
    pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value_retained_clone::retained_clone::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{self.close_reply(Some(original),body,effect,reply,false)}
    /// 🔁️ Recovers the same original-controller close action.
    pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value_retained_clone::retained_clone::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{self.close_reply(Some(original),body,effect,reply,true)}
    fn close_reply<'r>(&mut self,mut original:Option<&mut semio_framework_value_retained_clone::retained_clone::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{
        use semio_framework_value_retained_clone::retained_clone::{OriginalEffectCallbackMode,retained_clone_grant_admits};
        if !self.closing||self.advance_route.is_some()||self.take_reply.is_some(){return Err(ValueError::invariant("field original advance must settle before close"))}
        let invocation=effect.invocation().ok_or_else(||ValueError::invariant("field close lacks original invocation"))?;let identity=invocation.identity();let mode=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive};if invocation.mode()!=mode{return Err(ValueError::invariant("field close invocation changed"))}
        let route=if recover{let (prior,route,selected_body)=self.close_route.ok_or_else(||ValueError::invariant("field close has no original action"))?;if prior!=identity||selected_body!=body{return Err(ValueError::invariant("field close action changed"))}route}else{if self.close_route.is_some(){return Err(ValueError::invariant("field close requires recovery"))}if self.requires_original_birth(){return Err(ValueError::invariant("field Birth must settle before effect"))}if self.retirement.is_empty()&&self.value.is_none()&&self.cursor.terminal_is_empty(){return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}if self.requires_original_control()&&original.is_none(){return Err(ValueError::invariant("field close requires original controller"))}let demand=match self.close_demand(body){Ok(d)=>d,Err(error)=>return Ok(reply.complete(Err(error.into())))};let work=match self.close_work_demand(body){Ok(work)=>work,Err(error)=>return Ok(reply.complete(Err(error.into())))};let remaining=match effect.remaining_work_units(){Ok(work)=>work,Err(error)=>return Ok(reply.complete(Err(error.into())))};if remaining<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !self.retirement.is_empty(){if self.retirement.requires_original_control(){3}else{1}}else if self.value.is_some(){let turn=self.retirement.begin_granted(&mut *self.value,effect);return Ok(reply.complete(turn.result.map(|s|s.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))}else if !self.cursor.close_started(){5}else if self.cursor.terminal_is_empty(){return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}else if self.cursor.requires_original_control(){4}else{2}};
        let state=self;let mut scope=reply.progress().scope(&mut state.close_route,(identity,route,body))?;let child=scope.borrow()?;let done=match(route,recover){(1,false)=>state.retirement.step_into(body,effect,child),(1,true)=>state.retirement.recover_step_into(body,effect,child),(2,false)=>state.cursor.close_into(body,effect,child),(2,true)=>state.cursor.recover_close_into(body,effect,child),(3,false)=>state.retirement.step_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("field original controller missing"))?,body,effect,child),(3,true)=>state.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("field original controller missing"))?,body,effect,child),(4,false)=>state.cursor.close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("field original controller missing"))?,body,effect,child),(4,true)=>state.cursor.recover_close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("field original controller missing"))?,body,effect,child),(5,false)=>state.cursor.begin_close_into(effect,child),(5,true)=>state.cursor.recover_begin_close_into(effect,child),_=>Err(ValueError::invariant("field close route changed"))}?;drop(done);Ok(scope.forwarded())
    }

    /// 🫙️ Reports that candidate, displaced field and all original aliases have returned.
    pub fn terminal_is_empty(&self) -> bool { self.value.is_none() && self.retirement.is_empty() && self.cursor.terminal_is_empty() && self.advance_route.is_none() && self.take_reply.is_none() && self.close_route.is_none() }
}

/// 🧭️ An immutable original request owns its projected Source and field producer.
pub struct RetainedFieldProducer<T:RetainedClone>{field:std::mem::ManuallyDrop<RetainedFieldPreparation<T>>,source:std::mem::ManuallyDrop<semio_framework_value_retained_clone::retained_clone::RetainedOwnedProjection<T>>,body:usize,maximum_work_units:u64,turn:semio_framework_value_retained_clone::retained_clone::OriginalSourceTurnIdentity}
/// 🧵️ A producer context borrows the real dispatch that owns its request.
pub struct RetainedFieldProducerContext<'turn>{turn:semio_framework_value_retained_clone::retained_clone::OriginalSourceTurnWitness<'turn>}
impl<'turn> RetainedFieldProducerContext<'turn>{
 /// 🪪️ Lends the actual original Source turn for producer validation.
 pub fn new(turn:semio_framework_value_retained_clone::retained_clone::OriginalSourceTurnWitness<'turn>)->Self{Self{turn}}
}
impl<T:RetainedClone> RetainedFieldProducer<T>{
 /// 📏️ Quotes the resident request, original field and projection headers.
 pub fn admission_demand()->Result<RetirementDemand,ValueError>{let copy_bytes=std::mem::size_of::<Option<RetainedFieldPreparation<T>>>().checked_add(std::mem::size_of::<Option<semio_framework_value_retained_clone::retained_clone::RetainedOwnedProjection<T>>>()).and_then(|n|n.checked_add(std::mem::size_of::<Option<semio_framework_value_retained_clone::retained_clone::OriginalEffectAuthority<Self>>>())).ok_or_else(||ValueError::invariant("field producer admission extent overflow"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})}
 /// 📦️ Publishes one frozen original request after its real Work and copy admission.
 pub fn admit<'r>(field:&mut Option<RetainedFieldPreparation<T>>,source:&mut Option<semio_framework_value_retained_clone::retained_clone::RetainedOwnedProjection<T>>,body:usize,maximum_work_units:u64,turn:semio_framework_value_retained_clone::retained_clone::OriginalSourceTurnWitness<'_>,output:&mut Option<semio_framework_value_retained_clone::retained_clone::OriginalEffectAuthority<Self>>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if output.is_some()||field.is_none()||source.is_none(){return Err(ValueError::invariant("field producer admission slots are invalid"))}if effect.work_source_turn()!=Some(turn.identity()){return Err(ValueError::invariant("field producer admission changed original Source"))}let demand=Self::admission_demand()?;if effect.remaining_work_units()?<1||!semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"field producer admission exceeded original Work"))))}let producer=Self{field:std::mem::ManuallyDrop::new(field.take().expect("checked field")),source:std::mem::ManuallyDrop::new(source.take().expect("checked source")),body,maximum_work_units,turn:turn.identity()};*output=Some(semio_framework_value_retained_clone::retained_clone::OriginalEffectAuthority::new(producer));Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
 /// 📏️ Quotes the original producer and both returned owner slots.
 pub fn return_demand()->Result<RetirementDemand,ValueError>{let copy_bytes=std::mem::size_of::<Option<Self>>().checked_add(std::mem::size_of::<Option<RetainedFieldPreparation<T>>>()).and_then(|n|n.checked_add(std::mem::size_of::<Option<semio_framework_value_retained_clone::retained_clone::RetainedOwnedProjection<T>>>())).ok_or_else(||ValueError::invariant("field producer return extent overflow"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})}
 /// 📤️ Returns the same two resident owners after the original action is settled.
 pub fn release_into<'r>(slot:&mut Option<Self>,field:&mut Option<RetainedFieldPreparation<T>>,source:&mut Option<semio_framework_value_retained_clone::retained_clone::RetainedOwnedProjection<T>>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if field.is_some()||source.is_some(){return Err(ValueError::invariant("field producer return slots are occupied"))}let Some(owner)=slot.as_ref()else{return Err(ValueError::invariant("field producer return owner absent"))};if owner.field.advance_route.is_some()||owner.field.take_reply.is_some()||owner.field.close_route.is_some(){return Err(ValueError::invariant("field producer has an unresolved action"))}if effect.work_source_turn()!=Some(owner.turn){return Err(ValueError::invariant("field producer return changed original Source"))}let demand=Self::return_demand()?;if effect.remaining_work_units()?<1||!semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"field producer return exceeded original Work"))))}let mut owner=std::mem::ManuallyDrop::new(slot.take().expect("checked owner"));unsafe{*field=Some(std::mem::ManuallyDrop::take(&mut owner.field));*source=Some(std::mem::ManuallyDrop::take(&mut owner.source))}Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
 /// 📏️ Quotes the frozen original request on its retained Source.
 pub fn demand(&self)->Result<RetirementDemand,ValueError>{self.field.demand(self.source.borrow()?,self.body,self.maximum_work_units)}
 /// ⛽️ Quotes the same frozen original Work request.
 pub fn work_demand(&self)->Result<u64,ValueError>{self.field.advance_work_demand(self.source.borrow()?,self.body,self.maximum_work_units)}
}
impl<T:RetainedClone> semio_framework_value_retained_clone::retained_clone::OriginalEffectProducer for RetainedFieldProducer<T>{
 type Output=RetainedCloneStep;type Failure=semio_framework_value_retained_clone::OriginalRetirementFailure;type Context<'turn,'source>=RetainedFieldProducerContext<'turn> where 'source:'turn;
 fn validate_context<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Result<(),ValueError>where 'source:'turn{if !context.turn.matches(self.turn){return Err(ValueError::invariant("field producer changed original Source turn"))}self.source.borrow()?;Ok(())}
 fn source_turn<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Option<semio_framework_value_retained_clone::retained_clone::OriginalSourceTurnIdentity>where 'source:'turn{Some(self.turn)}
 fn receive<'r,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,Self::Failure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,Self::Failure>,ValueError>where 'source:'turn{self.field.advance_into(self.source.borrow()?,self.body,self.maximum_work_units,effect,reply)}
 fn recover<'r,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_retained_clone::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,Self::Failure>)->Result<semio_framework_value_retained_clone::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,Self::Failure>,ValueError>where 'source:'turn{self.field.recover_advance_into(self.source.borrow()?,self.body,self.maximum_work_units,effect,reply)}
}
impl<T:RetainedClone> Drop for RetainedFieldProducer<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.field.terminal_is_empty()&&self.source.terminal_is_empty(),"field producer retains original owners");if self.field.terminal_is_empty()&&self.source.terminal_is_empty(){unsafe{std::mem::ManuallyDrop::drop(&mut self.field);std::mem::ManuallyDrop::drop(&mut self.source)}}}}

impl<T: RetainedClone> Drop for RetainedFieldPreparation<T> {
    fn drop(&mut self) { let empty = self.terminal_is_empty() || self.is_pristine(); assert!(std::thread::panicking() || empty, "retained field preparation requires typed complete closure"); if empty { unsafe { std::mem::ManuallyDrop::drop(&mut self.value); std::mem::ManuallyDrop::drop(&mut self.take_reply); } } }
}
