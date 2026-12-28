//! 🔗 Lends paid child projections from one original worksheet append candidate.

use super::{RetainedWorksheetAppendProof, XlsxDiff, XlsxSnapshot};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::RetainedCloneRef};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{WorkbookPart, project_store_field, projection_quote};
use semio_s_artifact_stdio_xml::schema::diff::XmlDiff;
use semio_s_artifact_stdio_zip::opc::{OpcRelationship, diff::OpcContentTypeRow};

/// 🧩 Selects one child projection within the structurally proved append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum WorksheetAppendLane {
    Workbook = 0x5841_0001,
    Part,
    Relationship,
    ContentType,
}

impl WorksheetAppendLane {
    /// 📚 Lists the workbook, XML-part and package projections in acquisition order.
    pub const ALL: [Self; 4] = [Self::Workbook, Self::Part, Self::Relationship, Self::ContentType];

    /// 📏 Quotes the selected child access against the existing candidate lease.
    pub fn quote(self) -> Result<(RetirementDemand, u64), ValueError> {
        match self {
            Self::Workbook => projection_quote::<XlsxDiff, XmlDiff>(),
            Self::Part => projection_quote::<XlsxDiff, XlsxXmlPart>(),
            Self::Relationship => projection_quote::<XlsxDiff, OpcRelationship>(),
            Self::ContentType => projection_quote::<XlsxDiff, OpcContentTypeRow>(),
        }
    }
}

/// 🪪 Lends the selected authored child on the candidate's original lease.
pub enum WorksheetAppendProjection<'a> {
    Workbook(RetainedCloneRef<'a, XmlDiff>),
    Part(RetainedCloneRef<'a, XlsxXmlPart>),
    Relationship(RetainedCloneRef<'a, OpcRelationship>),
    ContentType(RetainedCloneRef<'a, OpcContentTypeRow>),
}

impl RetainedWorksheetAppendProof {
    /// 👁 Lends a child within a read-only demand callback.
    pub fn with_quote_lane<R>(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        workbook: &WorkbookPart<'_, XlsxXmlPart>, lane: WorksheetAppendLane,
        quote: impl for<'a> FnOnce(WorksheetAppendProjection<'a>) -> Result<R, ValueError>,
    ) -> Result<R, ValueError> {
        if !self.matches_sources(original, diff, workbook) { return Err(changed()); }
        let discriminator = lane as usize;
        let projection = match lane {
            WorksheetAppendLane::Workbook => WorksheetAppendProjection::Workbook(diff.try_project(discriminator, |source| workbook_document(source).ok_or_else(changed))?),
            WorksheetAppendLane::Part => WorksheetAppendProjection::Part(diff.try_project(discriminator, |source| inserted_part(source).ok_or_else(changed))?),
            WorksheetAppendLane::Relationship => WorksheetAppendProjection::Relationship(diff.try_project(discriminator, |source| relationship(source).ok_or_else(changed))?),
            WorksheetAppendLane::ContentType => WorksheetAppendProjection::ContentType(diff.try_project(discriminator, |source| content_type(source).ok_or_else(changed))?),
        };
        quote(projection)
    }

    /// 🎟 Reissues one paid child for the same validated snapshot, workbook and candidate.
    pub fn project_lane<'a>(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'a, XlsxDiff>,
        workbook: &WorkbookPart<'_, XlsxXmlPart>, lane: WorksheetAppendLane, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(WorksheetAppendProjection<'a>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = if self.matches(original, diff, workbook, effect) {
            match lane {
                WorksheetAppendLane::Workbook => lend(diff, lane, effect, workbook_document, WorksheetAppendProjection::Workbook),
                WorksheetAppendLane::Part => lend(diff, lane, effect, inserted_part, WorksheetAppendProjection::Part),
                WorksheetAppendLane::Relationship => lend(diff, lane, effect, relationship, WorksheetAppendProjection::Relationship),
                WorksheetAppendLane::ContentType => lend(diff, lane, effect, content_type, WorksheetAppendProjection::ContentType),
            }
        } else {
            Err(changed())
        };
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}

fn lend<'a, T: 'a>(
    diff: RetainedCloneRef<'a, XlsxDiff>, lane: WorksheetAppendLane, effect: &mut RetainedAllocationEffect<'_>,
    select: impl FnOnce(&'a XlsxDiff) -> Option<&'a T>,
    project: impl FnOnce(RetainedCloneRef<'a, T>) -> WorksheetAppendProjection<'a>,
) -> Result<Option<(WorksheetAppendProjection<'a>, RetainedCloneProgress)>, ValueError> {
    project_store_field(diff, lane as usize, effect, |candidate| select(candidate).ok_or_else(changed))
        .map(|result| result.map(|(source, receipt)| (project(source), receipt)))
}

fn workbook_document(source: &XlsxDiff) -> Option<&XmlDiff> {
    source.xml_parts.as_ref()?.modified.first()?.patch.document.as_ref()
}

fn inserted_part(source: &XlsxDiff) -> Option<&XlsxXmlPart> {
    source.worksheet_insert_shape().map(|shape| &shape.part.row)
}

fn relationship(source: &XlsxDiff) -> Option<&OpcRelationship> {
    source.worksheet_insert_shape().map(|shape| &shape.relationship.row)
}

fn content_type(source: &XlsxDiff) -> Option<&OpcContentTypeRow> {
    source.worksheet_insert_shape().map(|shape| &shape.override_entry.row)
}

fn changed() -> ValueError { ValueError::invariant("worksheet append child projection source changed") }
