//! 📍 Paid post-insertion cell-address construction for a proved array cache.

use super::{cell_owned_revision::{OwnedCellRevisionOutput, OwnedRevisionAuthority}, OriginalTurnFailure, RetirementDemand, StepContext, ValueError, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, receive_original_retained_work, size_of};
use semio_framework_value::ValueRefusalKind;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxCellAddress;

/// 📦 Retains partially authored address fields while the exact insertion proof stays live.
pub struct CacheAddressBuilder {
    authority: OwnedRevisionAuthority,
    hash: u64,
    part_bytes: usize,
    namespace_bytes: usize,
    part: String,
    path: Vec<usize>,
    namespace: String,
    local: String,
    revision: String,
    phase: u8,
    issued_buffers: Option<[usize; 5]>,
    settled: bool,
}

impl Drop for CacheAddressBuilder {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.retained_bytes() == 0, "cache address needs paid retirement");
    }
}

impl CacheAddressBuilder {
    /// 📏 Quotes custody of a source-bound empty address builder.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() } }

    /// 🎟 Binds an empty builder to a published post-insertion cell revision.
    pub fn receive(proof: &OwnedCellRevisionOutput, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let hash = proof.address_details(cx)?.2;
        if output.is_some() { return Err(ValueError::invariant("cache address builder occupied").into()); }
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let (authority, worksheet, actual_hash, _) = proof.address_details(cx)?;
            if actual_hash != hash { return Err(ValueError::invariant("cache address revision changed")); }
            *output = Some(Self { authority, hash, part_bytes: worksheet.part_path.len(), namespace_bytes: worksheet.namespace_uri.len(), part: String::new(), path: Vec::new(), namespace: String::new(), local: String::new(), revision: String::new(), phase: 0, issued_buffers: None, settled: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }

    fn current(&self, proof: &OwnedCellRevisionOutput, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.authority.same(&proof.address_details(cx)?.0) || proof.address_details(cx)?.2 != self.hash { return Err(ValueError::invariant("cache address proof changed")); }
        Ok(())
    }

    fn retained_bytes(&self) -> usize { self.part.capacity() + self.path.capacity() * size_of::<usize>() + self.namespace.capacity() + self.local.capacity() + self.revision.capacity() }

    fn extent(&self) -> Result<(usize, usize), ValueError> {
        Ok(match self.phase {
            0 => (self.part.len(), self.part_bytes),
            1 => (self.path.len(), 3),
            2 => (self.namespace.len(), self.namespace_bytes),
            3 => (self.local.len(), 1),
            4 => (self.revision.len(), 16),
            5 => (0, 0),
            _ => return Err(ValueError::invariant("cache address phase changed")),
        })
    }

    /// 📏 Quotes one allocation, character, index or fixed phase transition.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        let (_, required) = self.extent()?;
        if self.phase == 5 { return Ok(Default::default()); }
        let capacity = match self.phase { 0 => self.part.capacity(), 1 => self.path.capacity(), 2 => self.namespace.capacity(), 3 => self.local.capacity(), 4 => self.revision.capacity(), _ => 0 };
        let bytes = if capacity < required { required.checked_mul(if self.phase == 1 { size_of::<usize>() } else { 1 }).ok_or_else(|| ValueError::invariant("cache address allocation overflow"))? } else { 0 };
        Ok(RetirementDemand { copy_bytes: size_of::<Self>() + 4, capacity_bytes: bytes, depth: 1, ..Default::default() })
    }

    /// ⏭ Performs one paid allocation, Unicode scalar copy, path index or revision digit.
    pub fn advance(&mut self, proof: &OwnedCellRevisionOutput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.current(proof, cx)?;
        let (length, required) = self.extent()?;
        if self.phase == 5 { return Ok(true); }
        let demand = self.demand()?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.current(proof, cx)?;
            let (_, worksheet, hash, path) = proof.address_details(cx)?;
            self.settled = false;
            let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if demand.capacity_bytes != 0 {
                if effect.actual().is_some() { return Err(ValueError::invariant("cache address allocation marker occupied").with_retained_progress(progress)); }
                *effect.actual() = Some(0);
                let allocation = match self.phase {
                    0 => self.part.try_reserve_exact(required),
                    1 => self.path.try_reserve_exact(required),
                    2 => self.namespace.try_reserve_exact(required),
                    3 => self.local.try_reserve_exact(required),
                    4 => self.revision.try_reserve_exact(required),
                    _ => return Err(ValueError::invariant("cache address allocation phase changed").with_retained_progress(progress)),
                };
                let actual = match self.phase { 0 => self.part.capacity(), 1 => self.path.capacity() * size_of::<usize>(), 2 => self.namespace.capacity(), 3 => self.local.capacity(), 4 => self.revision.capacity(), _ => 0 };
                *effect.actual() = Some(actual); progress.retained_capacity_bytes = actual;
                if allocation.is_err() || actual > demand.capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "cache address allocation refused").with_retained_progress(progress)); }
            } else if length == required { self.phase += 1; }
            else {
                match self.phase {
                    0 => copy_char(&mut self.part, &worksheet.part_path).map_err(|error| error.with_retained_progress(progress))?,
                    1 => self.path.push(path[length]),
                    2 => copy_char(&mut self.namespace, &worksheet.namespace_uri).map_err(|error| error.with_retained_progress(progress))?,
                    3 => self.local.push('c'),
                    4 => self.revision.push(char::from(b"0123456789abcdef"[((hash >> ((15 - length) * 4)) & 15) as usize])),
                    _ => return Err(ValueError::invariant("cache address copy phase changed").with_retained_progress(progress)),
                }
            }
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(self.phase == 5)
    }

    /// ✅ Reports whether the complete address can be transferred.
    pub fn is_complete(&self) -> bool { self.settled && self.phase == 5 }

    /// 📏 Quotes moving the fully prepared fields into the typed mutation address.
    pub fn finish_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<XlsxCellAddress>() + size_of::<Option<XlsxCellAddress>>() + size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 📤 Transfers the exact proven address without cloning its paid allocations.
    pub fn finish(&mut self, proof: &OwnedCellRevisionOutput, output: &mut Option<XlsxCellAddress>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.current(proof, cx)?;
        if self.phase != 5 || output.is_some() { return Err(ValueError::invariant("cache address is not ready").into()); }
        let demand = Self::finish_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.current(proof, cx)?;
            self.settled = false;
            self.phase = 6;
            self.issued_buffers = Some([
                self.part.as_ptr() as usize, self.path.as_ptr() as usize, self.namespace.as_ptr() as usize,
                self.local.as_ptr() as usize, self.revision.as_ptr() as usize,
            ]);
            *output = Some(XlsxCellAddress { part_path: std::mem::take(&mut self.part), node_path: std::mem::take(&mut self.path), namespace_uri: std::mem::take(&mut self.namespace), local_name: std::mem::take(&mut self.local), revision: std::mem::take(&mut self.revision) });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(output.is_some())
    }

    /// ♻️ Returns the issued address to its original builder before retiring its buffers.
    pub fn reclaim(&mut self, input: &mut Option<XlsxCellAddress>, proof: &OwnedCellRevisionOutput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let parents = proof.retirement_authority(cx)?;
        let address = input.as_ref().ok_or_else(|| ValueError::invariant("cache address handback missing"))?;
        let buffers = [
            address.part_path.as_ptr() as usize, address.node_path.as_ptr() as usize,
            address.namespace_uri.as_ptr() as usize, address.local_name.as_ptr() as usize,
            address.revision.as_ptr() as usize,
        ];
        if !cx.original_retirement_active() || !self.authority.matches(parents) || self.phase != 6
            || self.retained_bytes() != 0 || self.issued_buffers != Some(buffers)
        {
            return Err(ValueError::invariant("cache address handback source changed").into());
        }
        let demand = Self::finish_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let address = input.take().expect("authenticated address handback");
            self.part = address.part_path;
            self.path = address.node_path;
            self.namespace = address.namespace_uri;
            self.local = address.local_name;
            self.revision = address.revision;
            self.issued_buffers = None;
            self.phase = 5;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(input.is_none())
    }

    /// 📉 Quotes one owned buffer release or the empty builder return.
    pub fn close_demand(&self) -> RetirementDemand {
        let release_bytes = [self.part.capacity(), self.path.capacity() * size_of::<usize>(), self.namespace.capacity(), self.local.capacity(), self.revision.capacity()].into_iter().find(|bytes| *bytes != 0).unwrap_or(0);
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Self>(), release_bytes, depth: 1, ..Default::default() }
    }

    /// ♻️ Returns one allocation on the original stale-safe retirement source.
    pub fn close(output: &mut Option<Self>, proof: &OwnedCellRevisionOutput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true) };
        let parents = proof.retirement_authority(cx)?;
        if !value.authority.matches(parents) || !cx.original_retirement_active() { return Err(ValueError::invariant("cache address retirement source changed").into()); }
        let demand = value.close_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let value = output.as_mut().expect("builder checked");
            if value.part.capacity() != 0 { drop(std::mem::take(&mut value.part)); }
            else if value.path.capacity() != 0 { drop(std::mem::take(&mut value.path)); }
            else if value.namespace.capacity() != 0 { drop(std::mem::take(&mut value.namespace)); }
            else if value.local.capacity() != 0 { drop(std::mem::take(&mut value.local)); }
            else if value.revision.capacity() != 0 { drop(std::mem::take(&mut value.revision)); }
            else { *output = None; }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}

fn copy_char(output: &mut String, input: &str) -> Result<(), ValueError> {
    let next = input.get(output.len()..).and_then(|remaining| remaining.chars().next()).ok_or_else(|| ValueError::invariant("cache address source changed"))?;
    if output.len() + next.len_utf8() > output.capacity() { return Err(ValueError::invariant("cache address storage changed")); }
    output.push(next);
    Ok(())
}
