//! 🎒️ The original Curve row slices as one prospective Pack Value operation.
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearPlacement, LinearResultPreparation};
use crate::schema::mutations::Nest2dMutation;
use semio_framework_dsl_record::native_encoding::{
    FieldProjectionSource, FieldProjectionView, intrinsic_pack_key, intrinsic_pack_view, projection_path_error,
};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonTree};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_kernel::os_pack::{pack_rt, record::{BorrowedPackDocumentCursor, BorrowedPackDocumentFailure}};
/// 🪪️ The immutable header and exact original spans admitted before Pack measurement.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LinearAppendPackBinding {
    header: usize,
    placements: (usize, usize),
    unplaced: (usize, usize),
}

/// 🧺️ A typed Append header with two borrowed original result prefixes.
pub struct LinearAppendPackSource<'a> {
    header: &'a Nest2dMutation,
    placements: &'a [Nest2dLinearPlacement],
    unplaced: &'a [Nest2dInstanceKey],
    placed_field: usize,
    unplaced_field: usize,
}

impl<'a> LinearAppendPackSource<'a> {
    /// 🧭️ Selects the projected array fields from the actual typed operation.
    pub fn new(header: &'a Nest2dMutation, placements: &'a [Nest2dLinearPlacement], unplaced: &'a [Nest2dInstanceKey]) -> Result<Self, ValueError> {
        let Nest2dMutation::AppendLinearResult(append) = header else {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Pack projection requires a Curve append header"));
        };
        if !append.placements.is_empty() || !append.unplaced.is_empty() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Pack projection requires empty owned append arrays"));
        }
        let ArtifactCanonicalJsonNode::Object(count) = append.canonical_tree_node()? else {
            return Err(projection_path_error());
        };
        let find = |name| -> Result<usize, ValueError> {
            for field in 0..count {
                if intrinsic_pack_key(append, field)? == name { return Ok(field); }
            }
            Err(projection_path_error())
        };
        Ok(Self { header, placements, unplaced, placed_field: find("placements")?, unplaced_field: find("unplaced")? })
    }

    /// 🧷️ Identifies the stable header and frozen row storage across recreated views.
    pub fn binding(&self) -> LinearAppendPackBinding {
        LinearAppendPackBinding {
            header: self.projection_identity(),
            placements: (self.placements.as_ptr() as usize, self.placements.len()),
            unplaced: (self.unplaced.as_ptr() as usize, self.unplaced.len()),
        }
    }

    fn tree(&self, path: &[usize]) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> {
        let [0, tail @ ..] = path else { return Err(projection_path_error()) };
        let (mut tree, remaining): (&dyn ArtifactCanonicalJsonTree, _) = match tail {
            [0, field, row, remaining @ ..] if *field == self.placed_field =>
                (self.placements.get(*row).ok_or_else(projection_path_error)?, remaining),
            [0, field, row, remaining @ ..] if *field == self.unplaced_field =>
                (self.unplaced.get(*row).ok_or_else(projection_path_error)?, remaining),
            _ => (self.header, tail),
        };
        for field in remaining { tree = tree.canonical_tree_child(*field)?; }
        Ok(tree)
    }
}

impl FieldProjectionSource for LinearAppendPackSource<'_> {
    fn projection_identity(&self) -> usize { std::ptr::from_ref(self.header) as usize }

    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        match path {
            [] => Ok(FieldProjectionView::Record(&[1])),
            [0, 0, field] if *field == self.placed_field => Ok(FieldProjectionView::IntrinsicArray(self.placements.len())),
            [0, 0, field] if *field == self.unplaced_field => Ok(FieldProjectionView::IntrinsicArray(self.unplaced.len())),
            _ => intrinsic_pack_view(self.tree(path)?),
        }
    }

    fn projection_key(&self, path: &[usize], field: usize) -> Result<&str, ValueError> {
        intrinsic_pack_key(self.tree(path)?, field)
    }
}

/// ↩️ Projects the exact Truncate inverse from one privately frozen Append and its real digest.
pub struct LinearAppendInversePackSource<'a> {
    template: Nest2dMutation,
    binding: LinearAppendPackBinding,
    run_id: &'a str,
    source: &'a str,
    tail: &'a str,
    run_field: usize,
    source_field: usize,
    tail_field: usize,
}

