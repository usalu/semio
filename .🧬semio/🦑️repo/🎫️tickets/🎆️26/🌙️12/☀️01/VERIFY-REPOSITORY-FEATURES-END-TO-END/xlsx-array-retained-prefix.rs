//! 🧮 Ticket-local draft intended as a child of canonical_edit; not installed.
use super::{ArrayCreation, ArrayCreationPreview, ArrayGroupStatus, OverlapStorage, OverlapStorageEffect, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorksheetAddressCursor, WorksheetAddressStatus, WorksheetAddressStorage, XlsxWorksheetAddress, XlsxWorksheetAuthority};
use std::{mem::size_of, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Lookup, LookupTransfer, LookupRetire, Preview, PreviewRetire, Ready, Closing }

/// 🧾 Owns the Store snapshot and command fields captured by the input-transfer route.
pub struct ArrayPrefix {
    owner: Option<Arc<XlsxSnapshot>>, sheet: Option<String>, formula: Option<String>,
    bounds: (u32, u32, u32, u32), cursor: WorksheetAddressCursor,
    authority: Option<XlsxWorksheetAuthority>, preview: Option<ArrayCreationPreview>, phase: Phase,
    lookup_binding_retired: bool,
}

/// 📦 A completed preview before cold diff, recalculation, or Store preparation.
pub struct PreparedArrayPrefix { pub preview: ArrayCreationPreview }

/// 🚦 Allocation and release must be admitted against the returned quote.
pub enum PrefixDemand {
    Work(usize), LookupCopy(usize), LookupTransfer(usize), LookupStorage(WorksheetAddressStatus, WorksheetAddressStorage),
    PreviewStorage(OverlapStorage, OverlapStorageEffect), Release(usize), PreviewTransfer(usize), Ready,
    PayloadRetirementRequired,
}

/// 📤 One actual owner transferred for bounded close under the captured Store read.
pub enum PrefixRetirementPayload {
    Text(String),
    Worksheet(XlsxWorksheetAddress),
    Preview { snapshot: Arc<XlsxSnapshot>, creation: Option<ArrayCreation> },
    SnapshotAlias(Arc<XlsxSnapshot>),
}

impl ArrayPrefix {
    /// 🧷 Consumes the Store owner and fields captured by the retained input-transfer route.
    pub fn from_captured(owner: Arc<XlsxSnapshot>, sheet: String, bounds: (u32, u32, u32, u32), formula: String) -> Self {
        let cursor = WorksheetAddressCursor::for_snapshot(&owner);
        Self { owner: Some(owner), sheet: Some(sheet), formula: Some(formula), bounds, cursor, authority: None, preview: None, phase: Phase::Lookup, lookup_binding_retired: false }
    }

    /// 🧭 Reports whether the next turn belongs to worksheet lookup.
    pub fn is_looking_up(&self) -> bool { self.phase == Phase::Lookup }

    /// ⏭ Performs one cursor turn, never draining either cursor.
    pub fn advance(&mut self, budget: usize, copy_bytes: usize) -> Result<(usize, usize, PrefixDemand), String> {
        let result = self.advance_inner(budget, copy_bytes);
        if result.is_err() { self.begin_close(); }
        result
    }

    fn advance_inner(&mut self, budget: usize, copy_bytes: usize) -> Result<(usize, usize, PrefixDemand), String> {
        match self.phase {
            Phase::Lookup => {
                let owner = self.owner.as_ref().expect("active workbook");
                let sheet = self.sheet.as_deref().expect("active sheet name");
                let (work, copied, status) = self.cursor.advance(owner, sheet, budget, copy_bytes)?;
                let demand = match status {
                    WorksheetAddressStatus::Complete => {
                        self.phase = Phase::LookupTransfer;
                        PrefixDemand::LookupTransfer(Self::lookup_transfer_bytes())
                    }
                    WorksheetAddressStatus::Progress => PrefixDemand::Work(0),
                    WorksheetAddressStatus::NeedBudget(n) => PrefixDemand::Work(n),
                    WorksheetAddressStatus::NeedOutputCopy(bytes) => PrefixDemand::LookupCopy(bytes),
                    other => PrefixDemand::LookupStorage(other, self.cursor.storage_demand(other)),
                };
                Ok((work, copied, demand))
            }
            Phase::LookupTransfer => Ok((0, 0, PrefixDemand::LookupTransfer(Self::lookup_transfer_bytes()))),
            Phase::LookupRetire => Ok((0, 0, self.lookup_retirement_demand())),
            Phase::Preview => {
                let preview = self.preview.as_mut().ok_or("missing preview")?;
                let (work, status) = preview.advance(budget)?;
                let demand = match status {
                    ArrayGroupStatus::Progress => PrefixDemand::Work(0),
                    ArrayGroupStatus::NeedBudget(n) => PrefixDemand::Work(n),
                    ArrayGroupStatus::NeedStorage(d) => PrefixDemand::PreviewStorage(d, preview.storage_demand(d)),
                    ArrayGroupStatus::Complete => { self.phase = Phase::PreviewRetire; PrefixDemand::Release(preview.next_release_bytes()) }
                };
                Ok((work, 0, demand))
            }
            Phase::PreviewRetire => {
                let release = self.preview.as_ref().ok_or("missing preview")?.next_release_bytes();
                if release != 0 { return Ok((0, 0, PrefixDemand::Release(release))); }
                self.phase = Phase::Ready;
                Ok((0, 0, PrefixDemand::Ready))
            }
            Phase::Ready => Ok((0, 0, PrefixDemand::Ready)),
            Phase::Closing => Err("array prefix is closing".into()),
        }
    }

