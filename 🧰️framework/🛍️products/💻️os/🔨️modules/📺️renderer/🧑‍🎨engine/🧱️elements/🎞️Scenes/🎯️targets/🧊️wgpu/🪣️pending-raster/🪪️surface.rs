//! 🪪️ Issuer-bound pending raster surface admission.
use super::*;
use semio_framework_value::{RetainedAllocationEffect, ValueRefusalKind};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterSurfaceAdmission { Building, Ready, Occupied }

pub struct OwnedRasterAdmission {
    issuer: OriginalSourceTurnIssuerIdentity,
    id: Option<String>,
    fifo: Option<Box<semio_renderer_wgpu_raster_decode::RasterFifoSlots>>,
    surface: Option<PendingRasterSurface>,
    boxed: Option<Box<PendingRasterSurface>>,
    retirement: Option<PendingRasterSurfaceRetirement>,
    published: Option<AdmittedSurfaceToken>,
    closing: bool,
}

fn issuer(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
    effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| ValueError::invariant("raster surface requires original source issuer"))
}

fn lookup_work(id: &str) -> u64 { (SCENE_SURFACE_CAPACITY as u64).saturating_mul(id.len().saturating_add(1) as u64).saturating_add(1) }

/// 📏️ Quotes the next surface admission action before it changes custody.
pub fn next_owned_raster_admission_demand(id: &str) -> (RetirementDemand, u64) {
    PENDING_RASTER_ADMISSION.with(|cell| admission_demand(cell.borrow().as_ref(), id))
}

fn admission_demand(owner: Option<&OwnedRasterAdmission>, id: &str) -> (RetirementDemand, u64) {
    match owner {
        None => {
            let exists = PENDING_RASTER_STATE.with(|state| state.borrow().as_ref().is_some_and(|map| map.contains_key(id)));
            if exists { (RetirementDemand { depth: 1, ..Default::default() }, lookup_work(id)) }
            else { (RetirementDemand { copy_bytes: size_of::<Option<OwnedRasterAdmission>>().saturating_add(id.len()), capacity_bytes: id.len(), depth: 1, ..Default::default() }, lookup_work(id).saturating_add(id.len() as u64).saturating_add(1)) }
        }
        Some(owner) if owner.published.is_some() => (RetirementDemand { copy_bytes: size_of::<Option<OwnedRasterAdmission>>(), depth: 1, ..Default::default() }, lookup_work(id)),
        Some(owner) if owner.fifo.is_none() && owner.surface.is_none() && owner.boxed.is_none() => semio_renderer_wgpu_raster_decode::raster_fifo_birth_demand(),
        Some(owner) if owner.surface.is_none() && owner.boxed.is_none() => (PendingRasterSurface::funded_fifo_demand(), 1),
        Some(owner) if owner.boxed.is_none() => (RetirementDemand { copy_bytes: size_of::<Option<PendingRasterSurface>>() + size_of::<PendingRasterSurface>() + size_of::<Option<Box<PendingRasterSurface>>>(), capacity_bytes: size_of::<PendingRasterSurface>(), depth: 1, ..Default::default() }, 1),
        Some(owner) => AdmittedSurfaceMap::<Box<PendingRasterSurface>>::insert_absent_demand(owner.id.as_deref().unwrap_or("")),
    }
}

/// 🌱️ Advances only the original issuer's retained surface and publishes it once.
pub fn advance_owned_raster_admission(id: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<(RasterSurfaceAdmission, RetainedCloneProgress), ValueError> {
    if id.is_empty() || id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid raster surface identifier")); }
    let original = issuer(effect)?;
    PENDING_RASTER_ADMISSION.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_some_and(|owner| owner.issuer != original) { return Ok((RasterSurfaceAdmission::Occupied, Default::default())); }
        if slot.as_ref().is_some_and(|owner| owner.closing) { return Ok((RasterSurfaceAdmission::Occupied, Default::default())); }
        let (demand, work) = admission_demand(slot.as_ref(), id);
        if !effect.funds(demand, work)? { return Ok((RasterSurfaceAdmission::Building, Default::default())); }
        if slot.is_none() {
            if PENDING_RASTER_MAP_CLOSING.with(|closing| *closing.borrow()) { return Err(ValueError::invariant("raster map is closing")); }
            let exists = PENDING_RASTER_STATE.with(|state| state.borrow().as_ref().is_some_and(|map| map.contains_key(id)));
            if exists {
                if !effect.performed(work)? { return Ok((RasterSurfaceAdmission::Building, Default::default())); }
                return Ok((RasterSurfaceAdmission::Ready, Default::default()));
            }
            let creation = RetirementDemand { copy_bytes: size_of::<Option<OwnedRasterAdmission>>().saturating_add(id.len()), capacity_bytes: id.len(), depth: 1, ..Default::default() };
            let creation_work = lookup_work(id).saturating_add(id.len() as u64).saturating_add(1);
            if !effect.funds(creation, creation_work)? { return Ok((RasterSurfaceAdmission::Building, Default::default())); }
            if effect.actual().is_some() { return Err(ValueError::invariant("raster surface allocation marker occupied")); }
            if !effect.performed(creation_work)? { return Ok((RasterSurfaceAdmission::Building, Default::default())); }
            let mut name = String::new();
            *effect.actual() = Some(0);
            name.try_reserve_exact(id.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "raster surface identifier allocation failed"))?;
            *effect.actual() = Some(name.capacity());
            name.push_str(id);
            let actual = name.capacity();
            *slot = Some(OwnedRasterAdmission { issuer: original, id: Some(name), fifo: None, surface: None, boxed: None, retirement: None, published: None, closing: false });
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: creation.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
            if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("raster surface allocation exceeded its grant").with_retained_progress(progress)); }
            return Ok((RasterSurfaceAdmission::Building, progress));
        }
        let owner = slot.as_mut().unwrap();
        if owner.id.as_ref().is_some_and(|held| held != id) { return Err(ValueError::invariant("raster surface identifier changed")); }
        if let Some(token) = owner.published {
            if !effect.performed(work)? { return Ok((RasterSurfaceAdmission::Building, Default::default())); }
            if !PENDING_RASTER_STATE.with(|state| state.borrow().as_ref().and_then(|map| map.token(id)) == Some(token)) { return Err(ValueError::invariant("published raster surface identity changed")); }
            *slot = None;
            return Ok((RasterSurfaceAdmission::Ready, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if owner.fifo.is_none() && owner.surface.is_none() && owner.boxed.is_none() {
            let progress = semio_renderer_wgpu_raster_decode::birth_raster_fifo(&mut owner.fifo, effect)?.unwrap_or_default();
            return Ok((RasterSurfaceAdmission::Building, progress));
        }
        if owner.surface.is_none() && owner.boxed.is_none() {
            let progress = PendingRasterSurface::from_funded_fifo(&mut owner.fifo, &mut owner.surface, effect)?.unwrap_or_default();
            return Ok((RasterSurfaceAdmission::Building, progress));
        }
        if owner.boxed.is_none() {
            if effect.actual().is_some() { return Err(ValueError::invariant("raster surface box allocation marker occupied")); }
            if !effect.performed(work)? { return Ok((RasterSurfaceAdmission::Building, Default::default())); }
            let surface = owner.surface.take().ok_or_else(|| ValueError::invariant("original raster surface required"))?;
            *effect.actual() = Some(0);
            owner.boxed = Some(Box::new(surface));
            *effect.actual() = Some(size_of::<PendingRasterSurface>());
            return Ok((RasterSurfaceAdmission::Building, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() }));
        }
        let inserted = PENDING_RASTER_STATE.with(|state| {
            let mut state = state.borrow_mut();
            let map = state.as_mut().ok_or_else(|| ValueError::invariant("raster map was not admitted"))?;
            map.insert_absent_funded(&mut owner.id, &mut owner.boxed, effect)
        })?;
        if let Some((token, progress)) = inserted { owner.published = Some(token); return Ok((RasterSurfaceAdmission::Building, progress)); }
        Ok((RasterSurfaceAdmission::Building, Default::default()))
    })
}

