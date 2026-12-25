//! 🧱️ Store owners and member visitors of the time-travel session: the owners implementation of the store state, the composed member run, commit, settle and query visitors and the selection and generation argument readers. See [`super`].

use super::*;

//#region 🔖️StoreState
impl<P, Mu> TimeTravelOwners for TimeTravelStoreState<P, Mu>
where
    P: ::protocol::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState,
    Mu: ::semio_os_kernel::StoreMutationFor<P>,
{
    fn replaying(&self) -> bool {
        self.replay.is_some()
    }

    fn preview_live(&self) -> bool {
        self.preview_owners_live()
    }

    fn preview_progress(&self) -> Option<store::os_store::replay::ReplayProgress> {
        if let Some(job) = self.preview_job.as_ref() {
            return Some(job.progress());
        }
        if self.preview_cancelled || self.preview_base.is_none() {
            return None;
        }
        let done = self.preview_derived.as_ref().map_or(0, |owner| {
            u32::try_from(owner.progress().items).unwrap_or(u32::MAX)
        });
        Some(store::os_store::replay::ReplayProgress { done, total: 0 })
    }

    fn processed(&self) -> Option<u32> {
        self.replay.as_ref().map(|replay| replay.operation_preparation_progress().items).filter(|items| *items > 0).map(|items| u32::try_from(items).unwrap_or(u32::MAX))
    }

    fn has_pending_work(&self) -> bool {
        self.finalizing()||self.finished_cancelled&&self.finished.is_some()||self.snapshot_aliases.iter().any(Option::is_some) || self.snapshot_close.is_some() || self.snapshot_issuers.is_some()&&self.preview_base.is_none() || self.snapshot_issuer_close.iter().any(Option::is_some) || self.discard_effects.as_ref().is_some_and(|owner|owner.closing) || self.preview_progress().is_some()||self.preview_derived.as_ref().is_some_and(|owner|owner.is_closing())||self.preview_cancelled&&(self.preview_owners_live()||self.preview_input.is_some())||self.preview_input_close.is_some()||self.preview_original_close.is_some() || self.retirements.capacity()!=0 || !self.discarded.is_empty() || self.discarded_has_physical_capacity() || self.discarded_pending.is_some() || self.discarded_active.is_some() || self.discarded_factory.is_some() || self.discarded_factory_close.is_some()
    }

    fn terminal_is_empty(&self) -> bool {
        !self.finalizing()&&self.snapshot_aliases.iter().all(Option::is_none) && self.snapshot_close.is_none() && self.snapshot_issuers.is_none() && self.snapshot_issuer_close.iter().all(Option::is_none) && self.discard_effects.is_none() && self.staged.is_none() && self.kind.is_none() && self.preview.is_none() && self.preview_job.is_none() && self.preview_input.is_none()&&self.preview_base.is_none()&&self.preview_original.is_none()&&self.preview_source.is_none()&&self.preview_native_input.is_none()&&self.preview_derived.is_none()&&self.preview_input_close.is_none()&&self.preview_original_close.is_none() && self.replay.is_none() && self.finished.is_none() && self.head.is_none() && self.retirements.capacity()==0 && self.discarded_terminal_is_empty() && self.discarded_pending.is_none() && self.discarded_active.is_none() && self.discarded_factory.is_none() && self.discarded_factory_close.is_none()
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.original_retirement_demands(body) }
    fn command_pending(&self)->bool{self.discard_effects.is_some()||self.finalizing()}
    fn finalizing(&self)->bool{TimeTravelStoreState::finalizing(self)}
    fn close_session_begin_bytes(&self) -> usize {
        (4 + usize::from(self.discard_effects.is_some()) + 2 * usize::from(self.preview_derived.is_some())) * size_of::<bool>()
    }
    fn begin_session_close(&mut self) {
        self.commit_closing = self.finalizing();
        if let Some(owner) = self.discard_effects.as_mut() { owner.closing = true; }
        self.preview_cancelled = true;
        self.replay_cancelled = true;
        self.finished_cancelled = self.finished.is_some();
        if let Some(owner) = self.preview_derived.as_mut() { owner.cancel(); }
    }
    fn original_sources_close_pending(&self) -> bool {
        (self.preview_cancelled || self.preview_job_closing) && self.preview_job.is_some()
            || self.replay_cancelled && self.replay.is_some()
            || self.finished_cancelled && self.finished.is_some()
    }
    fn close_session_handoff_demand(&self) -> Option<RetirementDemand> {
        let issuer = size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>();
        let copy_bytes = if self.discard_issuer_missing() {
            issuer
        } else if self.snapshot_issuer_close.iter().all(Option::is_none)
            && self.snapshot_aliases.iter().any(Option::is_none)
            && (self.preview.is_some() || self.head.is_some())
        {
            2 * size_of::<Option<store::os_store::snapshot_read::ArtifactDerivedSnapshot<P>>>()
                + if self.snapshot_issuers.is_none() { 2 * issuer } else { 0 }
        } else if self.discarded_pending.is_none() && self.discarded_factory_close.is_none()
            && (self.staged.is_some() || self.kind.is_some())
        {
            2 * size_of::<Option<Mu>>() + if self.discarded_factory.is_none() { issuer } else { 0 }
        } else {
            return None;
        };
        Some(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }
    fn requires_original_control(&self)->bool{self.preview_derived.as_ref().is_some_and(|owner|owner.is_closing()&&owner.requires_original_control())||self.retirements.iter().any(|owner|owner.requires_original_control())}
    fn retire_step_controlled(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,control:&mut dyn semio_framework_value::OriginalRetirementControl)->Result<Option<RetainedCloneStep>,Fault>{self.original_retirement_step_controlled(effect,control).map_err(ValueError::into_fault)}
    fn retire_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, Fault> { self.original_retirement_step(effect).map_err(ValueError::into_fault) }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// 🪆️ The queue the composing document records a member's original replay transitions from, and their exact owner edge.
#[doc(hidden)]
pub struct TimeTravelMemberOutbound<'a> {
    pub queue: &'a mut std::collections::VecDeque<store::os_store::backbone::BackboneMessage>,
    pub path: &'a MemberPath,
    pub lane: &'a mut Option<store::os_store::backbone::original_outbox::OriginalBackboneMemberLane>,
}

/// ✍️ One typed history-edit command against a composed member's store (design §12): creates the member's owners on the
/// first visit, then runs the command on them.
#[doc(hidden)]
pub  struct TimeTravelMemberRun<'a,'c> {
    pub owners: &'a mut Option<Box<dyn TimeTravelOwners>>,
    pub command: TimeTravelStoreCommand,
    pub receiving: Option<&'a mut semio_framework_job::StepContext<'c>>,
    pub outbound: Option<TimeTravelMemberOutbound<'a>>,
}

impl store::MemberStoreVisitorMut for TimeTravelMemberRun<'_,'_> {
    type Output = Result<TimeTravelStoreOutput, Fault>;

    async fn visit_mut<P, Mu>(self, store: &mut ArtifactStore<P, Mu>) -> Self::Output
    where
        P: ::protocol::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + ::semio_os_kernel::StoreState,
        Mu: protocol::SemanticMutation<P> + ::semio_os_kernel::StoreMutationFor<P>,
    {
        for documents in <Mu as ::protocol::Mutation<P>>::INPUT_SCHEMA_DOCUMENTS {
            semio_framework_schema_registry::register_referenced_schema_documents(documents);
        }
        let owners = self.owners.get_or_insert_with(|| Box::new(TimeTravelStoreState::<P, Mu>::new(|op| protocol::SemanticMutation::<P>::label(op))) as Box<dyn TimeTravelOwners>);
        let state = owners.as_any_mut().downcast_mut::<TimeTravelStoreState<P, Mu>>().ok_or_else(|| Fault::new(FaultOrigin::Plugin, FaultCode::new("timeTravel.member-store-kind"), "a composed member's history-edit owners belong to another store kind"))?;
        match (self.command, self.outbound, self.receiving) {
            (TimeTravelStoreCommand::StepCommit, Some(outbound), Some(cx)) => Ok(match state.step_commit_routed(store, cx, Some(outbound)) {
                Ok(outcome) => TimeTravelStoreOutput::Committed(outcome),
                Err(failure) => TimeTravelStoreOutput::CommitRefused(failure),
            }),
            (command, _, receiving) => state.run(store, command, receiving),
        }
    }
}

/// 🪪️ Transfers the actual finalization request into the original composed member's retained Store state.
#[doc(hidden)]
pub struct TimeTravelMemberCommit<'a,'c>{pub owners:&'a mut Option<Box<dyn TimeTravelOwners>>,pub request:&'a mut Option<store::HistoryFinalization>,pub actor:Option<&'a str>,pub receiving:&'a mut semio_framework_job::StepContext<'c>}
impl store::MemberStoreVisitorMut for TimeTravelMemberCommit<'_,'_>{type Output=Result<TimeTravelCommit,Fault>;async fn visit_mut<P,Mu>(self,store:&mut ArtifactStore<P,Mu>)->Self::Output where P: store::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + ::semio_os_kernel::StoreState,Mu: protocol::SemanticMutation<P> + ::semio_os_kernel::StoreMutationFor<P>{let state=self.owners.as_deref_mut().and_then(|owners|owners.as_any_mut().downcast_mut::<TimeTravelStoreState<P,Mu>>()).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original member finalization Store state is absent").into_fault())?;state.commit_finished(store,self.request,self.actor,self.receiving)}}

/// 🧽️ Settles a composed member's owners for `stage` against its store (design §12).
#[doc(hidden)]
pub struct TimeTravelMemberSettle<'a> {
    pub owners: &'a mut dyn TimeTravelOwners,
    pub stage: TimeTravelStage,
}

impl store::MemberStoreVisitor for TimeTravelMemberSettle<'_> {
    type Output = Result<(), Fault>;

    fn visit<P, Mu>(self, store: &ArtifactStore<P, Mu>) -> Self::Output
    where
        P: ::protocol::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + ::semio_os_kernel::StoreState,
        Mu: protocol::SemanticMutation<P> + ::semio_os_kernel::StoreMutationFor<P>,
    {
        self.owners.as_any_mut().downcast_mut::<TimeTravelStoreState<P, Mu>>().ok_or_else(|| Fault::new(FaultOrigin::Plugin, FaultCode::new("timeTravel.member-store-kind"), "a composed member's history-edit owners belong to another store kind"))?.settle(store, self.stage)
    }
}

/// 🔎️ A store-only read of a composed member's store (design §12).
#[doc(hidden)]
pub struct TimeTravelMemberQuery<'a> {
    pub owners: Option<&'a dyn TimeTravelOwners>,
    pub query: TimeTravelStoreQuery,
}

impl store::MemberStoreVisitor for TimeTravelMemberQuery<'_> {
    type Output = TimeTravelQueryOutput;

    fn visit<P, Mu>(self, store: &ArtifactStore<P, Mu>) -> Self::Output
    where
        P: ::protocol::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + ::semio_os_kernel::StoreState,
        Mu: protocol::SemanticMutation<P> + ::semio_os_kernel::StoreMutationFor<P>,
    {
        TimeTravelStoreState::<P, Mu>::query(self.owners.and_then(|owners| owners.as_any().downcast_ref::<TimeTravelStoreState<P, Mu>>()), store, self.query)
    }
}
//#endregion 🔖️StoreState

