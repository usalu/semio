//! 🪣️ Fixed raster FIFO with exact checkout ownership.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_ui_prepared::PreparedRasterProducer;

pub const RASTER_FIFO_CAPACITY: usize = 16;
pub type RasterFifoSlots = [Option<PreparedRasterProducer>; RASTER_FIFO_CAPACITY];
pub type PendingRasterQueue = RasterQueue<PreparedRasterProducer, RASTER_FIFO_CAPACITY>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingRasterQueueToken {
    pub slot: u8,
    pub epoch: u64,
}

pub struct RasterQueue<T, const N: usize> {
    pub slots: Option<Box<[Option<T>; N]>>,
    pub epochs: [u64; N],
    pub head: u8,
    pub len: u8,
    pub checked_out: Option<PendingRasterQueueToken>,
}

impl<T, const N: usize> Default for RasterQueue<T, N> {
    fn default() -> Self {
        Self { slots: None, epochs: [0; N], head: 0, len: 0, checked_out: None }
    }
}

impl<T, const N: usize> RasterQueue<T, N> {
    pub fn len(&self) -> usize { usize::from(self.len) }
    pub fn is_full(&self) -> bool { self.slots.is_none() || self.len() >= N }

    pub fn push_back(&mut self, value: T) -> Result<(), T> {
        if self.is_full() || N > u8::MAX as usize { return Err(value); }
        let index = (usize::from(self.head) + self.len()) % N;
        let Some(slots) = self.slots.as_mut() else { return Err(value) };
        if slots[index].is_some() { return Err(value); }
        let Some(epoch) = self.epochs[index].checked_add(1) else { return Err(value) };
        self.epochs[index] = epoch;
        slots[index] = Some(value);
        self.len += 1;
        Ok(())
    }

    pub fn checkout_front(&mut self) -> Option<PendingRasterQueueToken> {
        if self.len == 0 || self.checked_out.is_some() { return None; }
        let index = usize::from(self.head);
        self.slots.as_ref()?.get(index)?.as_ref()?;
        let token = PendingRasterQueueToken { slot: self.head, epoch: self.epochs[index] };
        self.checked_out = Some(token);
        Some(token)
    }

    pub fn take_checked_out(&mut self, token: PendingRasterQueueToken) -> Option<T> {
        if self.checked_out != Some(token) || self.head != token.slot || self.epochs.get(usize::from(token.slot)) != Some(&token.epoch) { return None; }
        let value = self.slots.as_mut()?.get_mut(usize::from(token.slot))?.take()?;
        self.checked_out = None;
        self.head = ((usize::from(self.head) + 1) % N) as u8;
        self.len -= 1;
        Some(value)
    }

    pub fn hand_back(&mut self, token: PendingRasterQueueToken) -> bool {
        if self.checked_out != Some(token) || self.head != token.slot || self.epochs.get(usize::from(token.slot)) != Some(&token.epoch) || self.slots.as_ref().and_then(|slots| slots.get(usize::from(token.slot))).is_none_or(Option::is_none) { return false; }
        self.checked_out = None;
        true
    }

    pub fn pop_front_for_close(&mut self) -> Option<T> {
        let token = self.checkout_front()?;
        self.take_checked_out(token)
    }
}

#[cfg(any(test, feature = "testkit"))]
impl RasterQueue<PreparedRasterProducer, RASTER_FIFO_CAPACITY> {
    pub fn close_all(&mut self, grant: semio_framework_value::RetainedCloneGrant) {
        while let Some(mut producer) = self.pop_front_for_close() {
            producer.begin_close();
            while !producer.terminal_is_empty() { producer.close_step(grant).expect("funded fixture raster close"); }
        }
    }
}

/// 📏️ Quotes the exact fixed FIFO allocation and initialization.
pub fn raster_fifo_birth_demand() -> (RetirementDemand, u64) {
    let bytes = std::mem::size_of::<RasterFifoSlots>();
    (RetirementDemand { copy_bytes: bytes + std::mem::size_of::<Option<Box<RasterFifoSlots>>>(), capacity_bytes: bytes, depth: 1, ..Default::default() }, RASTER_FIFO_CAPACITY as u64 + 1)
}

/// 🌱️ Allocates the FIFO only under the caller's original retained effect.
pub fn birth_raster_fifo(output: &mut Option<Box<RasterFifoSlots>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if output.is_some() { return Err(ValueError::invariant("raster FIFO output is occupied")); }
    let (demand, work) = raster_fifo_birth_demand();
    if !effect.funds(demand, work)? { return Ok(None); }
    if effect.actual().is_some() { return Err(ValueError::invariant("raster FIFO allocation marker occupied")); }
    if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster FIFO initialization refused")); }
    let layout = std::alloc::Layout::new::<RasterFifoSlots>();
    *effect.actual() = Some(0);
    let pointer = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<Option<PreparedRasterProducer>>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::AllocationFailed, "raster FIFO allocation failed"))?;
    *effect.actual() = Some(layout.size());
    for index in 0..RASTER_FIFO_CAPACITY { unsafe { pointer.as_ptr().add(index).write(None); } }
    *output = Some(unsafe { Box::from_raw(pointer.as_ptr().cast::<RasterFifoSlots>()) });
    Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: layout.size(), ..Default::default() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_fifo_transitions_preserve_exact_checkout() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/queue.json")).unwrap();
        assert_eq!(fixture["capacity"], 2);
        let mut queue = RasterQueue::<String, 2> { slots: Some(Box::new([None, None])), ..Default::default() };
        let mut held = None;
        let mut stale = None;
        for action in fixture["actions"].as_array().unwrap() {
            match action["op"].as_str().unwrap() {
                "push" => assert_eq!(queue.push_back(action["id"].as_str().unwrap().to_owned()).is_ok(), action["ok"].as_bool().unwrap()),
                "checkout" => {
                    let token = queue.checkout_front();
                    let actual = token.and_then(|token| queue.slots.as_ref().unwrap()[usize::from(token.slot)].as_deref());
                    assert_eq!(actual, action["id"].as_str());
                    if token.is_some() { held = token; }
                }
                "handback" => assert_eq!(queue.hand_back(held.take().unwrap()), action["ok"].as_bool().unwrap()),
                "take" => {
                    let token = held.take().unwrap();
                    assert_eq!(queue.take_checked_out(token).as_deref(), action["id"].as_str());
                    stale = Some(token);
                }
                "take-stale" => assert_eq!(queue.take_checked_out(stale.unwrap()).as_deref(), action["id"].as_str()),
                _ => panic!("unknown FIFO fixture action"),
            }
        }
        assert_eq!(queue.len(), 0);
        assert!(queue.checked_out.is_none());
    }
}
