//! 🔒 Holds a pool-owned query outcome between older and newer publications.

/// 🚧 One admitted query, including all older work and its complete owned outcome.
pub struct PublicationBarrier<P, O> {
    before: Option<P>,
    outcome: Option<O>,
    after: P,
    generation: u64,
    leased: bool,
}

/// 📨 The ordered values released after a query has completed.
#[cfg(test)]
pub struct BarrierRelease<P, O> {
    pub before: Option<P>,
    pub outcome: O,
    pub after: P,
}

impl<P: Default, O> PublicationBarrier<P, O> {
    /// 🎫 Reserves the exact position before the query is submitted to the actor.
    pub fn reserve(before: Option<P>) -> Self {
        Self { before, outcome: None, after: P::default(), generation: 0, leased: false }
    }

    /// 🛰️ Accumulates later background work behind the query.
    pub fn after_mut(&mut self) -> &mut P {
        &mut self.after
    }

    /// 📥 Fills the reserved position; duplicate completions remain owned by the caller.
    pub fn complete(&mut self, outcome: O) -> Result<(), O> {
        if self.outcome.is_some() || self.leased { return Err(outcome); }
        self.outcome = Some(outcome);
        Ok(())
    }

    /// ⏳ Keeps the barrier closed until its full outcome has arrived.
    pub fn ready(&self) -> bool {
        self.outcome.is_some()
    }

    /// 📤 Releases the older publication before the complete outcome; pending reservations remain held.
    #[cfg(test)]
    pub fn release(self) -> Result<BarrierRelease<P, O>, Self> {
        if !self.ready() { return Err(self); }
        let Self { before, outcome, after, .. } = self;
        Ok(BarrierRelease { before, outcome: outcome.expect("ready outcome"), after })
    }
}

/// 🗃️ Pool publication storage, with one outstanding ordered admission per instance.
pub struct PublicationStore<P, O> {
    background: std::collections::BTreeMap<u32, P>,
    barriers: std::collections::BTreeMap<u32, PublicationBarrier<P, O>>,
    checkouts: std::collections::BTreeMap<u32, u64>,
    generation: u64,
}

impl<P, O> Default for PublicationStore<P, O> {
    fn default() -> Self { Self { background: Default::default(), barriers: Default::default(), checkouts: Default::default(), generation: 0 } }
}

impl<P: Default, O> PublicationStore<P, O> {
    /// 🎫 Captures all older publication before admitting a query for this instance.
    pub fn reserve(&mut self, instance: u32) -> bool {
        if self.barriers.contains_key(&instance) || self.checkouts.contains_key(&instance) { return false; }
        let Some(generation) = self.generation.checked_add(1) else { return false };
        self.generation = generation;
        let before = self.background.remove(&instance);
        let mut barrier = PublicationBarrier::reserve(before);
        barrier.generation = generation;
        self.barriers.insert(instance, barrier);
        true
    }

    /// 🛑️ Admits a query only when older publication is already safe to carry.
    pub fn reserve_if(&mut self, instance: u32, allow: impl FnOnce(&P) -> bool) -> bool {
        if self.background.get(&instance).is_some_and(|publication| !allow(publication)) { return false; }
        self.reserve(instance)
    }

    /// ⏳ Identifies the exchange whose completion frames still belong to its full outcome.
    pub fn awaiting(&self, instance: u32) -> bool {
        self.barriers.get(&instance).is_some_and(|barrier| !barrier.ready() && !barrier.leased)
    }

    /// 📥 Fills the admitted query without losing a refused or duplicate result.
    pub fn complete(&mut self, instance: u32, outcome: O) -> Result<(), O> {
        match self.barriers.get_mut(&instance) {
            Some(barrier) => barrier.complete(outcome),
            None => Err(outcome),
        }
    }

