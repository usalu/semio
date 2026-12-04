//! 🔢️ Ordered paid staging for one original numeric cell.

use super::{ScalarAddressBinding, ScalarCellLexeme, ScalarCellLexemeKind, ScalarNumericCellBacking, ScalarNumericCellParts, ScalarNumericText, assemble_scalar_numeric_cell, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::{snapshot::XlsxCellValue}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 📦️ Returned partial staging owners; the caller must retire every held field and allocation.
pub struct ScalarNumericStageReturn {
    pub number: Option<ScalarNumericText>,
    pub names: [Option<ScalarCellLexeme>; 6],
    pub backing: ScalarNumericCellBacking,
    pub parts: ScalarNumericCellParts,
    pub node: Option<XmlNode>,
}

impl ScalarNumericStageReturn {
    /// 📏️ Quotes the next non-node cancellation action, leaving XML retirement to its owner.
    pub fn close_non_node_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(number) = self.number.as_ref().filter(|v| !v.is_terminal()) { return Ok(Some(number.close_demand())); }
        if let Some(name) = self.names.iter().flatten().find(|v| !v.is_terminal()) { return Ok(Some(name.close_demand())); }
        if !self.backing.is_empty() { return Ok(Some(self.backing.close_demand())); }
        let demand = super::scalar_numeric_cell_parts_close_demand(&self.parts)?;
        if demand.release_bytes > 0 { return Ok(Some(demand)); }
        for value in [&self.parts.cell_name, &self.parts.value_name, &self.parts.reference_name, &self.parts.reference, &self.parts.numeric_text, &self.parts.cell_type[0], &self.parts.cell_type[1]] {
            if let Some(value) = value { return Ok(Some(RetirementDemand { copy_bytes: size_of::<Option<String>>(), release_bytes: value.capacity(), depth: 1, ..Default::default() })); }
        }
        Ok(None)
    }

    /// ♻️ Releases one paid staging allocation without touching any original input or XML node.
    pub fn close_non_node(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(demand) = self.close_non_node_demand()? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let step = if let Some(number) = self.number.as_mut().filter(|v| !v.is_terminal()) { number.close(effect)? }
        else if let Some(name) = self.names.iter_mut().flatten().find(|v| !v.is_terminal()) { name.close(effect)? }
        else if !self.backing.is_empty() { self.backing.close(effect)? }
        else if super::scalar_numeric_cell_parts_close_demand(&self.parts)?.release_bytes > 0 { super::close_scalar_numeric_cell_parts(&mut self.parts, effect)? }
        else {
            if !effect.performed(1)? { return Err(ValueError::invariant("scalar stage string close exceeded Work")); }
            let [type_name, type_value] = &mut self.parts.cell_type;
            for value in [&mut self.parts.cell_name, &mut self.parts.value_name, &mut self.parts.reference_name, &mut self.parts.reference, &mut self.parts.numeric_text, type_name, type_value] {
                if value.is_some() { drop(value.take()); break; }
            }
            RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })
        };
        Ok(RetainedCloneStep::Progress(step.progress()))
    }
}

/// 🔢️ Retains ordered staging state without copying the original mutation or worksheet.
pub struct ScalarNumericStage {
    root: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    value: (u64, usize, usize, usize),
    binding: ScalarAddressBinding,
    state: Option<ScalarNumericStageReturn>,
    published: bool,
}

