//! 📬️ Forms store preparation: the exact retained-byte accounting, the one-item admission footprint and the store preparation factory.

use super::*;

//#region 📬️StorePreparation
fn forms_store_mutation_retained_bytes<M: protocol::OpBinary>(mutation: &M) -> Result<usize, String> {
    protocol::OpBinary::encode_op(mutation).map(|bytes| bytes.len()).map_err(|_| "forms-store-mutation-encode-failed".to_string())
}

fn admit_forms_store_mutation<P, M: protocol::OpBinary + protocol::Mutation<P>>(mutation: &M) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let retained_bytes = forms_store_mutation_retained_bytes(mutation)?;
    if retained_bytes > FORMS_STORE_MUTATION_MAXIMUM_BYTES {
        return Err("forms-store-mutation-envelope".into());
    }
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf::<P, M>(mutation, retained_bytes))
}

fn forms_store_inverse<P, M>(base: &P, mutation: &M) -> Result<Vec<M>, String>
where
    M: protocol::Mutation<P> + protocol::OpBinary,
{
    admit_forms_store_mutation::<P, M>(mutation)?;
    let inverse = protocol::ColdMutation::inverse(mutation, base).map_err(semio_framework_value::ValueError::into_message)?;
    if inverse.iter().any(|step| admit_forms_store_mutation::<P, M>(step).is_err()) {
        return Err("forms-store-inverse-mutation-envelope".into());
    }
    Ok(inverse)
}

/// 🪜️ The units of one preparation: each grows with the document, so the store can report progress and cancel between any two.
enum FormsStorePhase<P, M: protocol::Mutation<P>> {
    Inverse,
    Diff { inverse: Vec<M> },
    Apply { inverse: Vec<M>, diff: M::Diff },
}

impl<P, M: protocol::Mutation<P>> FormsStorePhase<P, M> {
    fn retire_cold(self) {
        let (inverse, diff) = match self {
            Self::Inverse => return,
            Self::Diff { inverse } => (inverse, None),
            Self::Apply { inverse, diff } => (inverse, Some(diff)),
        };
        inverse.into_iter().for_each(<M as protocol::Mutation<P>>::retire_cold);
        diff.into_iter().for_each(<M::Diff as protocol::MutationDiff<P>>::retire_cold);
    }
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub(super) struct FormsStorePreparationFactory<P, M> {
    prefix: &'static str,
    marker: std::marker::PhantomData<fn() -> (P, M)>,
}

impl<P, M> FormsStorePreparationFactory<P, M> {
    pub(super) fn new(prefix: &'static str) -> Self {
        Self { prefix, marker: std::marker::PhantomData }
    }
}

struct FormsStorePreparation<P: 'static, M: protocol::Mutation<P> + 'static> {
    owners: store::OneItemOwners<P, M>,
    phase: FormsStorePhase<P, M>,
    prefix: &'static str,
    pub(super) retained_bytes: usize,
    pub(super) checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

impl<P, M> store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<P, M> for FormsStorePreparationFactory<P, M>
where
    P: Clone + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static,
    M: protocol::Mutation<P> + protocol::OpBinary + semio_framework_value::retirement::RetireOwned + store::ArtifactCanonicalJsonTree + Send + Sync + 'static,
    M::Diff: Send,
{
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<M>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<M>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> { store::admit_artifact_batch_digest(edit, grant) }

    fn preflight(&self, mutation: &M, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("forms-store-lane".into());
        }
        admit_forms_store_mutation::<P, M>(mutation)
    }

    fn begin_demand(&self, _mutation: &M, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<FormsStorePreparation<P, M>>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &M, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        let demand = self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<P, M, M>>()
            .checked_add(demand.capacity_bytes)
            .ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "forms preparation header quote overflow"))
    }

    fn begin(&self, request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<P, M, M>, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<P, M>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<P, M, M>)> {
        let demand = match self.begin_demand(&request.mutation, request.lane) { Ok(demand) => demand, Err(error) => return Err((error, request)) };
        let progress = match demand.admit(grant.retained_grant()) { Ok(progress) => progress, Err(error) => return Err((error, request)) };
        let retained_bytes = forms_store_mutation_retained_bytes(&request.mutation).unwrap_or(FORMS_STORE_MUTATION_MAXIMUM_BYTES.saturating_add(1));
        if request.lane != store::os_store::store_schema::HistoryLane::Document
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_ID_BYTES
            || retained_bytes > FORMS_STORE_MUTATION_MAXIMUM_BYTES
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preparation rejected original publication authority"), request));
        }
        Ok((Box::new(FormsStorePreparation {
            owners: store::OneItemOwners::from_request(request),
            phase: FormsStorePhase::Inverse,
            prefix: self.prefix,
            retained_bytes,
            checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(),
            cancelled: false,
            last_work: 0,
        }), progress))
    }
}