    /// 🛰️ Appends later work behind an outstanding query.
    pub fn publication_mut(&mut self, instance: u32) -> &mut P {
        match self.barriers.get_mut(&instance) {
            Some(barrier) => barrier.after_mut(),
            None => self.background.entry(instance).or_default(),
        }
    }

    /// 📬 Refuses to overtake an outstanding query, even after its result arrives.
    pub fn take_background(&mut self, instance: u32) -> Option<P> {
        if self.barriers.contains_key(&instance) { None } else { self.background.remove(&instance) }
    }

    /// 🎫️ Holds the exact background drain before it takes its publication.
    pub fn start_background(&mut self, instance: u32) -> Option<u64> {
        if self.barriers.contains_key(&instance) || self.checkouts.contains_key(&instance) { return None; }
        let generation = self.generation.checked_add(1)?;
        self.generation = generation;
        self.checkouts.insert(instance, generation);
        Some(generation)
    }

    /// 📦️ Checks out older publication and prevents queries until its exact drain settles.
    #[cfg(test)]
    pub fn checkout_background(&mut self, instance: u32) -> Option<(P, u64)> {
        if !self.background.contains_key(&instance) { return None; }
        let generation = self.start_background(instance)?;
        Some((self.background.remove(&instance)?, generation))
    }

    /// 🔒️ Verifies the exact outstanding background checkout.
    pub fn background_held(&self, instance: u32, generation: u64) -> bool {
        self.checkouts.get(&instance) == Some(&generation)
    }

    /// ✅️ Releases only the exact completed background drain.
    pub fn finish_background(&mut self, instance: u32, generation: u64) -> bool {
        if self.checkouts.get(&instance) != Some(&generation) { return false; }
        self.checkouts.remove(&instance);
        true
    }

    /// 🗑️ Retires all publication custody when an instance is destroyed.
    pub fn forget(&mut self, instance: u32) {
        self.background.remove(&instance);
        self.barriers.remove(&instance);
        self.checkouts.remove(&instance);
    }
}

/// 📨 A temporarily borrowed publication; abandoning it returns its remaining custody to the pool.
pub struct PublicationLease<P: Default, O> {
    store: std::sync::Arc<std::sync::Mutex<PublicationStore<P, O>>>,
    instance: u32,
    generation: u64,
    before: Option<P>,
    outcome: Option<O>,
    committed: bool,
    wake: fn(),
}

impl<P: Default, O> PublicationLease<P, O> {
    /// 📬 Takes one ready publication while keeping newer work behind its barrier.
    pub fn take(store: std::sync::Arc<std::sync::Mutex<PublicationStore<P, O>>>, instance: u32, wake: fn()) -> Option<Self> {
        let (generation, before, outcome) = {
            let mut state = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let barrier = state.barriers.get_mut(&instance)?;
            if barrier.leased { return None; }
            let outcome = barrier.outcome.take()?;
            barrier.leased = true;
            (barrier.generation, barrier.before.take(), outcome)
        };
        Some(Self { store, instance, generation, before, outcome: Some(outcome), committed: false, wake })
    }

    /// 🪪️ Checks the instance that owns this exact publication lease.
    pub fn owns_instance(&self, instance: u32) -> bool { self.instance == instance }

    /// 📖 Borrows the older publication while the barrier remains closed.
    pub fn before_mut(&mut self) -> Option<&mut P> { self.before.as_mut() }

    /// ✅ Acknowledges the older publication after it has been completely applied.
    pub fn acknowledge_before(&mut self) { self.before = None; }

    /// 📖 Borrows the outcome only after the older publication has been acknowledged.
    pub fn outcome_mut(&mut self) -> Option<&mut O> {
        if self.before.is_some() { None } else { self.outcome.as_mut() }
    }

    /// ⏸️ Returns custody without scheduling a retry when a consumer cannot yet apply it.
    pub fn suspend(mut self) {
        self.wake = || {};
    }

