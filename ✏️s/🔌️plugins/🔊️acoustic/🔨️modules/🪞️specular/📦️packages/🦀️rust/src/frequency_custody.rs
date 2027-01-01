//! 🎧️ Paid custody for a staged frequency response cursor.
use semio_acoustic_room::{room_codec::AcousticSnapshot, wire};
use semio_acoustic_simulation::{impulse::{ImpulseOptions, ImpulsePairSeed}, room_frequency::{RoomFrequencyCursor, RoomFrequencyProgress}};
use semio_framework_job::{OriginalConstructionAdmission, OriginalConstructionDemand, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🌱️ A compact, snapshot-independent pair and its zero-based ordinals.
pub struct FrequencySeed {
    pair: ImpulsePairSeed,
    /// 🔊️ Source ordinal in the room snapshot.
    pub source: u8,
    /// 🎧️ Receiver ordinal in the room snapshot.
    pub receiver: u8,
}
impl FrequencySeed {
    /// 🔢️ Returns the selected source and receiver ordinals.
    pub fn ordinals(&self) -> (u8, u8) { (self.source, self.receiver) }
    /// 🎯️ Projects one validated pair without retaining the source snapshot.
    pub fn from_snapshot(snapshot: &AcousticSnapshot, source_id: &str, receiver_id: &str, source: u8, receiver: u8) -> Result<Self, ValueError> {
        if source >= 8 || receiver >= 8 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid frequency selection")); }
        let pair = wire::project_specular_selected_pair(&snapshot.scene, source_id, receiver_id)
            .map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "invalid frequency pair"))?;
        let source_at = snapshot.scene.get("sources").and_then(|v| v.as_array()).and_then(|v| v.get(source as usize)).and_then(|v| v.get("id")).and_then(|v| v.as_str());
        let receiver_at = snapshot.scene.get("receivers").and_then(|v| v.as_array()).and_then(|v| v.get(receiver as usize)).and_then(|v| v.get("id")).and_then(|v| v.as_str());
        if source_at != Some(pair.source_id) || receiver_at != Some(pair.receiver_id) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "frequency ordinals do not match pair")); }
        Ok(Self { pair: ImpulsePairSeed { room: pair.room, source_position: pair.source_position, source_power: pair.source_power,
            source_heading: pair.source_heading, source_directivity: pair.source_directivity,
            receiver_position: pair.receiver_position, receiver_heading: pair.receiver_heading }, source, receiver })
    }
}

