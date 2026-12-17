
/// 🧮 Admits one existing planner allocation, copy, or release in the original job turn.
fn scope_original_turn<T>(
    effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    demand: RetainedCloneGrant,
    run: impl FnOnce(RetainedCloneGrant) -> (T, RetainedCloneProgress),
) -> Result<Option<(T, RetainedCloneProgress)>, semio_framework_value::ValueError> {
    use semio_framework_value::ValueError;
    let grant = effect.grant();
    if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes
        || grant.maximum_capacity_bytes < demand.maximum_capacity_bytes || grant.maximum_release_bytes < demand.maximum_release_bytes
        || grant.maximum_depth < demand.maximum_depth
    {
        return Ok(None);
    }
    let allocates = demand.maximum_capacity_bytes != 0;
    if allocates && effect.actual().is_some() { return Ok(None); }
    if demand.maximum_items != 0 && !effect.performed(1)? { return Ok(None); }
    if allocates { *effect.actual() = Some(0); }
    let (result, progress) = run(demand);
    if allocates { *effect.actual() = Some(progress.retained_capacity_bytes); }
    if !progress.fits(demand) {
        return Err(ValueError::invariant("Canvas scope operation exceeded its original quote").with_retained_progress(progress));
    }
    Ok(Some((result,progress)))
}

impl CanvasCompactScopeBuild {
    /// 🛎️ Transfers the immutable typed layer owner before starting the private plan.
    pub fn begin_original(layers: &mut Option<Vec<CanvasLayer>>, depth: usize,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Self,RetainedCloneProgress)>,semio_framework_value::ValueError> {
        let Some(input) = layers.as_ref() else { return Ok(None); };
        let Some(buffer) = CanvasCompactScopeBuffer::new(input.len()) else {
            return Err(semio_framework_value::ValueError::invariant("Canvas scope extent overflow"));
        };
        let demand=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<Self>(), maximum_depth:1, ..Default::default() };
        scope_original_turn(effect,demand,|_| {
            let input=layers.take().expect("admitted Canvas layers");
            (Self {
                planner:ManuallyDrop::new(CanvasIndexedScopePlanner::new(input,depth)),
                buffer:ManuallyDrop::new(buffer), pending:None, phase:BuildPhase::Planning,
            },RetainedCloneProgress { copied_items:1,copied_bytes:demand.maximum_copy_bytes,..Default::default() })
        })
    }

    /// 🧭 Advances the compact planner or its private output once under the original effect.
    pub fn step_original(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<(CanvasScopeBuildStep,RetainedCloneProgress),semio_framework_value::ValueError> {
        let demand=self.next_demand().ok_or_else(||semio_framework_value::ValueError::invariant("Canvas scope plan cannot quote its next turn"))?;
        Ok(scope_original_turn(effect,demand,|grant|self.step(grant))?
            .unwrap_or((CanvasScopeBuildStep::Pending,Default::default())))
    }

    /// 📦 Transfers the still-matched immutable layers and sealed scope backing together.
    pub fn take_ready_original(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<Option<((Vec<CanvasLayer>,CanvasCompactScopeBuffer),RetainedCloneProgress)>,semio_framework_value::ValueError> {
        if self.phase != BuildPhase::Ready { return Ok(None); }
        let demand=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<Vec<CanvasLayer>>()+size_of::<CanvasCompactScopeBuffer>(),
            maximum_depth:1,..Default::default() };
        let result=scope_original_turn(effect,demand,|grant| match self.take_ready(grant) {
            Some((owned,progress)) => (Some(owned),progress),
            None => (None,Default::default()),
        })?;
        match result {
            Some((Some(owned),progress)) => Ok(Some((owned,progress))),
            Some((None,_)) => Err(semio_framework_value::ValueError::invariant("Canvas ready scope owner could not transfer")),
            None => Ok(None),
        }
    }

    /// 🛑 Changes only the planner frontier and preserves every allocated owner.
    pub fn cancel_original(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<Option<RetainedCloneProgress>,semio_framework_value::ValueError> {
        if matches!(self.phase,BuildPhase::Handed | BuildPhase::Cancelled) { return Ok(Some(Default::default())); }
        let demand=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<BuildPhase>()+size_of::<Option<CanvasCompactScopeOp>>()+size_of::<CanvasIndexedScopePlanner>(),
            maximum_depth:1,..Default::default() };
        Ok(scope_original_turn(effect,demand,|_| {
            self.cancel();
            ((),RetainedCloneProgress { copied_items:1,copied_bytes:demand.maximum_copy_bytes,..Default::default() })
        })?.map(|(_,progress)|progress))
    }

    /// ♻️ Returns the original layers only after retiring the planner and scope backing.
    pub fn close_original(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<(Option<Vec<CanvasLayer>>,RetainedCloneProgress),semio_framework_value::ValueError> {
        let demand=self.next_close_demand().ok_or_else(||semio_framework_value::ValueError::invariant("Canvas scope close has no owned frontier"))?;
        let result=scope_original_turn(effect,demand,|grant| {
            if demand.maximum_release_bytes!=0 {
                return match self.close_step(grant) {
                    Some((_,progress)) => (Ok(None),progress),
                    None => (Err(()),Default::default()),
                };
            }
            match self.take_cancelled(grant) {
                Some((layers,progress)) => (Ok(Some(layers)),progress),
                None => (Err(()),Default::default()),
            }
        })?;
        match result {
            Some((Ok(layers),progress)) => Ok((layers,progress)),
            Some((Err(()),progress)) => Err(semio_framework_value::ValueError::invariant("Canvas scope close changed its quoted frontier").with_retained_progress(progress)),
            None => Ok((None,Default::default())),
        }
    }
}

impl CanvasCompactScopeBuffer {
    /// 🧹 Releases an uninstalled scope backing in an original turn.
    pub fn close_original(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError> {
        if self.is_empty() { return Ok((true,Default::default())); }
        let demand=self.next_demand().ok_or_else(||semio_framework_value::ValueError::invariant("Canvas scope buffer cannot quote its release"))?;
        let result=scope_original_turn(effect,demand,|grant| match self.close_step(grant) {
            Some((done,progress)) => (Some(done),progress),
            None => (None,Default::default()),
        })?;
        match result {
            Some((Some(done),progress)) => Ok((done,progress)),
            Some((None,_)) => Err(semio_framework_value::ValueError::invariant("Canvas scope buffer release changed its quote")),
            None => Ok((false,Default::default())),
        }
    }
}
