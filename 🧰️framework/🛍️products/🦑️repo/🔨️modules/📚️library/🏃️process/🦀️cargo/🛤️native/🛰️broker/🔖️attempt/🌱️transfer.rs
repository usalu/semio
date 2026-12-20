use super::{
    AdmittedPeer, Handoff,
    wire::{Frame, Operation},
};
use crate::growth::pending::{Attached, Claim, Deferred, Owner, Status};
use std::sync::{Arc, atomic::AtomicBool};
use std::time::Duration;

/// 🧮 Exact compiler unit and funded amount in the owned source scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GrowthUnit {
    source_digest: String,
    local_input_key: String,
    unit: String,
    predicted_bytes: u64,
    extra_megabytes: u64,
}

pub(crate) struct Carried<T, E>(Handoff<Deferred<GrowthUnit, T, E>>);

impl AdmittedPeer {
    pub(crate) fn growth_unit(&self, unit: &str, predicted_bytes: u64, extra_megabytes: u64) -> Option<GrowthUnit> {
        if unit.is_empty() || predicted_bytes == 0 || extra_megabytes == 0 {
            return None;
        }
        Some(GrowthUnit { source_digest: self.source.clone(), local_input_key: self.input_digest.clone(), unit: unit.to_owned(), predicted_bytes, extra_megabytes })
    }

    pub(crate) fn detach_growth<T, E>(&self, frame: &Frame, gone: &AtomicBool, exact: &GrowthUnit, owner: &Owner<GrowthUnit, T, E>, attached: &Attached<GrowthUnit, T, E>) -> Option<Carried<T, E>>
    where
        T: Send + 'static,
        E: Send + 'static,
    {
        if frame.op != Operation::GrowthDetach || exact.source_digest != self.source || exact.local_input_key != self.input_digest {
            return None;
        }
        self.detach(frame.attempt, &frame.source_digest, &frame.local_input_key, gone, || {
            let deferred = owner.handoff_matching(attached, exact)?;
            let withdraw = Arc::new(deferred.cancellation());
            Some((deferred, withdraw))
        })
        .map(Carried)
    }

    pub(super) fn recarry_growth<T, E>(&self, frame: &Frame, gone: &AtomicBool, exact: &GrowthUnit, previous: Carried<T, E>) -> Option<Carried<T, E>> {
        if frame.op != Operation::GrowthDetach || !previous.matches(self, exact) {
            return None;
        }
        let Handoff { withdraw, carried, .. } = previous.0;
        self.detach(frame.attempt, &frame.source_digest, &frame.local_input_key, gone, || Some((carried, withdraw))).map(Carried)
    }

    pub(crate) fn claim_growth<T, E>(&self, carried: &Carried<T, E>, exact: &GrowthUnit, owner: &Owner<GrowthUnit, T, E>) -> Option<Claim<T, E>> {
        self.with_carried(&carried.0, |deferred| owner.claim(deferred, exact))
    }
}

impl<T, E> Carried<T, E> {
    pub(super) fn sequence(&self) -> u64 {
        self.0.sequence
    }

    pub(super) fn matches(&self, peer: &AdmittedPeer, exact: &GrowthUnit) -> bool {
        self.0.carried.matches(exact) && peer.with_carried(&self.0, |_| ()).is_some()
    }

    pub(crate) fn wait_ready(&self, wait: Duration) -> Status {
        if !self.0.ready_to_resume() {
            return Status::Closed;
        }
        let status = self.0.carried.wait_ready(wait);
        if self.0.ready_to_resume() { status } else { Status::Closed }
    }
}
