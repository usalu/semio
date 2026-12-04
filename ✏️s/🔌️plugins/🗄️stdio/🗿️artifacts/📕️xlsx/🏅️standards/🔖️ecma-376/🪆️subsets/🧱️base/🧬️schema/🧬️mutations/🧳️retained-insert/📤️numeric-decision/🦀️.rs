//! 📤️ Ordered paid numeric staging, permit and sparse decision publication.

use super::{ScalarAddressBinding, ScalarDiffBacking, ScalarDiffInputs, ScalarNumericStage, ScalarVacancyProof, SuccessorPatchDraft, SuccessorReferenceEdit, typed_diff::{ScalarSuccessorFrame, frame_demand, frame_scalar_insertion_patch_paid, scalar_diff_frame_work}, xlsx_inferences::cell_address::XlsxCellVacancyAddress, xlsx_model::{diff::XlsxDiff, snapshot::XlsxCellValue, vocabulary::revision::WorksheetChildInsertion}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::{diff::XmlChildModified, snapshot::XmlNode};
use std::mem::size_of;

/// 📦️ Returned decision custody for independent controlled retirement.
pub struct ScalarNumericDecisionReturn { pub stage: ScalarNumericStage, pub row: Option<super::ScalarNumericRow>, pub backing: ScalarDiffBacking, pub inputs: ScalarDiffInputs, successor: Option<SuccessorPatchDraft>, modifications: Vec<XmlChildModified> }

impl ScalarNumericDecisionReturn {
    /// 🌱️ Wraps an unconsumed stage in empty return custody for its paid close.
    pub fn from_stage(stage: ScalarNumericStage) -> Self {
        Self { stage, row: None, backing: ScalarDiffBacking::default(), inputs: ScalarDiffInputs { part_path: None, node: None, added: Vec::new(), inner: Vec::new(), outer: Vec::new(), parts: Vec::new() }, successor: None, modifications: Vec::new() }
    }

    /// 📏️ Quotes the next diff backing or staged path release, excluding the stage and XML node.
    pub fn close_non_node_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(demand) = self.successor.as_ref().and_then(SuccessorPatchDraft::close_quote) { return Ok(Some(demand)); }
        if self.modifications.capacity() != 0 { return Ok(Some(modifications_demand(self.modifications.capacity(), false))); }
        if !self.backing.is_empty() { return Ok(Some(self.backing.close_demand())); }
        let demand = super::scalar_diff_inputs_close_demand(&self.inputs)?;
        if demand.release_bytes > 0 { return Ok(Some(demand)); }
        if let Some(path) = self.inputs.part_path.as_ref() { return Ok(Some(RetirementDemand { copy_bytes: size_of::<Option<String>>(), release_bytes: path.capacity(), depth: 1, ..Default::default() })); }
        Ok(None)
    }

    /// ♻️ Releases one funded diff backing or path without touching the stage or XML node.
    pub fn close_non_node(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(demand) = self.close_non_node_demand()? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let step = if let Some(successor) = self.successor.as_mut().filter(|successor| successor.close_quote().is_some()) { successor.close(effect)? }
        else if self.modifications.capacity() != 0 {
            if !effect.performed(1)? { return Err(ValueError::invariant("scalar successor backing close exceeded Work")); }
            drop(std::mem::take(&mut self.modifications));
            RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })
        }
        else if !self.backing.is_empty() { self.backing.close(effect)? }
        else if super::scalar_diff_inputs_close_demand(&self.inputs)?.release_bytes > 0 { super::close_scalar_diff_inputs(&mut self.inputs, effect)? }
        else {
            if !effect.performed(1)? { return Err(ValueError::invariant("scalar decision path close exceeded Work")); }
            drop(self.inputs.part_path.take());
            RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })
        };
        Ok(RetainedCloneStep::Progress(step.progress()))
    }
}

