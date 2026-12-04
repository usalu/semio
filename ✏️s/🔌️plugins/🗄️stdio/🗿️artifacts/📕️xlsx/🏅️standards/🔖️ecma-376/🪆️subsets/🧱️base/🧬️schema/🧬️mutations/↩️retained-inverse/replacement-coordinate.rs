//! 📍 Source-bound namespace and coordinate proof for an authored replacement cell.

use super::{ReplacementDraftSources, StoreCellSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot, vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor}};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

#[derive(Clone, Copy)]
enum Phase { Name, Namespace, NamespaceBytes, BeforeReference, AfterReference, ReferenceBytes, Accepted, Refused(&'static str) }

/// 🚦 The result of one bounded authored-coordinate check.
pub enum ReplacementCoordinateStep {
    Progress(RetainedCloneProgress),
    Accepted(RetainedCloneProgress),
    Refused(RetainedCloneProgress, &'static str),
}

/// 📍 Verifies the authored cell stays at the same explicit or implicit original coordinate.
pub struct ReplacementCoordinates {
    snapshot: Identity,
    address: Identity,
    node: Identity,
    path: [usize; 3],
    phase: Phase,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    before: ReferenceAttribute,
    after: ReferenceAttribute,
    offset: usize,
}

#[derive(Default)]
struct ReferenceAttribute { next: usize, found: Option<usize> }

impl ReplacementCoordinates {
    /// 📏 Quotes fixed metadata admission or return without allocating.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Captures the original worksheet, address and exactly authored XML sources.
    pub fn receive(
        target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementDraftSources<'_>,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let path = target.position_in(snapshot, sources.address).ok_or_else(fault)?.path;
        let demand = Self::custody_demand();
        if !admit(effect, demand, 6)? || !effect.performed(6)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let mark = progress(demand);
        if sources.address.get().node_path.as_slice() != path { return Err(fault().with_retained_progress(mark)); }
        *output = Some(Self {
            snapshot: snapshot.reference_identity(), address: sources.address.reference_identity(), node: sources.node.reference_identity(),
            path, phase: Phase::Name, name: Default::default(), namespace: Default::default(),
            before: Default::default(), after: Default::default(), offset: 0,
        });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// ⛽ Quotes the exact original worksheet reborrow and bounded comparison budget.
    pub fn advance_demand(maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if maximum == 0 { return Err(fault()); }
        let projected = StoreCellSource::root_demand();
        let copy_bytes = size_of::<Self>().checked_add(projected.copy_bytes).ok_or_else(fault)?;
        let fixed_work = StoreCellSource::root_work()?.checked_add(9).ok_or_else(fault)?;
        let work = u64::try_from(maximum).ok().and_then(|work| work.checked_add(fixed_work)).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, depth: projected.depth.max(1), ..Default::default() }, work))
    }

    /// ⏭ Checks one bounded part of the replacement's namespace or unqualified cell reference.
    pub fn advance(
        &mut self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementDraftSources<'_>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<ReplacementCoordinateStep> {
        let start = effect.performed_work();
        let result = (|| {
            let (demand, total) = Self::advance_demand(maximum)?;
            if !admit(effect, demand, total)? { return Ok(ReplacementCoordinateStep::Progress(Default::default())); }
            if !effect.performed(9)? { return Err(fault()); }
            if self.snapshot != snapshot.reference_identity() || !self.matches(target, snapshot, sources) { return Err(fault()); }
            if matches!(self.phase, Phase::Accepted | Phase::Refused(_)) { return Ok(self.status(progress(fixed(size_of::<Phase>())))); }
            let root_work = StoreCellSource::root_work()?;
            if !effect.performed(root_work)? { return Err(fault()); }
            let issued = target.project_root(snapshot, sources.address, effect.grant(), root_work);
            if issued.work != u128::from(root_work) { return Err(issued.result.err().unwrap_or_else(fault)); }
            let (root, _) = issued.result?.ok_or_else(fault)?;
            let [sheet_data, row, cell] = self.path;
            let data = child(root.get(), sheet_data)?;
            let row = child(data, row)?;
            let prior = child(row, cell)?;
            let authored = sources.node.get();
            let ancestors = [root.get(), data, row, authored];
            let used = self.compare(ancestors, prior, sources.address.get().namespace_uri.as_str(), maximum);
            if !effect.performed(u64::try_from(used).map_err(|_| fault())?)? { return Err(fault()); }
            Ok(self.status(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// ✅ Admits staging only for an accepted proof under the exact snapshot and authored sources.
    pub fn authorizes(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementDraftSources<'_>) -> bool {
        matches!(self.phase, Phase::Accepted) && self.snapshot == snapshot.reference_identity() && self.matches(target, snapshot, sources)
    }

    /// ♻ Returns the allocation-free coordinate proof.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::custody_demand();
        if !admit(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *output = None;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    fn matches(&self, target: &StoreCellSource, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementDraftSources<'_>) -> bool {
        self.address == sources.address.reference_identity() && self.node == sources.node.reference_identity()
            && target.position_in(snapshot, sources.address).is_some_and(|position| position.path == self.path)
    }

    fn compare(&mut self, ancestors: [&XmlNode; 4], prior: &XmlNode, expected_namespace: &str, maximum: usize) -> usize {
        let XmlNode::Element { name, attrs, .. } = ancestors[3] else {
            self.phase = Phase::Refused("authored replacement must be a SpreadsheetML cell element");
            return 0;
        };
        let XmlNode::Element { attrs: before, .. } = prior else {
            self.phase = Phase::Refused("original replacement target must be an element");
            return 0;
        };
        match self.phase {
            Phase::Name => {
                let (used, complete) = self.name.advance(name, maximum);
                if complete {
                    self.phase = match self.name.parts(name) {
                        Some((_, "c")) => Phase::Namespace,
                        _ => Phase::Refused("authored replacement must be a SpreadsheetML cell element"),
                    };
                }
                used
            }
            Phase::Namespace => {
                let prefix = self.name.parts(name).expect("reborrowed authored qualified name").0;
                let (used, complete) = self.namespace.advance(&ancestors, prefix, maximum);
                if complete { self.phase = Phase::NamespaceBytes; }
                used
            }
            Phase::NamespaceBytes => {
                let namespace = self.namespace.namespace(&ancestors).unwrap_or_default();
                let (used, result) = compare_bytes(namespace, expected_namespace, &mut self.offset, maximum);
                match result {
                    None => {}
                    Some(true) => { self.offset = 0; self.phase = Phase::BeforeReference; }
                    Some(false) => self.phase = Phase::Refused("authored replacement changed the SpreadsheetML namespace"),
                }
                used
            }
            Phase::BeforeReference => {
                let (used, result) = self.before.advance(before, maximum);
                match result {
                    None => {}
                    Some(true) => self.phase = Phase::AfterReference,
                    Some(false) => self.phase = Phase::Refused("original cell has duplicate unqualified references"),
                }
                used
            }
            Phase::AfterReference => {
                let (used, result) = self.after.advance(attrs, maximum);
                match result {
                    None => {}
                    Some(true) => self.phase = Phase::ReferenceBytes,
                    Some(false) => self.phase = Phase::Refused("authored cell has duplicate unqualified references"),
                }
                used
            }
            Phase::ReferenceBytes => {
                let (used, result) = match (self.before.reference(before), self.after.reference(attrs)) {
                    (None, None) => (0, Some(true)),
                    (Some(before), Some(after)) => compare_bytes(before, after, &mut self.offset, maximum),
                    _ => (0, Some(false)),
                };
                match result {
                    None => {}
                    Some(true) => self.phase = Phase::Accepted,
                    Some(false) => self.phase = Phase::Refused("authored replacement changed its cell reference"),
                }
                used
            }
            Phase::Accepted | Phase::Refused(_) => 0,
        }
    }

    fn status(&self, receipt: RetainedCloneProgress) -> ReplacementCoordinateStep {
        match self.phase {
            Phase::Accepted => ReplacementCoordinateStep::Accepted(receipt),
            Phase::Refused(reason) => ReplacementCoordinateStep::Refused(receipt, reason),
            _ => ReplacementCoordinateStep::Progress(receipt),
        }
    }
}

impl ReferenceAttribute {
    fn advance(&mut self, attrs: &[XmlAttr], maximum: usize) -> (usize, Option<bool>) {
        let mut used = 0;
        for attribute in attrs.iter().skip(self.next).take(maximum) {
            used += 1;
            let index = self.next;
            self.next += 1;
            if attribute.name == "r" && self.found.replace(index).is_some() { return (used, Some(false)); }
        }
        (used, (self.next == attrs.len()).then_some(true))
    }

    fn reference<'a>(&self, attrs: &'a [XmlAttr]) -> Option<&'a str> {
        self.found.and_then(|index| attrs.get(index)).map(|attr| attr.value.as_str())
    }
}

fn compare_bytes(left: &str, right: &str, offset: &mut usize, maximum: usize) -> (usize, Option<bool>) {
    if left.len() != right.len() { return (0, Some(false)); }
    let used = maximum.min(left.len() - *offset);
    let next = *offset + used;
    if left.as_bytes()[*offset..next] != right.as_bytes()[*offset..next] { return (used, Some(false)); }
    *offset = next;
    (used, (next == left.len()).then_some(true))
}
fn child(node: &XmlNode, index: usize) -> Result<&XmlNode, ValueError> {
    let XmlNode::Element { children, .. } = node else { return Err(fault()); };
    children.get(index).ok_or_else(fault)
}
fn admit(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("replacement coordinate source, custody or work changed") }