impl<'a> LinearAppendInversePackSource<'a> {
    fn new(source: &LinearAppendPackSource<'a>, identity: &'a [u8; 81]) -> Result<Self, ValueError> {
        use crate::schema::mutations::linear_result::TruncateLinearStage;
        let Nest2dMutation::AppendLinearResult(append) = source.header else { return Err(projection_path_error()) };
        let expected_placements = append.placement_offset.checked_add(u32::try_from(source.placements.len()).map_err(|_| projection_path_error())?).ok_or_else(projection_path_error)?;
        let expected_unplaced = append.unplaced_offset.checked_add(u32::try_from(source.unplaced.len()).map_err(|_| projection_path_error())?).ok_or_else(projection_path_error)?;
        let inverse = TruncateLinearStage { run_id: String::new(), source: String::new(), placement_offset: append.placement_offset, unplaced_offset: append.unplaced_offset, expected_placements, expected_unplaced, expected_tail: String::new() };
        let ArtifactCanonicalJsonNode::Object(count) = inverse.canonical_tree_node()? else { return Err(projection_path_error()) };
        let find = |name| -> Result<usize, ValueError> { (0..count).find(|field| intrinsic_pack_key(&inverse, *field).is_ok_and(|key| key == name)).ok_or_else(projection_path_error) };
        let (run_field, source_field, tail_field) = (find("runId")?, find("source")?, find("expectedTail")?);
        Ok(Self { template: Nest2dMutation::TruncateLinearStage(inverse), binding: source.binding(), run_id: &append.run_id, source: &append.source, tail: std::str::from_utf8(identity).map_err(|_| projection_path_error())?, run_field, source_field, tail_field })
    }
    fn tree(&self, path: &[usize]) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> {
        let [0, tail @ ..] = path else { return Err(projection_path_error()) };
        let mut tree: &dyn ArtifactCanonicalJsonTree = &self.template;
        for field in tail { tree = tree.canonical_tree_child(*field)?; }
        Ok(tree)
    }
}

impl FieldProjectionSource for LinearAppendInversePackSource<'_> {
    fn projection_identity(&self) -> usize { self.binding.header }
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        match path {
            [] => Ok(FieldProjectionView::Record(&[1])),
            [0, 0, field] if *field == self.run_field => Ok(FieldProjectionView::IntrinsicText(self.run_id)),
            [0, 0, field] if *field == self.source_field => Ok(FieldProjectionView::IntrinsicText(self.source)),
            [0, 0, field] if *field == self.tail_field => Ok(FieldProjectionView::IntrinsicText(self.tail)),
            _ => intrinsic_pack_view(self.tree(path)?),
        }
    }
    fn projection_key(&self, path: &[usize], field: usize) -> Result<&str, ValueError> { intrinsic_pack_key(self.tree(path)?, field) }
}

/// 📜️ The measured Pack length for one original header and two frozen spans.
pub struct LinearAppendPackMeasurement {
    binding: LinearAppendPackBinding,
    length: usize,
    source: Option<OriginalSourceTurnIssuerIdentity>,
    inverse_tail: Option<[u8; 81]>,
}

impl LinearAppendPackMeasurement {
    /// 🔐️ Consumes the size evidence while the same original spans are still frozen.
    pub fn qualify(self, source: &LinearAppendPackSource<'_>) -> Result<usize, ValueError> {
        if self.inverse_tail.is_some() || self.binding != source.binding() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Curve Pack measurement no longer names the original rows"));
        }
        Ok(self.length)
    }
}

/// 📏️ Measures one prospective canonical Pack operation and keeps its temporary ownership until paid close.
pub struct LinearAppendPackQuote {
    binding: LinearAppendPackBinding,
    cursor: BorrowedPackDocumentCursor,
    closing: bool,
    source: Option<OriginalSourceTurnIssuerIdentity>,
    inverse_tail: Option<[u8; 81]>,
}