    fn lookup_transfer_bytes() -> usize {
        size_of::<XlsxWorksheetAddress>() + size_of::<Option<XlsxWorksheetAuthority>>()
            + size_of::<std::sync::Weak<XlsxSnapshot>>() + size_of::<Phase>()
    }

    /// 📥 Admits the address and weak binding transfer after output is complete.
    pub fn transfer_lookup(&mut self, grant: usize) -> Result<Option<usize>, String> {
        if self.phase != Phase::LookupTransfer || self.authority.is_some() {
            return Err("worksheet authority transfer is not ready".into());
        }
        let bytes = Self::lookup_transfer_bytes();
        if grant < bytes { return Ok(None); }
        self.authority = Some(self.cursor.finish_authority(self.owner.as_ref().ok_or("missing workbook owner")?)?);
        self.phase = Phase::LookupRetire;
        Ok(Some(bytes))
    }

    fn lookup_retirement_demand(&self) -> PrefixDemand {
        let bytes = self.cursor.next_release_bytes();
        if bytes == 0 { PrefixDemand::PreviewTransfer(Self::preview_transfer_bytes()) }
        else { PrefixDemand::Release(bytes) }
    }

    fn preview_transfer_bytes() -> usize {
        size_of::<Option<XlsxWorksheetAuthority>>() + size_of::<Option<String>>()
            + size_of::<Option<ArrayCreationPreview>>() + size_of::<Phase>()
    }

