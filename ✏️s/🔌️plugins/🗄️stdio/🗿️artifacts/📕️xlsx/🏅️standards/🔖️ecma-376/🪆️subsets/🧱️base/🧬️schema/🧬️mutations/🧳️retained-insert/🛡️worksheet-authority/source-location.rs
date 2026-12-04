//! 🧭 Bounded worksheet location from the Store's exact snapshot and serialized address.
use super::{
    xlsx_inferences::cell_address::{WorksheetPartCursor, XlsxWorksheetAddress},
    xlsx_model::{
        snapshot::XlsxSnapshot,
        vocabulary::{CanonicalPartPathCursor, SML_NS, SML_NS_STRICT, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor},
    },
};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneGrant, RetainedCloneRef, retained_clone_grant_admits},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Path,
    Find,
    Unique,
    RootName,
    RootNamespace,
    DataName,
    DataNamespace,
    Complete,
    Refused,
}

/// 🪪 Locates the exact worksheet root and sheetData coordinate before revision verification.
pub struct StoreWorksheetLocation {
    snapshot: (u64, usize, usize, usize),
    address: (u64, usize, usize, usize),
    phase: Phase,
    path: CanonicalPartPathCursor,
    part: WorksheetPartCursor,
    index: Option<usize>,
    data: Option<usize>,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
}

impl StoreWorksheetLocation {
    /// ⛽ Covers reference authentication, fixed dispatch, and one bounded cursor operation.
    pub const ADVANCE_WORK: u64 = 4;

    /// 📦 Quotes placement or retirement of the fixed cursor.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📏 Quotes the largest fixed-state update in a location step.
    pub fn advance_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Binds the exact Store snapshot and projected worksheet address.
    pub fn receive(
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>,
        address: RetainedCloneRef<'_, XlsxWorksheetAddress>,
        output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() {
                return Err(ValueError::invariant("Store worksheet location output occupied"));
            }
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            *output = Some(Self {
                snapshot: snapshot.reference_identity(),
                address: address.reference_identity(),
                phase: Phase::Path,
                path: Default::default(),
                part: Default::default(),
                index: None,
                data: None,
                name: Default::default(),
                namespace: Default::default(),
            });
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ⏭️ Checks canonical part path, a unique XML part, and both expanded element names.
    pub fn advance(
        &mut self,
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>,
        address: RetainedCloneRef<'_, XlsxWorksheetAddress>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::advance_demand();
            if self.is_complete() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(Self::ADVANCE_WORK)? {
                return Ok(None);
            }
            self.check(snapshot, address)?;
            if self.advance_location(snapshot.get(), address.get()).is_none() {
                self.phase = Phase::Refused;
            }
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🚦 Indicates whether the location was resolved or refused.
    pub fn is_complete(&self) -> bool {
        matches!(self.phase, Phase::Complete | Phase::Refused)
    }

    /// 📍 Returns the accepted sheetData coordinate for the revision proof.
    pub fn sheet_data_index(&self) -> Option<usize> {
        (self.phase == Phase::Complete).then_some(self.data).flatten()
    }

    /// 📏 Quotes projection of the located worksheet root from its original Store lease.
    pub fn root_demand() -> RetirementDemand {
        RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>()
    }

    /// 🌳 Projects the exact root for revision verification and subsequent placement scans.
    pub fn project_root<'a>(
        &self,
        snapshot: RetainedCloneRef<'a, XlsxSnapshot>,
        address: RetainedCloneRef<'_, XlsxWorksheetAddress>,
        grant: RetainedCloneGrant,
        maximum_work: u64,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        if let Err(error) = self.check(snapshot, address) {
            return RetainedWorkOutcome { result: Err(error), work: 0 };
        }
        let Some(index) = self.index.filter(|_| self.phase == Phase::Complete) else {
            return RetainedWorkOutcome { result: Err(ValueError::invariant("Store worksheet location unavailable")), work: 0 };
        };
        snapshot.project_paid(index, 1, maximum_work, grant, move |snapshot| RetainedWorkOutcome {
            result: snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref())
                .ok_or_else(|| ValueError::invariant("Store worksheet root disappeared")),
            work: 1,
        })
    }