impl ScalarNumericStage {
    /// 📏️ Quotes the initialized resident state and original identities.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>() + size_of::<ScalarNumericStageReturn>(), depth: 1, ..Default::default() } }
    /// 📥️ Binds a numeric insertion to its already verified sources.
    /// The caller must pass the address and value from the same authentic numeric selection.
    pub fn receive(binding: ScalarAddressBinding, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("numeric stage slot is occupied")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(8)? { return Err(ValueError::invariant("numeric stage receive exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        binding.site(root, address).ok_or_else(|| ValueError::invariant("numeric stage address source changed").with_retained_progress(receipt))?;
        if address.source_identity() != value.source_identity() || !ScalarNumericText::supports(value.get()) { return Err(ValueError::invariant("numeric stage requires a same-source direct cell insertion").with_retained_progress(receipt)); }
        let boolean = matches!(value.get(), XlsxCellValue::Boolean(_));
        let parts = ScalarNumericCellParts { cell_name: None, value_name: None, reference_name: None, reference: None, numeric_text: None, cell_type: [None, None], cell_attrs: Vec::new(), cell_children: Vec::new(), value_children: Vec::new() };
        *output = Some(Self { root: root.reference_identity(), address: address.reference_identity(), value: value.reference_identity(), binding, state: Some(ScalarNumericStageReturn { number: None, names: std::array::from_fn(|_| None), backing: ScalarNumericCellBacking::new(boolean), parts, node: None }), published: false });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    fn check(&self, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<(), ValueError> {
        if self.published || self.state.is_none() || self.root != root.reference_identity() || self.address != address.reference_identity() || self.value != value.reference_identity() || self.binding.site(root, address).is_none() { return Err(ValueError::invariant("numeric stage original source changed")); }
        Ok(())
    }

    /// 🪪️ Checks the original worksheet, address and value identities without reading payload bytes.
    pub fn matches_sources(&self, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>) -> bool { self.check(root, address, value).is_ok() }

    /// ✅️ Reports the completed node while the exact original sources remain bound.
    pub fn node_ready(&self, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<bool, ValueError> {
        self.check(root, address, value)?;
        Ok(self.state.as_ref().and_then(|state| state.node.as_ref()).is_some())
    }

    /// 📏️ Quotes the actual next staging action and its bounded computational work.
    pub fn next_demand(&self, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<(RetirementDemand, u64), ValueError> {
        self.check(root, address, value)?;
        let state = self.state.as_ref().expect("checked numeric stage");
        if state.node.is_some() { return Ok((RetirementDemand::default(), 0)); }
        if state.parts.numeric_text.is_none() {
            return match state.number.as_ref() {
                None => Ok((ScalarNumericText::receive_demand(), ScalarNumericText::source_work(value.get()))),
                Some(number) => Ok((number.next_demand(value)?.unwrap_or_else(ScalarNumericText::take_demand), 1)),
            };
        }
        if let Some(index) = next_lexeme(&state.parts, value.get()) {
            return match state.names[index].as_ref() {
                None => Ok((ScalarCellLexeme::receive_demand(), ScalarCellLexeme::receive_work())),
                Some(name) => Ok((name.next_demand(&self.binding, root, address)?.unwrap_or_else(ScalarCellLexeme::take_demand), 1)),
            };
        }
        if let Some(demand) = state.backing.next_demand() { return Ok((demand, 1)); }
        if state.parts.cell_attrs.capacity() == 0 { return Ok((ScalarNumericCellBacking::transfer_demand(), 1)); }
        Ok((super::scalar_numeric_cell_demand(), 8))
    }

    /// ⏭️ Advances exactly one value, name, backing or assembly action.
    pub fn advance(&mut self, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(root, address, value)?;
        let state = self.state.as_mut().expect("checked numeric stage");
        if state.node.is_some() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if state.parts.numeric_text.is_none() {
            let step = match state.number.as_mut() {
                None => ScalarNumericText::receive(value, &mut state.number, effect)?,
                Some(number) if number.next_demand(value)?.is_some() => number.advance(value, effect)?,
                Some(number) => number.take(value, &mut state.parts.numeric_text, effect)?,
            };
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(index) = next_lexeme(&state.parts, value.get()) {
            let (kind, output) = match index {
                0 => (ScalarCellLexemeKind::CellName, &mut state.parts.cell_name),
                1 => (ScalarCellLexemeKind::ValueName, &mut state.parts.value_name),
                2 => (ScalarCellLexemeKind::ReferenceName, &mut state.parts.reference_name),
                3 => (ScalarCellLexemeKind::Reference, &mut state.parts.reference),
                4 => (ScalarCellLexemeKind::TypeName, &mut state.parts.cell_type[0]),
                5 => (ScalarCellLexemeKind::BooleanType, &mut state.parts.cell_type[1]),
                _ => unreachable!(),
            };
            let step = match state.names[index].as_mut() {
                None => ScalarCellLexeme::receive(&self.binding, root, address, kind, &mut state.names[index], effect)?,
                Some(name) if name.next_demand(&self.binding, root, address)?.is_some() => name.advance(&self.binding, root, address, effect)?,
                Some(name) => name.take(&self.binding, root, address, output, effect)?,
            };
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if state.backing.next_demand().is_some() { return Ok(RetainedCloneStep::Progress(state.backing.advance(effect)?.progress())); }
        if state.parts.cell_attrs.capacity() == 0 { return Ok(RetainedCloneStep::Progress(state.backing.transfer(&mut state.parts, effect)?.progress())); }
        assemble_scalar_numeric_cell(&self.binding, root, address, &mut state.parts, &mut state.node, effect)
    }

    /// 📏️ Quotes moving the completed original node into the caller's empty slot.
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<XmlNode>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📤️ Transfers only the complete staged node, preserving all inputs on an unfunded turn.
    pub fn take(&mut self, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(root, address, value)?;
        if output.is_some() || self.state.as_ref().and_then(|state| state.node.as_ref()).is_none() { return Err(ValueError::invariant("numeric stage node is not ready")); }
        let demand = Self::take_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("numeric stage node transfer exceeded Work")); }
        *output = self.state.as_mut().expect("checked numeric stage").node.take(); self.published = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📏️ Quotes returning all remaining staging owners for independent controlled retirement.
    pub fn return_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<ScalarNumericStageReturn>>(), depth: 1, ..Default::default() } }
    /// 📤️ Returns partial or completed staging custody without dropping held allocations.
    pub fn take_state(&mut self, output: &mut Option<ScalarNumericStageReturn>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || self.state.is_none() { return Err(ValueError::invariant("numeric stage custody is unavailable")); }
        let demand = Self::return_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("numeric stage custody return exceeded Work")); }
        *output = self.state.take();
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

fn next_lexeme(parts: &ScalarNumericCellParts, value: &XlsxCellValue) -> Option<usize> {
    let names = [&parts.cell_name, &parts.value_name, &parts.reference_name, &parts.reference, &parts.cell_type[0], &parts.cell_type[1]];
    let count = if matches!(value, XlsxCellValue::Boolean(_)) { names.len() } else { 4 };
    names[..count].iter().position(|name| name.is_none())
}

impl Drop for ScalarNumericStage { fn drop(&mut self) { assert!(std::thread::panicking() || self.state.is_none(), "numeric stage requires paid custody return"); } }