    /// 📥 Admits the fixed owner transfers after all worksheet scratch storage has retired.
    pub fn transfer_preview(&mut self, grant: usize) -> Result<Option<usize>, &'static str> {
        if self.phase != Phase::LookupRetire || self.cursor.next_release_bytes() != 0 {
            return Err("worksheet scratch retirement is incomplete");
        }
        let bytes = Self::preview_transfer_bytes();
        if grant < bytes { return Ok(None); }
        let preview = ArrayCreationPreview::take_from_worksheet(
            self.owner.as_ref().ok_or("missing workbook owner")?, &mut self.authority, self.bounds, &mut self.formula,
        )?;
        self.preview = Some(preview);
        self.phase = Phase::Preview;
        Ok(Some(bytes))
    }

    /// 💾 Admits a previously quoted lookup storage request.
    pub fn reserve_lookup(&mut self, demand: WorksheetAddressStatus) -> Result<WorksheetAddressStorage, &'static str> {
        if self.phase != Phase::Lookup { return Err("not looking up"); }
        self.cursor.reserve(demand)
    }

    /// 📥 Admits a previously quoted overlap storage request.
    pub fn reserve_preview(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> {
        if self.phase != Phase::Preview { return Err("not previewing"); }
        self.preview.as_mut().ok_or("missing preview")?.reserve(demand)
    }

    /// 🛑 Prevents later turns and handoff, including after an error.
    pub fn begin_close(&mut self) {
        self.phase = Phase::Closing;
        if let Some(preview) = &mut self.preview { preview.begin_retirement(); }
    }

    /// ♻ Quotes the next cursor allocation; payload retirement remains a separate requirement.
    pub fn next_release(&self) -> PrefixDemand {
        let cursor = self.cursor.next_release_bytes();
        if cursor != 0 { return PrefixDemand::Release(cursor); }
        if let Some(preview) = &self.preview {
            let bytes = preview.next_release_bytes();
            if bytes != 0 { return PrefixDemand::Release(bytes); }
        }
        PrefixDemand::PayloadRetirementRequired
    }

    /// 📉 Releases at most one quoted cursor allocation when the grant covers it.
    pub fn release(&mut self, grant: usize) -> usize {
        if !matches!(self.phase, Phase::LookupRetire | Phase::PreviewRetire | Phase::Closing) { return 0; }
        if self.cursor.next_release_bytes() != 0 { return self.cursor.release_storage(grant); }
        self.preview.as_mut().map_or(0, |p| p.release_storage(grant))
    }

    /// 📏 Quotes the next payload transfer after all cursor allocations have retired.
    pub fn next_close_payload_bytes(&self) -> Option<usize> {
        if self.phase != Phase::Closing || matches!(self.next_release(), PrefixDemand::Release(_)) { return None; }
        if !self.lookup_binding_retired { return Some(Self::lookup_binding_copy_bytes()); }
        if self.preview.is_some() || self.authority.is_some() || self.formula.is_some() || self.sheet.is_some() || self.owner.is_some() {
            return Some(size_of::<Option<PrefixRetirementPayload>>() + size_of::<Option<ArrayCreationPreview>>());
        }
        None
    }

    fn lookup_binding_copy_bytes() -> usize {
        size_of::<Option<std::sync::Weak<XlsxSnapshot>>>() + size_of::<bool>()
    }

    /// 🧭 Reports whether the weak lookup binding has retired.
    pub fn lookup_binding_retired(&self) -> bool { self.lookup_binding_retired }

    /// 🧷 Releases the weak lookup binding while both the Store read and this Arc are alive.
    pub fn retire_lookup_binding(&mut self, grant: usize) -> Result<bool, &'static str> {
        if self.phase != Phase::Closing || self.lookup_binding_retired || self.cursor.next_release_bytes() != 0 {
            return Err("worksheet lookup binding is not ready to retire");
        }
        if grant < Self::lookup_binding_copy_bytes() { return Ok(false); }
        self.cursor.retire_snapshot_binding(self.owner.as_ref().ok_or("missing workbook owner")?)?;
        self.lookup_binding_retired = true;
        Ok(true)
    }

    /// 🎒 Moves one quoted owner into an empty retirement slot for the original caller to settle.
    pub fn take_close_payload(&mut self, grant: usize, output: &mut Option<PrefixRetirementPayload>) -> Result<bool, &'static str> {
        if self.phase != Phase::Closing || !self.lookup_binding_retired || output.is_some() {
            return Err("array prefix close transfer is not ready");
        }
        let Some(bytes) = self.next_close_payload_bytes() else { return Ok(false) };
        if grant < bytes { return Ok(false); }
        if let Some(preview) = self.preview.as_mut() {
            if let Some(diagnostic) = preview.take_retirement_diagnostic() {
                *output = Some(PrefixRetirementPayload::Text(diagnostic));
            } else {
                if !preview.retirement_ready() { return Err("array vacancy retirement is incomplete"); }
                let preview = self.preview.take().expect("verified preview owner");
                match preview.into_retirement_parts() {
                    Ok((snapshot, creation)) => *output = Some(PrefixRetirementPayload::Preview { snapshot, creation }),
                    Err(preview) => {
                        self.preview = Some(preview);
                        return Err("array preview retirement changed");
                    }
                }
            }
        } else if let Some(worksheet) = self.authority.as_ref() {
            let owner = self.owner.as_ref().ok_or("missing workbook owner")?;
            if !worksheet.matches_snapshot(owner) { return Err("worksheet and original workbook differ"); }
            let (address, _) = self.authority.take().expect("checked authority").into_parts(owner).expect("checked workbook");
            *output = Some(PrefixRetirementPayload::Worksheet(address));
        } else if let Some(text) = self.formula.take().or_else(|| self.sheet.take()) {
            *output = Some(PrefixRetirementPayload::Text(text));
        } else {
            *output = self.owner.take().map(PrefixRetirementPayload::SnapshotAlias);
        }
        Ok(output.is_some())
    }

    /// 📤 Transfers the completed preview and seals the remaining prefix owners for close.
    pub fn take_prepared(&mut self) -> Option<PreparedArrayPrefix> {
        if self.phase != Phase::Ready { return None; }
        let preview = self.preview.take()?;
        self.begin_close();
        Some(PreparedArrayPrefix { preview })
    }

    /// ✅ Reports when the prefix has transferred or released every owner.
    pub fn terminal_is_empty(&self) -> bool {
        self.phase == Phase::Closing && !matches!(self.next_release(), PrefixDemand::Release(_))
            && self.next_close_payload_bytes().is_none()
    }
}
