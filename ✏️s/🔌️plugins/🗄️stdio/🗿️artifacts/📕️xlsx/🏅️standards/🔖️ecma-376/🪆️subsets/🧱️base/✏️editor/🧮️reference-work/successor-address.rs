//! 📍 Paid address construction from the staged array successor.
use super::{cache::ArrayCacheRows, cache_mutation::CacheMutationBuilder, cell_revision::CellRevisionOutput, receive_original_retained_work, size_of, OriginalTurnFailure, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, StepContext, ValueError};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxCellAddress;

/// 🧷 Holds the exact published proof while its address is constructed.
pub struct SuccessorAddress<'p, 'a> {
    proof: &'p CellRevisionOutput<'a>,
    address: Option<XlsxCellAddress>,
    phase: u8,
    settled: bool,
}

impl Drop for SuccessorAddress<'_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.address.is_none(), "successor address needs paid handback"); }
}

impl<'p, 'a> SuccessorAddress<'p, 'a> {
    /// 📏 Quotes the fixed builder and empty address headers.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<XlsxCellAddress>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Binds to the exact published staged cell proof.
    pub fn receive(proof: &'p CellRevisionOutput<'a>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        proof.details(cx)?;
        if output.is_some() { return Err(ValueError::invariant("successor address slot occupied").into()); }
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            proof.details(cx)?;
            *output = Some(Self { proof, address: Some(XlsxCellAddress { part_path: String::new(), node_path: Vec::new(), namespace_uri: String::new(), local_name: String::new(), revision: String::new() }), phase: 0, settled: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }

    /// ✅ Reports a complete address still held by its proof owner.
    pub fn ready(&self) -> bool { self.settled && self.phase == 5 && self.address.is_some() }

    /// 📏 Quotes one allocation, character, coordinate or state transition.
    pub fn demand(&self, cx: &StepContext<'_>) -> Result<RetirementDemand, ValueError> {
        if !self.settled { return Err(ValueError::invariant("successor address requires retirement")); }
        let (_, worksheet, _, _, _) = self.proof.details(cx)?;
        let address = self.address.as_ref().ok_or_else(|| ValueError::invariant("successor address transferred"))?;
        let capacity_bytes = match self.phase {
            0 if address.part_path.capacity() == 0 => worksheet.part_path.len(),
            1 if address.namespace_uri.capacity() == 0 => worksheet.namespace_uri.len(),
            2 if address.local_name.capacity() == 0 => 1,
            3 if address.revision.capacity() == 0 => 16,
            4 if address.node_path.capacity() == 0 => 3 * size_of::<usize>(),
            0..=5 => 0,
            _ => return Err(ValueError::invariant("successor address phase invalid")),
        };
        Ok(RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Vec<usize>>() + size_of::<usize>() + size_of::<u8>() + size_of::<bool>() + size_of::<[u8; 16]>() + size_of::<[usize; 3]>() + size_of::<[&semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode; 4]>() + size_of::<u64>() + 4, capacity_bytes, depth: 1, ..Default::default() })
    }

    /// ⏭️ Copies at most one Unicode character or path index per paid turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.ready() { self.proof.details(cx)?; return Ok(true); }
        let demand = self.demand(cx)?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let (_, worksheet, _, hash, path) = self.proof.details(cx)?;
            let mut digits = [0u8; 16];
            for (index, digit) in digits.iter_mut().enumerate() { *digit = b"0123456789abcdef"[((hash >> ((15 - index) * 4)) & 15) as usize]; }
            let revision = std::str::from_utf8(&digits).map_err(|_| ValueError::invariant("successor hash digits invalid"))?;
            let address = self.address.as_mut().ok_or_else(|| ValueError::invariant("successor address transferred"))?;
            self.settled = false;
            let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if self.phase < 4 {
                let (source, target) = match self.phase {
                    0 => (worksheet.part_path.as_str(), &mut address.part_path),
                    1 => (worksheet.namespace_uri.as_str(), &mut address.namespace_uri),
                    2 => ("c", &mut address.local_name),
                    3 => (revision, &mut address.revision),
                    _ => unreachable!(),
                };
                if target.capacity() == 0 && !source.is_empty() {
                    if effect.actual().is_some() { return Err(ValueError::invariant("successor allocation marker occupied").with_retained_progress(progress)); }
                    *effect.actual() = Some(0);
                    let allocated = target.try_reserve_exact(source.len()).is_ok();
                    let actual = target.capacity(); *effect.actual() = Some(actual); progress.retained_capacity_bytes = actual;
                    if !allocated || actual < source.len() || actual > demand.capacity_bytes { return Err(ValueError::invariant("successor text allocation refused").with_retained_progress(progress)); }
                } else if target.len() < source.len() {
                    let character = source.get(target.len()..).and_then(|tail| tail.chars().next()).ok_or_else(|| ValueError::invariant("successor text boundary changed").with_retained_progress(progress))?;
                    if target.capacity() - target.len() < character.len_utf8() { return Err(ValueError::invariant("successor text capacity changed").with_retained_progress(progress)); }
                    target.push(character);
                } else { self.phase += 1; }
            } else if self.phase == 4 {
                if address.node_path.capacity() == 0 {
                    if effect.actual().is_some() { return Err(ValueError::invariant("successor allocation marker occupied").with_retained_progress(progress)); }
                    *effect.actual() = Some(0);
                    let allocated = address.node_path.try_reserve_exact(3).is_ok();
                    let actual = address.node_path.capacity().checked_mul(size_of::<usize>()).ok_or_else(|| ValueError::invariant("successor path allocation overflow").with_retained_progress(progress))?;
                    *effect.actual() = Some(actual); progress.retained_capacity_bytes = actual;
                    if !allocated || actual < 3 * size_of::<usize>() || actual > demand.capacity_bytes { return Err(ValueError::invariant("successor path allocation refused").with_retained_progress(progress)); }
                } else if address.node_path.len() < 3 { address.node_path.push(path[address.node_path.len()]); }
                else { self.phase = 5; }
            } else { return Err(ValueError::invariant("successor address phase invalid").with_retained_progress(progress)); }
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(self.ready())
    }