fn close_lane(cx: &mut StepContext<'_>, only: Option<OriginalSourceTurnIssuerIdentity>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    PENDING_RASTER_ADMISSION.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(owner) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) };
        if only.is_some_and(|identity| identity != owner.issuer) { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        if !owner.closing {
            let bytes = size_of::<bool>();
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                owner.closing = true;
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
            });
        }
        if let Some(retirement) = owner.retirement.as_mut() {
            if !retirement.close_step(cx)? { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            if !retirement.terminal_is_empty() { return Err(ValueError::invariant("raster surface retirement is not empty").into()); }
            let bytes = size_of::<Option<PendingRasterSurfaceRetirement>>();
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                owner.retirement = None;
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
            });
        }
        if owner.boxed.is_some() {
            let bytes = size_of::<Option<Box<PendingRasterSurface>>>() + size_of::<Option<String>>() + size_of::<Option<PendingRasterSurfaceRetirement>>();
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                let id = owner.id.take().expect("retained raster surface identifier");
                let value = owner.boxed.take().expect("retained boxed raster surface");
                owner.retirement = Some(PendingRasterSurfaceRetirement::new_boxed(AdmittedSurfaceCloseOwner { id, value }));
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
            });
        }
        if owner.surface.is_some() {
            let bytes = size_of::<Option<PendingRasterSurface>>() + size_of::<Option<String>>() + size_of::<Option<PendingRasterSurfaceRetirement>>();
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
                let id = owner.id.take().expect("retained raster surface identifier");
                let value = owner.surface.take().expect("retained raster surface");
                owner.retirement = Some(PendingRasterSurfaceRetirement::new(AdmittedSurfaceCloseOwner { id, value }));
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
            });
        }
        if owner.fifo.is_some() {
            let bytes = size_of::<Option<Box<semio_renderer_wgpu_raster_decode::RasterFifoSlots>>>();
            let released = size_of::<semio_renderer_wgpu_raster_decode::RasterFifoSlots>();
            let work = semio_renderer_wgpu_raster_decode::RASTER_FIFO_CAPACITY as u64 + 1;
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, release_bytes: released, depth: 1, ..Default::default() }, work, |_| {
                drop(owner.fifo.take());
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: released, ..Default::default() })), work: work as u128 }
            });
        }
        if let Some(id) = owner.id.as_ref() {
            let bytes = size_of::<Option<String>>();
            let released = id.capacity();
            let work = id.len() as u64 + 1;
            return close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, release_bytes: released, depth: 1, ..Default::default() }, work, |_| {
                drop(owner.id.take());
                RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, released_bytes: released, ..Default::default() })), work: work as u128 }
            });
        }
        let bytes = size_of::<Option<OwnedRasterAdmission>>();
        let step = close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
            *slot = None;
            RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(if slot.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    })
}

/// ♻️ Closes only the admission held by the current original issuer.
pub fn close_owned_raster_admission(cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    if PENDING_RASTER_ADMISSION.with(|cell| cell.borrow().is_none()) { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
    let identity = cx.original_source_turn_identity().map(|turn| turn.issuer()).ok_or_else(|| ValueError::invariant("raster surface close requires original source issuer"))?;
    close_lane(cx, Some(identity))
}

pub(super) fn close_any_raster_admission(cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> { close_lane(cx, None) }
