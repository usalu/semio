//! 📬️ The original owners of one one-item Store preparation and the effect-shaped ladder that closes them.

use semio_framework_value_snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands, SnapshotRead};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, OriginalRetirementPoll, RetainedAllocationEffect, RetirementPollExit, SnapshotRetirementFactory};
use semio_os_store_one_item_publication::{ArtifactStoreOneItemLiveAuthority, ArtifactStoreOneItemPrepared, ArtifactStoreOneItemPreparationRequest};
use semio_os_spr::Edit;
use semio_framework_value::retained_clone::{admit_retained_clone_close, admit_retained_clone_progress, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::{FactoryAuthority, FactoryRetirement, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::{size_of, ManuallyDrop};
use std::sync::Arc;
use super::returned_custody::{close_returned_edit, close_returned_post, returned_edit_demands, returned_post_demands};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🧳️ Every original owner a one-item preparation holds, each retired in its own fully granted turn.
///
/// 🧩️ A preparation embeds one and keeps only its domain scalars beside it: `base`, `mutation` and `authority` come from the
/// transferred request ([`OneItemOwners::from_request`]); `inverse`, `candidate`, `sealed`, `refused` and `failure` are the
/// staging slots a domain moves its in-flight results through; `prepared` is the sealed publication. `begin_close` then
/// `close_step` (with the four `close_demands` quotes) implement the preparation's whole close contract.
pub struct OneItemOwners<P: 'static, M: 'static> {
    pub base: ManuallyDrop<Option<SnapshotRead<P>>>,
    pub mutation: ManuallyDrop<Option<M>>,
    pub inverse: ManuallyDrop<Option<Vec<M>>>,
    pub candidate: ManuallyDrop<Option<(P, Vec<M>, M)>>,
    pub sealed: ManuallyDrop<Option<(P, Edit<M>)>>,
    pub refused: ManuallyDrop<Option<(Edit<M>, Arc<P>)>>,
    pub failure: ManuallyDrop<Option<ValueError>>,
    returned_edit: ManuallyDrop<Option<Edit<M>>>,
    returned_edit_close: ManuallyDrop<Option<semio_os_store_ledger::edit_retirement::ArtifactStoreDecodedEditRetirement<M>>>,
    returned_post: ManuallyDrop<Option<Arc<P>>>,
    pub authority: ManuallyDrop<Option<Arc<ArtifactStoreOneItemLiveAuthority>>>,
    pub prepared: ManuallyDrop<Option<ArtifactStoreOneItemPrepared<P, M>>>,
    pub mutation_retirement: ManuallyDrop<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<M>>>>,
    pub snapshot_retirement: ManuallyDrop<Option<Arc<dyn SnapshotRetirementFactory<P>>>>,
    pub active: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    pub factories: ManuallyDrop<[Option<FactoryAuthority>; 2]>,
    pub closing: bool,
}

impl<P: 'static, M: 'static> OneItemOwners<P, M> {
    fn all_empty(&self) -> bool {
        self.base.is_none()
            && self.mutation.is_none()
            && self.inverse.is_none()
            && self.candidate.is_none()
            && self.sealed.is_none()
            && self.refused.is_none()
            && self.returned_edit.is_none()
            && self.returned_edit_close.is_none()
            && self.returned_post.is_none()
            && self.failure.is_none()
            && self.authority.is_none()
            && self.prepared.is_none()
            && self.mutation_retirement.is_none()
            && self.snapshot_retirement.is_none()
            && self.active.is_none()
            && self.factories.iter().all(Option::is_none)
    }

    /// 🔒️ Starts the close; no further preparation work may be admitted.
    pub fn begin_close(&mut self) {
        self.closing = true;
    }

    pub fn is_closing(&self) -> bool {
        self.closing
    }

    /// 🏁️ True once the close began and every original owner has been retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.all_empty()
    }
}

impl<P: 'static, M: 'static> Drop for OneItemOwners<P, M> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.all_empty(), "one-item preparation must retain its original owners until supplied-grant terminal closure");
    }
}