impl<P, M> FormsStorePreparation<P, M>
where
    P: Clone + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static,
    M: protocol::Mutation<P> + protocol::OpBinary + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static,
    M::Diff: Send,
{
    /// 🪜️ Runs the parked unit under the original owners.
    fn advance_owned(&mut self) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
        let base = self.owners.base.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "forms-store-base-owner-missing"))?;
        let mutation = self.owners.mutation.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "forms-store-mutation-owner-missing"))?;
        let refused = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "forms-store-preparation-refused");
        let (post, inverse) = match std::mem::replace(&mut self.phase, FormsStorePhase::Inverse) {
            FormsStorePhase::Inverse => {
                let inverse = forms_store_inverse(base.get(), mutation).map_err(|_| refused())?;
                return Ok(self.turned(1, FormsStorePhase::Diff { inverse }));
            }
            FormsStorePhase::Diff { inverse } => {
                let diff = protocol::ColdMutation::diff(mutation, base.get()).into_parts().0;
                return Ok(self.turned(2, FormsStorePhase::Apply { inverse, diff }));
            }
            FormsStorePhase::Apply { inverse, diff } => {
                let post = protocol::apply_diff_cold(&diff, base.get()).map_err(|_| refused());
                <M::Diff as protocol::MutationDiff<P>>::retire_cold(diff);
                (post?, inverse)
            }
        };
        let authority = self.owners.authority.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "forms-store-authority-missing"))?;
        let forward = self.owners.mutation.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "forms-store-mutation-owner-missing"))?;
        let prepared = match authority.prepare_one_item(authority.next_edit(forward, inverse), std::sync::Arc::new(post)) {
            Ok(prepared) => prepared,
            Err((error, edit, post)) => {
                *self.owners.refused = Some((edit, post));
                return Err(error);
            }
        };
        self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 3, completed_items: 1, completed_bytes: self.retained_bytes as u64, digest: prepared.edit_digest() };
        *self.owners.prepared = Some(prepared);
        Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: self.retained_bytes, ..Default::default() }))
    }

    /// 👣️ Parks the next unit and reports this one.
    fn turned(&mut self, cursor: u32, next: FormsStorePhase<P, M>) -> store::os_store::one_item::ArtifactStoreOneItemPreparationStep {
        self.phase = next;
        self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor, ..self.checkpoint };
        store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Progress(self.checkpoint, semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, ..Default::default() })
    }
}

impl<P, M> store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<P, M> for FormsStorePreparation<P, M>
where
    P: Clone + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static,
    M: protocol::Mutation<P> + protocol::OpBinary + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static,
    M::Diff: Send,
{
    fn advance(&mut self, _body: usize, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::OriginalReceivingPrimary> {
        self.last_work = 0;
        if !grant.permits_one() || self.cancelled || self.owners.is_closing() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        if self.owners.refused.is_some() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation retains its original semantic refusal").into());
        }
        if self.owners.prepared.is_some() {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, Default::default()));
        }
        if grant.maximum_copy_bytes < self.retained_bytes || !receiving.prepare_work(1)? {
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
        }
        self.last_work = 1;
        let outcome = self.advance_owned();
        receiving.commit_work(u128::from(self.last_work))?;
        outcome.map_err(Into::into)
    }

    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { self.checkpoint }
    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<P, M>> { self.owners.prepared.as_ref() }
    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<P, M>> { self.owners.prepared.take() }
    fn last_turn_work(&self) -> u64 { self.last_work }
    fn has_pending_receiving_recovery(&self) -> bool { false }
    fn pending_receiving_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { None }
    fn finish_receiving_recovery(&mut self, _body: usize, _control: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> {
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "forms preparation has no pending receiving recovery").into()), work: 0 }
    }
    fn cancel(&mut self) { self.cancelled = true; }
    fn begin_close(&mut self) {
        std::mem::replace(&mut self.phase, FormsStorePhase::Inverse).retire_cold();
        self.owners.begin_close();
    }
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.owners.close_step(effect) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}
//#endregion 📬️StorePreparation
