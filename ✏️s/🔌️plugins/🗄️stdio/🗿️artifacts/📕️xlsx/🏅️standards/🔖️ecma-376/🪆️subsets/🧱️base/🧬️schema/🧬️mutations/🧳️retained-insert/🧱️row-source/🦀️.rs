//! 🧱️ Original missing-row inputs for the existing paid XML row producer.

use super::{ScalarAddressBinding, ScalarInsertionSite, cell_lexeme::parent_name, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::vocabulary::{array_anchor_lexemes::ArrayAnchorCoordinates, revision::WorksheetChildInsertion}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 🧱️ Holds the exact original missing-row placement and canonical first-cell coordinates.
#[derive(Clone, Copy)]
pub struct ScalarRowSource { source: (u64, usize, usize, usize), address: (u64, usize, usize, usize), site: ScalarInsertionSite, coordinates: ArrayAnchorCoordinates }

impl ScalarRowSource {
    /// 📏️ Quotes fixed binding and bounded coordinate formatting.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<ArrayAnchorCoordinates>(), depth: 1, ..Default::default() } }
    /// ⛽️ Quotes the bounded original parent and coordinate initialization work.
    pub fn receive_work() -> u64 { 128 }
    /// 📥️ Binds a missing-row site for `ArrayAnchorInput::receive_row`.
    pub fn receive(binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("scalar row source slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::receive_work() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(Self::receive_work())? { return Err(ValueError::invariant("scalar row source exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let site = binding.site(source, address).ok_or_else(|| ValueError::invariant("scalar row source changed").with_retained_progress(receipt))?;
        if !matches!(site.insertion, WorksheetChildInsertion::Row { .. }) { return Err(ValueError::invariant("scalar row source already has a row").with_retained_progress(receipt)); }
        let parent = parent_name(source.get(), site).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        if parent != "sheetData" && !parent.ends_with(":sheetData") { return Err(ValueError::invariant("scalar row parent is not sheetData").with_retained_progress(receipt)); }
        let value = address.get();
        let coordinates = ArrayAnchorCoordinates::new(value.row, value.column, value.row, value.column).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        *output = Some(Self { source: source.reference_identity(), address: address.reference_identity(), site, coordinates });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    /// 📍️ Reborrows the original lexical parent and fixed coordinates for the paid row producer.
    pub fn inputs<'a>(&'a self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'a, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>) -> Result<(&'a str, &'a ArrayAnchorCoordinates), ValueError> {
        if self.source != source.reference_identity() || self.address != address.reference_identity() || binding.site(source, address) != Some(self.site) { return Err(ValueError::invariant("scalar row source changed")); }
        Ok((parent_name(source.get(), self.site).map_err(ValueError::invariant)?, &self.coordinates))
    }
}

/// 📏️ Quotes adding a staged numeric cell to an already funded empty row.
pub fn scalar_row_attach_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<XmlNode>>() + size_of::<Vec<XmlNode>>() + size_of::<XmlNode>(), depth: 1, ..Default::default() } }

/// 🧩️ Moves a staged cell into the paid row buffer; the caller retains and retires the row.
pub fn attach_scalar_row_cell(row_source: &ScalarRowSource, binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, row: &mut Option<XmlNode>, cell: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    row_source.inputs(binding, source, address)?;
    let Some(XmlNode::Element { children, .. }) = row.as_ref() else { return Err(ValueError::invariant("scalar staged row is absent")); };
    if !children.is_empty() || children.capacity() < 1 || cell.is_none() { return Err(ValueError::invariant("scalar staged row backing or cell is absent")); }
    let demand = scalar_row_attach_demand();
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(1)? { return Err(ValueError::invariant("scalar row cell attachment exceeded Work")); }
    let Some(XmlNode::Element { children, .. }) = row.as_mut() else { unreachable!("checked scalar row") };
    children.push(cell.take().expect("checked scalar cell"));
    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
}