impl<P: RetireOwned + Send + Sync + 'static, M: RetireOwned + Send + 'static> OneItemOwners<P, M> {
    /// 🌱️ Takes ownership of the exact request bundle the Store transferred.
    pub fn from_request(request: ArtifactStoreOneItemPreparationRequest<P, M, M>) -> Self {
        let ArtifactStoreOneItemPreparationRequest { operation: _, generation: _, base_revision: _, lane: _, authority, base, mutation, mutation_retirement, snapshot_retirement } = request;
        Self {
            base: ManuallyDrop::new(Some(base)),
            mutation: ManuallyDrop::new(Some(mutation)),
            inverse: ManuallyDrop::new(None),
            candidate: ManuallyDrop::new(None),
            sealed: ManuallyDrop::new(None),
            refused: ManuallyDrop::new(None), returned_edit: ManuallyDrop::new(None), returned_edit_close: ManuallyDrop::new(None), returned_post: ManuallyDrop::new(None),
            failure: ManuallyDrop::new(None),
            authority: ManuallyDrop::new(Some(authority)),
            prepared: ManuallyDrop::new(None),
            mutation_retirement: ManuallyDrop::new(Some(mutation_retirement)),
            snapshot_retirement: ManuallyDrop::new(Some(snapshot_retirement)),
            active: ManuallyDrop::new(None),
            factories: ManuallyDrop::new(Default::default()),
            closing: false,
        }
    }

    /// 🧪️ Owners holding only a mutation and the two installed issuers, detached from any Store request — for conformance
    /// laws of a preparation's cancel and close behaviour, which need no base root or publication authority.
    pub fn detached(mutation: M, mutation_retirement: Arc<dyn ArtifactOwnedValueRetirementFactory<M>>, snapshot_retirement: Arc<dyn SnapshotRetirementFactory<P>>) -> Self {
        Self {
            base: ManuallyDrop::new(None),
            mutation: ManuallyDrop::new(Some(mutation)),
            inverse: ManuallyDrop::new(None),
            candidate: ManuallyDrop::new(None),
            sealed: ManuallyDrop::new(None),
            refused: ManuallyDrop::new(None), returned_edit: ManuallyDrop::new(None), returned_edit_close: ManuallyDrop::new(None), returned_post: ManuallyDrop::new(None),
            failure: ManuallyDrop::new(None),
            authority: ManuallyDrop::new(None),
            prepared: ManuallyDrop::new(None),
            mutation_retirement: ManuallyDrop::new(Some(mutation_retirement)),
            snapshot_retirement: ManuallyDrop::new(Some(snapshot_retirement)),
            active: ManuallyDrop::new(None),
            factories: ManuallyDrop::new(Default::default()),
            closing: false,
        }
    }

