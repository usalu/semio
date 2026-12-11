//! 🫙️ Bounded original replay outcome custody.

use super::*;

/// 🪪️ Exact original replay owner, including the actor activation generation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OriginalReplayOutcomeOwner { pub instance: u32, pub actor: ActorId, pub job: u64 }

enum OriginalReplayOutcomeSlot<T> { Reserved(OriginalReplayOutcomeOwner), Ready(OriginalReplayOutcomeOwner, T) }

/// 🫙️ Bounded original-turn custody reserved before a guest crossing.
pub struct OriginalReplayOutcomes<T> { slots: Vec<Option<OriginalReplayOutcomeSlot<T>>> }

impl<T> OriginalReplayOutcomes<T> {
    pub fn new(capacity: usize) -> Self { Self { slots: (0..capacity).map(|_| None).collect() } }
    pub fn is_occupied(&self, instance: u32) -> bool {
        self.slots.iter().flatten().any(|slot| match slot { OriginalReplayOutcomeSlot::Reserved(current) | OriginalReplayOutcomeSlot::Ready(current, _) => current.instance == instance })
    }
    pub fn can_reserve(&self, owner: OriginalReplayOutcomeOwner) -> bool {
        self.slots.iter().any(Option::is_none) && !self.slots.iter().flatten().any(|slot| match slot { OriginalReplayOutcomeSlot::Reserved(current) | OriginalReplayOutcomeSlot::Ready(current, _) => current.instance == owner.instance })
    }
    pub fn reserve(&mut self, owner: OriginalReplayOutcomeOwner) -> bool {
        if !self.can_reserve(owner) { return false; }
        *self.slots.iter_mut().find(|slot| slot.is_none()).expect("checked free replay outcome slot") = Some(OriginalReplayOutcomeSlot::Reserved(owner));
        true
    }
    pub fn publish(&mut self, owner: OriginalReplayOutcomeOwner, outcome: T) {
        let slot = self.slots.iter_mut().find(|slot| matches!(slot, Some(OriginalReplayOutcomeSlot::Reserved(current)) if *current == owner)).expect("original replay reservation remains exact");
        *slot = Some(OriginalReplayOutcomeSlot::Ready(owner, outcome));
    }
    pub fn release(&mut self, owner: OriginalReplayOutcomeOwner) {
        if let Some(slot) = self.slots.iter_mut().find(|slot| matches!(slot, Some(OriginalReplayOutcomeSlot::Reserved(current)) if *current == owner)) { *slot = None; }
    }
    pub fn take(&mut self, owner: OriginalReplayOutcomeOwner) -> Option<T> {
        let slot = self.slots.iter_mut().find(|slot| matches!(slot, Some(OriginalReplayOutcomeSlot::Ready(current, _)) if *current == owner))?;
        match slot.take() { Some(OriginalReplayOutcomeSlot::Ready(_, outcome)) => Some(outcome), _ => unreachable!() }
    }
}

