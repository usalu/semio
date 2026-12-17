//! 🪪️ Ticket-stage original Raster snapshot and child-frame authority binding.
use crate::candidate::FrameReader;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits, retirement::arc_custody::ArcLease};
use semio_s_artifact_raster_raster_model::{SemioImageSnapshot, snapshot::RasterSnapshot};
use std::sync::Arc;

impl FrameReader for SemioImageSnapshot {
    fn dimensions(&self) -> [u32; 2] { [self.width, self.height] }
    fn pixels(&self) -> &[u8] { self.frames.first().map_or(&[], |frame| frame.rgba8.as_slice()) }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct RasterFrameBinding {
    snapshot: ArcLease<RasterSnapshot>,
    child: ArcLease<SemioImageSnapshot>,
    dimensions: [u32; 2],
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

impl RasterFrameBinding {
    pub fn admit(snapshot: &Arc<RasterSnapshot>, key: &str, dimensions: [u32; 2], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if key.is_empty() || key.len() > 4096 { return Err(invalid("invalid pixel attachment key")); }
        let asset = snapshot.assets.get(key).ok_or_else(|| invalid("pixel attachment is absent"))?;
        let child = asset.local_owner.as_deref().and_then(|owner| owner.downcast_ref::<SemioImageSnapshot>()).ok_or_else(|| invalid("pixel attachment is not materialized"))?;
        let length = (dimensions[0] as usize).checked_mul(dimensions[1] as usize).and_then(|count| count.checked_mul(4)).ok_or_else(|| invalid("pixel extent overflows"))?;
        if dimensions.contains(&0) || child.dimensions() != dimensions || child.pixels().len() != length { return Err(invalid("pixel frame does not match its extent")); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        let child = asset.local_owner::<SemioImageSnapshot>().ok_or_else(|| invalid("pixel attachment disappeared"))?;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(Some((Self { snapshot: ArcLease::new(snapshot.clone()), child: ArcLease::new(child), dimensions }, progress)))
    }

    pub fn source<'a>(&'a self, snapshot: &Arc<RasterSnapshot>, original_key: &str) -> Result<&'a Arc<SemioImageSnapshot>, ValueError> {
        if !self.snapshot.0.as_ref().is_some_and(|held| Arc::ptr_eq(held, snapshot)) { return Err(invalid("pixel snapshot authority changed")); }
        let child = snapshot.assets.get(original_key).and_then(|asset| asset.local_owner.as_deref()).and_then(|owner| owner.downcast_ref::<SemioImageSnapshot>()).ok_or_else(|| invalid("pixel attachment disappeared"))?;
        let held = self.child.0.as_ref().ok_or_else(|| invalid("pixel child authority is absent"))?;
        if !std::ptr::eq(held.as_ref(), child) || child.dimensions() != self.dimensions
            || child.pixels().len() != self.dimensions[0] as usize * self.dimensions[1] as usize * 4
        { return Err(invalid("pixel child or frame changed")); }
        Ok(held)
    }
}