/// 📤️ Orders original numeric staging, exact path proof, permit and typed diff publication.
pub struct ScalarNumericDecision {
    root: (u64, usize, usize, usize), address: (u64, usize, usize, usize), value: (u64, usize, usize, usize),
    binding: ScalarAddressBinding, state: Option<ScalarNumericDecisionReturn>, offset: usize, path_checked: bool, permit: bool, published: bool, publication: Option<(usize, usize)>,
}

impl ScalarNumericDecision {
    /// 📏️ Quotes the fixed source binding and transfer of the original path and numeric stage.
    pub fn receive_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>() + 2 * size_of::<Option<ScalarNumericStage>>() + 2 * size_of::<Option<String>>(), depth: 1, ..Default::default() } }
    /// 📥️ Binds a completed worksheet authority, vacancy proof, original selected value and owned path.
    /// The caller must pass the three references from the same authenticated mutation selection.
    pub fn receive(proof: &ScalarVacancyProof, binding: ScalarAddressBinding, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, stage: &mut Option<ScalarNumericStage>, path: &mut Option<String>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || stage.is_none() || path.is_none() { return Err(ValueError::invariant("numeric decision input is unavailable")); }
        let demand = Self::receive_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(8)? { return Err(ValueError::invariant("numeric decision receive exceeded Work")); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let site = binding.site(root, address).ok_or_else(|| ValueError::invariant("numeric decision address changed").with_retained_progress(receipt))?;
        if proof.verified_site(root).ok() != Some(site) || !stage.as_ref().expect("checked stage").matches_sources(root, address, value) { return Err(ValueError::invariant("numeric decision requires the original selection").with_retained_progress(receipt)); }
        let successor = match (site.insertion, binding.unanchor_successor(root, address)) {
            (WorksheetChildInsertion::Cell { sheet_data, row, cell }, Some(index)) if index >= cell =>
                Some(SuccessorPatchDraft::receive(root, [sheet_data, row, index], SuccessorReferenceEdit::Remove).map_err(|error| error.with_retained_progress(receipt))?),
            (_, Some(_)) => return Err(ValueError::invariant("scalar successor does not follow the insertion").with_retained_progress(receipt)),
            (_, None) => None,
        };
        let inputs = ScalarDiffInputs { part_path: path.take(), node: None, added: Vec::new(), inner: Vec::new(), outer: Vec::new(), parts: Vec::new() };
        *output = Some(Self { root: root.reference_identity(), address: address.reference_identity(), value: value.reference_identity(), binding, state: Some(ScalarNumericDecisionReturn { stage: stage.take().expect("checked stage"), row: matches!(site.insertion, WorksheetChildInsertion::Row { .. }).then(super::ScalarNumericRow::default), backing: ScalarDiffBacking::default(), inputs, successor, modifications: Vec::new() }), offset: 0, path_checked: false, permit: false, published: false, publication: None });
        Ok(RetainedCloneStep::Complete(receipt))
    }

    fn check(&self, proof: &ScalarVacancyProof, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<(), ValueError> {
        if self.state.is_none() || self.root != root.reference_identity() || self.address != address.reference_identity() || self.value != value.reference_identity() || self.binding.site(root, address).is_none() || proof.verified_site(root).ok() != self.binding.site(root, address) { return Err(ValueError::invariant("numeric decision original source changed")); }
        Ok(())
    }

    /// 📏️ Quotes the exact next decision child or resident publication action.
    pub fn next_demand(&self, proof: &ScalarVacancyProof, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, output: &Option<XlsxDiff>) -> Result<(RetirementDemand, u64), ValueError> {
        self.check(proof, root, address, value)?;
        if self.published { return if self.published_matches(output) { Ok((RetirementDemand::default(), 0)) } else { Err(ValueError::invariant("numeric decision published output changed")) }; }
        if output.is_some() { return Err(ValueError::invariant("numeric decision output is occupied")); }
        let state = self.state.as_ref().expect("checked numeric decision");
        if state.inputs.node.is_none() && !state.row.as_ref().is_some_and(|row| row.needs_transfer()) {
            return if state.stage.node_ready(root, address, value)? { Ok((ScalarNumericStage::take_demand(), 1)) } else { state.stage.next_demand(root, address, value) };
        }
        if let Some(row) = state.row.as_ref().filter(|row| !row.is_complete()) { return row.next_demand(&self.binding, root, address, &state.inputs.node); }
        if !self.path_checked { return Ok((RetirementDemand { copy_bytes: size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() }, 1)); }
        if let Some(demand) = state.backing.next_demand() { return Ok((demand, 1)); }
        if state.inputs.parts.capacity() == 0 { return Ok((ScalarDiffBacking::transfer_demand(), 1)); }
        if let Some(successor) = state.successor.as_ref() {
            if !successor.ready() { return Ok((successor.quote()?, 1)); }
            if state.modifications.capacity() == 0 { return Ok((modifications_demand(1, true), 1)); }
        }
        if !self.permit { return Ok((RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }, 8)); }
        let compound = state.successor.is_some();
        let mut demand = frame_demand(compound);
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<bool>() + size_of::<Option<(usize, usize)>>()).ok_or_else(|| ValueError::invariant("numeric decision publication quote overflow"))?;
        Ok((demand, 1 + scalar_diff_frame_work(compound)))
    }

    /// ⏭️ Advances one original stage, path byte, backing, permit or typed publication action.
    pub fn advance(&mut self, proof: &ScalarVacancyProof, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, value: RetainedCloneRef<'_, XlsxCellValue>, output: &mut Option<XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(proof, root, address, value)?;
        if self.published { return if self.published_matches(output) { Ok(RetainedCloneStep::Complete(Default::default())) } else { Err(ValueError::invariant("numeric decision published output changed")) }; }
        if output.is_some() { return Err(ValueError::invariant("numeric decision output is occupied")); }
        let state = self.state.as_mut().expect("checked numeric decision");
        if state.inputs.node.is_none() && !state.row.as_ref().is_some_and(|row| row.needs_transfer()) {
            let step = if state.stage.node_ready(root, address, value)? { state.stage.take(root, address, value, &mut state.inputs.node, effect)? } else { state.stage.advance(root, address, value, effect)? };
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(row) = state.row.as_mut().filter(|row| !row.is_complete()) {
            return Ok(RetainedCloneStep::Progress(row.advance(&self.binding, root, address, &mut state.inputs.node, effect)?.progress()));
        }
        if !self.path_checked {
            let demand = RetirementDemand { copy_bytes: size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::invariant("numeric decision path check exceeded Work")); }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let staged = state.inputs.part_path.as_ref().expect("held staged path").as_bytes();
            let original = address.get().worksheet.part_path.as_bytes();
            if staged.len() != original.len() || (self.offset < staged.len() && staged[self.offset] != original[self.offset]) { return Err(ValueError::invariant("numeric decision staged path changed").with_retained_progress(receipt)); }
            if self.offset == staged.len() { self.path_checked = true; } else { self.offset += 1; }
            return Ok(RetainedCloneStep::Progress(receipt));
        }
        if state.backing.next_demand().is_some() { return Ok(RetainedCloneStep::Progress(state.backing.advance(effect)?.progress())); }
        if state.inputs.parts.capacity() == 0 { return Ok(RetainedCloneStep::Progress(state.backing.transfer(&mut state.inputs, effect)?.progress())); }
        if let Some(successor) = state.successor.as_mut() {
            if !successor.ready() { return Ok(RetainedCloneStep::Progress(successor.advance(root, effect)?.progress())); }
            if state.modifications.capacity() == 0 { return reserve_modifications(&mut state.modifications, effect); }
        }
        if !self.permit {
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(8)? { return Err(ValueError::invariant("numeric decision permit exceeded Work")); }
            self.permit = true;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let metadata = size_of::<bool>() + size_of::<Option<(usize, usize)>>();
        let compound = state.successor.is_some();
        let mut demand = frame_demand(compound); demand.copy_bytes = demand.copy_bytes.checked_add(metadata).ok_or_else(|| ValueError::invariant("numeric decision publication quote overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 + scalar_diff_frame_work(compound) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("numeric decision publication exceeded Work")); }
        let successor = if let Some(patch) = state.successor.as_mut() {
            let index = self.binding.unanchor_successor(root, address).ok_or_else(|| ValueError::invariant("scalar successor binding changed"))?;
            Some(ScalarSuccessorFrame { index, patch, modifications: &mut state.modifications })
        } else { None };
        let step = frame_scalar_insertion_patch_paid(proof, root, &mut state.inputs, successor, output, effect)?;
        let mut receipt = step.progress(); receipt.copied_bytes += metadata;
        if matches!(step, RetainedCloneStep::Complete(_)) {
            let vector = output.as_ref().and_then(|diff| diff.xml_parts.as_ref()).map(|parts| parts.modified.as_ptr() as usize).ok_or_else(|| ValueError::invariant("numeric decision publication is absent").with_retained_progress(receipt))?;
            self.publication = Some((std::ptr::from_ref(&*output) as usize, vector)); self.published = true;
            Ok(RetainedCloneStep::Complete(receipt))
        } else { Ok(RetainedCloneStep::Progress(receipt)) }
    }

    /// 🪪️ Checks the exact still-resident published diff slot and its original modification storage.
    pub fn published_matches(&self, output: &Option<XlsxDiff>) -> bool {
        let vector = output.as_ref().and_then(|diff| diff.xml_parts.as_ref()).map(|parts| parts.modified.as_ptr() as usize);
        self.published && self.publication == vector.map(|vector| (std::ptr::from_ref(output) as usize, vector))
    }

    /// 📏️ Quotes projection of the exact published insertion through its issued diff.
    pub fn inserted_projection_demand() -> RetirementDemand { RetainedCloneRef::<XlsxDiff>::projection_demand::<XmlNode>() }

    /// ⛽ Quotes the exact nested authored-node projection.
    pub fn inserted_projection_work() -> Result<u64, ValueError> { RetainedCloneRef::<XlsxDiff>::projection_work_demand(8) }

    /// 🌿️ Projects the staged node only from the same published vector and proved physical site.
    pub fn project_inserted<'a>(&self, proof: &ScalarVacancyProof, root: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, diff: RetainedCloneRef<'a, XlsxDiff>, grant: semio_framework_value::RetainedCloneGrant, maximum_work: u64) -> semio_framework_value::RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        diff.project_paid(0, 8, maximum_work, grant, |value| {
            let result = (|| {
                let site = proof.verified_site(root).map_err(ValueError::invariant)?;
                if !self.published || self.binding.site(root, address) != Some(site) { return Err(ValueError::invariant("numeric decision source changed")); }
                let pointer = value.xml_parts.as_ref().map(|parts| parts.modified.as_ptr() as usize);
                if self.root != root.reference_identity() || self.publication.map(|(_, vector)| vector) != pointer {
                    return Err(ValueError::invariant("numeric inverse published diff changed"));
                }
                inserted_node(value, site.insertion, self.binding.unanchor_successor(root, address))
            })();
            semio_framework_value::RetainedWorkOutcome { result, work: 8 }
        })
    }

    /// 📏️ Quotes returning all remaining original decision custody.
    pub fn return_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Option<ScalarNumericDecisionReturn>>(), depth: 1, ..Default::default() } }
    /// 📤️ Returns partial or completed decision owners without dropping their allocations.
    pub fn take_state(&mut self, output: &mut Option<ScalarNumericDecisionReturn>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || self.state.is_none() { return Err(ValueError::invariant("numeric decision custody is unavailable")); }
        let demand = Self::return_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("numeric decision custody return exceeded Work")); }
        *output = self.state.take();
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

