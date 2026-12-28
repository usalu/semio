//! 📄 Funded construction of one blank SpreadsheetML worksheet document.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::{WORKSHEET_DATA_NAME, WORKSHEET_ELEMENT_NAME, WORKSHEET_NAMESPACE_ATTRIBUTE}, vocabulary::{SML_NS, SML_NS_STRICT}};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use std::mem::size_of;

/// 🏗️ Owns all partially constructed strings and vectors until paid publication or cancellation.
pub struct BlankWorksheetDocumentBuilder {
    issuer: OriginalSourceTurnIssuerIdentity,
    strict: bool,
    stage: u8,
    failed: bool,
    closing: bool,
    strings: [Option<String>; 4],
    attrs: Option<Vec<XmlAttr>>,
    children: Option<Vec<XmlNode>>,
}

impl BlankWorksheetDocumentBuilder {
    /// 📏 Quotes construction or final handback of the fixed builder header.
    pub fn custody_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>()) }

    /// 📥 Admits the header under the current original-source issuer without allocating.
    pub fn receive(strict: bool, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
        let demand = Self::custody_demand();
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = Some(Self { issuer, strict, stage: 0, failed: false, closing: false, strings: [None, None, None, None], attrs: None, children: None });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { Err(fault()) } else { Ok(()) }
    }

    fn text(&self) -> Option<&'static str> {
        match self.stage { 0 => Some(WORKSHEET_ELEMENT_NAME), 1 => Some(WORKSHEET_NAMESPACE_ATTRIBUTE), 2 => Some(if self.strict { SML_NS_STRICT } else { SML_NS }), 3 => Some(WORKSHEET_DATA_NAME), _ => None }
    }

    /// ✅ Reports when the two-node document can be handed to its next owner.
    pub fn ready(&self) -> bool { self.stage == 6 && !self.failed && !self.closing }

    /// 📏 Quotes the next single allocation, text byte, or ownership transfer.
    pub fn demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.failed || self.closing { return Err(fault()); }
        if let Some(text) = self.text() {
            let slot = &self.strings[self.stage as usize];
            if slot.is_none() { return Ok((RetirementDemand { capacity_bytes: text.len(), ..fixed(size_of::<Option<String>>() + size_of::<bool>()) }, 1)); }
            return Ok((fixed(size_of::<String>() + size_of::<u8>() + 1), 1));
        }
        match self.stage {
            4 => Ok((RetirementDemand { capacity_bytes: size_of::<XmlAttr>(), ..fixed(size_of::<Option<Vec<XmlAttr>>>() + size_of::<u8>()) }, 1)),
            5 => Ok((RetirementDemand { capacity_bytes: size_of::<XmlNode>(), ..fixed(size_of::<Option<Vec<XmlNode>>>() + size_of::<u8>()) }, 1)),
            6 => Ok((Self::take_demand(), 3)),
            _ => Err(fault()),
        }
    }

    /// ⏭ Performs one paid allocation or copies one ASCII byte of the canonical shape.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(effect)?;
        if self.ready() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let (demand, work) = self.demand()?;
        let allocating = self.text().is_some_and(|_| self.strings[self.stage as usize].is_none()) || self.stage == 4 || self.stage == 5;
        if allocating && effect.actual().is_some() { return Err(fault()); }
        if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if let Some(text) = self.text() {
            let slot = &mut self.strings[self.stage as usize];
            if slot.is_none() {
                *effect.actual() = Some(0);
                let mut value = String::new();
                let result = value.try_reserve_exact(text.len());
                let actual = value.capacity();
                *effect.actual() = Some(actual);
                *slot = Some(value);
                if result.is_err() || actual < text.len() || actual > demand.capacity_bytes {
                    self.failed = true;
                    return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "worksheet text allocation refused").with_retained_progress(progress(demand, actual)));
                }
                return Ok(RetainedCloneStep::Progress(progress(demand, actual)));
            }
            let value = slot.as_mut().ok_or_else(|| fault().with_retained_progress(progress(demand, 0)))?;
            let byte = *text.as_bytes().get(value.len()).ok_or_else(|| fault().with_retained_progress(progress(demand, 0)))?;
            if !byte.is_ascii() || value.capacity() - value.len() < 1 { return Err(fault().with_retained_progress(progress(demand, 0))); }
            value.push(char::from(byte));
            if value.len() == text.len() { self.stage += 1; }
            return Ok(RetainedCloneStep::Progress(progress(demand, 0)));
        }
        *effect.actual() = Some(0);
        let (ok, actual) = if self.stage == 4 {
            let mut rows = Vec::<XmlAttr>::new(); let ok = rows.try_reserve_exact(1).is_ok(); let actual = rows.capacity() * size_of::<XmlAttr>(); self.attrs = Some(rows); (ok, actual)
        } else if self.stage == 5 {
            let mut rows = Vec::<XmlNode>::new(); let ok = rows.try_reserve_exact(1).is_ok(); let actual = rows.capacity() * size_of::<XmlNode>(); self.children = Some(rows); (ok, actual)
        } else { return Err(fault()); };
        *effect.actual() = Some(actual);
        if !ok || actual != demand.capacity_bytes { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "worksheet vector allocation refused").with_retained_progress(progress(demand, actual))); }
        self.stage += 1;
        Ok(RetainedCloneStep::Progress(progress(demand, actual)))
    }

    /// 📏 Quotes the fixed transfer into the caller's document slot.
    pub fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<XmlDocument>>() + size_of::<XmlNode>() + size_of::<XmlAttr>()) }

    /// 📤 Moves the complete document into an empty caller-owned slot without allocating.
    pub fn take(owner: &mut Option<Self>, output: &mut Option<XmlDocument>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_ref().ok_or_else(fault)?; current.check(effect)?;
        if !current.ready() || output.is_some() || current.strings.iter().any(Option::is_none) || current.attrs.as_ref().is_none_or(|value| !value.is_empty() || value.capacity() < 1) || current.children.as_ref().is_none_or(|value| !value.is_empty() || value.capacity() < 1) { return Err(fault()); }
        let demand = Self::take_demand();
        if !funded(effect, demand, 3)? || !effect.performed(3)? { return Ok(pending()); }
        let mut current = owner.take().expect("checked worksheet builder");
        let mut attrs = current.attrs.take().expect("admitted attributes");
        let mut children = current.children.take().expect("admitted children");
        attrs.push(XmlAttr { name: current.strings[1].take().expect("admitted attribute name"), value: current.strings[2].take().expect("admitted namespace") });
        children.push(XmlNode::Element { name: current.strings[3].take().expect("admitted sheetData"), attrs: Vec::new(), children: Vec::new() });
        *output = Some(XmlDocument { root: Some(XmlNode::Element { name: current.strings[0].take().expect("admitted worksheet"), attrs, children }), ..Default::default() });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 🛑 Begins funded cancellation without dropping any staged owner.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(effect)?;
        if self.closing { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = fixed(size_of::<bool>());
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        self.closing = true;
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📏 Quotes release of the next resident allocation or final header.
    pub fn close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        let release = if let Some(value) = self.children.as_ref() { Some(value.capacity() * size_of::<XmlNode>()) }
        else if let Some(value) = self.attrs.as_ref() { Some(value.capacity() * size_of::<XmlAttr>()) }
        else { self.strings.iter().rev().find_map(|value| value.as_ref().map(String::capacity)) };
        Ok((RetirementDemand { release_bytes: release.unwrap_or(0), ..fixed(size_of::<Option<Self>>()) }, 1))
    }

    /// ♻ Releases one allocation per turn and finally returns the empty header.
    pub fn close(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_mut().ok_or_else(fault)?; current.check(effect)?;
        let (demand, work) = current.close_demand()?;
        if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if current.children.is_some() { drop(current.children.take()); }
        else if current.attrs.is_some() { drop(current.attrs.take()); }
        else if let Some(value) = current.strings.iter_mut().rev().find(|value| value.is_some()) { drop(value.take()); }
        else { *owner = None; return Ok(RetainedCloneStep::Complete(progress(demand, 0))); }
        Ok(RetainedCloneStep::Progress(progress(demand, 0)))
    }
}

impl Drop for BlankWorksheetDocumentBuilder {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.strings.iter().all(Option::is_none) && self.attrs.is_none() && self.children.is_none(), "blank worksheet builder requires paid publication or cancellation"); }
}

pub(super) fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
pub(super) fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
pub(super) fn progress(demand: RetirementDemand, capacity: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, released_bytes: demand.release_bytes } }
pub(super) fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
pub(super) fn fault() -> ValueError { ValueError::invariant("worksheet builder requires its original source issuer") }
