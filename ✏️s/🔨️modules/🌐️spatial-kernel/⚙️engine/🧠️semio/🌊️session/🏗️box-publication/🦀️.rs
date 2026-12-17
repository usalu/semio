//! 🪪️ Original paid publication of an already-built box topology.
use super::{box_session::Identity, BoxSessionSource, SessionCapture, SolidPublication};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

const KEY_BYTES: usize = 64;

/// 🧺 Retains the unpublished session, publication and stable writer key.
pub struct BoxSessionPublication { identity: Identity, capture: Option<SessionCapture>, solid: Option<SolidPublication>, keys: [String; 3], key_turn: usize, staged: bool, published: bool, closing: bool, done: bool }
impl BoxSessionPublication {
    /// 🎟️ Admits both original topology owners together without taking them on denial.
    pub fn admit(capture: &mut Option<SessionCapture>, solid: &mut Option<SolidPublication>, source: &mut Option<BoxSessionSource>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let identity = Identity::read(cx)?;
        if source.as_ref().is_none_or(|source| source.identity != identity) { return Err(ValueError::invariant("box publication requires its original source token").into()); }
        if capture.as_ref().and_then(SessionCapture::session).is_none() || !solid.as_ref().is_some_and(SolidPublication::topology_ready) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "box publication requires ready original topology").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<SessionCapture>>() + std::mem::size_of::<Option<SolidPublication>>() + std::mem::size_of::<Option<BoxSessionSource>>(), depth: 1, ..Default::default() };
        if cx.original_source_total_grant().maximum_release_bytes < 3 * KEY_BYTES { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "box keys exceed original release authority").into()); }
        if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        drop(source.take());
        Ok(Some(Self { identity, capture: capture.take(), solid: solid.take(), keys: Default::default(), key_turn: 0, staged: false, published: false, closing: false, done: false }))
    }
    /// 🛑 Admits orphaned unpublished owners solely for original paid rollback, including after cancellation.
    pub fn admit_close(capture: &mut Option<SessionCapture>, solid: &mut Option<SolidPublication>, source: &mut Option<BoxSessionSource>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let identity = Identity::read(cx)?;
        if source.as_ref().is_none_or(|source| source.identity != identity) { return Err(ValueError::invariant("box publication close requires its original source token").into()); }
        if capture.as_ref().and_then(SessionCapture::session).is_none() || !solid.as_ref().is_some_and(SolidPublication::topology_ready) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "box publication close requires ready original topology").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<SessionCapture>>() + std::mem::size_of::<Option<SolidPublication>>() + std::mem::size_of::<Option<BoxSessionSource>>(), depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        drop(source.take());
        Ok(Some(Self { identity, capture: capture.take(), solid: solid.take(), keys: Default::default(), key_turn: 0, staged: false, published: false, closing: true, done: false }))
    }
    /// 🛑 Admits a handed-off certified session solely for original paid rollback.
    pub fn admit_published_close(capture: &mut Option<SessionCapture>, key: &mut Option<String>, source: &mut Option<BoxSessionSource>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let identity = Identity::read(cx)?;
        if source.as_ref().is_none_or(|source| source.identity != identity) { return Err(ValueError::invariant("box certified close requires its original source token").into()); }
        let capture_ref = capture.as_ref().ok_or_else(|| ValueError::invariant("box certified close requires its original session"))?;
        let key_ref = key.as_ref().ok_or_else(|| ValueError::invariant("box certified close requires its original key"))?;
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<SessionCapture>>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<BoxSessionSource>>(), depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(None); }
        capture_ref.with_original_certified_solid(key_ref, |_, _, _, _| Ok(()))?;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        drop(source.take());
        Ok(Some(Self { identity, capture: capture.take(), solid: None, keys: [String::new(), String::new(), key.take().unwrap()], key_turn: 6, staged: false, published: true, closing: true, done: false }))
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.identity != Identity::read(cx)? { return Err(ValueError::invariant("box publication requires its original source and recipient").into()); }
        Ok(())
    }
    /// 🧭️ Identifies the current bounded original publication phase.
    pub fn phase(&self) -> &'static str {
        if self.key_turn == 0 { "keys" } else if self.key_turn < 6 { "key-allocated" } else if self.staged { "staged" } else if self.published && self.solid.is_some() { "published" } else if self.published { "ready" } else { "publication" }
    }
    /// 📏️ Quotes the next key, claim, publication, plan retirement or handoff.
    pub fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.done { return Ok(Default::default()); }
        if self.closing { return self.close_demand(body); }
        if self.key_turn < 6 { return Ok(if self.key_turn % 2 == 0 { RetirementDemand { copy_bytes: std::mem::size_of::<String>(), capacity_bytes: KEY_BYTES, release_bytes: KEY_BYTES, depth: 1, ..Default::default() } } else { RetirementDemand { copy_bytes: KEY_BYTES, depth: 1, ..Default::default() } }); }
        if !self.published { return self.capture.as_ref().unwrap().solid_primitive_demand(self.solid.as_ref().unwrap(), self.staged, body); }
        if let Some(solid) = self.solid.as_ref() {
            if !solid.terminal_is_empty() { return self.capture.as_ref().unwrap().solid_primitive_close_demand(solid); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SolidPublication>>(), depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: std::mem::size_of::<SessionCapture>() + std::mem::size_of::<String>() + std::mem::size_of::<BoxSessionSource>(), depth: 1, ..Default::default() })
    }
    /// ⏭️ Advances one original key, claim, solid publication or plan retirement turn.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.done || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "box publication cancelled").into()); }
        let grant = cx.retained_grant(); let demand = self.next_demand(grant.maximum_copy_bytes)?;
        if self.key_turn < 6 && self.key_turn % 2 == 0 {
            let current = self.keys.iter().map(String::capacity).sum::<usize>();
            if current.checked_add(KEY_BYTES).is_none_or(|needed| needed > cx.original_source_total_grant().maximum_release_bytes) { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "box keys exceed original release authority").into()); }
        }
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if self.key_turn < 6 {
            let index = self.key_turn / 2;
            if self.key_turn % 2 == 0 {
                if !cx.charge_work_unit() { return Ok(false); }
                let layout = std::alloc::Layout::array::<u8>(KEY_BYTES).map_err(|_| ValueError::invariant("box key layout exceeds bounds"))?;
                let pointer = unsafe { std::alloc::alloc(layout) };
                if pointer.is_null() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "box key allocation failed").into()); }
                self.keys[index] = unsafe { String::from_utf8_unchecked(Vec::from_raw_parts(pointer, 0, KEY_BYTES)) };
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: KEY_BYTES, ..Default::default() })?;
            } else {
                if !cx.charge_work_unit() { return Ok(false); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: KEY_BYTES, ..Default::default() })?;
                self.keys[index].push_str(self.solid.as_ref().unwrap().handle());
            }
            self.key_turn += 1; return Ok(false);
        }
        if !self.published {
            let [live, claim, _] = &mut self.keys;
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_ref().unwrap().step_solid_primitive(self.solid.as_mut().unwrap(), live, claim, &mut self.staged, effect))? else { return Ok(false); };
            cx.consume_work(work); let (done, progress) = result?; cx.consume_retained(progress)?; self.published = done; return Ok(false);
        }
        if self.solid.as_ref().is_some_and(|solid| !solid.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_ref().unwrap().close_solid_primitive(self.solid.as_mut().unwrap(), effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if self.solid.is_some() {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.solid.take(); return Ok(true);
        }
        Ok(true)
    }
    /// 📤️ Hands off the certified session and its exact stable writer key together.
    pub fn take(&mut self, capture: &mut Option<SessionCapture>, key: &mut Option<String>, source: &mut Option<BoxSessionSource>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.done || cx.is_cancelled() || capture.is_some() || key.is_some() || source.is_some() { return Err(ValueError::invariant("box publication requires empty original recipients").into()); }
        if !self.published || self.solid.is_some() { return Ok(false); }
        let demand = self.next_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        *capture = self.capture.take(); *key = Some(std::mem::take(&mut self.keys[2])); *source = Some(BoxSessionSource { identity: self.identity }); self.done = true; Ok(true)
    }
    /// 🛑 Begins rollback of unpublished claims and retained original owners.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📏️ Quotes the next claim, topology, key or session retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.capture.is_none() {
            if let Some(key) = self.keys.iter().find(|key| key.capacity() != 0) { return Ok(RetirementDemand { release_bytes: key.capacity(), depth: 1, ..Default::default() }); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SessionCapture>>(), depth: 1, ..Default::default() });
        }
        let capture = self.capture.as_ref().unwrap();
        if self.staged { return capture.staged_geometry_claim_close_demand(&self.keys[0]); }
        if let Some(solid) = self.solid.as_ref() {
            if !solid.terminal_is_empty() { return capture.solid_primitive_close_demand(solid); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SolidPublication>>(), depth: 1, ..Default::default() });
        }
        if let Some(key) = self.keys.iter().find(|key| key.capacity() != 0) { return Ok(RetirementDemand { release_bytes: key.capacity(), depth: 1, ..Default::default() }); }
        if !capture.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: capture.next_close_copy_byte_demand()?, capacity_bytes: capture.next_close_capacity_byte_demand(body)?, release_bytes: capture.next_close_release_byte_demand()?, depth: capture.next_close_depth_demand()?.max(1) }); }
        Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SessionCapture>>(), depth: 1, ..Default::default() })
    }
    /// 🧹️ Retires one original claim, topology, key or session unit.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?; self.begin_close(); if self.terminal_is_empty() { return Ok(true); }
        let grant = cx.retained_grant(); let demand = self.close_demand(grant.maximum_copy_bytes)?;
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if self.staged {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_ref().unwrap().close_staged_geometry_claim(&self.keys[0], effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; if progress.copied_items != 0 { self.staged = false; } return Ok(false);
        }
        if self.solid.as_ref().is_some_and(|solid| !solid.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_ref().unwrap().close_solid_primitive(self.solid.as_mut().unwrap(), effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if self.solid.is_some() {
            if !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.solid.take(); return Ok(false);
        }
        if let Some(index) = self.keys.iter().position(|key| key.capacity() != 0) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
                let released_bytes = self.keys[index].capacity(); drop(std::mem::take(&mut self.keys[index]));
                Ok::<_, ValueError>(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() })
            })? else { return Ok(false); };
            cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; return Ok(false);
        }
        if self.capture.as_ref().is_some_and(|capture| !capture.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_mut().unwrap().close_step(effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if !cx.charge_work_unit() { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.capture.take(); self.done = true; Ok(true)
    }
    /// ✅ Reports when the publication holds no original owners.
    pub fn terminal_is_empty(&self) -> bool { self.done && self.capture.is_none() && self.solid.is_none() && self.keys.iter().all(|key| key.capacity() == 0) }
}
impl Drop for BoxSessionPublication { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "box publication requires original retirement or handoff"); } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
