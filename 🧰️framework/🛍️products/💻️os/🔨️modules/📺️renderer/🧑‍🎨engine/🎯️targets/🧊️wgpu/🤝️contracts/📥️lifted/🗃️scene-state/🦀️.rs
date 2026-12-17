//! 🗃️ Admitted surface map: the bounded, epoch-checked slot table every per-surface registry of the renderer keeps (token, fault, rejection, close owner and the map itself), lifted out of the scene state for the `contracts` crate of the renderer partition (plan section 5.2).

#[path = "🪣️birth.rs"]
mod birth;
pub use birth::AdmittedSurfaceMapBirth;

//#region 🗃️AdmittedSurfaceMap
pub const SCENE_SURFACE_CAPACITY: usize = 256;

pub const SCENE_SURFACE_ID_BYTE_CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmittedSurfaceToken {
    pub slot: u16,
    pub epoch: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmittedSurfaceFault {
    IdCapacity,
    ItemCapacity,
    ReplacementPending,
    RejectedPending,
    Closing,
}

#[derive(Debug)]
pub struct AdmittedSurfaceRejected<T> {
    pub fault: AdmittedSurfaceFault,
    pub id: String,
    pub value: T,
}

pub struct AdmittedSurfaceCloseOwner<T> {
    pub id: String,
    pub value: T,
}

pub struct AdmittedSurfaceEntry<T> {
    pub id: String,
    pub(crate) epoch: u64,
    pub value: T,
}

pub struct AdmittedSurfaceMap<T> {
    pub slots: Box<[Option<AdmittedSurfaceEntry<T>>; SCENE_SURFACE_CAPACITY]>,
    pub(crate) epochs: [u64; SCENE_SURFACE_CAPACITY],
    pub order: [Option<u16>; SCENE_SURFACE_CAPACITY],
    order_len: usize,
    pub external_reservations: usize,
    pub(crate) fault: Option<&'static str>,
    pub rejected: Option<Box<AdmittedSurfaceRejected<T>>>,
    retired: Option<Box<AdmittedSurfaceCloseOwner<T>>>,
    pub closing: bool,
}

impl<T> Default for AdmittedSurfaceMap<T> {
    fn default() -> Self {
        Self { slots: semio_framework_async_slots::boxed_fixed_slots(|| None), epochs: [0; SCENE_SURFACE_CAPACITY], order: [None; SCENE_SURFACE_CAPACITY], order_len: 0, external_reservations: 0, fault: None, rejected: None, retired: None, closing: false }
    }
}

impl<T> AdmittedSurfaceMap<T> {
    /// 📏️ Quotes exact absent-entry transfer and bounded identity/slot searches.
    pub fn insert_absent_demand(id: &str) -> (semio_framework_value::RetirementDemand, u64) {
        use std::mem::size_of;
        let bytes = size_of::<Option<String>>() + size_of::<Option<T>>() + size_of::<Option<AdmittedSurfaceEntry<T>>>() + size_of::<Option<u16>>() + 2 * size_of::<u64>() + size_of::<usize>();
        (semio_framework_value::RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, (SCENE_SURFACE_CAPACITY as u64).saturating_mul(id.len().saturating_add(2) as u64).saturating_add(1))
    }

    /// 📥️ Moves one original identifier and value only into a verified empty slot.
    pub fn insert_absent_funded(&mut self, id: &mut Option<String>, value: &mut Option<T>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(AdmittedSurfaceToken, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let original = id.as_ref().ok_or_else(|| ValueError::invariant("surface insertion lost its identifier"))?;
        if value.is_none() { return Err(ValueError::invariant("surface insertion lost its value")); }
        let (demand, work) = Self::insert_absent_demand(original);
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "surface insertion exceeded original work")); }
        if self.closing || self.admission_blocked() { return Ok(None); }
        if original.len() > SCENE_SURFACE_ID_BYTE_CAPACITY { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "surface identifier exceeds its fixed capacity")); }
        if self.existing_slot(original).is_some() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "surface identifier is already admitted")); }
        if self.order_len.checked_add(self.external_reservations).is_none_or(|owners| owners >= SCENE_SURFACE_CAPACITY) { return Ok(None); }
        let Some(slot) = self.slots.iter().position(Option::is_none) else { return Err(ValueError::invariant("surface credit has no empty slot")); };
        self.epochs[slot] = self.epochs[slot].wrapping_add(1).max(1);
        self.order[self.order_len] = Some(slot as u16);
        self.order_len += 1;
        self.slots[slot] = Some(AdmittedSurfaceEntry { id: id.take().unwrap(), epoch: self.epochs[slot], value: value.take().unwrap() });
        Ok(Some((AdmittedSurfaceToken { slot: slot as u16, epoch: self.epochs[slot] }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    fn existing_slot(&self, id: &str) -> Option<usize> {
        self.slots.iter().position(|entry| entry.as_ref().is_some_and(|entry| entry.id == id))
    }

    fn admit_slot(&mut self, id: &str) -> Result<usize, AdmittedSurfaceFault> {
        if self.closing {
            return Err(AdmittedSurfaceFault::Closing);
        }
        if let Some(slot) = self.existing_slot(id) {
            return Ok(slot);
        }
        if id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY {
            self.fault = Some("scene surface identifier exceeded fixed credits");
            return Err(AdmittedSurfaceFault::IdCapacity);
        }
        if self.order_len.checked_add(self.external_reservations).map_or(true, |owners| owners >= SCENE_SURFACE_CAPACITY) {
            self.fault = Some("scene surface item credits exceeded");
            return Err(AdmittedSurfaceFault::ItemCapacity);
        }
        let slot = self.slots.iter().position(Option::is_none).expect("surface order credits imply one free fixed slot");
        self.order[self.order_len] = Some(slot as u16);
        self.order_len += 1;
        Ok(slot)
    }

    pub fn try_insert(&mut self, id: String, value: T) -> Result<AdmittedSurfaceToken, AdmittedSurfaceRejected<T>> {
        let slot = match self.admit_slot(&id) {
            Ok(slot) => slot,
            Err(fault) => return Err(AdmittedSurfaceRejected { fault, id, value }),
        };
        if let Some(entry) = self.slots[slot].as_mut() {
            if self.retired.is_some() {
                return Err(AdmittedSurfaceRejected { fault: AdmittedSurfaceFault::ReplacementPending, id, value });
            }
            self.epochs[slot] = self.epochs[slot].wrapping_add(1).max(1);
            entry.epoch = self.epochs[slot];
            let previous = std::mem::replace(&mut entry.value, value);
            self.retired = Some(Box::new(AdmittedSurfaceCloseOwner { id, value: previous }));
            return Ok(AdmittedSurfaceToken { slot: slot as u16, epoch: entry.epoch });
        }
        self.epochs[slot] = self.epochs[slot].wrapping_add(1).max(1);
        self.slots[slot] = Some(AdmittedSurfaceEntry { id, epoch: self.epochs[slot], value });
        Ok(AdmittedSurfaceToken { slot: slot as u16, epoch: self.epochs[slot] })
    }

    pub fn retain_rejected(&mut self, rejected: AdmittedSurfaceRejected<T>) -> Result<(), AdmittedSurfaceRejected<T>> {
        if self.rejected.is_some() {
            return Err(AdmittedSurfaceRejected { fault: AdmittedSurfaceFault::RejectedPending, ..rejected });
        }
        self.rejected = Some(Box::new(rejected));
        Ok(())
    }

    pub fn retain_first_rejected(&mut self, rejected: AdmittedSurfaceRejected<T>) {
        assert!(self.rejected.is_none(), "surface producer must stop while one exact rejected owner is retained");
        self.rejected = Some(Box::new(rejected));
    }

    pub fn admission_blocked(&self) -> bool {
        self.closing || self.rejected.is_some() || self.retired.is_some()
    }

    /// 🚦️ Reserves the fixed scene-owner grants for owners draining outside this map.
    pub fn set_external_reservations(&mut self, reservations: usize) -> bool {
        if reservations > SCENE_SURFACE_CAPACITY.saturating_sub(self.order_len) {
            self.record_fault("scene surface external reservations exceeded item credits");
            return false;
        }
        self.external_reservations = reservations;
        true
    }

    pub fn get_or_insert_with(&mut self, id: String, create: impl FnOnce() -> T) -> Option<&mut T> {
        let slot = self.admit_slot(&id).ok()?;
        if self.slots[slot].is_none() {
            self.epochs[slot] = self.epochs[slot].wrapping_add(1).max(1);
            self.slots[slot] = Some(AdmittedSurfaceEntry { id, epoch: self.epochs[slot], value: create() });
        }
        self.slots[slot].as_mut().map(|entry| &mut entry.value)
    }

    pub fn id_at(&self, index: usize) -> Option<&str> {
        let slot = usize::from(self.order.get(index).copied().flatten()?);
        self.slots.get(slot).and_then(Option::as_ref).map(|entry| entry.id.as_str())
    }

    pub fn get_mut_at(&mut self,index:usize)->Option<&mut T>{
        let slot=usize::from(self.order.get(index).copied().flatten()?);
        self.slots.get_mut(slot).and_then(Option::as_mut).map(|entry|&mut entry.value)
    }

    pub fn len(&self) -> usize {
        self.order_len
    }

    pub fn is_empty(&self) -> bool {
        self.order_len == 0
    }

    pub fn contains_key(&self, id: &str) -> bool {
        self.existing_slot(id).is_some()
    }

    pub fn token(&self, id: &str) -> Option<AdmittedSurfaceToken> {
        let slot = self.existing_slot(id)?;
        Some(AdmittedSurfaceToken { slot: slot as u16, epoch: self.slots[slot].as_ref()?.epoch })
    }

    pub fn get_token(&self, token: AdmittedSurfaceToken) -> Option<&T> {
        self.slots.get(usize::from(token.slot)).and_then(Option::as_ref).filter(|entry| entry.epoch == token.epoch).map(|entry| &entry.value)
    }

    pub fn get_token_mut(&mut self, token: AdmittedSurfaceToken) -> Option<&mut T> {
        self.slots.get_mut(usize::from(token.slot)).and_then(Option::as_mut).filter(|entry| entry.epoch == token.epoch).map(|entry| &mut entry.value)
    }

    pub fn get(&self, id: &str) -> Option<&T> {
        self.existing_slot(id).and_then(|slot| self.slots[slot].as_ref().map(|entry| &entry.value))
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut T> {
        let slot = self.existing_slot(id)?;
        self.slots[slot].as_mut().map(|entry| &mut entry.value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &T)> {
        self.order[..self.order_len].iter().filter_map(|slot| {
            let entry = self.slots[usize::from((*slot).expect("admitted surface order slot"))].as_ref()?;
            Some((&entry.id, &entry.value))
        })
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.iter().map(|(id, _)| id)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().flatten().map(|entry| &entry.value)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&String, &mut T)> {
        self.slots.iter_mut().flatten().map(|entry| (&entry.id, &mut entry.value))
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.slots.iter_mut().flatten().map(|entry| &mut entry.value)
    }

    pub fn remove(&mut self, id: &str) -> Option<T> {
        let slot = self.existing_slot(id)?;
        let Some(index) = (0..self.order_len).find(|index| self.order[*index] == Some(slot as u16)) else {
            self.fault = Some("scene surface order lost ownership");
            return self.slots[slot].take().map(|entry| entry.value);
        };
        let value = self.slots[slot].take().map(|entry| entry.value);
        for cursor in index..self.order_len - 1 {
            self.order[cursor] = self.order[cursor + 1];
        }
        self.order_len -= 1;
        self.order[self.order_len] = None;
        value
    }

    pub fn take_exact_to_retirement(&mut self, token: AdmittedSurfaceToken) -> Option<AdmittedSurfaceCloseOwner<T>> {
        let slot = usize::from(token.slot);
        let entry = self.slots.get(slot)?.as_ref()?;
        if entry.epoch != token.epoch {
            return None;
        }
        let index = (0..self.order_len).find(|index| self.order[*index] == Some(token.slot))?;
        let entry = self.slots[slot].take()?;
        for cursor in index..self.order_len - 1 {
            self.order[cursor] = self.order[cursor + 1];
        }
        self.order_len -= 1;
        self.order[self.order_len] = None;
        self.external_reservations += 1;
        Some(AdmittedSurfaceCloseOwner { id: entry.id, value: entry.value })
    }

    /// 📏️ Quotes exact token removal, order compaction and retained owner transfer.
    pub fn take_exact_demand() -> (semio_framework_value::RetirementDemand, u64) {
        use std::mem::size_of;
        let bytes = size_of::<Option<AdmittedSurfaceEntry<T>>>() + size_of::<Option<AdmittedSurfaceCloseOwner<T>>>() + size_of::<[Option<u16>; SCENE_SURFACE_CAPACITY]>() + 2 * size_of::<usize>();
        (semio_framework_value::RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 2 * SCENE_SURFACE_CAPACITY as u64 + 1)
    }

    /// 🪪️ Moves only the exact live token under the caller's original effect.
    pub fn take_exact_funded(&mut self, token: AdmittedSurfaceToken, output: &mut Option<AdmittedSurfaceCloseOwner<T>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::invariant("surface retirement output is occupied")); }
        let (demand, work) = Self::take_exact_demand();
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "surface exact retirement refused")); }
        let Some(owner) = self.take_exact_to_retirement(token) else { return Ok(None) };
        *output = Some(owner);
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub fn acknowledge_retired_owner(&mut self) {
        self.external_reservations = self.external_reservations.checked_sub(1).expect("one admitted owner is awaiting retirement");
    }

    pub fn clear(&mut self) {
        self.closing = true;
        self.record_fault("scene surface clear requires retained close pumping");
    }

    pub fn take_fault(&mut self) -> Option<&'static str> {
        self.fault.take()
    }

    pub fn record_fault(&mut self, fault: &'static str) {
        if self.fault.is_none() {
            self.fault = Some(fault);
        }
    }

    pub fn begin_close(&mut self) {
        self.closing = true;
    }

    /// 📏️ Quotes the next allocation-free original surface handoff.
    pub fn close_transfer_demand() -> semio_framework_value::RetirementDemand {
        use std::mem::size_of;
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<AdmittedSurfaceEntry<T>>>() + size_of::<Option<AdmittedSurfaceCloseOwner<T>>>() + size_of::<Option<u16>>() + size_of::<usize>(), depth: 1, ..Default::default() }
    }
    pub fn close_transfer_pending(&self) -> bool { self.order_len != 0 || self.rejected.is_some() || self.retired.is_some() }

    /// ♻️ Moves one closing map entry into the caller's empty retained slot.
    pub fn close_transfer_funded(&mut self, output: &mut Option<AdmittedSurfaceCloseOwner<T>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if !self.closing || output.is_some() { return Err(ValueError::invariant("surface close transfer lacks its original authority")); }
        if self.rejected.is_some() || self.retired.is_some() { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "surface map has a separate retained rejection")); }
        if self.order_len == 0 { return Ok(None); }
        let slot = usize::from(self.order[self.order_len - 1].ok_or_else(|| ValueError::invariant("surface close order is absent"))?);
        if self.slots.get(slot).is_none_or(Option::is_none) { return Err(ValueError::invariant("surface close entry is absent")); }
        let demand = Self::close_transfer_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "surface close transfer refused")); }
        self.order_len -= 1;
        self.order[self.order_len] = None;
        let entry = self.slots[slot].take().unwrap();
        *output = Some(AdmittedSurfaceCloseOwner { id: entry.id, value: entry.value });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub fn close_step(&mut self) -> Option<AdmittedSurfaceCloseOwner<T>> {
        if let Some(rejected) = self.rejected.take() {
            return Some(AdmittedSurfaceCloseOwner { id: rejected.id, value: rejected.value });
        }
        if let Some(retired) = self.retired.take() {
            return Some(*retired);
        }
        if self.order_len == 0 {
            return None;
        }
        self.order_len -= 1;
        let slot = usize::from(self.order[self.order_len].take().expect("admitted close order slot"));
        self.slots[slot].take().map(|entry| AdmittedSurfaceCloseOwner { id: entry.id, value: entry.value })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.order_len == 0 && self.external_reservations == 0 && self.slots.iter().all(Option::is_none) && self.rejected.is_none() && self.retired.is_none()
    }
}
impl<'a, T> IntoIterator for &'a AdmittedSurfaceMap<T> {
    type Item = (&'a String, &'a T);
    type IntoIter = Box<dyn Iterator<Item = Self::Item> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}
//#endregion 🗃️AdmittedSurfaceMap

#[cfg(test)]
use serde_json::Value;

#[cfg(test)]
#[path = "../../../../../🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-admitted-surface-map/🦀️.rs"]
mod admitted_surface_map_tests;

