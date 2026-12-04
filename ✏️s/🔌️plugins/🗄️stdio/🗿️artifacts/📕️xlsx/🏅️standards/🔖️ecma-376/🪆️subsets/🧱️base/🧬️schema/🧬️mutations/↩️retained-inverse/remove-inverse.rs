//! ↩️ Paid typed inverse staging for an authenticated numeric cell removal.

use super::{NumericRemovalInverseInputs, NumericRemovalRevision, NumericRemovalSources, NumericRemovalValue};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, XlsxCellPlacement, XlsxCellVacancyAddress, XlsxWorksheetAddress};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use std::mem::{size_of, take};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Path, Namespace, LocalName, Token, Coordinates, Rows, Frame, Ready, Closed }

/// 🧳 Owns partially funded inverse fields until typed publication or paid cancellation.
pub struct NumericRemovalInverseDraft<T> {
    sources: [(u64, usize, usize, usize); 5],
    inputs: NumericRemovalInverseInputs,
    issuer: OriginalSourceTurnIssuerIdentity,
    phase: Phase,
    closing: bool,
    path: Option<String>,
    namespace: Option<String>,
    local_name: Option<String>,
    revision: Option<String>,
    node_path: Vec<usize>,
    rows: Vec<T>,
}

impl<T> NumericRemovalInverseDraft<T> {
    /// 📏 Quotes fixed owner birth and the authenticated vacancy handoff.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + NumericRemovalRevision::inverse_demand().copy_bytes) }

    /// 📥 Captures only the proven post-removal vacancy and exact issued sources.
    pub fn receive<M>(revision: &NumericRemovalRevision, sources: NumericRemovalSources<'_, '_, '_, '_, M>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        run(effect, |effect| {
            if output.is_some() { return Err(fault()); }
            let demand = Self::receive_demand();
            if !admits(effect, demand, 5)? || !effect.performed(1)? { return Ok(None); }
            let mark = progress(fixed(size_of::<Option<Self>>()), 0);
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
            let (inputs, receipt) = revision.inverse(sources, effect).result.map_err(|error| { let total = mark.saturating_add(error.retained_progress()); error.with_retained_progress(total) })?.ok_or_else(|| fault().with_retained_progress(mark))?;
            *output = Some(Self { sources: identities(&sources), inputs, issuer, phase: Phase::Path, closing: false, path: None, namespace: None, local_name: None, revision: None, node_path: Vec::new(), rows: Vec::new() });
            Ok(Some(mark.checked_add(receipt)?))
        })
    }

    /// 📏 Quotes one native handoff and a single bounded field or ownership action.
    pub fn demand<M>(&self, sources: &NumericRemovalSources<'_, '_, '_, '_, M>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.sources != identities(sources) { return Err(fault()); }
        self.quote_address(sources.address.get())
    }

