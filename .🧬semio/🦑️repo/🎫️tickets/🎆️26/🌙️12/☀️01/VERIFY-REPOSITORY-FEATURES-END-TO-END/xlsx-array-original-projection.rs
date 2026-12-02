use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef, RetainedCloneSource, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use protocol::os_store::snapshot_read::SnapshotRead;

type ArrayOriginalSource = RetainedCloneSource<XlsxSnapshot, SnapshotRead<XlsxSnapshot>>;

/// 🪪 Binds the validated array preview to the actual Store read and original sheetData.
pub struct ArrayOriginalSheetData {
    source_identity: (u64, usize, usize, usize),
    read_identity: (usize, u16, u64),
    generation: u64,
    revision: [u8; 32],
    part: usize,
    child: usize,
    closing: bool,
}

impl ArrayOriginalSheetData {
    /// 🔐 Checks the real read, exact snapshot pointer and completed vacancy proof.
    pub fn from_preview(source: &ArrayOriginalSource, preview: &ArrayCreationPreview, generation: u64, revision: [u8; 32]) -> Result<Self, ValueError> {
        let invalid = || ValueError::literal(ValueRefusalKind::InvariantViolated, "array original sheetData authority changed");
        let read = source.try_authority()?;
        let root = source.try_borrow()?;
        if !read.commit_authority_matches(generation, revision) || !std::ptr::eq(read.get(), root.get()) || !std::ptr::eq(root.get(), Arc::as_ref(&preview.snapshot)) || preview.refused || preview.content.is_some() || !preview.vacancy.is_complete() { return Err(invalid()); }
        let worksheet = root.get().xml_parts.get(preview.part_index).and_then(|part| part.document.root.as_ref()).ok_or_else(invalid)?;
        let child = preview.vacancy.sheet_data_index(worksheet).map_err(|_| invalid())?;
        if preview.creation.as_ref().map(|create| create.worksheet.node_path.as_slice()) != Some(&[child][..]) { return Err(invalid()); }
        Ok(Self { source_identity: root.reference_identity(), read_identity: read.lease_identity().ok_or_else(invalid)?, generation, revision, part: preview.part_index, child, closing: false })
    }

    /// 📏 Quotes the existing retained-source reference projection.
    pub fn projection_demand() -> RetirementDemand { RetainedCloneRef::<XlsxSnapshot>::projection_demand::<XmlNode>() }

    /// ⛽ Quotes the fixed index access and issuer checks in addition to projection bookkeeping.
    pub fn projection_work() -> Result<u64, ValueError> { RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(8) }

    /// 🧬 Lends the exact original node to the existing XmlNode retained-clone cursor.
    pub fn project<'a>(&self, source: &'a ArrayOriginalSource, work: u64, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        let invalid = || ValueError::literal(ValueRefusalKind::InvariantViolated, "array original sheetData authority changed");
        if self.closing { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        let result = (|| {
            let read = source.try_authority()?;
            let root = source.try_borrow()?;
            if read.lease_identity() != Some(self.read_identity) || !read.commit_authority_matches(self.generation, self.revision) || root.reference_identity() != self.source_identity || !std::ptr::eq(read.get(), root.get()) { return Err(invalid()); }
            Ok(root)
        })();
        let root = match result { Ok(root) => root, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        root.project_paid(self.child, 8, work, grant, |snapshot| {
            let node = snapshot.xml_parts.get(self.part).and_then(|part| part.document.root.as_ref()).and_then(|root| match root { XmlNode::Element { children, .. } => children.get(self.child), _ => None }).ok_or_else(invalid);
            RetainedWorkOutcome { result: node, work: 8 }
        })
    }

    /// 🛑 Makes later projections inert; the caller separately closes any clone cursor and source.
    pub fn begin_close(&mut self) { self.closing = true; }
}