    /// 🧪️ Captures the caller's exact returned edit, post root and retirement issuers for durable fixture closure; public only because the durable-group testing helpers of another crate construct it, and only under `durable-group-testing`.
    #[cfg(feature = "durable-group-testing")]
    #[doc(hidden)]
    pub fn from_returned(edit: Edit<M>, post: Arc<P>, mutation_retirement: Arc<dyn ArtifactOwnedValueRetirementFactory<M>>, snapshot_retirement: Arc<dyn SnapshotRetirementFactory<P>>) -> Self {
        Self { base: ManuallyDrop::new(None), mutation: ManuallyDrop::new(None), inverse: ManuallyDrop::new(None), candidate: ManuallyDrop::new(None), sealed: ManuallyDrop::new(None), refused: ManuallyDrop::new(Some((edit, post))), returned_edit: ManuallyDrop::new(None), returned_edit_close: ManuallyDrop::new(None), returned_post: ManuallyDrop::new(None), failure: ManuallyDrop::new(None), authority: ManuallyDrop::new(None), prepared: ManuallyDrop::new(None), mutation_retirement: ManuallyDrop::new(Some(mutation_retirement)), snapshot_retirement: ManuallyDrop::new(Some(snapshot_retirement)), active: ManuallyDrop::new(None), factories: ManuallyDrop::new(Default::default()), closing: false }
    }
    /// 📮️ Quotes returned fixture closure before handing its originals to their captured retirement authorities; public only for the durable-group testing helpers of another crate, and only under `durable-group-testing`.
    #[cfg(feature = "durable-group-testing")]
    #[doc(hidden)]
    pub fn begin_returned_close(&mut self) -> Result<(), ValueError> {
        if let Some((edit, post)) = self.refused.take() {
            let mutations = self.mutation_retirement.take().expect("original returned mutation issuer");
            let snapshots = self.snapshot_retirement.take().expect("original returned snapshot issuer");
            let birth = ArtifactStoreOneItemPrepared::<P, M>::retirement_birth_demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: birth.capacity_bytes, maximum_release_bytes: 0, maximum_depth: birth.depth };
            match semio_os_store_one_item_publication::prepared_retirement::ArtifactStorePreparedRetirement::admit_returned(edit, post, mutations, snapshots, grant) {
                Ok((owner, progress)) => { assert!(progress.fits(grant)); *self.active = Some(owner); }
                Err((error, edit, post, mutations, snapshots)) => { *self.refused = Some((edit, post)); *self.mutation_retirement = Some(mutations); *self.snapshot_retirement = Some(snapshots); return Err(error); }
            }
        }
        self.begin_close();
        Ok(())
    }
    /// 📏️ Quotes the single indivisible turn the next close action will spend.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let nested = |mut demand: RetirementDemand| -> Result<RetirementDemand, ValueError> {
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "preparation close depth overflow"))?;
            Ok(demand)
        };
        if let Some(active) = self.active.as_ref() {
            return nested(artifact_retirement_box_demands(active, body)?);
        }
        if self.prepared.is_some() {
            let birth = ArtifactStoreOneItemPrepared::<P, M>::retirement_birth_demand();
            let copy_bytes = size_of::<Option<ArtifactStoreOneItemPrepared<P, M>>>() + size_of::<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<M>>>>() + size_of::<Option<Arc<dyn SnapshotRetirementFactory<P>>>>() + size_of::<Option<Box<dyn ErasedSnapshotRetirement>>>() + birth.capacity_bytes;
            return Ok(RetirementDemand { copy_bytes, capacity_bytes: birth.capacity_bytes, depth: birth.depth + 1, ..Default::default() });
        }
        if self.mutation.is_some() {
            return nested(artifact_retirement_owned_birth_demands(&*self.mutation)?);
        }
        if self.inverse.is_some() {
            return nested(artifact_retirement_owned_birth_demands(&*self.inverse)?);
        }
        if self.candidate.is_some() {
            return nested(artifact_retirement_owned_birth_demands(&*self.candidate)?);
        }
        if self.sealed.is_some() {
            return nested(artifact_retirement_owned_birth_demands(&*self.sealed)?);
        }
        if self.refused.is_some() {
            return nested(RetirementDemand { copy_bytes: 2 * size_of::<(Edit<M>, Arc<P>)>(), depth: 1, ..Default::default() });
        }
        if self.returned_edit.is_some() || self.returned_edit_close.is_some() {
            return nested(returned_edit_demands(&self.returned_edit, &self.returned_edit_close, body)?);
        }
        if self.returned_post.is_some() {
            return nested(returned_post_demands(&self.returned_post, &self.snapshot_retirement)?);
        }
        if self.failure.is_some() {
            return nested(artifact_retirement_owned_birth_demands(&*self.failure)?);
        }
        if self.base.is_some() {
            return nested(artifact_retirement_owned_birth_demands(&*self.base)?);
        }
        if let Some(authority) = self.authority.as_ref() {
            let birth = authority.retirement_birth_demand();
            let copy_bytes = size_of::<Option<Arc<ArtifactStoreOneItemLiveAuthority>>>() + size_of::<Option<Box<dyn ErasedSnapshotRetirement>>>() + birth.capacity_bytes;
            return Ok(RetirementDemand { copy_bytes, capacity_bytes: birth.capacity_bytes, depth: birth.depth + 1, ..Default::default() });
        }
        if self.mutation_retirement.is_some() || self.snapshot_retirement.is_some() {
            return Ok(RetirementDemand { copy_bytes: size_of::<Arc<dyn FactoryRetirement>>(), depth: 1, ..Default::default() });
        }
        self.factories.iter().find_map(Option::as_ref).map_or(Ok(Default::default()), |factory| nested(factory.demands(body)?))
    }

    /// ⏱️ Selects the actual close child or the next bounded inline ownership transfer.
    pub fn next_close_work(&self, body: usize) -> Result<u64, ValueError> {
        if !self.closing || self.terminal_is_empty() { return Ok(0); }
        let selected = |work: u64| if work == 0 { Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "nonterminal preparation child has no positive selected Work quote")) } else { Ok(work) };
        if let Some(active) = self.active.as_ref() { return if active.terminal_is_empty() { Ok(1) } else { selected(active.next_computational_work(body)?) }; }
        if self.prepared.is_some() || self.mutation.is_some() || self.inverse.is_some() || self.candidate.is_some() || self.sealed.is_some() || self.refused.is_some() { return Ok(1); }
        if let Some(owner) = self.returned_edit_close.as_ref() { return if owner.terminal_is_empty() { Ok(1) } else { selected(owner.next_computational_work(body)?) }; }
        if self.returned_edit.is_some() || self.returned_post.is_some() || self.failure.is_some() || self.base.is_some() || self.authority.is_some() || self.mutation_retirement.is_some() || self.snapshot_retirement.is_some() { return Ok(1); }
        if let Some(factory) = self.factories.iter().find_map(Option::as_ref) {
            let work = factory.next_computational_work(body)?;
            if !factory.terminal_is_empty() && work == 0 { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "nonterminal preparation factory has no positive selected Work quote")); }
            return work.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "preparation factory close Work overflow"));
        }
        Err(ValueError::invariant("nonterminal preparation lost its original close owner"))
    }

    /// ♻️ Retires exactly one original owner (or one child turn of it) under the effect's grant; a pending child keeps every owner.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let result = self.close_ladder(effect);
        RetirementPollExit::settle(effect, result)
    }

    fn close_ladder(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        let grant = effect.grant();
        let empty = RetainedCloneProgress::default();
        if !self.closing || grant.maximum_items == 0 {
            return Ok(RetainedCloneStep::Progress(empty));
        }
        if self.terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(empty));
        }
        let demand = self.close_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth.max(1) {
            return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "preparation close exceeds original depth").into());
        }
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes {
            return Ok(RetainedCloneStep::Progress(empty));
        }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        if self.active.is_some() {
            let step = RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.active, child.maximum_copy_bytes, &mut effect.nested(child)))?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.prepared.is_some() {
            if self.mutation_retirement.is_none() || self.snapshot_retirement.is_none() {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "preparation retains its original installed issuers").into());
            }
            if effect.actual().is_some() { return Err(ValueError::invariant("prepared close birth allocation marker is occupied").into()); }
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            *effect.actual() = Some(0);
            let original = self.prepared.take().expect("observed original prepared candidate");
            let mutations = self.mutation_retirement.take().expect("original mutation issuer");
            let snapshots = self.snapshot_retirement.take().expect("original snapshot issuer");
            let child = RetainedCloneGrant { maximum_copy_bytes: child.maximum_copy_bytes - demand.copy_bytes, ..child };
            return match original.admit_retirement(mutations, snapshots, child) {
                Ok((owner, mut progress)) => {
                    *effect.actual() = Some(progress.retained_capacity_bytes);
                    *self.active = Some(owner);
                    admit_retained_clone_progress(child, progress, "original prepared close birth")?;
                    if progress.retained_capacity_bytes != demand.capacity_bytes {
                        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "preparation child changed its actual admitted birth").into());
                    }
                    progress.copied_bytes = progress.copied_bytes.checked_add(demand.copy_bytes).ok_or_else(|| ValueError::invariant("prepared close copy receipt overflow"))?;
                    Ok(RetainedCloneStep::Progress(progress))
                }
                Err((error, original, mutations, snapshots)) => {
                    *self.prepared = Some(original);
                    *self.mutation_retirement = Some(mutations);
                    *self.snapshot_retirement = Some(snapshots);
                    Err(error.into())
                }
            };
        }
        if self.mutation.is_some() {
            return artifact_retirement_admit_owned(&mut self.mutation, &mut self.active, &mut effect.nested(child)).result.map_err(Into::into);
        }
        if self.inverse.is_some() {
            return artifact_retirement_admit_owned(&mut self.inverse, &mut self.active, &mut effect.nested(child)).result.map_err(Into::into);
        }
        if self.candidate.is_some() {
            return artifact_retirement_admit_owned(&mut self.candidate, &mut self.active, &mut effect.nested(child)).result.map_err(Into::into);
        }
        if self.sealed.is_some() {
            return artifact_retirement_admit_owned(&mut self.sealed, &mut self.active, &mut effect.nested(child)).result.map_err(Into::into);
        }
        if self.refused.is_some() {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            let (edit, post) = self.refused.take().ok_or_else(|| ValueError::invariant("returned edit and post absent"))?;
            *self.returned_edit = Some(edit);
            *self.returned_post = Some(post);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * size_of::<(Edit<M>, Arc<P>)>(), ..Default::default() }));
        }
        if self.returned_edit.is_some() || self.returned_edit_close.is_some() {
            if let Some(step) = close_returned_edit(&mut self.returned_edit, &mut self.returned_edit_close, &mut self.mutation_retirement, &mut effect.nested(child))? { return Ok(step); }
        }
        if self.returned_post.is_some() {
            if let Some(step) = close_returned_post(&mut self.returned_post, &self.snapshot_retirement, &mut self.active, &mut effect.nested(child))? { return Ok(step); }
        }
        if self.failure.is_some() {
            return artifact_retirement_admit_owned(&mut self.failure, &mut self.active, &mut effect.nested(child)).result.map_err(Into::into);
        }
        if self.base.is_some() {
            return artifact_retirement_admit_owned(&mut self.base, &mut self.active, &mut effect.nested(child)).result.map_err(Into::into);
        }
        if self.authority.is_some() {
            if effect.actual().is_some() { return Err(ValueError::invariant("authority close birth allocation marker is occupied").into()); }
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            *effect.actual() = Some(0);
            let authority = self.authority.take().expect("selected original authority");
            let child = RetainedCloneGrant { maximum_copy_bytes: child.maximum_copy_bytes - demand.copy_bytes, ..child };
            return match authority.retire(child) {
                Ok((owner, mut progress)) => {
                    *effect.actual() = Some(progress.retained_capacity_bytes);
                    *self.active = Some(owner);
                    admit_retained_clone_progress(child, progress, "original preparation authority close birth")?;
                    if progress.retained_capacity_bytes != demand.capacity_bytes {
                        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "preparation authority changed admitted birth").into());
                    }
                    progress.copied_bytes = progress.copied_bytes.checked_add(demand.copy_bytes).ok_or_else(|| ValueError::invariant("authority close copy receipt overflow"))?;
                    Ok(RetainedCloneStep::Progress(progress))
                }
                Err((error, original)) => {
                    *self.authority = Some(original);
                    Err(error.into())
                }
            };
        }
        if self.mutation_retirement.is_some() {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            let factory = self.mutation_retirement.take().expect("selected original mutation factory");
            let factory: Arc<dyn FactoryRetirement> = factory;
            self.factories[0] = Some(FactoryAuthority::new(factory));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty }));
        }
        if self.snapshot_retirement.is_some() {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            let factory = self.snapshot_retirement.take().expect("selected original snapshot factory");
            let factory: Arc<dyn FactoryRetirement> = factory;
            self.factories[1] = Some(FactoryAuthority::new(factory));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty }));
        }
        let slot = self.factories.iter_mut().find(|slot| slot.is_some()).expect("original preparation factory alias");
        let factory = slot.as_mut().expect("original preparation factory alias");
        let step = RetirementPollExit::resume(factory.step(child.maximum_copy_bytes, &mut effect.nested(child)))?;
        let step = admit_retained_clone_close(child, step, factory.terminal_is_empty(), "original preparation factory close")?;
        if factory.terminal_is_empty() {
            if !effect.performed(1)? { return Err(ValueError::invariant("preparation factory terminal removal lost its admitted Work").into()); }
            *slot = None;
        }
        Ok(if self.all_empty() { RetainedCloneStep::Complete(step.progress()) } else { RetainedCloneStep::Progress(step.progress()) })
    }
}