    /// 📏 Quotes bounded inverse staging using the original borrowed address.
    pub fn quote_address(&self, address: &XlsxCellAddress) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let token = digits(self.inputs.revision);
        let child = match self.phase {
            Phase::Path => text_quote(&address.part_path, &self.path)?,
            Phase::Namespace => text_quote(&address.namespace_uri, &self.namespace)?,
            Phase::LocalName => text_quote("sheetData", &self.local_name)?,
            Phase::Token => text_quote(std::str::from_utf8(&token).expect("hexadecimal"), &self.revision)?,
            Phase::Coordinates => allocation_quote(size_of::<Vec<usize>>(), size_of::<usize>()),
            Phase::Rows => allocation_quote(size_of::<Vec<T>>(), size_of::<T>()),
            Phase::Frame => fixed(size_of::<XlsxCellVacancyAddress>() + size_of::<XlsxCellValue>() + size_of::<T>() + size_of::<Vec<T>>() + size_of::<Option<Vec<T>>>()),
            Phase::Ready | Phase::Closed => return Err(fault()),
        };
        let mut demand = child;
        demand.copy_bytes = demand.copy_bytes.checked_add(NumericRemovalRevision::inverse_demand().copy_bytes).and_then(|n| n.checked_add(size_of::<Phase>())).ok_or_else(fault)?;
        Ok((demand, if self.phase == Phase::Frame { 12 } else { 6 }))
    }

    /// 🛠 Funds one bounded field operation, then constructs the caller's constant-work InsertCell leaf.
    /// The constructor must only move the supplied address and numeric value into its mutation variant.
    pub fn advance<M>(&mut self, revision: &NumericRemovalRevision, sources: NumericRemovalSources<'_, '_, '_, '_, M>, output: &mut Option<Vec<T>>, effect: &mut RetainedAllocationEffect<'_>, construct: impl FnOnce(XlsxCellVacancyAddress, XlsxCellValue) -> T) -> RetainedWorkOutcome<RetainedCloneStep> {
        run(effect, |effect| {
            let (demand, work) = self.demand(&sources)?;
            if !admits(effect, demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let (inputs, source_mark) = revision.inverse(sources, effect).result?.ok_or_else(fault)?;
            if inputs.sheet_data != self.inputs.sheet_data || inputs.row != self.inputs.row || inputs.column != self.inputs.column || inputs.insertion_index != self.inputs.insertion_index || inputs.keep_row != self.inputs.keep_row || inputs.unanchor_next != self.inputs.unanchor_next || inputs.value != self.inputs.value || inputs.revision != self.inputs.revision { return Err(fault().with_retained_progress(source_mark)); }
            let previous = self.phase;
            let token = digits(inputs.revision);
            let step = match self.phase {
                Phase::Path => stage_text(&sources.address.get().part_path, &mut self.path, effect),
                Phase::Namespace => stage_text(&sources.address.get().namespace_uri, &mut self.namespace, effect),
                Phase::LocalName => stage_text("sheetData", &mut self.local_name, effect),
                Phase::Token => stage_text(std::str::from_utf8(&token).expect("hexadecimal"), &mut self.revision, effect),
                Phase::Coordinates => reserve_vec(&mut self.node_path, effect).and_then(|mark| {
                    if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); }
                    self.node_path.push(inputs.sheet_data); Ok(RetainedCloneStep::Complete(mark))
                }),
                Phase::Rows => reserve_vec(&mut self.rows, effect).map(RetainedCloneStep::Complete),
                Phase::Frame => {
                    if output.is_some() || self.node_path.as_slice() != [inputs.sheet_data] || self.rows.capacity() == 0 || !self.rows.is_empty() || self.path.is_none() || self.namespace.is_none() || self.local_name.as_deref() != Some("sheetData") || self.revision.is_none() { return Err(fault()); }
                    if !effect.performed(8)? { return Err(fault()); }
                    let worksheet = XlsxWorksheetAddress { part_path: self.path.take().expect("funded path"), node_path: take(&mut self.node_path), namespace_uri: self.namespace.take().expect("funded namespace"), local_name: self.local_name.take().expect("funded local name"), revision: self.revision.take().expect("funded revision") };
                    let address = XlsxCellVacancyAddress { worksheet, row: inputs.row, column: inputs.column, placement: Some(XlsxCellPlacement { index: inputs.insertion_index, unanchor_next: inputs.unanchor_next }) };
                    let value = match inputs.value {
                        NumericRemovalValue::Number(bits) => XlsxCellValue::Number(f64::from_bits(bits)),
                        NumericRemovalValue::Boolean(value) => XlsxCellValue::Boolean(value),
                    };
                    self.rows.push(construct(address, value));
                    *output = Some(take(&mut self.rows));
                    Ok(RetainedCloneStep::Complete(progress(fixed(demand.copy_bytes - NumericRemovalRevision::inverse_demand().copy_bytes - size_of::<Phase>()), 0)))
                }
                Phase::Ready | Phase::Closed => return Err(fault()),
            }.map_err(|error| { let total = source_mark.saturating_add(error.retained_progress()); error.with_retained_progress(total) })?;
            if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = match previous { Phase::Path => Phase::Namespace, Phase::Namespace => Phase::LocalName, Phase::LocalName => Phase::Token, Phase::Token => Phase::Coordinates, Phase::Coordinates => Phase::Rows, Phase::Rows => Phase::Frame, Phase::Frame => Phase::Ready, _ => return Err(fault()) }; }
            let mut receipt = source_mark.checked_add(step.progress())?;
            if self.phase != previous { receipt.copied_bytes += size_of::<Phase>(); }
            Ok(if self.phase == Phase::Ready { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })
    }

    /// ✅ Reports completed transfer to the caller's typed result slot.
    pub fn ready(&self) -> bool { !self.closing && self.phase == Phase::Ready }

    /// 🛑 Seals the staged inverse before its original-issuer cancellation.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(fault()); }
        let demand = fixed(size_of::<bool>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(progress(demand, 0))); }
        self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 🚦 Reports whether the paid close seal has been admitted.
    pub fn close_started(&self) -> bool { self.closing }

    /// 📏 Quotes one owned allocation return or the final metadata retirement.
    pub fn close_demand(&self) -> RetirementDemand {
        for field in [&self.path, &self.namespace, &self.local_name, &self.revision] {
            if let Some(value) = field { return release(size_of::<Option<String>>(), value.capacity()); }
        }
        if self.node_path.capacity() != 0 { return release(size_of::<Vec<usize>>(), self.node_path.capacity() * size_of::<usize>()); }
        if self.rows.capacity() != 0 { return release(size_of::<Vec<T>>(), self.rows.capacity() * size_of::<T>()); }
        fixed(size_of::<Self>())
    }

    /// ♻ Returns one untransferred allocation or closes the empty owner under a paid turn.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.closing { return Err(fault()); }
        if self.phase == Phase::Closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand();
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(progress(fixed(demand.copy_bytes), 0))); }
        for field in [&mut self.path, &mut self.namespace, &mut self.local_name, &mut self.revision] {
            if field.is_some() { drop(field.take()); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); }
        }
        if self.node_path.capacity() != 0 { drop(take(&mut self.node_path)); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); }
        if self.rows.capacity() != 0 { if !self.rows.is_empty() { return Err(fault().with_retained_progress(progress(demand, 0))); } drop(take(&mut self.rows)); return Ok(RetainedCloneStep::Progress(progress(demand, 0))); }
        self.phase = Phase::Closed;
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// ✅ Reports that no staged inverse allocation remains owned.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed }

    /// ♻ Returns the closed owner under its original Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let demand = fixed(size_of::<Option<Self>>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !owner.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault().with_retained_progress(progress(demand, 0))); }
        *output = None; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }
}