impl LinearAppendPackQuote {
    /// 📋️ Quotes the initial inline state and its caller-owned destination.
    pub fn construction_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(),
            depth: 1, ..Default::default()
        }
    }

    /// 🧷️ Admits a quoted inline cursor for the frozen header and two original spans.
    /// The caller preserves their original contents through measurement and retirement.
    pub fn admit(source: &LinearAppendPackSource<'_>, maximum_bytes: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Curve Pack quote destination is occupied"));
        }
        let demand = Self::construction_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(None);
        }
        *output = Some(Self { binding: source.binding(), cursor: BorrowedPackDocumentCursor::with_maximum_file_len(maximum_bytes), closing: false, source: None, inverse_tail: None });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🧷️ Admits a forward quote tied to the exact original Source that will consume it.
    pub fn admit_original(source: &LinearAppendPackSource<'_>, maximum_bytes: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(projection_path_error)?;
        let admitted = Self::admit(source, maximum_bytes, output, effect)?;
        if admitted.is_some() { output.as_mut().expect("admitted Curve Pack quote").source = Some(issuer); }
        Ok(admitted)
    }

    fn validate_effect(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.source.is_some_and(|source| Some(source) != effect.work_source_turn().map(|turn| turn.issuer())) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Curve Pack quote changed its original Source")) }
        Ok(())
    }

    fn validate_source(&self, source: &LinearAppendPackSource<'_>) -> Result<(), ValueError> {
        if self.inverse_tail.is_some() || self.binding != source.binding() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Curve Pack quote changed its original header or rows"));
        }
        Ok(())
    }

    /// ⏱️ Quotes the next measurement turn. A finished measurement can move to paid close.
    pub fn next_measurement_demand(&self, source: &LinearAppendPackSource<'_>) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        self.validate_source(source)?;
        if self.closing || self.cursor.output_len().is_some() { return Ok(None); }
        let demand = RetirementDemand {
            copy_bytes: self.cursor.next_copy_byte_demand()?,
            capacity_bytes: self.cursor.next_capacity_byte_demand()?,
            depth: self.cursor.next_depth_demand()?,
            ..Default::default()
        };
        Ok(Some((demand, self.cursor.next_work_demand_with_source(source)?)))
    }

    /// 🔍️ Advances a single measurement event without emitting the document.
    pub fn measure(&mut self, source: &LinearAppendPackSource<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, BorrowedPackDocumentFailure> {
        self.validate_source(source)?; self.validate_effect(effect)?;
        if self.closing {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Closing Curve Pack quote cannot measure").into());
        }
        if self.cursor.output_len().is_some() { return Ok(Default::default()); }
        self.cursor.advance(source, pack_rt::wire_value_spec(), &mut [], effect).map(|turn| turn.progress)
    }

    /// 🌱️ Admits a second quote for the exact inverse of the same frozen originals.
    pub fn admit_inverse(source: &LinearAppendInversePackSource<'_>, maximum_bytes: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(projection_path_error()) }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(projection_path_error)?;
        let demand = Self::construction_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None) }
        let tail: [u8; 81] = source.tail.as_bytes().try_into().map_err(|_| projection_path_error())?;
        *output = Some(Self { binding: source.binding, cursor: BorrowedPackDocumentCursor::with_maximum_file_len(maximum_bytes), closing: false, source: Some(issuer), inverse_tail: Some(tail) });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn validate_inverse(&self, source: &LinearAppendInversePackSource<'_>) -> Result<(), ValueError> {
        if self.binding != source.binding || self.inverse_tail.as_ref().map(|tail| tail.as_slice()) != Some(source.tail.as_bytes()) { return Err(projection_path_error()) }
        Ok(())
    }
    /// 📏️ Quotes the next inverse measurement without advancing it.
    pub fn next_inverse_demand(&self, source: &LinearAppendInversePackSource<'_>) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        self.validate_inverse(source)?;
        if self.closing || self.cursor.output_len().is_some() { return Ok(None) }
        let demand = RetirementDemand { copy_bytes: self.cursor.next_copy_byte_demand()?, capacity_bytes: self.cursor.next_capacity_byte_demand()?, depth: self.cursor.next_depth_demand()?, ..Default::default() };
        Ok(Some((demand, self.cursor.next_work_demand_with_source(source)?)))
    }
    /// 🔍️ Advances one paid inverse Pack measurement event.
    pub fn measure_inverse(&mut self, source: &LinearAppendInversePackSource<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, BorrowedPackDocumentFailure> {
        self.validate_inverse(source)?; self.validate_effect(effect)?;
        if self.closing { return Err(projection_path_error().into()) }
        if self.cursor.output_len().is_some() { return Ok(Default::default()) }
        self.cursor.advance(source, pack_rt::wire_value_spec(), &mut [], effect).map(|turn| turn.progress)
    }
    /// 📤️ Hands off the completed inverse length and exact digest only after the Pack cursor closes.
    pub fn take_inverse_measurement(slot: &mut Option<Self>, source: &LinearAppendInversePackSource<'_>, output: &mut Option<LinearAppendPackMeasurement>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let quote = slot.as_ref().ok_or_else(projection_path_error)?; quote.validate_inverse(source)?; quote.validate_effect(effect)?;
        if output.is_some() { return Err(projection_path_error()) }
        let Some(length) = quote.terminal_is_empty().then(|| quote.cursor.output_len()).flatten() else { return Ok(None) };
        let demand = Self::measurement_handoff_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None) }
        *output = Some(LinearAppendPackMeasurement { binding: quote.binding, length, source: quote.source, inverse_tail: quote.inverse_tail }); *slot = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// ♻️ Quotes closure of the exact native cursor before its original budget is returned.
    pub fn next_close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing {
            return Ok((semio_framework_value::retained_clone::retained_close_start_demand(false), 1));
        }
        Ok((self.cursor.retirement_demands()?, self.cursor.next_close_work_demand()))
    }

    /// 🧹️ Retires one cursor step after measurement, refusal or cancellation.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, BorrowedPackDocumentFailure> {
        self.validate_effect(effect)?;
        if !self.closing {
            return semio_framework_value::retained_clone::start_retained_close(&mut self.closing, effect).result.map_err(Into::into);
        }
        if effect.remaining_work_units()? < self.cursor.next_close_work_demand() { return Ok(Default::default()); }
        self.cursor.close(effect).map(|turn| turn.progress)
    }

    /// ✅️ Reports that all temporary encoding owners were retired.
    pub fn terminal_is_empty(&self) -> bool { self.cursor.terminal_is_empty() }

    /// 📐️ Reports the allowed file size after paid close for the same immutable source.
    pub fn measured_length(&self, source: &LinearAppendPackSource<'_>) -> Result<Option<usize>, ValueError> {
        self.validate_source(source)?;
        Ok(self.terminal_is_empty().then(|| self.cursor.output_len()).flatten())
    }

    /// 📦️ Quotes releasing a drained inline quote and moving its fixed measurement.
    pub fn measurement_handoff_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Option<LinearAppendPackMeasurement>>(),
            depth: 1, ..Default::default()
        }
    }

    /// 📤️ Transfers a completed measurement exactly once after the temporary Pack owners are empty.
    pub fn take_measurement(slot: &mut Option<Self>, source: &LinearAppendPackSource<'_>, output: &mut Option<LinearAppendPackMeasurement>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let quote = slot.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "Curve Pack quote is absent"))?;
        quote.validate_effect(effect)?;
        if output.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Curve Pack measurement destination is occupied"));
        }
        let Some(length) = quote.measured_length(source)? else { return Ok(None) };
        let demand = Self::measurement_handoff_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(None);
        }
        *output = Some(LinearAppendPackMeasurement { binding: quote.binding, length, source: quote.source, inverse_tail: None });
        *slot = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}