    /// ✅ Releases newer publications after the caller has applied every held field in order.
    pub fn commit(mut self) -> Result<(), Self> {
        if self.before.is_some() || self.outcome.is_none() { return Err(self); }
        {
            let mut state = self.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if !state.barriers.get(&self.instance).is_some_and(|barrier| barrier.generation == self.generation && barrier.leased) { drop(state); return Err(self); }
            let barrier = state.barriers.remove(&self.instance).expect("leased barrier");
            state.background.insert(self.instance, barrier.after);
        }
        self.outcome = None;
        self.committed = true;
        (self.wake)();
        Ok(())
    }
}

impl<P: Default, O> Drop for PublicationLease<P, O> {
    fn drop(&mut self) {
        if self.committed { return; }
        let restored = {
            let mut state = self.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(barrier) = state.barriers.get_mut(&self.instance).filter(|barrier| barrier.generation == self.generation && barrier.leased) {
                barrier.before = self.before.take();
                barrier.outcome = self.outcome.take();
                barrier.leased = false;
                true
            } else { false }
        };
        if restored { (self.wake)(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct Outcome { frames: Vec<u8>, surfaces: Vec<u8>, ingress: u8, effects: Vec<u8>, typed: Vec<u8> }

    #[test]
    fn checked_out_publication_blocks_query_until_exact_acknowledgement() {
        let mut store = PublicationStore::<Vec<u8>, ()>::default();
        store.publication_mut(7).push(1);
        let (publication, ticket) = store.checkout_background(7).unwrap();
        assert_eq!(publication, vec![1]);
        assert!(!store.reserve_if(7, Vec::is_empty));
        assert!(!store.finish_background(7, ticket + 1));
        assert!(store.finish_background(7, ticket));
        assert!(store.reserve_if(7, Vec::is_empty));
        store.forget(7);
        store.publication_mut(7).push(2);
        let (_, stale) = store.checkout_background(7).unwrap();
        store.forget(7);
        store.publication_mut(7).push(3);
        let (_, current) = store.checkout_background(7).unwrap();
        assert!(!store.finish_background(7, stale));
        assert!(!store.reserve_if(7, Vec::is_empty));
        assert!(store.finish_background(7, current));
    }

    #[test]
    fn conditional_reservation_preserves_unapplied_older_work() {
        let mut store = PublicationStore::<Vec<u8>, ()>::default();
        store.publication_mut(7).push(1);
        assert!(!store.reserve_if(7, Vec::is_empty));
        assert_eq!(store.take_background(7), Some(vec![1]));
        assert!(store.reserve_if(7, Vec::is_empty));
    }

    #[test]
    fn pending_barrier_retains_older_publication_and_all_outcome_fields() {
        let barrier = PublicationBarrier::reserve(Some(vec![1]));
        let mut barrier = match barrier.release() { Err(barrier) => barrier, Ok(_) => panic!("pending barrier released") };
        barrier.after_mut().push(8);
        barrier.after_mut().push(9);
        let full = Outcome { frames: vec![2], surfaces: vec![3], ingress: 4, effects: vec![5], typed: vec![6] };
        assert!(barrier.complete(full).is_ok());
        let duplicate = Outcome { frames: vec![7], surfaces: vec![], ingress: 0, effects: vec![], typed: vec![] };
        assert_eq!(barrier.complete(duplicate).unwrap_err().frames, vec![7]);
        let released = match barrier.release() { Ok(released) => released, Err(_) => panic!("completed barrier withheld") };
        assert_eq!(released.before, Some(vec![1]));
        assert_eq!(released.after, vec![8, 9]);
        assert_eq!(released.outcome, Outcome { frames: vec![2], surfaces: vec![3], ingress: 4, effects: vec![5], typed: vec![6] });
    }

    #[test]
    fn interleaved_publications_cannot_overtake_a_pending_or_completed_query() {
        let mut store = PublicationStore::<Vec<u8>, Outcome>::default();
        store.publication_mut(4).push(1);
        assert!(store.reserve(4));
        assert!(!store.reserve(4));
        store.publication_mut(4).push(3);
        store.publication_mut(5).push(7);
        assert_eq!(store.take_background(4), None);
        assert_eq!(store.take_background(5), Some(vec![7]));
        let full = Outcome { frames: vec![2], surfaces: vec![4], ingress: 5, effects: vec![6], typed: vec![7] };
        assert!(store.complete(4, full).is_ok());
        store.publication_mut(4).push(8);
        assert_eq!(store.take_background(4), None);
        let barrier = store.barriers.remove(&4).unwrap();
        let result = match barrier.release() { Ok(result) => result, Err(_) => panic!("completed barrier withheld") };
        assert_eq!(result.before, Some(vec![1]));
        assert_eq!(result.outcome.frames, vec![2]);
        assert_eq!(result.outcome.surfaces, vec![4]);
        assert_eq!(result.outcome.ingress, 5);
        assert_eq!(result.outcome.effects, vec![6]);
        assert_eq!(result.outcome.typed, vec![7]);
        assert_eq!(result.after, vec![3, 8]);
    }


    #[test]
    fn cancelled_lease_restores_custody_and_blocks_later_publication_until_acknowledged() {
        let store = std::sync::Arc::new(std::sync::Mutex::new(PublicationStore::<Vec<u8>, Outcome>::default()));
        {
            let mut state = store.lock().unwrap();
            state.publication_mut(4).push(1);
            assert!(state.reserve(4));
            assert!(state.complete(4, Outcome { frames: vec![2], surfaces: vec![3], ingress: 4, effects: vec![5], typed: vec![6] }).is_ok());
            state.publication_mut(4).push(7);
        }
        let lease = PublicationLease::take(store.clone(), 4, || {}).unwrap();
        assert!(store.lock().unwrap().complete(4, Outcome { frames: vec![], surfaces: vec![], ingress: 0, effects: vec![], typed: vec![] }).is_err());
        assert!(PublicationLease::take(store.clone(), 4, || {}).is_none());
        let lease = match lease.commit() { Err(lease) => lease, Ok(()) => panic!("unapplied outcome committed") };
        drop(lease);
        let mut lease = PublicationLease::take(store.clone(), 4, || {}).unwrap();
        assert!(lease.outcome_mut().is_none());
        assert_eq!(lease.before_mut(), Some(&mut vec![1]));
        lease.acknowledge_before();
        let outcome = lease.outcome_mut().unwrap();
        assert_eq!((&outcome.frames, &outcome.surfaces, outcome.ingress, &outcome.effects, &outcome.typed), (&vec![2], &vec![3], 4, &vec![5], &vec![6]));
        store.lock().unwrap().publication_mut(4).push(8);
        assert!(store.lock().unwrap().take_background(4).is_none());
        assert!(lease.commit().is_ok());
        assert_eq!(store.lock().unwrap().take_background(4), Some(vec![7, 8]));
    }


    #[test]
    fn retired_owner_lease_cannot_restore_into_a_new_generation() {
        let store = std::sync::Arc::new(std::sync::Mutex::new(PublicationStore::<Vec<u8>, u8>::default()));
        {
            let mut state = store.lock().unwrap();
            assert!(state.reserve(4));
            assert!(state.complete(4, 1).is_ok());
        }
        let old = PublicationLease::take(store.clone(), 4, || {}).unwrap();
        {
            let mut state = store.lock().unwrap();
            state.forget(4);
            assert!(state.reserve(4));
            assert!(state.complete(4, 2).is_ok());
        }
        let old = match old.commit() { Err(old) => old, Ok(()) => panic!("stale lease committed") };
        drop(old);
        let mut current = PublicationLease::take(store.clone(), 4, || {}).unwrap();
        assert_eq!(current.outcome_mut(), Some(&mut 2));
        assert!(current.commit().is_ok());
    }

}