impl Drop for ScalarNumericDecision { fn drop(&mut self) { assert!(std::thread::panicking() || self.state.is_none(), "numeric decision requires paid custody return"); } }

fn inserted_node(diff: &XlsxDiff, site: WorksheetChildInsertion, successor: Option<usize>) -> Result<&XmlNode, ValueError> {
    use semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff;
    let fault = || ValueError::invariant("numeric published insertion shape changed");
    let parts = diff.xml_parts.as_ref().ok_or_else(fault)?;
    let [part] = parts.modified.as_slice() else { return Err(fault()); };
    let root = part.patch.document.as_ref().and_then(|document| document.root.as_ref()).ok_or_else(fault)?;
    let XmlNodeDiff::Element(root) = root else { return Err(fault()); };
    let children = root.children.as_ref().ok_or_else(fault)?;
    let [outer] = children.modified.as_slice() else { return Err(fault()); };
    let (sheet_data, row, child) = match site {
        WorksheetChildInsertion::Row { sheet_data, row } => (sheet_data, None, row),
        WorksheetChildInsertion::Cell { sheet_data, row, cell } => (sheet_data, Some(row), cell),
    };
    if outer.index != sheet_data { return Err(fault()); }
    let XmlNodeDiff::Element(sheet) = &outer.diff else { return Err(fault()); };
    let sheet = sheet.children.as_ref().ok_or_else(fault)?;
    let leaf = if let Some(row) = row {
        let [inner] = sheet.modified.as_slice() else { return Err(fault()); };
        if inner.index != row { return Err(fault()); }
        let XmlNodeDiff::Element(leaf) = &inner.diff else { return Err(fault()); };
        leaf.children.as_ref().ok_or_else(fault)?
    } else { sheet };
    match (successor, leaf.modified.as_slice()) {
        (None, []) => {}
        (Some(index), [changed]) if changed.index == index => {
            let XmlNodeDiff::Element(changed) = &changed.diff else { return Err(fault()); };
            let attributes = changed.attributes.as_ref().ok_or_else(fault)?;
            if changed.name.is_some() || changed.children.is_some() || !attributes.added.is_empty()
                || !attributes.modified.is_empty() || !matches!(attributes.removed.as_slice(), [name] if name == "r")
            { return Err(fault()); }
        }
        _ => return Err(fault()),
    }
    let [added] = leaf.added.as_slice() else { return Err(fault()); };
    if added.index != child { return Err(fault()); }
    Ok(&added.item)
}

fn modifications_demand(count: usize, allocate: bool) -> RetirementDemand {
    let bytes = count * size_of::<XmlChildModified>();
    let (capacity_bytes, release_bytes) = if allocate { (bytes, 0) } else { (0, bytes) };
    RetirementDemand { copy_bytes: size_of::<Vec<XmlChildModified>>(), capacity_bytes, release_bytes, depth: 1, ..Default::default() }
}

fn reserve_modifications(output: &mut Vec<XmlChildModified>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = modifications_demand(1, true);
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 {
        return Ok(RetainedCloneStep::Progress(Default::default()));
    }
    if effect.actual().is_some() || !effect.performed(1)? { return Err(ValueError::invariant("scalar successor backing changed")); }
    *effect.actual() = Some(0);
    let reserved = output.try_reserve_exact(1).is_ok();
    let actual = output.capacity() * size_of::<XmlChildModified>();
    *effect.actual() = Some(actual);
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
    if !reserved || actual < demand.capacity_bytes || actual > effect.grant().maximum_capacity_bytes {
        return Err(ValueError::invariant("scalar successor backing allocation failed").with_retained_progress(receipt));
    }
    Ok(RetainedCloneStep::Progress(receipt))
}