//#region 🔖️Pointer
/// 🎯️ The draft value of reference input `input` read from `selection`, the current selection of its declared domain:
/// the selected ids typed by the input's id type (ids the type cannot spell are skipped), all of them up to `max_items`
/// for a many-reference, else the first. Refused `unknown-input` for an input that is no reference or names no domain,
/// `no-selection` when the domain selects nothing at the input's granularity.
#[doc(hidden)]
pub fn time_travel_selection_value(input: &ActionArgDef, selection: Option<&protocol::DomainSelection>) -> Result<DslValue, TimeTravelActionRefusal> {
    let ArgSchema::Reference { domain: Some(_), granularity, many, max_items, id_type, .. } = &input.schema else { return Err(TimeTravelActionRefusal::UnknownInput) };
    let selection = selection.filter(|selection| granularity.as_ref().is_none_or(|granularity| *granularity == selection.granularity)).ok_or(TimeTravelActionRefusal::NoSelection)?;
    let mut ids = selection.ids.iter().filter_map(|id| id_type.id_value(id));
    if !*many {
        return ids.next().ok_or(TimeTravelActionRefusal::NoSelection);
    }
    let ids: Vec<DslValue> = ids.take(max_items.map_or(usize::MAX, |max| max as usize)).collect();
    match ids.is_empty() {
        true => Err(TimeTravelActionRefusal::NoSelection),
        false => Ok(DslValue::Array(ids)),
    }
}
//#endregion 🔖️Pointer

//#region 🔖️Driver
/// 🧿️ The session generation a verb names, in every shape the wire hands it over; `None` addresses the live session.
#[doc(hidden)]
pub fn time_travel_arg_generation(args: Option<&DslValue>) -> Option<u32> {
    semio_plugin_tool_run::tool_run_arg_u64(args, HISTORY_EDIT_ARG_GENERATION).and_then(|generation| u32::try_from(generation).ok())
}
//#endregion 🔖️Driver