/// 🧱️ Owns the missing-row input and staged XML until the numeric cell is attached.
#[derive(Default)]
pub struct ScalarNumericRow {
    pub source: Option<ScalarRowSource>,
    pub input: Option<super::xlsx_model::vocabulary::array_anchor_input::ArrayAnchorInput>,
    pub row: Option<XmlNode>,
    attached: bool,
    complete: bool,
}

impl ScalarNumericRow {
    /// ✅️ Reports that the original staged cell has become a complete row.
    pub fn is_complete(&self) -> bool { self.complete }

    /// 📤️ Reports that the row owns the cell and must transfer into the empty destination.
    pub fn needs_transfer(&self) -> bool { self.attached && !self.complete }

    /// 📏️ Quotes the next row construction, attachment or custody transfer.
    pub fn next_demand(&self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, cell: &Option<XmlNode>) -> Result<(RetirementDemand, u64), ValueError> {
        use super::xlsx_model::vocabulary::array_anchor_input::ArrayAnchorInput;
        if self.complete { return Ok((RetirementDemand::default(), 0)); }
        let Some(row_source) = self.source.as_ref() else { return Ok((ScalarRowSource::receive_demand(), ScalarRowSource::receive_work())); };
        let (parent, coordinates) = row_source.inputs(binding, source, address)?;
        let Some(input) = self.input.as_ref() else { return Ok((ArrayAnchorInput::receive_demand(), 1)); };
        if !input.matches_placement(parent, coordinates) { return Err(ValueError::invariant("scalar row input original placement changed")); }
        if self.row.is_none() {
            return if input.is_ready() { Ok((ArrayAnchorInput::take_row_demand(), 1)) } else { Ok((input.next_demand(parent).ok_or_else(|| ValueError::invariant("scalar row input is unavailable"))?, 1)) };
        }
        if !self.attached {
            if cell.is_none() { return Err(ValueError::invariant("scalar row cell is absent")); }
            let mut demand = scalar_row_attach_demand(); demand.copy_bytes += size_of::<bool>();
            return Ok((demand, 2));
        }
        if cell.is_some() { return Err(ValueError::invariant("scalar row destination is occupied")); }
        Ok((RetirementDemand { copy_bytes: 2 * size_of::<Option<XmlNode>>() + size_of::<bool>(), depth: 1, ..Default::default() }, 1))
    }

    /// ⏭️ Advances one original-backed row action without cloning its source or staged cell.
    pub fn advance(&mut self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, cell: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        use super::xlsx_model::vocabulary::array_anchor_input::ArrayAnchorInput;
        let (demand, work) = self.next_demand(binding, source, address, cell)?;
        if self.complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.source.is_none() { return Ok(RetainedCloneStep::Progress(ScalarRowSource::receive(binding, source, address, &mut self.source, effect)?.progress())); }
        let row_source = self.source.as_ref().expect("checked row source");
        let (parent, coordinates) = row_source.inputs(binding, source, address)?;
        if self.input.is_none() { return Ok(RetainedCloneStep::Progress(ArrayAnchorInput::receive_row(parent, coordinates, &mut self.input, effect)?.progress())); }
        if self.row.is_none() {
            let input = self.input.as_mut().expect("checked row input");
            let step = if input.is_ready() { input.take_row(&mut self.row, effect)? } else { input.advance(parent, effect)? };
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if !self.attached {
            if !effect.performed(1)? { return Err(ValueError::invariant("scalar row attachment metadata exceeded Work")); }
            let step = attach_scalar_row_cell(row_source, binding, source, address, &mut self.row, cell, effect)?;
            let mut receipt = step.progress(); receipt.copied_bytes += size_of::<bool>();
            if matches!(step, RetainedCloneStep::Complete(_)) { self.attached = true; }
            return Ok(RetainedCloneStep::Progress(receipt));
        }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar row transfer exceeded Work")); }
        *cell = self.row.take(); self.complete = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}