/// 🧮️ Owns settled cursor construction and its retained allocations.
pub(super) struct FrequencyCustody {
    admission: OriginalConstructionAdmission,
    cursor: Option<Box<RoomFrequencyCursor>>,
}
impl FrequencyCustody {
    /// 🌱️ Creates empty custody.
    pub(super) fn empty() -> Self { Self { admission: OriginalConstructionAdmission::default(), cursor: None } }
    /// 🏭️ Admits initial cursor and impulse storage with a settled original construction receipt.
    pub(super) fn admit(&mut self, seed: &FrequencySeed, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let capacity = size_of::<RoomFrequencyCursor>() + RoomFrequencyCursor::initial_capacity_bytes();
        let copied = capacity + size_of::<Option<Box<RoomFrequencyCursor>>>();
        semio_framework_job::admit_original_construction_settled(cx, &mut self.admission, &mut self.cursor, birth_demand(), 2048, |_, reported| {
            let options = ImpulseOptions { duration_seconds: 2.0, include_late: true };
            let result = RoomFrequencyCursor::from_pair(&seed.pair, &options)
                .map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "invalid frequency pair"))
                .map(|cursor| { *reported = Some(capacity); (Box::new(cursor.with_correlation()), RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, ..Default::default() }) });
            RetainedWorkOutcome { result, work: 2048 }
        })
    }
    /// 🪞️ Borrows a settled cursor.
    pub(super) fn cursor_mut(&mut self) -> Option<&mut RoomFrequencyCursor> {
        if self.admission.terminal_is_empty() { self.cursor.as_deref_mut() } else { None }
    }
    /// 🪞️ Borrows a settled cursor immutably.
    pub(super) fn cursor(&self) -> Option<&RoomFrequencyCursor> {
        if self.admission.terminal_is_empty() { self.cursor.as_deref() } else { None }
    }
    /// ▶️ Pays for a bounded allocation or work turn.
    pub(super) fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.allocate(cx)? || cx.should_yield() { return Ok(false); }
        let limit = if self.cursor().is_some_and(|cursor| matches!(cursor.progress(), RoomFrequencyProgress::Correlation { .. })) {
            semio_acoustic_simulation::binaural_correlation::MAX_CORRELATION_WORK_PER_ADVANCE
        } else { 1024 };
        let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(limit);
        if budget == 0 || !cx.charge_work_units(budget as u64) { return Ok(false); }
        self.cursor_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "frequency cursor absent"))?.advance_admitted(budget)
            .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message).into())
    }
    /// 📦️ Pays for at most one quoted allocation.
    pub(super) fn allocate(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(cursor) = self.cursor_mut() else { return Ok(false) };
        let bytes = cursor.next_allocation_bytes();
        if bytes == 0 { return Ok(true); }
        let demand = RetirementDemand { copy_bytes: size_of::<usize>(), capacity_bytes: bytes, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let allocated = cursor.allocate_next(bytes);
        if allocated != bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "frequency allocation quote changed").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(true)
    }
    /// 📏️ Quotes the next retirement step.
    pub(super) fn close_demand(&self) -> RetirementDemand {
        if !self.admission.terminal_is_empty() { self.admission.interrupted_retirement_demand() }
        else if let Some(cursor) = self.cursor.as_ref() {
            let bytes = cursor.next_release_bytes();
            RetirementDemand { copy_bytes: size_of::<Option<Box<RoomFrequencyCursor>>>(), release_bytes: if bytes == 0 { size_of::<RoomFrequencyCursor>() } else { bytes }, depth: 1, ..Default::default() }
        } else { RetirementDemand::default() }
    }
    /// ♻️ Releases one paid block or the empty cursor shell.
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() { self.admission.retire_interrupted_step(cx)?; return Ok(false); }
        if self.cursor.is_none() { return Ok(true); }
        let demand = self.close_demand();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let cursor = self.cursor.as_mut().unwrap();
        if cursor.next_release_bytes() == 0 { self.cursor = None; }
        else if cursor.release_next(demand.release_bytes) != demand.release_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "frequency release quote changed").into()); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(self.terminal_is_empty())
    }
    /// ✅️ Reports whether construction and cursor custody have retired.
    pub(super) fn terminal_is_empty(&self) -> bool { self.cursor.is_none() && self.admission.terminal_is_empty() }
}
fn birth_demand() -> OriginalConstructionDemand {
    let bytes = size_of::<RoomFrequencyCursor>() + RoomFrequencyCursor::initial_capacity_bytes();
    OriginalConstructionDemand { items: 1, copy_bytes: bytes + size_of::<Option<Box<RoomFrequencyCursor>>>(), capacity_bytes: bytes, release_bytes: 0, depth: 1 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_seed_and_birth_quote_are_bounded() {
        let snapshot = AcousticSnapshot::default();
        let seed = FrequencySeed::from_snapshot(&snapshot, "", "", 0, 0).unwrap();
        assert_eq!((seed.source, seed.receiver), (0, 0));
        assert!(FrequencySeed::from_snapshot(&snapshot, "", "", 1, 0).is_err());
        assert!(!std::mem::needs_drop::<FrequencySeed>());
        let (quote, _) = semio_framework_job::original_construction_settled_quote::<Box<RoomFrequencyCursor>>(birth_demand(), 2048).unwrap();
        assert!(quote.copy_bytes <= 32768 && quote.capacity_bytes <= 32768);
        assert!(quote.copy_bytes > 4096 || quote.capacity_bytes > 4096);
    }
}
