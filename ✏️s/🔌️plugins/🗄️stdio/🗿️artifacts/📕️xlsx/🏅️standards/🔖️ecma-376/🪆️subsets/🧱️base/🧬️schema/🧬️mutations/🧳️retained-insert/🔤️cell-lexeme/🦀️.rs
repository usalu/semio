//! 🔤️ Funded original-parent names and coordinates for an authored numeric cell.

use super::{ScalarAddressBinding, ScalarInsertionSite, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::vocabulary::{array_anchor_lexemes::{ArrayAnchorCoordinates, ArrayAnchorNameCursor}, revision::WorksheetChildInsertion}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 🔤️ One XML name or canonical reference of a numeric cell.
#[derive(Clone, Copy)]
pub enum ScalarCellLexemeKind { CellName, ValueName, ReferenceName, Reference, TypeName, BooleanType }

/// 🧵️ Builds one lexeme while reborrowing the bound original worksheet parent.
pub struct ScalarCellLexeme {
    source: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    site: ScalarInsertionSite,
    kind: ScalarCellLexemeKind,
    name: ArrayAnchorNameCursor,
    coordinates: ArrayAnchorCoordinates,
    output: Option<String>,
    failed: bool,
    terminal: bool,
}

impl ScalarCellLexeme {
    /// 📏️ Quotes fixed source binding, parent selection and bounded coordinate formatting.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<ArrayAnchorCoordinates>(), depth: 1, ..Default::default() } }
    /// ⛽️ Quotes the bounded parent and coordinate initialization work.
    pub fn receive_work() -> u64 { 128 }
    /// 📥️ Binds the exact validated original address and lexical parent without allocating.
    pub fn receive(binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, kind: ScalarCellLexemeKind, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("scalar XML lexeme slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::receive_work() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(Self::receive_work())? { return Err(ValueError::invariant("scalar XML lexeme initialization exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let site = binding.site(source, address).ok_or_else(|| ValueError::invariant("scalar XML lexeme source changed").with_retained_progress(receipt))?;
        let parent = parent_name(source.get(), site).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        let value = address.get();
        let coordinates = ArrayAnchorCoordinates::new(value.row, value.column, value.row, value.column).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
        *output = Some(Self { source: source.reference_identity(), address: address.reference_identity(), site, kind, name: ArrayAnchorNameCursor::new(parent), coordinates, output: None, failed: false, terminal: false });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    fn parent<'a>(&self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'a, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>) -> Result<&'a str, ValueError> {
        if self.source != source.reference_identity() || self.address != address.reference_identity() || binding.site(source, address) != Some(self.site) || self.failed || self.terminal { return Err(ValueError::invariant("scalar XML lexeme original source changed")); }
        parent_name(source.get(), self.site).map_err(ValueError::invariant)
    }

    fn parts<'a>(&'a self, prefix: &'a str) -> [&'a str; 3] {
        match self.kind {
            ScalarCellLexemeKind::CellName => [prefix, if prefix.is_empty() { "" } else { ":" }, "c"],
            ScalarCellLexemeKind::ValueName => [prefix, if prefix.is_empty() { "" } else { ":" }, "v"],
            ScalarCellLexemeKind::ReferenceName => ["", "", "r"],
            ScalarCellLexemeKind::Reference => [self.coordinates.reference(), "", ""],
            ScalarCellLexemeKind::TypeName => ["", "", "t"],
            ScalarCellLexemeKind::BooleanType => ["", "", "b"],
        }
    }

    /// 📏️ Quotes the next parent-name, allocation or Unicode-scalar action.
    pub fn next_demand(&self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>) -> Result<Option<RetirementDemand>, ValueError> {
        let parent = self.parent(binding, source, address)?;
        let Some(prefix) = self.name.prefix(parent) else { return Ok(Some(ArrayAnchorNameCursor::step_demand())); };
        let parts = self.parts(prefix);
        let length = parts.iter().try_fold(0usize, |total, part| total.checked_add(part.len())).ok_or_else(|| ValueError::invariant("scalar XML lexeme length overflow"))?;
        let (copy_bytes, capacity_bytes) = match &self.output {
            None => (size_of::<Option<String>>() + size_of::<bool>(), length),
            Some(value) if value.len() < length => (size_of::<String>() + scalar(parts, value.len()).ok_or_else(|| ValueError::invariant("scalar XML lexeme offset changed"))?.len_utf8(), 0),
            Some(_) => return Ok(None),
        };
        Ok(Some(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }))
    }

    /// ⏭️ Advances one original name byte, one allocation or one Unicode scalar.
    pub fn advance(&mut self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let parent = self.parent(binding, source, address)?;
        if self.name.prefix(parent).is_none() {
            let step = self.name.advance(parent, effect)?;
            if matches!(step, RetainedCloneStep::Complete(_)) && self.name.prefix(parent).is_none() { return Err(ValueError::invariant("scalar XML parent is not a qualified row or sheetData").with_retained_progress(step.progress())); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        let Some(demand) = self.next_demand(binding, source, address)? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if self.output.is_none() && effect.actual().is_some() { return Err(ValueError::invariant("scalar XML lexeme allocation marker is occupied")); }
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar XML lexeme exceeded Work")); }
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if let Some(value) = self.output.as_ref() {
            let prefix = self.name.prefix(parent).expect("validated parent prefix");
            let parts = self.parts(prefix);
            let ch = scalar(parts, value.len()).ok_or_else(|| ValueError::invariant("scalar XML lexeme offset changed").with_retained_progress(receipt))?;
            let length = parts.iter().map(|part| part.len()).sum::<usize>();
            let value = self.output.as_mut().expect("checked XML lexeme buffer");
            value.push(ch);
            return Ok(if value.len() == length { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) });
        }
        *effect.actual() = Some(0);
        let mut value = String::new();
        if value.try_reserve_exact(demand.capacity_bytes).is_err() { self.failed = true; return Err(ValueError::invariant("scalar XML lexeme allocation failed").with_retained_progress(receipt)); }
        let actual = value.capacity(); *effect.actual() = Some(actual); receipt.retained_capacity_bytes = actual; self.output = Some(value);
        if actual < demand.capacity_bytes || actual > grant.maximum_capacity_bytes { self.failed = true; return Err(ValueError::invariant("scalar XML lexeme allocation differed from its grant").with_retained_progress(receipt)); }
        Ok(RetainedCloneStep::Progress(receipt))
    }

    /// 📏️ Quotes transfer of one finished lexeme.
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<String>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📤️ Transfers a completed string without copying its payload.
    pub fn take(&mut self, binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || self.next_demand(binding, source, address)?.is_some() { return Err(ValueError::invariant("scalar XML lexeme is not ready to transfer")); }
        let demand = Self::take_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar XML lexeme transfer exceeded Work")); }
        *output = self.output.take(); self.terminal = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// ✅️ Reports that this cursor has transferred or released its allocation.
    pub fn is_terminal(&self) -> bool { self.terminal }

    /// 📉️ Quotes release of the unfinished paid string.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.terminal { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<bool>(), release_bytes: self.output.as_ref().map_or(0, String::capacity), depth: 1, ..Default::default() }
    }
    /// ♻️ Returns the owned capacity and seals the cursor independently of the original source.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.terminal { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar XML lexeme close exceeded Work")); }
        drop(self.output.take()); self.terminal = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
    }
}

impl Drop for ScalarCellLexeme { fn drop(&mut self) { assert!(std::thread::panicking() || self.output.is_none(), "scalar XML lexeme requires paid retirement or transfer"); } }

pub(crate) fn parent_name(root: &XmlNode, site: ScalarInsertionSite) -> Result<&str, &'static str> {
    let (sheet_data, row) = match site.insertion { WorksheetChildInsertion::Row { sheet_data, .. } => (sheet_data, None), WorksheetChildInsertion::Cell { sheet_data, row, .. } => (sheet_data, Some(row)) };
    let XmlNode::Element { children, .. } = root else { return Err("scalar worksheet root changed"); };
    let XmlNode::Element { name, children, .. } = children.get(sheet_data).ok_or("scalar sheetData changed")? else { return Err("scalar sheetData changed"); };
    let Some(row) = row else { return Ok(name); };
    let XmlNode::Element { name, .. } = children.get(row).ok_or("scalar row changed")? else { return Err("scalar row changed"); };
    Ok(name)
}

fn scalar(parts: [&str; 3], mut offset: usize) -> Option<char> {
    for part in parts { if offset < part.len() { return part.get(offset..)?.chars().next(); } offset -= part.len(); }
    None
}