use semio_framework_value::original_vector_concat::{allocate_exact_vector, exact_vector_bytes, append_original_row, original_row_append_demand, OriginalEffectReply, OriginalSourceTurnIssuerIdentity, OriginalVectorCursor};
use std::mem::{ManuallyDrop, size_of};
use semio_os_kernel::os_store::one_item_publication::ArtifactMutationPages;

/// 🧾️ Exact offsets acknowledged by a successful original mutation-page append.
#[derive(Debug, PartialEq, Eq)]
pub struct LinearAppendPageReceipt { previous: (u32, u32), next: (u32, u32) }
impl LinearAppendPageReceipt {
    /// 📤️ Consumes the single acknowledgement into its previous and next offsets.
    pub fn into_offsets(self) -> ((u32, u32), (u32, u32)) { (self.previous, self.next) }
}

/// 🧭️ Tracks the accepted authored offsets for one privately retained original mutation page.
pub struct LinearAppendPageFrontier {
    source: OriginalSourceTurnIssuerIdentity,
    page: usize,
    page_len: usize,
    offsets: (u32, u32),
    closed: bool,
}
impl LinearAppendPageFrontier {
    /// 📏️ Quotes the fixed Source, page and initial offset metadata.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 🌱️ Binds one exact page and zero authored offsets under its genuine original Source.
    pub fn birth(pages: &ArtifactMutationPages<Nest2dMutation>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = FrozenLinearAppend::source(effect)?; if output.is_some() { return Err(FrozenLinearAppend::invalid()) }
        let demand = Self::birth_demand(); if !FrozenLinearAppend::paid(effect, demand)? { return Ok(None) }
        *output = Some(Self { source, page: std::ptr::from_ref(pages) as usize, page_len: pages.len(), offsets: (0, 0), closed: false });
        Ok(Some(FrozenLinearAppend::progress(demand)))
    }
    /// 📍️ Borrows the last accepted authored offsets.
    pub fn offsets(&self) -> (u32, u32) { self.offsets }
    fn validate(&self, pages: &ArtifactMutationPages<Nest2dMutation>, previous: (u32, u32), effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.closed || self.source != FrozenLinearAppend::source(effect)? || self.page != std::ptr::from_ref(pages) as usize || self.page_len != pages.len() || self.offsets != previous { return Err(FrozenLinearAppend::invalid()) }
        Ok(())
    }
    /// 🛑️ Pays the terminal flag after the caller has stopped issuing page appends.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.source != FrozenLinearAppend::source(effect)? { return Err(FrozenLinearAppend::invalid()) }
        if self.closed { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }; if !FrozenLinearAppend::paid(effect, demand)? { return Ok(None) }
        self.closed = true; Ok(Some(FrozenLinearAppend::progress(demand)))
    }
}