    /// 📤 Transfers the staged address directly to the cache mutation owner.
    pub fn handoff(&mut self, cache: &mut Option<ArrayCacheRows>, output: &mut Option<CacheMutationBuilder<'a>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.ready() { return Err(ValueError::invariant("successor address is incomplete").into()); }
        CacheMutationBuilder::receive(self.proof, &mut self.address, cache, output, cx)
    }

    /// ♻️ Returns the exact cache builder inputs to this frame under original retirement.
    pub fn return_from_cache(&mut self, builder: &mut Option<CacheMutationBuilder<'a>>, cache: &mut Option<ArrayCacheRows>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.address.is_some() { return Err(ValueError::invariant("successor address handback slot occupied").into()); }
        CacheMutationBuilder::close(builder, self.proof, &mut self.address, cache, cx)
    }

    /// 📉 Quotes release of one retained backing or the empty owner.
    pub fn close_demand(&self) -> RetirementDemand {
        let release_bytes = self.address.as_ref().map_or(0, |address| {
            if address.node_path.capacity() != 0 { address.node_path.capacity() * size_of::<usize>() }
            else if address.revision.capacity() != 0 { address.revision.capacity() }
            else if address.local_name.capacity() != 0 { address.local_name.capacity() }
            else if address.namespace_uri.capacity() != 0 { address.namespace_uri.capacity() }
            else { address.part_path.capacity() }
        });
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<XlsxCellAddress>() + size_of::<bool>(), release_bytes, depth: 1, ..Default::default() }
    }

    /// ♻️ Returns one allocation under the same original retirement source.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        value.proof.retirement_read(cx)?;
        let demand = value.close_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let value = output.as_mut().expect("successor address checked");
            if let Some(address) = value.address.as_mut() {
                if address.node_path.capacity() != 0 { address.node_path = Vec::new(); }
                else if address.revision.capacity() != 0 { address.revision = String::new(); }
                else if address.local_name.capacity() != 0 { address.local_name = String::new(); }
                else if address.namespace_uri.capacity() != 0 { address.namespace_uri = String::new(); }
                else if address.part_path.capacity() != 0 { address.part_path = String::new(); }
                else { value.address = None; }
            } else { *output = None; }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}
