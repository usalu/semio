//! 🎒️ Source-bound exact Pack extents of private prior Curve operations.
use semio_framework_dsl_record::native_encoding::{FieldProjectionSource, FieldProjectionView, intrinsic_pack_key, intrinsic_pack_view, projection_path_error};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode, ArtifactCanonicalJsonTree};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value_control_contract::OriginalSourceTurnIssuerIdentity;
use semio_os_kernel::os_pack::{pack_rt, record::{BorrowedPackDocumentCursor, BorrowedPackDocumentFailure}};
use super::{PreviousLinearDrain, PreviousLinearOperation, PreviousLinearPage, PreviousLinearRestore};

/// 🧭️ Selects the forward private drain or its inverse restore representation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreviousLinearWireKind { Drain, Restore }

#[derive(Clone, Copy, PartialEq, Eq)]
struct PreviousLinearWireBinding {
    owner: usize, before: (usize, usize), after: (usize, usize),
    placements: (usize, usize), unplaced: (usize, usize), tail: [u8; 81], kind: PreviousLinearWireKind,
}

/// 🎒️ Projects a private previous-result operation from its unchanged original header and row page.
pub struct PreviousLinearWireSource<'a> {
    template: PreviousLinearOperation, page: &'a PreviousLinearPage<'a>, tail: &'a [u8; 81],
    run_field: usize, source_field: usize, tail_field: Option<usize>, placed_field: Option<usize>, missing_field: Option<usize>, kind: PreviousLinearWireKind,
}

impl<'a> PreviousLinearWireSource<'a> {
    /// 🌱️ Selects one typed operation without cloning the previous header or rows. The caller must separately authenticate the supplied tail digest.
    pub fn new(page: &'a PreviousLinearPage<'a>, tail: &'a [u8; 81], kind: PreviousLinearWireKind) -> Result<Self, ValueError> {
        let invalid = projection_path_error;
        if page.previous().run_id.is_empty() || page.previous().source.is_empty() || !tail.starts_with(b"linear-result-v1:") || !tail[17..].iter().all(|byte| matches!(*byte, b'0'..=b'9' | b'a'..=b'f')) { return Err(invalid()) }
        let (p, u) = page.after(); let (ep, eu) = page.before();
        let (p, u, ep, eu) = (u32::try_from(p).map_err(|_| invalid())?, u32::try_from(u).map_err(|_| invalid())?, u32::try_from(ep).map_err(|_| invalid())?, u32::try_from(eu).map_err(|_| invalid())?);
        let template = match kind {
            PreviousLinearWireKind::Drain => PreviousLinearOperation::DrainPrevious(PreviousLinearDrain { run_id: String::new(), source: String::new(), placement_offset: p, unplaced_offset: u, expected_placements: ep, expected_unplaced: eu, expected_tail: String::new() }),
            PreviousLinearWireKind::Restore => PreviousLinearOperation::RestorePrevious(PreviousLinearRestore { run_id: String::new(), source: String::new(), placement_offset: p, unplaced_offset: u, placements: Vec::new(), unplaced: Vec::new() }),
        };
        let ArtifactCanonicalJsonNode::Object(count) = template.canonical_tree_node()? else { return Err(invalid()) };
        let find = |name| -> Result<usize, ValueError> { (0..count).find(|index| intrinsic_pack_key(&template, *index).is_ok_and(|key| key == name)).ok_or_else(invalid) };
        Ok(Self { run_field: find("runId")?, source_field: find("source")?, tail_field: (kind == PreviousLinearWireKind::Drain).then(|| find("expectedTail")).transpose()?, placed_field: (kind == PreviousLinearWireKind::Restore).then(|| find("placements")).transpose()?, missing_field: (kind == PreviousLinearWireKind::Restore).then(|| find("unplaced")).transpose()?, template, page, tail, kind })
    }
    fn binding(&self) -> PreviousLinearWireBinding {
        PreviousLinearWireBinding { owner: std::ptr::from_ref(self.page.previous()) as usize, before: self.page.before(), after: self.page.after(), placements: (self.page.placements().as_ptr() as usize, self.page.placements().len()), unplaced: (self.page.unplaced().as_ptr() as usize, self.page.unplaced().len()), tail: *self.tail, kind: self.kind }
    }
    fn tree(&self, path: &[usize]) -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> {
        let [0, tail @ ..] = path else { return Err(projection_path_error()) };
        let (mut value, remaining): (&dyn ArtifactCanonicalJsonTree, _) = match tail {
            [field, row, remaining @ ..] if Some(*field) == self.placed_field => (self.page.placements().get(*row).ok_or_else(projection_path_error)?, remaining),
            [field, row, remaining @ ..] if Some(*field) == self.missing_field => (self.page.unplaced().get(*row).ok_or_else(projection_path_error)?, remaining),
            _ => (&self.template, tail),
        };
        for field in remaining { value = value.canonical_tree_child(*field)?; }
        Ok(value)
    }
}