/// 🧳️ Holds the exact Curve publication header and original row cursors through paid transfer or return.
pub struct FrozenLinearAppend {
    header: ManuallyDrop<Vec<Nest2dMutation>>,
    placed: ManuallyDrop<Option<OriginalVectorCursor<Nest2dLinearPlacement>>>,
    missing: ManuallyDrop<Option<OriginalVectorCursor<Nest2dInstanceKey>>>,
    pending_placed: ManuallyDrop<Option<Nest2dLinearPlacement>>,
    pending_missing: ManuallyDrop<Option<Nest2dInstanceKey>>,
    pending_header: ManuallyDrop<Option<Nest2dMutation>>,
    page_binding: Option<(usize, usize)>,
    page_done: bool,
    counts: (usize, usize),
    digest: Option<LinearResultPreparation>,
    identity: Option<[u8; 81]>,
    source: OriginalSourceTurnIssuerIdentity,
    qualified: bool,
    returning: bool,
}

impl FrozenLinearAppend {
    fn invalid() -> ValueError { ValueError::invariant("Curve frozen original ownership changed") }
    fn source(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
        effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(Self::invalid)
    }
    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if Self::source(effect)? != self.source { return Err(Self::invalid()) }
        Ok(())
    }
    fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
        if !effect.funds(demand, 1)? { return Ok(false) }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Curve original transfer exceeded its Work")) }
        Ok(true)
    }
    fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes }
    }
    /// 📏️ Quotes stable header storage and the original resident ownership moves.
    pub fn birth_demand() -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<Nest2dMutation>>() + size_of::<Nest2dMutation>() + size_of::<Vec<Nest2dMutation>>() + size_of::<Option<OriginalVectorCursor<Nest2dLinearPlacement>>>() + size_of::<Option<OriginalVectorCursor<Nest2dInstanceKey>>>(), capacity_bytes: exact_vector_bytes::<Nest2dMutation>(1)?, depth: 1, ..Default::default() })
    }
    /// 🌱️ Admits both originals and a pre-funded empty Append header into stable Source-bound custody.
    pub fn birth(header: &mut Option<Nest2dMutation>, placed: &mut Option<OriginalVectorCursor<Nest2dLinearPlacement>>, missing: &mut Option<OriginalVectorCursor<Nest2dInstanceKey>>, counts: (usize, usize), output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = Self::source(effect)?;
        let Nest2dMutation::AppendLinearResult(append) = header.as_ref().ok_or_else(Self::invalid)? else { return Err(Self::invalid()) };
        if !matches!(counts.0.checked_add(counts.1), Some(1..=super::publication_batch::MAXIMUM_ROWS)) || u32::try_from(counts.0).ok().and_then(|count| append.placement_offset.checked_add(count)).is_none() || u32::try_from(counts.1).ok().and_then(|count| append.unplaced_offset.checked_add(count)).is_none() || output.is_some() || !append.placements.is_empty() || !append.unplaced.is_empty() || append.placements.capacity() < counts.0 || append.unplaced.capacity() < counts.1 || placed.as_ref().ok_or_else(Self::invalid)?.remaining().len() < counts.0 || missing.as_ref().ok_or_else(Self::invalid)?.remaining().len() < counts.1 || placed.as_ref().expect("checked original cursor").close_started() || missing.as_ref().expect("checked original cursor").close_started() { return Err(Self::invalid()) }
        let demand = Self::birth_demand()?;
        if effect.actual().is_some() { return Err(Self::invalid()) }
        if !Self::paid(effect, demand)? { return Ok(None) }
        let selected_placed = &placed.as_ref().expect("checked original cursor").remaining()[..counts.0];
        let selected_missing = &missing.as_ref().expect("checked original cursor").remaining()[..counts.1];
        let digest = LinearResultPreparation::new(selected_placed, selected_missing);
        *effect.actual() = Some(0);
        let mut stable = allocate_exact_vector::<Nest2dMutation>(1)?;
        *effect.actual() = Some(demand.capacity_bytes);
        stable.push(header.take().expect("funded original Curve header"));
        *output = Some(Self { header: ManuallyDrop::new(stable), placed: ManuallyDrop::new(placed.take()), missing: ManuallyDrop::new(missing.take()), pending_placed: ManuallyDrop::new(None), pending_missing: ManuallyDrop::new(None), pending_header: ManuallyDrop::new(None), page_binding: None, page_done: false, counts, digest: Some(digest), identity: None, source, qualified: false, returning: false });
        Ok(Some(Self::progress(demand)))
    }
    /// 👁️ Reconstructs a temporary projection while all selected original rows remain immutable.
    pub fn projection(&self) -> Result<LinearAppendPackSource<'_>, ValueError> {
        if self.qualified || self.returning { return Err(Self::invalid()) }
        let header = self.header.first().ok_or_else(Self::invalid)?;
        let placed = self.placed.as_ref().ok_or_else(Self::invalid)?.remaining().get(..self.counts.0).ok_or_else(Self::invalid)?;
        let missing = self.missing.as_ref().ok_or_else(Self::invalid)?.remaining().get(..self.counts.1).ok_or_else(Self::invalid)?;
        LinearAppendPackSource::new(header, placed, missing)
    }
    /// ⏱️ Quotes the next selected original result digest page.
    pub fn next_digest_work(&self) -> Result<Option<u64>, ValueError> {
        if self.qualified || self.returning { return Err(Self::invalid()) }
        let Some(digest) = self.digest.as_ref() else { return Ok(None) };
        let placed = self.placed.as_ref().ok_or_else(Self::invalid)?.remaining().get(..self.counts.0).ok_or_else(Self::invalid)?;
        let missing = self.missing.as_ref().ok_or_else(Self::invalid)?.remaining().get(..self.counts.1).ok_or_else(Self::invalid)?;
        digest.next_work(placed, missing).map(Some).map_err(|_| Self::invalid())
    }
    /// 📏️ Quotes the resident hash state and fixed identity output for one digest turn.
    pub fn digest_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<LinearResultPreparation>() + size_of::<Option<[u8; 81]>>() + 81, depth: 1, ..Default::default() }
    }
    /// 🔏️ Hashes at most one original ID page or section transition under the exact Source.
    pub fn digest_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.check(effect)?;
        let Some(work) = self.next_digest_work()? else { return Ok(Default::default()) };
        let demand = Self::digest_demand();
        if !effect.funds(demand, work)? { return Ok(Default::default()) }
        if !effect.performed(work)? { return Err(Self::invalid()) }
        let placed = self.placed.as_ref().ok_or_else(Self::invalid)?.remaining().get(..self.counts.0).ok_or_else(Self::invalid)?;
        let missing = self.missing.as_ref().ok_or_else(Self::invalid)?.remaining().get(..self.counts.1).ok_or_else(Self::invalid)?;
        if let Some(result) = self.digest.as_mut().ok_or_else(Self::invalid)?.advance(placed, missing).map_err(|_| Self::invalid())? {
            let mut identity = [0u8; 81]; identity[..17].copy_from_slice(b"linear-result-v1:");
            const HEX: &[u8; 16] = b"0123456789abcdef";
            for (index, byte) in result.iter().enumerate() { identity[17 + index * 2] = HEX[(byte >> 4) as usize]; identity[18 + index * 2] = HEX[(byte & 15) as usize]; }
            self.digest = None; self.identity = Some(identity);
        }
        Ok(Self::progress(demand))
    }
    /// ↩️ Borrows the exact inverse only after the selected original rows have been hashed.
    pub fn inverse_projection(&self) -> Result<LinearAppendInversePackSource<'_>, ValueError> {
        let source = self.projection()?;
        let identity = self.identity.as_ref().ok_or_else(Self::invalid)?;
        LinearAppendInversePackSource::new(&source, identity)
    }
    /// 🔐️ Quotes consuming both measurements and setting the transfer flag.
    pub fn qualify_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<LinearAppendPackMeasurement>>() + 2 * size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }
    /// ✅️ Starts transfer only after exact forward and inverse measurements name these frozen originals.
    pub fn qualify(&mut self, forward: &mut Option<LinearAppendPackMeasurement>, inverse: &mut Option<LinearAppendPackMeasurement>, maximum_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<((usize, usize), RetainedCloneProgress)>, ValueError> {
        self.check(effect)?;
        let view = self.projection()?;
        let forward_quote = forward.as_ref().ok_or_else(Self::invalid)?;
        let inverse_quote = inverse.as_ref().ok_or_else(Self::invalid)?;
        if forward_quote.binding != view.binding() || forward_quote.source != Some(self.source) || forward_quote.inverse_tail.is_some() || inverse_quote.binding != view.binding() || inverse_quote.source != Some(self.source) || inverse_quote.inverse_tail.as_ref() != self.identity.as_ref() || self.identity.is_none() { return Err(Self::invalid()) }
        if forward_quote.length > maximum_bytes || inverse_quote.length > maximum_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Curve forward or inverse exceeds its admitted wire ceiling")) }
        let demand = Self::qualify_demand();
        if !Self::paid(effect, demand)? { return Ok(None) }
        let lengths = (forward.take().expect("checked forward measurement").length, inverse.take().expect("checked inverse measurement").length);
        self.qualified = true;
        Ok(Some((lengths, Self::progress(demand))))
    }
    /// 📐️ Quotes the next retained original row take or append, without copying row content.
    pub fn next_transfer_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if !self.qualified || self.returning { return Err(Self::invalid()) }
        let Nest2dMutation::AppendLinearResult(append) = self.header.first().ok_or_else(Self::invalid)? else { return Err(Self::invalid()) };
        if self.pending_placed.is_some() { return Ok(Some(original_row_append_demand::<Nest2dLinearPlacement>())) }
        if self.pending_missing.is_some() { return Ok(Some(original_row_append_demand::<Nest2dInstanceKey>())) }
        let demand = if append.placements.len() < self.counts.0 { self.placed.as_ref().ok_or_else(Self::invalid)?.next_take_demand() }
            else if append.unplaced.len() < self.counts.1 { self.missing.as_ref().ok_or_else(Self::invalid)?.next_take_demand() }
            else { return Ok(None) };
        Ok(Some(demand))
    }
    /// ➡️ Moves at most one original row into a pending slot or its already-funded Append vector.
    pub fn transfer(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.check(effect)?;
        let Some(demand) = self.next_transfer_demand()? else { return Ok(Default::default()) };
        if !effect.funds(demand, 1)? { return Ok(Default::default()) }
        let Nest2dMutation::AppendLinearResult(append) = self.header.first_mut().ok_or_else(Self::invalid)? else { return Err(Self::invalid()) };
        if self.pending_placed.is_some() { return Ok(append_original_row(&mut append.placements, &mut self.pending_placed, effect)?.unwrap_or_default()) }
        if self.pending_missing.is_some() { return Ok(append_original_row(&mut append.unplaced, &mut self.pending_missing, effect)?.unwrap_or_default()) }
        let mut reply = None;
        if append.placements.len() < self.counts.0 {
            self.placed.as_mut().ok_or_else(Self::invalid)?.take_front_into(&mut self.pending_placed, effect, OriginalEffectReply::borrow(&mut reply)?)?;
        } else {
            self.missing.as_mut().ok_or_else(Self::invalid)?.take_front_into(&mut self.pending_missing, effect, OriginalEffectReply::borrow(&mut reply)?)?;
        }
        reply.ok_or_else(Self::invalid)?.map(|step| step.progress())
    }
    /// 📏️ Quotes staging the completed header or appending it into a funded original page.
    pub fn next_page_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if self.returning || !self.qualified { return Err(Self::invalid()) }
        if self.page_done { return Ok(None) }
        if self.pending_header.is_some() {
            let mut demand = ArtifactMutationPages::<Nest2dMutation>::append_original_demand();
            demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<LinearAppendPageReceipt>>() + size_of::<bool>() + size_of::<Option<(usize, usize)>>() + size_of::<(u32, u32)>() + size_of::<usize>()).ok_or_else(Self::invalid)?;
            return Ok(Some(demand));
        }
        if self.next_transfer_demand()?.is_some() { return Err(Self::invalid()) }
        Ok(Some(RetirementDemand { copy_bytes: size_of::<Vec<Nest2dMutation>>() + size_of::<Option<Nest2dMutation>>() + size_of::<Nest2dMutation>() + size_of::<Option<(usize, usize)>>(), depth: 1, ..Default::default() }))
    }
    /// 📦️ Stages or appends one complete original mutation; the caller retains this exact page privately across turns.
    pub fn append_page(&mut self, pages: &mut ArtifactMutationPages<Nest2dMutation>, frontier: &mut LinearAppendPageFrontier, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<LinearAppendPageReceipt>, RetainedCloneProgress)>, ValueError> {
        self.check(effect)?;
        let Some(demand) = self.next_page_demand()? else { return Ok(None) };
        let page = (std::ptr::from_mut(&mut *pages) as usize, pages.len());
        if let Some(binding) = self.page_binding { if binding != page { return Err(Self::invalid()) } }
        let header = self.pending_header.as_ref().or_else(|| self.header.first()).ok_or_else(Self::invalid)?;
        let Nest2dMutation::AppendLinearResult(append) = header else { return Err(Self::invalid()) };
        if append.placements.len() != self.counts.0 || append.unplaced.len() != self.counts.1 { return Err(Self::invalid()) }
        let previous = (append.placement_offset, append.unplaced_offset);
        frontier.validate(pages, previous, effect)?;
        let page_len = frontier.page_len.checked_add(1).ok_or_else(Self::invalid)?;
        let next = (previous.0.checked_add(u32::try_from(self.counts.0).map_err(|_| Self::invalid())?).ok_or_else(Self::invalid)?, previous.1.checked_add(u32::try_from(self.counts.1).map_err(|_| Self::invalid())?).ok_or_else(Self::invalid)?);
        if !effect.funds(demand, 1)? { return Ok(None) }
        if self.pending_header.is_none() {
            if !Self::paid(effect, demand)? { return Ok(None) }
            *self.pending_header = self.header.pop(); self.page_binding = Some(page);
            return Ok(Some((None, Self::progress(demand))));
        }
        let Some(mut progress) = pages.append_original(&mut self.pending_header, effect)? else { return Ok(None) };
        progress.copied_bytes = demand.copy_bytes; self.page_binding = None; self.page_done = true; frontier.page_len = page_len; frontier.offsets = next;
        Ok(Some((Some(LinearAppendPageReceipt { previous, next }), progress)))
    }
    /// 🛑️ Elects paid handback; the caller retires the separately returned original owners.
    pub fn begin_return(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.check(effect)?;
        if self.returning { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>() + size_of::<Option<LinearResultPreparation>>() + size_of::<Option<[u8; 81]>>(), depth: 1, ..Default::default() };
        if !Self::paid(effect, demand)? { return Ok(None) }
        self.digest = None; self.identity = None; self.returning = true; Ok(Some(Self::progress(demand)))
    }
    fn handback<T>(slot: &mut Option<T>, output: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(Self::invalid()) }
        if slot.is_none() { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<T>>(), depth: 1, ..Default::default() };
        if !Self::paid(effect, demand)? { return Ok(None) }
        *output = slot.take(); Ok(Some(Self::progress(demand)))
    }
    /// 🫴️ Returns the pending placement without dropping its nested original data.
    pub fn return_pending_placed(&mut self, output: &mut Option<Nest2dLinearPlacement>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.pending_placed, output, effect) }
    /// 🫴️ Returns the pending missing key without dropping its nested original data.
    pub fn return_pending_missing(&mut self, output: &mut Option<Nest2dInstanceKey>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.pending_missing, output, effect) }
    /// 🫴️ Returns the original placement cursor with its untouched remainder and backing.
    pub fn return_placed(&mut self, output: &mut Option<OriginalVectorCursor<Nest2dLinearPlacement>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.placed, output, effect) }
    /// 🫴️ Returns the original missing-key cursor with its untouched remainder and backing.
    pub fn return_missing(&mut self, output: &mut Option<OriginalVectorCursor<Nest2dInstanceKey>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.check(effect)?; if !self.returning { return Err(Self::invalid()) } Self::handback(&mut self.missing, output, effect) }
    /// 📤️ Returns the original partial or complete Append without dropping its rows.
    pub fn return_header(&mut self, output: &mut Option<Nest2dMutation>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.check(effect)?; if !self.returning || output.is_some() { return Err(Self::invalid()) }
        if self.pending_header.is_some() {
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<Nest2dMutation>>() + size_of::<Option<(usize, usize)>>(), depth: 1, ..Default::default() };
            if !Self::paid(effect, demand)? { return Ok(None) }
            *output = self.pending_header.take(); self.page_binding = None; return Ok(Some(Self::progress(demand)));
        }
        if self.header.is_empty() { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: size_of::<Vec<Nest2dMutation>>() + size_of::<Option<Nest2dMutation>>() + size_of::<Nest2dMutation>(), depth: 1, ..Default::default() };
        if !Self::paid(effect, demand)? { return Ok(None) }
        *output = self.header.pop(); Ok(Some(Self::progress(demand)))
    }
    /// ♻️ Releases the empty stable header backing after every original has been returned.
    pub fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.check(effect)?; if !self.returning || !self.header.is_empty() || self.placed.is_some() || self.missing.is_some() || self.pending_placed.is_some() || self.pending_missing.is_some() || self.pending_header.is_some() || self.page_binding.is_some() { return Err(Self::invalid()) }
        if self.header.capacity() == 0 { return Ok(Some(Default::default())) }
        let demand = RetirementDemand { copy_bytes: size_of::<Vec<Nest2dMutation>>(), release_bytes: exact_vector_bytes::<Nest2dMutation>(1)?, depth: 1, ..Default::default() };
        if !Self::paid(effect, demand)? { return Ok(None) }
        drop(std::mem::take(&mut *self.header)); Ok(Some(Self::progress(demand)))
    }
    /// 🏁️ Confirms that all original and physical custody has been handed back.
    pub fn terminal_is_empty(&self) -> bool { self.returning && self.header.is_empty() && self.header.capacity() == 0 && self.placed.is_none() && self.missing.is_none() && self.pending_placed.is_none() && self.pending_missing.is_none() && self.pending_header.is_none() && self.page_binding.is_none() }
}

impl Drop for FrozenLinearAppend {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "Curve original owner dropped before paid handback") }
}
