//! 🔀️ Retained publication of a certified exact difference or affine placement.
use super::{Session, SolidPublication};
use semio_framework_3d_brep_engine::{AnalyticTransform, BooleanOperand, BooleanOperation, CertifiedBooleanResult};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::sync::Arc;

const KEY_BYTES: usize = 64;

/// 📤️ One bounded turn or the newly published exact handle and its receipt.
pub enum ExactSolidJobStep { Working(RetainedCloneProgress), Ready(RetainedCloneProgress) }

/// 🧮️ Owns an unpublished solid journal until publication or rollback.
#[must_use = "exact solid jobs require explicit retirement"]
pub struct ExactSolidJob {
    owner: usize,
    solid: Option<SolidPublication>,
    keys: [String; 3],
    key_turn: usize,
    staged: bool,
    published: bool,
    closing: bool,
}

impl ExactSolidJob {
    /// 📏️ Quotes the fixed captured recipe and original publication journal.
    pub fn admission_demand(session: &Session, a: &str, b: &str) -> Result<RetirementDemand, ValueError> {
        let claims = session.state.claims.try_lock().map_err(|_| super::ownership_busy())?;
        let own = claims.get(&session.state.authority).ok_or_else(super::ownership_busy)?;
        if session.is_closed() || !own.contains(a) || !own.contains(b) { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "exact difference requires two handles claimed by this authority")); }
        let claim_depth = claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(a)?.max(own.handles.next_contains_depth_demand(b)?)).ok_or_else(|| ValueError::invariant("exact difference claim depth overflow"))?;
        let depth = claim_depth.max(session.certified_solid_depth(a)?).max(session.certified_solid_depth(b)?).max(1);
        Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<SolidPublication>() + BooleanOperand::recipe_copy_bytes(), depth, ..Default::default() })
    }

    /// 🎟️ Admits one exact difference from two certified handles in the same session.
    pub fn admit(session: &Session, a: &str, b: &str, slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if slot.is_some() { return Err(ValueError::invariant("exact difference admission requires an empty slot")); }
        let demand = Self::admission_demand(session, a, b)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
        let claims = session.state.claims.try_lock().map_err(|_| super::ownership_busy())?;
        let own = claims.get(&session.state.authority).ok_or_else(super::ownership_busy)?;
        if session.is_closed() || !own.contains(a) || !own.contains(b) { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "exact difference requires two handles claimed by this authority")); }
        let claim_depth = claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(a)?.max(own.handles.next_contains_depth_demand(b)?)).ok_or_else(|| ValueError::invariant("exact difference claim depth overflow"))?;
        let depth = claim_depth.max(session.certified_solid_depth(a)?).max(session.certified_solid_depth(b)?).max(1);
        if effect.grant().maximum_depth < depth || !effect.performed(1)? { return Ok(Default::default()); }
        let first = session.capture_boolean_operand(a)?;
        let solid = match session.plan_certified_boolean(a, b, &first, BooleanOperation::Cut)? {
            CertifiedBooleanResult::Solid(solid) => solid,
            CertifiedBooleanResult::Group(_) => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "exact difference with multiple solids is not supported by this job")),
        };
        *slot = Some(Self { owner: Arc::as_ptr(&session.state) as usize, solid: Some(solid), keys: Default::default(), key_turn: 0, staged: false, published: false, closing: false });
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 📏️ Quotes the original claim and fixed placement journal.
    pub fn placement_demand(session: &Session, source: &str) -> Result<RetirementDemand, ValueError> {
        let claims = session.state.claims.try_lock().map_err(|_| super::ownership_busy())?;
        let own = claims.get(&session.state.authority).ok_or_else(super::ownership_busy)?;
        if session.is_closed() || !own.contains(source) { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "exact placement requires a handle claimed by this authority")); }
        let claim_depth = claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(source)?).ok_or_else(|| ValueError::invariant("exact placement claim depth overflow"))?;
        Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<SolidPublication>(), depth: claim_depth.max(session.certified_solid_depth(source)?).max(1), ..Default::default() })
    }

    /// 🧭️ Admits a certified row-major affine image into the same publication lifecycle.
    pub fn admit_placement(session: &Session, source: &str, affine: [[f64; 4]; 3], slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if slot.is_some() { return Err(ValueError::invariant("exact placement admission requires an empty slot")); }
        let transform = AnalyticTransform::Affine(affine);
        transform.map()?;
        let demand = Self::placement_demand(session, source)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
        let claims = session.state.claims.try_lock().map_err(|_| super::ownership_busy())?;
        let own = claims.get(&session.state.authority).ok_or_else(super::ownership_busy)?;
        if session.is_closed() || !own.contains(source) { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "exact placement requires a handle claimed by this authority")); }
        let claim_depth = claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(source)?).ok_or_else(|| ValueError::invariant("exact placement claim depth overflow"))?;
        let depth = claim_depth.max(session.certified_solid_depth(source)?).max(1);
        if effect.grant().maximum_depth < depth || !effect.performed(1)? { return Ok(Default::default()); }
        let solid = session.plan_certified_solid_transform(source, transform)?.ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "affine image has no certified solid representation"))?;
        *slot = Some(Self { owner: Arc::as_ptr(&session.state) as usize, solid: Some(solid), keys: Default::default(), key_turn: 0, staged: false, published: false, closing: false });
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    fn validate(&self, session: &Session) -> Result<(), ValueError> {
        if self.owner != Arc::as_ptr(&session.state) as usize { return Err(ValueError::invariant("exact difference requires its original session")); }
        Ok(())
    }

    /// 📏️ Quotes the next allocation, topology action or publication.
    pub fn next_demand(&self, session: &Session, copy: usize) -> Result<RetirementDemand, ValueError> {
        self.validate(session)?;
        if self.closing || self.published { return self.close_demand(session); }
        let solid = self.solid.as_ref().ok_or_else(|| ValueError::invariant("exact difference journal missing"))?;
        if !solid.topology_ready() { return session.solid_primitive_demand(solid, false, copy); }
        if self.key_turn < 6 {
            return Ok(if self.key_turn % 2 == 0 { RetirementDemand { copy_bytes: std::mem::size_of::<String>(), capacity_bytes: KEY_BYTES, release_bytes: KEY_BYTES, depth: 1, ..Default::default() } } else { RetirementDemand { copy_bytes: KEY_BYTES, depth: 1, ..Default::default() } });
        }
        let mut demand = session.solid_primitive_demand(solid, self.staged, copy)?;
        if self.staged && demand.capacity_bytes == 0 {
            demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Option<String>>()).ok_or_else(|| ValueError::invariant("exact difference handoff demand overflow"))?;
        }
        Ok(demand)
    }

    /// ⏭️ Advances one paid action, handing the handle to the caller on publication.
    pub fn step(&mut self, session: &Session, result: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<ExactSolidJobStep, ValueError> {
        self.validate(session)?;
        if self.closing || self.published { return Err(ValueError::invariant("exact difference is already closing or published")); }
        if result.is_some() { return Err(ValueError::invariant("exact difference requires an empty result slot")); }
        let demand = self.next_demand(session, effect.grant().maximum_copy_bytes)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(ExactSolidJobStep::Working(Default::default())); }
        let solid = self.solid.as_mut().unwrap();
        if !solid.topology_ready() { return session.step_solid_primitive_topology(solid, effect).map(ExactSolidJobStep::Working); }
        if self.key_turn < 6 {
            if !effect.performed(1)? { return Ok(ExactSolidJobStep::Working(Default::default())); }
            let index = self.key_turn / 2;
            let progress = if self.key_turn % 2 == 0 {
                let layout = std::alloc::Layout::array::<u8>(KEY_BYTES).map_err(|_| ValueError::invariant("exact difference key layout"))?;
                let pointer = unsafe { std::alloc::alloc(layout) };
                if pointer.is_null() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "exact difference key allocation failed")); }
                self.keys[index] = unsafe { String::from_utf8_unchecked(Vec::from_raw_parts(pointer, 0, KEY_BYTES)) };
                RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: KEY_BYTES, ..Default::default() }
            } else {
                if solid.handle().len() > KEY_BYTES { return Err(ValueError::invariant("exact difference handle exceeds key capacity")); }
                self.keys[index].push_str(solid.handle());
                RetainedCloneProgress { copied_items: 1, copied_bytes: KEY_BYTES, ..Default::default() }
            };
            self.key_turn += 1;
            return Ok(ExactSolidJobStep::Working(progress));
        }
        let [live, claim, result_key] = &mut self.keys;
        let (done, mut progress) = session.step_solid_primitive(solid, live, claim, &mut self.staged, effect)?;
        if done {
            progress.copied_bytes += std::mem::size_of::<Option<String>>();
            self.published = true;
            *result = Some(std::mem::take(result_key));
            Ok(ExactSolidJobStep::Ready(progress))
        } else { Ok(ExactSolidJobStep::Working(progress)) }
    }

    /// 🛑 Begins rollback or retirement after a result has been handed off.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏️ Quotes the next staged claim, journal or key retirement.
    pub fn close_demand(&self, session: &Session) -> Result<RetirementDemand, ValueError> {
        self.validate(session)?;
        if self.staged { return session.staged_geometry_claim_close_demand(&self.keys[0]); }
        if let Some(solid) = &self.solid {
            if !solid.terminal_is_empty() { return session.solid_primitive_close_demand(solid); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SolidPublication>>(), depth: 1, ..Default::default() });
        }
        if let Some(key) = self.keys.iter().find(|key| key.capacity() != 0) { return Ok(RetirementDemand { release_bytes: key.capacity(), depth: 1, ..Default::default() }); }
        Ok(Default::default())
    }

    /// 🧹️ Retires one original claim, journal or key without touching the result owner.
    pub fn close_step(&mut self, session: &Session, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.validate(session)?;
        self.closing = true;
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand(session)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.staged {
            let progress = session.close_staged_geometry_claim(&self.keys[0], effect)?;
            if progress.copied_items != 0 { self.staged = false; }
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if let Some(solid) = &mut self.solid {
            if !solid.terminal_is_empty() { return session.close_solid_primitive(solid, effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.solid.take();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if let Some(index) = self.keys.iter().position(|key| key.capacity() != 0) {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let released_bytes = self.keys[index].capacity();
            drop(std::mem::take(&mut self.keys[index]));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }));
        }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }

    /// ✅ Reports that no unpublished owners remain.
    pub fn terminal_is_empty(&self) -> bool { self.solid.is_none() && self.keys.iter().all(|key| key.capacity() == 0) }
}

impl Drop for ExactSolidJob {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "exact difference requires original retirement"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