impl FieldProjectionSource for PreviousLinearWireSource<'_> {
    fn projection_identity(&self) -> usize { std::ptr::from_ref(self.page.previous()) as usize }
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        match path {
            [] => Ok(FieldProjectionView::Record(&[1])),
            [0, field] if *field == self.run_field => Ok(FieldProjectionView::IntrinsicText(&self.page.previous().run_id)),
            [0, field] if *field == self.source_field => Ok(FieldProjectionView::IntrinsicText(&self.page.previous().source)),
            [0, field] if Some(*field) == self.tail_field => Ok(FieldProjectionView::IntrinsicText(std::str::from_utf8(self.tail).map_err(|_| projection_path_error())?)),
            [0, field] if Some(*field) == self.placed_field => Ok(FieldProjectionView::IntrinsicArray(self.page.placements().len())),
            [0, field] if Some(*field) == self.missing_field => Ok(FieldProjectionView::IntrinsicArray(self.page.unplaced().len())),
            _ => intrinsic_pack_view(self.tree(path)?),
        }
    }
    fn projection_key(&self, path: &[usize], field: usize) -> Result<&str, ValueError> { intrinsic_pack_key(self.tree(path)?, field) }
}

/// 📏️ Retains one original-Source Pack measurement until its bounded cursor is closed.
pub struct PreviousLinearWireQuote { binding: PreviousLinearWireBinding, source: OriginalSourceTurnIssuerIdentity, cursor: BorrowedPackDocumentCursor, closing: bool }

impl PreviousLinearWireQuote {
    /// 📋️ Quotes the inline measurement owner before admission.
    pub fn construction_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    /// 🧷️ Admits one exact operation under its retained Original Source.
    pub fn admit(source: &PreviousLinearWireSource<'_>, maximum_bytes: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(projection_path_error)?;
        if output.is_some() { return Err(projection_path_error()) }
        let demand = Self::construction_demand();
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None) }
        *output = Some(Self { binding: source.binding(), source: issuer, cursor: BorrowedPackDocumentCursor::with_maximum_file_len(maximum_bytes), closing: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn validate(&self, source: &PreviousLinearWireSource<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        self.validate_effect(effect)?;
        if self.binding != source.binding() { return Err(projection_path_error()) }
        Ok(())
    }
    fn validate_effect(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if Some(self.source) != effect.work_source_turn().map(|turn| turn.issuer()) { return Err(projection_path_error()) }
        Ok(())
    }
    /// ⏱️ Quotes the next bounded measurement event for the same original page.
    pub fn next_demand(&self, source: &PreviousLinearWireSource<'_>) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.binding != source.binding() { return Err(projection_path_error()) }
        if self.closing || self.cursor.output_len().is_some() { return Ok(None) }
        Ok(Some((RetirementDemand { copy_bytes: self.cursor.next_copy_byte_demand()?, capacity_bytes: self.cursor.next_capacity_byte_demand()?, depth: self.cursor.next_depth_demand()?, ..Default::default() }, self.cursor.next_work_demand_with_source(source)?)))
    }
    /// 🔍️ Measures one bounded event without emitting or cloning the operation.
    pub fn measure(&mut self, source: &PreviousLinearWireSource<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, BorrowedPackDocumentFailure> {
        self.validate(source, effect)?;
        if self.closing { return Err(projection_path_error().into()) }
        if self.cursor.output_len().is_some() { return Ok(Default::default()) }
        self.cursor.advance(source, pack_rt::wire_value_spec(), &mut [], effect).map(|turn| turn.progress)
    }
    /// ♻️ Quotes closure of the retained native cursor.
    pub fn next_close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Ok((semio_framework_value::retained_clone::retained_close_start_demand(false), 1)) }
        Ok((self.cursor.retirement_demands()?, self.cursor.next_close_work_demand()))
    }
    /// 🧹️ Retires one cursor step under its original Source, even after the borrowed page is gone.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, BorrowedPackDocumentFailure> {
        self.validate_effect(effect)?;
        if !self.closing { return semio_framework_value::retained_clone::start_retained_close(&mut self.closing, effect).result.map_err(Into::into) }
        if effect.remaining_work_units()? < self.cursor.next_close_work_demand() { return Ok(Default::default()) }
        self.cursor.close(effect).map(|turn| turn.progress)
    }
    /// ✅️ Reports when the exact temporary cursor has completed controlled closure.
    pub fn terminal_is_empty(&self) -> bool { self.cursor.terminal_is_empty() }
    /// 📐️ Returns the exact completed extent only after the temporary cursor has closed.
    pub fn measured_length(&self, source: &PreviousLinearWireSource<'_>) -> Result<Option<usize>, ValueError> {
        if self.binding != source.binding() { return Err(projection_path_error()) }
        Ok(self.cursor.terminal_is_empty().then(|| self.cursor.output_len()).flatten())
    }
    /// 📤️ Returns the optional completed extent and releases the closed inline owner under its Source.
    pub fn finish(slot: &mut Option<Self>, source: &PreviousLinearWireSource<'_>, output: &mut Option<usize>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let quote = slot.as_ref().ok_or_else(projection_path_error)?; quote.validate(source, effect)?;
        if output.is_some() { return Err(projection_path_error()) }
        if !quote.terminal_is_empty() { return Ok(None) }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Option<usize>>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None) }
        *output = quote.cursor.output_len(); *slot = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 🛑️ Releases a closed canceled quote under its original Source without returning an extent.
    pub fn abandon(slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let quote = slot.as_ref().ok_or_else(projection_path_error)?; quote.validate_effect(effect)?;
        if !quote.terminal_is_empty() { return Ok(None) }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None) }
        *slot = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

