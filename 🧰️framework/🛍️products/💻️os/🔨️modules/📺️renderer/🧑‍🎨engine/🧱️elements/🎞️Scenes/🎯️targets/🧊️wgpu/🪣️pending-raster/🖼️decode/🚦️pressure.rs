//! 🚦️ Raster upload pressure belongs to the source issuer that observed a full queue.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity;
use std::{cell::RefCell, mem::size_of, sync::atomic::{AtomicU64, Ordering}};

const ISSUERS: usize = super::RASTER_FIFO_CAPACITY;
pub const RASTER_PRESSURE_SCAN_WORK: u64 = ISSUERS as u64;
type Signal = Option<OriginalSourceTurnIssuerIdentity>;

thread_local! {
    static PRESSURE: RefCell<[Signal; ISSUERS]> = const { RefCell::new([None; ISSUERS]) };
}

pub fn prepaint_raster_upload_pressure_demand() -> (RetirementDemand, u64) {
    (RetirementDemand { copy_bytes: size_of::<Signal>(), depth: 1, ..Default::default() }, RASTER_PRESSURE_SCAN_WORK * 2 + 1)
}

pub fn note_raster_upload_pressure(effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
    let owner = effect.work_source_turn().map(|turn| turn.issuer())
        .ok_or_else(|| ValueError::invariant("raster upload pressure lacks its source issuer"))?;
    let (demand, work) = prepaint_raster_upload_pressure_demand();
    if !effect.funds(demand, work)? { return Ok(None); }
    if !effect.performed(work)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster pressure publication exceeded its work grant"));
    }
    PRESSURE.with(|signals| {
        let mut signals = signals.borrow_mut();
        if signals.contains(&Some(owner)) { return Ok(Some(Default::default())); }
        let Some(slot) = signals.iter_mut().find(|signal| signal.is_none()) else { return Ok(None); };
        *slot = Some(owner);
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })
}

pub fn take_prepaint_raster_upload_pressure(cx: &mut StepContext<'_>) -> Result<Option<bool>, OriginalTurnFailure> {
    let Some(owner) = cx.original_source_turn_identity().map(|turn| turn.issuer()) else { return Ok(Some(false)); };
    let grant = cx.retained_grant();
    let (demand, work) = prepaint_raster_upload_pressure_demand();
    let Some((result, spent)) = cx.with_original_effect(grant, |_, effect| -> Result<_, ValueError> {
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster pressure retirement exceeded its work grant"));
        }
        let found = PRESSURE.with(|signals| {
            let mut signals = signals.borrow_mut();
            if let Some(slot) = signals.iter_mut().find(|signal| **signal == Some(owner)) {
                *slot = None;
                return true;
            }
            false
        });
        Ok(Some(found))
    })? else { return Ok(None); };
    cx.consume_fuel(u64::try_from(spent).unwrap_or(u64::MAX));
    let result = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
    if result == Some(true) {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    }
    Ok(result)
}

/// 🎟️ Identifies one uniquely stamped raster upload request in this renderer process.
pub struct RasterRequestStamp(u64);

impl RasterRequestStamp {
    pub fn value(&self) -> u64 { self.0 }
}

pub fn admit_raster_request_stamp(effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RasterRequestStamp, RetainedCloneProgress)>, ValueError> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let bytes = size_of::<RasterRequestStamp>();
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    if !effect.funds(demand, 1)? { return Ok(None); }
    if !effect.performed(1)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster request stamp exceeded its work grant"));
    }
    let stamp = NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
        .map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "raster request stamp exhausted"))?;
    Ok(Some((RasterRequestStamp(stamp), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
}