impl<T> Drop for NumericRemovalInverseDraft<T> { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "numeric removal inverse requires paid retirement"); } }
fn identities<M>(sources: &NumericRemovalSources<'_, '_, '_, '_, M>) -> [(u64, usize, usize, usize); 5] { [sources.mutation.reference_identity(), sources.address.reference_identity(), sources.root.reference_identity(), sources.node.reference_identity(), sources.diff.reference_identity()] }
fn digits(hash: u64) -> [u8; 16] { let hex = b"0123456789abcdef"; std::array::from_fn(|i| hex[((hash >> (60 - 4 * i)) & 15) as usize]) }
fn text_quote(original: &str, target: &Option<String>) -> Result<RetirementDemand, ValueError> {
    if original.is_empty() { return Err(fault()); }
    if let Some(text) = target { let next = original.get(text.len()..).and_then(|rest| rest.chars().next()).ok_or_else(fault)?; Ok(fixed(size_of::<String>() + next.len_utf8())) }
    else { Ok(allocation_quote(size_of::<Option<String>>(), original.len())) }
}
fn stage_text(original: &str, target: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if target.is_none() {
        let mut text = String::new(); let mark = reserve(original.len(), size_of::<Option<String>>(), effect, |n| { let ok = text.try_reserve_exact(n).is_ok(); (ok, text.capacity()) });
        *target = Some(text); return mark.map(RetainedCloneStep::Progress);
    }
    let text = target.as_mut().ok_or_else(fault)?;
    let next = original.get(text.len()..).and_then(|rest| rest.chars().next()).ok_or_else(fault)?;
    if text.capacity() - text.len() < next.len_utf8() || !effect.performed(1)? { return Err(fault()); }
    text.push(next); let mark = progress(fixed(size_of::<String>() + next.len_utf8()), 0);
    Ok(if text.len() == original.len() { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
}
fn reserve_vec<T>(target: &mut Vec<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
    if !target.is_empty() || target.capacity() != 0 || size_of::<T>() == 0 { return Err(fault()); }
    reserve(size_of::<T>(), size_of::<Vec<T>>(), effect, |_| { let ok = target.try_reserve_exact(1).is_ok(); (ok, target.capacity() * size_of::<T>()) })
}
fn reserve(capacity: usize, header: usize, effect: &mut RetainedAllocationEffect<'_>, allocate: impl FnOnce(usize) -> (bool, usize)) -> Result<RetainedCloneProgress, ValueError> {
    if effect.actual().is_some() || !effect.performed(1)? { return Err(fault()); }
    *effect.actual() = Some(0); let (ok, actual) = allocate(capacity); *effect.actual() = Some(actual);
    let mark = progress(fixed(header), actual);
    if !ok || actual < capacity || actual > effect.grant().maximum_capacity_bytes { return Err(fault().with_retained_progress(mark)); } Ok(mark)
}
fn run<T>(effect: &mut RetainedAllocationEffect<'_>, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> RetainedWorkOutcome<T> { let before = effect.performed_work(); let result = f(effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } }
fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn allocation_quote(copy_bytes: usize, capacity_bytes: usize) -> RetirementDemand { RetirementDemand { capacity_bytes, ..fixed(copy_bytes) } }
fn release(copy_bytes: usize, release_bytes: usize) -> RetirementDemand { RetirementDemand { release_bytes, ..fixed(copy_bytes) } }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand, retained_capacity_bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, released_bytes: demand.release_bytes } }
fn fault() -> ValueError { ValueError::invariant("numeric removal inverse custody, source or work changed") }