    pub(super) fn root_for_revision<'a>(
        &self,
        snapshot: RetainedCloneRef<'a, XlsxSnapshot>,
        address: RetainedCloneRef<'_, XlsxWorksheetAddress>,
    ) -> Result<&'a XmlNode, ValueError> {
        self.check(snapshot, address)?;
        let index = self.index.filter(|_| self.phase == Phase::Complete)
            .ok_or_else(|| ValueError::invariant("Store worksheet location unavailable"))?;
        snapshot.get().xml_parts.get(index).and_then(|part| part.document.root.as_ref())
            .ok_or_else(|| ValueError::invariant("Store worksheet root disappeared"))
    }

    /// ♻️ Returns a location cursor without touching the original address or workbook.
    pub fn retire(
        output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if output.is_none() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            *output = None;
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
    }

    fn check(&self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, address: RetainedCloneRef<'_, XlsxWorksheetAddress>) -> Result<(), ValueError> {
        if self.snapshot != snapshot.reference_identity() || self.address != address.reference_identity() {
            return Err(ValueError::invariant("Store worksheet location source changed"));
        }
        Ok(())
    }

    fn advance_location(&mut self, snapshot: &XlsxSnapshot, address: &XlsxWorksheetAddress) -> Option<()> {
        let bytes = address.part_path.as_bytes();
        match self.phase {
            Phase::Path => match self.path.advance(bytes, 1).1 {
                Some(true) => {
                    let [data] = address.node_path.as_slice() else { return None };
                    if address.local_name != "sheetData" || ![SML_NS, SML_NS_STRICT].contains(&address.namespace_uri.as_str()) {
                        return None;
                    }
                    self.data = Some(*data);
                    self.phase = Phase::Find;
                }
                Some(false) => return None,
                None => {}
            },
            Phase::Find if self.part.advance(snapshot, bytes, 1).1 => {
                let index = self.part.part_index()?;
                self.index = Some(index);
                self.part = WorksheetPartCursor::after_index(index)?;
                self.phase = Phase::Unique;
            }
            Phase::Unique if self.part.advance(snapshot, bytes, 1).1 => {
                if self.part.part_index().is_some() {
                    return None;
                }
                self.phase = Phase::RootName;
            }
            Phase::RootName | Phase::RootNamespace | Phase::DataName | Phase::DataNamespace => {
                self.advance_names(snapshot, address)?;
            }
            _ => {}
        }
        Some(())
    }

    fn advance_names(&mut self, snapshot: &XlsxSnapshot, address: &XlsxWorksheetAddress) -> Option<()> {
        let root = snapshot.xml_parts.get(self.index?)?.document.root.as_ref()?;
        let XmlNode::Element { children, .. } = root else { return None };
        let root_phase = matches!(self.phase, Phase::RootName | Phase::RootNamespace);
        let target = if root_phase { root } else { children.get(self.data?)? };
        let XmlNode::Element { name, .. } = target else { return None };
        if matches!(self.phase, Phase::RootName | Phase::DataName) {
            if self.name.advance(name, 1).1 {
                let local = self.name.parts(name)?.1;
                self.phase = match (root_phase, local) {
                    (true, "worksheet") => Phase::RootNamespace,
                    (false, "sheetData") => Phase::DataNamespace,
                    _ => return None,
                };
            }
            return Some(());
        }
        let prefix = self.name.parts(name)?.0;
        let ancestors = [root, target];
        let scope = if root_phase { &ancestors[..1] } else { &ancestors[..] };
        if self.namespace.advance(scope, prefix, 1).1 {
            if self.namespace.namespace(scope)? != address.namespace_uri {
                return None;
            }
            self.phase = if root_phase { Phase::DataName } else { Phase::Complete };
            self.name = Default::default();
            self.namespace = Default::default();
        }
        Some(())
    }
}
