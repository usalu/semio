//! 🧳 Prepares a worksheet name and numeric identity under one original workbook read.

use super::{
    collector::{NameSelection, WorksheetNameCollector},
    WorkbookNameStream,
};
use semio_framework_value::{
    native_decoding::allocate_empty_vec, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome,
    RetainedWorkPoll, RetirementDemand, ValueError,
};
use semio_plugin::retained_command::__job::{
    close_original_source_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext,
};
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::{effect::run_work, OriginalWorksheetRead};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::{
    cell_address::{
        worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityStatus},
        WorkbookRelationshipOwnerCursor, WorkbookSheetIdAllocator, WorksheetAttributeCursor, WorksheetPartCursor, WorksheetRelationshipCursor,
    },
    inventory::PackagePartNames,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    snapshot::{AppendMetadataCursor, AppendMetadataKind, AppendMetadataStep, ContentTypeOverrideCursor, XlsxSnapshot},
    vocabulary::{authored_worksheet_relationship_attributes, WorksheetPartNameAllocator, WorksheetRelationshipAllocator, WorksheetRelationshipChoice, WorksheetRelationshipDialect, WorksheetRelationshipTarget},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;
use std::{mem::size_of, sync::Arc};

const TURN_UNITS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Discover,
    AllocatePath(usize),
    InitializePath(usize),
    Name,
    AllocateIds(usize),
    InitializeIds(usize),
    Id,
    Part,
    RelationshipOwner,
    Relationship,
    NeighbourId,
    NeighbourRelationship,
    AllocateNeighbourPath(usize),
    InitializeNeighbourPath(usize),
    ResolveNeighbourPath,
    NeighbourPart,
    NeighbourOverride,
    Metadata,
    Ready,
    Closed,
}

#[derive(Clone, Copy)]
struct SourceBinding {
    turn: OriginalSourceBinding,
    lease: (usize, u16, u64),
    snapshot: usize,
}

impl SourceBinding {
    fn capture(read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Self, ValueError> {
        read.scratch_issuer(cx)?;
        let lease = read.lease().ok_or_else(|| ValueError::invariant("worksheet slot requires an original Store lease"))?;
        Ok(Self { turn: OriginalSourceBinding::borrow(cx), lease, snapshot: std::ptr::from_ref(read.snapshot()) as usize })
    }

    fn matches(self, other: Self) -> bool {
        self.turn == other.turn && self.lease == other.lease && self.snapshot == other.snapshot
    }
}

/// 🪪 The name stem and free identities proved against the workbook being edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetSlotSeed {
    pub stem: &'static str,
    pub suffix: usize,
    pub sheet_id: u32,
    pub part_ordinal: usize,
    pub relationship_owner: usize,
    pub relationship: WorksheetRelationshipChoice,
}

/// 📍 Physical workbook coordinates and naming inherited from the validated sheets element.
pub struct WorksheetAppendTarget<'a> {
    pub workbook_path: &'a [u8],
    pub workbook_parent: &'a [u8],
    pub relationship_target: WorksheetRelationshipTarget,
    pub relationship_attributes: (&'static str, &'static str),
    pub workbook_part: usize,
    pub sheets_child: usize,
    pub physical_index: usize,
    pub last_sheet_child: Option<usize>,
    pub relationship_index: usize,
    pub part_index: usize,
    pub override_index: usize,
    pub worksheet_count: usize,
    pub view_metadata_edits: usize,
    pub sheets_name: &'a str,
    pub sheets_prefix: &'a str,
    pub namespace: &'a str,
}

/// 🗄️ Owns the metered path and numeric occupancy storage until original-source retirement.
pub struct RetainedWorksheetSlot {
    stage: Stage,
    binding: Option<SourceBinding>,
    settled: bool,
    identity: WorksheetIdentityCursor,
    names: WorkbookNameStream,
    collector: WorksheetNameCollector,
    ids: WorkbookSheetIdAllocator,
    parts: WorksheetPartNameAllocator,
    relationship_owner_cursor: WorkbookRelationshipOwnerCursor,
    relationships: WorksheetRelationshipAllocator,
    neighbour_id: WorksheetAttributeCursor,
    neighbour_relationship: WorksheetRelationshipCursor,
    neighbour_target: RelationshipTargetCursor,
    neighbour_part: WorksheetPartCursor,
    neighbour_override: ContentTypeOverrideCursor,
    metadata: AppendMetadataCursor,
    view_metadata_edits: usize,
    neighbour_path: Option<Vec<u8>>,
    path: Option<Vec<u8>>,
    words: Option<Vec<u64>>,
    suffix: usize,
    sheet_id: u32,
    part_ordinal: usize,
    relationship_owner: usize,
    relationship: Option<WorksheetRelationshipChoice>,
}

impl Drop for RetainedWorksheetSlot {
    fn drop(&mut self) {
        assert!(
            std::thread::panicking() || self.path.is_none() && self.words.is_none() && self.neighbour_path.is_none(),
            "worksheet slot storage needs original retirement"
        );
    }
}

impl RetainedWorksheetSlot {
    /// 🗣️ Captures the session's language before discovering the worksheet names.
    pub fn new(locale: Option<semio_ui_locale::Locale>) -> Result<Self, &'static str> {
        Ok(Self {
            stage: Stage::Discover,
            binding: None,
            settled: true,
            identity: WorksheetIdentityCursor::default(),
            names: WorkbookNameStream::default(),
            collector: WorksheetNameCollector::new(super::name_language(locale)?),
            ids: WorkbookSheetIdAllocator::default(),
            parts: WorksheetPartNameAllocator::default(),
            relationship_owner_cursor: WorkbookRelationshipOwnerCursor::default(),
            relationships: WorksheetRelationshipAllocator::default(),
            neighbour_id: WorksheetAttributeCursor::new(true),
            neighbour_relationship: WorksheetRelationshipCursor::default(),
            neighbour_target: RelationshipTargetCursor::default(),
            neighbour_part: WorksheetPartCursor::exact(),
            neighbour_override: ContentTypeOverrideCursor::default(),
            metadata: AppendMetadataCursor::default(),
            view_metadata_edits: 0,
            neighbour_path: None,
            path: None,
            words: None,
            suffix: 0,
            sheet_id: 0,
            part_ordinal: 0,
            relationship_owner: 0,
            relationship: None,
        })
    }

    fn quote(&self, units: usize) -> Result<(RetirementDemand, usize), ValueError> {
        let header = size_of::<Stage>() + size_of::<Option<SourceBinding>>() + size_of::<bool>();
        let (copy, capacity_bytes, work) = match self.stage {
            Stage::Discover => (size_of::<WorksheetIdentityCursor>() + units, 0, units),
            Stage::AllocatePath(count) => (size_of::<Option<Vec<u8>>>(), count, 1),
            Stage::InitializePath(count) => {
                let work = units.min(count - self.path.as_ref().map_or(0, Vec::len));
                (size_of::<usize>() + work, 0, work)
            }
            Stage::Name => (size_of::<WorkbookNameStream>() + size_of::<WorksheetNameCollector>() + size_of::<usize>(), 0, units),
            Stage::AllocateIds(count) => (size_of::<Option<Vec<u64>>>(), word_bytes(count)?, 1),
            Stage::InitializeIds(count) => {
                let work = units.min(count - self.words.as_ref().map_or(0, Vec::len));
                (size_of::<usize>() + word_bytes(work)?, 0, work)
            }
            Stage::Id => (size_of::<WorkbookSheetIdAllocator>() + size_of::<u32>() + word_bytes(units)?, 0, units),
            Stage::Part => (size_of::<WorksheetPartNameAllocator>() + size_of::<usize>() + word_bytes(units)?, 0, units),
            Stage::RelationshipOwner => (size_of::<WorkbookRelationshipOwnerCursor>() + size_of::<usize>(), 0, units),
            Stage::Relationship => (
                size_of::<WorksheetRelationshipAllocator>() + size_of::<Option<WorksheetRelationshipChoice>>() + word_bytes(units)?,
                0,
                units,
            ),
            Stage::NeighbourId => (size_of::<WorksheetAttributeCursor>(), 0, units),
            Stage::NeighbourRelationship => (size_of::<WorksheetRelationshipCursor>(), 0, units),
            Stage::AllocateNeighbourPath(count) => (size_of::<Option<Vec<u8>>>(), count, 1),
            Stage::InitializeNeighbourPath(count) => {
                let work = units.min(count - self.neighbour_path.as_ref().map_or(0, Vec::len));
                (size_of::<usize>() + work, 0, work)
            }
            Stage::ResolveNeighbourPath => (size_of::<RelationshipTargetCursor>() + units, 0, units),
            Stage::NeighbourPart => (size_of::<WorksheetPartCursor>(), 0, units),
            Stage::NeighbourOverride => (size_of::<ContentTypeOverrideCursor>(), 0, units),
            Stage::Metadata => (size_of::<AppendMetadataCursor>() + size_of::<usize>(), 0, units),
            Stage::Ready | Stage::Closed => return Ok((RetirementDemand::default(), 0)),
        };
        Ok((RetirementDemand { copy_bytes: header + copy, capacity_bytes, depth: 1, ..Default::default() }, work))
    }

    /// 📏 Quotes the current resumable worksheet slot action for one available turn.
    pub fn demand(&self, maximum_work: usize) -> Result<RetirementDemand, ValueError> {
        if maximum_work == 0 {
            return Ok(RetirementDemand::default());
        }
        self.quote(maximum_work.min(TURN_UNITS)).map(|(demand, _)| demand)
    }

    /// ⏭️ Advances workbook discovery, localized naming and ID allocation on the same live read.
    pub fn advance(
        &mut self,
        read: &OriginalWorksheetRead,
        owner: &Arc<XlsxSnapshot>,
        generation: u64,
        revision: [u8; 32],
        cx: &mut StepContext<'_>,
    ) -> Result<Option<WorksheetSlotSeed>, OriginalTurnFailure> {
        if !self.settled || self.stage == Stage::Closed || !read.matches(generation, revision, owner) {
            return Err(ValueError::invariant("worksheet slot source or turn changed").into());
        }
        let binding = SourceBinding::capture(read, cx)?;
        if self.binding.is_some_and(|bound| !bound.matches(binding)) {
            return Err(ValueError::invariant("worksheet slot requires its initiating Store read").into());
        }
        if self.stage == Stage::Ready {
            return Ok(Some(self.seed()));
        }
        let units = (cx.fuel_remaining().min(TURN_UNITS as u64) as usize).min(cx.retained_grant().maximum_items);
        if units == 0 {
            return Ok(None);
        }
        let mut units = units;
        let (demand, work) = loop {
            let quote = self.quote(units)?;
            if units == 1 || cx.retained_work_can_enter(quote.0) {
                break quote;
            }
            units = (units / 2).max(1);
        };
        if run_work(cx, demand, |effect| {
            let result = (|| {
                if !effect.performed(work as u64)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                self.settled = false;
                self.binding = Some(binding);
                let mut progress = RetainedCloneProgress { copied_items: work, copied_bytes: demand.copy_bytes, ..Default::default() };
                let result = self.step(read.snapshot(), generation, revision, work, effect);
                progress.retained_capacity_bytes = effect.actual().unwrap_or(0);
                result.map_err(|error| error.with_retained_progress(progress))?;
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })? {
            self.settled = true;
        }
        Ok((self.stage == Stage::Ready && self.settled).then(|| self.seed()))
    }

    fn seed(&self) -> WorksheetSlotSeed {
        WorksheetSlotSeed {
            stem: self.collector.stem(),
            suffix: self.suffix,
            sheet_id: self.sheet_id,
            part_ordinal: self.part_ordinal,
            relationship_owner: self.relationship_owner,
            relationship: self.relationship.expect("ready worksheet relationship"),
        }
    }

    fn step(
        &mut self,
        snapshot: &XlsxSnapshot,
        generation: u64,
        revision: [u8; 32],
        work: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(), ValueError> {
        self.stage = match self.stage {
            Stage::Discover => {
                let path = self.path.as_deref_mut().unwrap_or(&mut []);
                let (_, status) = self.identity.advance_workbook_sheets(snapshot, path, work).map_err(ValueError::invariant)?;
                match status {
                    WorksheetIdentityStatus::Progress | WorksheetIdentityStatus::NeedBudget(_) => Stage::Discover,
                    WorksheetIdentityStatus::NeedWorkbookBytes(count) if count > 0 && self.path.is_none() => Stage::AllocatePath(count),
                    WorksheetIdentityStatus::Complete => Stage::RelationshipOwner,
                    _ => return Err(ValueError::invariant("worksheet slot workbook discovery requested unexpected storage")),
                }
            }
            Stage::AllocatePath(count) => {
                self.path = Some(allocate_empty_vec::<u8>(count, effect.actual())?);
                Stage::InitializePath(count)
            }
            Stage::InitializePath(count) => {
                let path = self.path.as_mut().ok_or_else(missing_storage)?;
                extend_zeros(path, count, work)?;
                if path.len() == count {
                    Stage::Discover
                } else {
                    Stage::InitializePath(count)
                }
            }
            Stage::Name => {
                let (root, sheets, namespace) = self.identity.workbook_sheets_source(snapshot).map_err(ValueError::invariant)?;
                let mut stream = self.names.turn(root, sheets, namespace, generation, revision);
                let (_, selection) = self.collector.advance(&mut stream, work).map_err(ValueError::invariant)?;
                match selection {
                    NameSelection::Pending => Stage::Name,
                    NameSelection::Complete(suffix) => {
                        self.suffix = suffix;
                        let ids = WorkbookSheetIdAllocator::required_words(sheets).map_err(ValueError::invariant)?;
                        let parts = WorksheetPartNameAllocator::required_words(PackagePartNames::new(snapshot).count())
                            .map_err(ValueError::invariant)?;
                        let edges = snapshot.opc.relationships.as_rows().get(self.relationship_owner).ok_or_else(missing_storage)?;
                        let relationships = WorksheetRelationshipAllocator::required_words(edges.1.len()).map_err(ValueError::invariant)?;
                        Stage::AllocateIds(ids.max(parts).max(relationships))
                    }
                    NameSelection::Cancelled => return Err(ValueError::invariant("worksheet slot naming was cancelled")),
                }
            }
            Stage::AllocateIds(count) => {
                self.words = Some(allocate_empty_vec::<u64>(count, effect.actual())?);
                Stage::InitializeIds(count)
            }
            Stage::InitializeIds(count) => {
                let words = self.words.as_mut().ok_or_else(missing_storage)?;
                extend_zeros(words, count, work)?;
                if words.len() == count {
                    Stage::Id
                } else {
                    Stage::InitializeIds(count)
                }
            }
            Stage::Id => {
                let (root, sheets, namespace) = self.identity.workbook_sheets_source(snapshot).map_err(ValueError::invariant)?;
                let required = WorkbookSheetIdAllocator::required_words(sheets).map_err(ValueError::invariant)?;
                let words = self.words.as_deref_mut().and_then(|words| words.get_mut(..required)).ok_or_else(missing_storage)?;
                let (_, id) = self.ids.advance(root, sheets, namespace, words, work).map_err(ValueError::invariant)?;
                if let Some(id) = id {
                    self.sheet_id = id;
                    Stage::Part
                } else {
                    Stage::Id
                }
            }
            Stage::Part => {
                let path = self
                    .identity
                    .workbook_path(self.path.as_deref().ok_or_else(missing_storage)?)
                    .ok_or_else(|| ValueError::invariant("worksheet slot workbook path missing"))?;
                let names = PackagePartNames::new(snapshot);
                let count = names.count();
                let required = WorksheetPartNameAllocator::required_words(count).map_err(ValueError::invariant)?;
                let words = self.words.as_deref_mut().and_then(|words| words.get_mut(..required)).ok_or_else(missing_storage)?;
                let (_, ordinal) = self.parts.advance(path, count, |index| names.get(index), words, work).map_err(ValueError::invariant)?;
                if let Some(ordinal) = ordinal {
                    self.part_ordinal = ordinal;
                    Stage::Relationship
                } else {
                    Stage::Part
                }
            }
            Stage::RelationshipOwner => {
                let path = self
                    .identity
                    .workbook_path(self.path.as_deref().ok_or_else(missing_storage)?)
                    .ok_or_else(|| ValueError::invariant("worksheet slot workbook path missing"))?;
                let (_, complete) = self.relationship_owner_cursor.advance(&snapshot.opc, path, work);
                if complete {
                    self.relationship_owner = self
                        .relationship_owner_cursor
                        .index()
                        .ok_or_else(|| ValueError::invariant("worksheet slot workbook relationships are missing"))?;
                    Stage::Name
                } else {
                    Stage::RelationshipOwner
                }
            }
            Stage::Relationship => {
                let (_, _, namespace) = self.identity.workbook_sheets_source(snapshot).map_err(ValueError::invariant)?;
                let (_, edges) = snapshot.opc.relationships.as_rows().get(self.relationship_owner).ok_or_else(missing_storage)?;
                let count = edges.len();
                let required = WorksheetRelationshipAllocator::required_words(count).map_err(ValueError::invariant)?;
                let words = self.words.as_deref_mut().and_then(|words| words.get_mut(..required)).ok_or_else(missing_storage)?;
                let (_, choice) = self
                    .relationships
                    .advance(
                        count,
                        |index| edges.get(index).map(|edge| (edge.id.as_str(), edge.rel_type.as_str())),
                        WorksheetRelationshipDialect::from_workbook(namespace),
                        words,
                        work,
                    )
                    .map_err(ValueError::invariant)?;
                if let Some(choice) = choice {
                    self.relationship = Some(choice);
                    Stage::NeighbourId
                } else {
                    Stage::Relationship
                }
            }
            Stage::NeighbourId => {
                if let Some(ancestors) = self.last_sheet_ancestors(snapshot)? {
                    let (_, done) = self.neighbour_id.advance(&ancestors, work).map_err(ValueError::invariant)?;
                    if !done {
                        Stage::NeighbourId
                    } else if self.neighbour_id.value(ancestors[2]).is_some() {
                        Stage::NeighbourRelationship
                    } else {
                        Stage::Metadata
                    }
                } else {
                    Stage::Metadata
                }
            }
            Stage::NeighbourRelationship => {
                let [_, _, sheet] = self.last_sheet_ancestors(snapshot)?.ok_or_else(missing_storage)?;
                let id = self.neighbour_id.value(sheet).ok_or_else(missing_storage)?;
                let path = self.identity.workbook_path(self.path.as_deref().ok_or_else(missing_storage)?)
                    .ok_or_else(missing_storage)?;
                let (_, done) = self.neighbour_relationship.advance(&snapshot.opc, path, id, work);
                if !done {
                    Stage::NeighbourRelationship
                } else if let Some(target) = self.neighbour_relationship.target(&snapshot.opc) {
                    let bytes = RelationshipTargetCursor::required_capacity(path, target);
                    if bytes == 0 { Stage::ResolveNeighbourPath } else { Stage::AllocateNeighbourPath(bytes) }
                } else {
                    Stage::Metadata
                }
            }
            Stage::AllocateNeighbourPath(count) => {
                self.neighbour_path = Some(allocate_empty_vec::<u8>(count, effect.actual())?);
                Stage::InitializeNeighbourPath(count)
            }
            Stage::InitializeNeighbourPath(count) => {
                let path = self.neighbour_path.as_mut().ok_or_else(missing_storage)?;
                extend_zeros(path, count, work)?;
                if path.len() == count { Stage::ResolveNeighbourPath } else { Stage::InitializeNeighbourPath(count) }
            }
            Stage::ResolveNeighbourPath => {
                let owner = self.identity.workbook_path(self.path.as_deref().ok_or_else(missing_storage)?)
                    .ok_or_else(missing_storage)?;
                let target = self.neighbour_relationship.target(&snapshot.opc).ok_or_else(missing_storage)?;
                let output = self.neighbour_path.as_deref_mut().unwrap_or(&mut []);
                let mut remaining = work;
                if self.neighbour_target.advance(owner, target, output, &mut remaining) {
                    Stage::NeighbourPart
                } else {
                    Stage::ResolveNeighbourPath
                }
            }
            Stage::NeighbourPart => {
                let output = self.neighbour_path.as_deref().unwrap_or(&[]);
                let bounds = self.neighbour_target.result_range(output.len()).ok_or_else(missing_storage)?;
                let (_, done) = self.neighbour_part.advance(snapshot, &output[bounds], work);
                if done { Stage::NeighbourOverride } else { Stage::NeighbourPart }
            }
            Stage::NeighbourOverride => {
                let output = self.neighbour_path.as_deref().unwrap_or(&[]);
                let bounds = self.neighbour_target.result_range(output.len()).ok_or_else(missing_storage)?;
                let (_, done) = self.neighbour_override.advance(&snapshot.opc, &output[bounds], work);
                if done { Stage::Metadata } else { Stage::NeighbourOverride }
            }
            Stage::Metadata => {
                let (root, _, namespace) = self.identity.workbook_sheets_source(snapshot).map_err(ValueError::invariant)?;
                let count = self.collector.worksheet_count().ok_or_else(missing_storage)?;
                match self.metadata.advance(root, namespace, count, work).map_err(ValueError::invariant)?.1 {
                    AppendMetadataStep::Complete => Stage::Ready,
                    AppendMetadataStep::Field { kind: AppendMetadataKind::ActiveTab | AppendMetadataKind::FirstSheet, value, .. } if value >= count => {
                        value.checked_add(1).ok_or_else(|| ValueError::invariant("workbook sheet index overflow"))?;
                        self.view_metadata_edits = self.view_metadata_edits.checked_add(1)
                            .ok_or_else(|| ValueError::invariant("worksheet append metadata count overflow"))?;
                        Stage::Metadata
                    }
                    AppendMetadataStep::Field { .. } | AppendMetadataStep::Pending => Stage::Metadata,
                }
            }
            Stage::Ready | Stage::Closed => return Err(ValueError::invariant("worksheet slot was already finished")),
        };
        Ok(())
    }

    fn last_sheet_ancestors<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<Option<[&'a XmlNode; 3]>, ValueError> {
        let Some(index) = self.names.last_sheet_child else { return Ok(None) };
        let (root, sheets, _) = self.identity.workbook_sheets_source(snapshot).map_err(ValueError::invariant)?;
        let XmlNode::Element { children, .. } = sheets else { return Err(missing_storage()) };
        let sheet = children.get(index).ok_or_else(missing_storage)?;
        Ok(Some([root, sheets, sheet]))
    }

    /// 🔗 Borrows the append location from the completed initiating Store read.
    pub fn append_target<'a>(&'a self, read: &'a OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<WorksheetAppendTarget<'a>, ValueError> {
        let binding = SourceBinding::capture(read, cx)?;
        if self.stage != Stage::Ready || !self.settled || !self.binding.is_some_and(|bound| bound.matches(binding)) || !read.current() {
            return Err(ValueError::invariant("worksheet append requires its completed initiating Store read"));
        }
        let workbook_path = self.identity
            .workbook_path(self.path.as_deref().ok_or_else(missing_storage)?)
            .ok_or_else(|| ValueError::invariant("worksheet slot workbook path missing"))?;
        let workbook_parent = self.parts.parent_end().and_then(|end| workbook_path.get(..end))
            .ok_or_else(|| ValueError::invariant("worksheet package parent is missing"))?;
        let relationship_target = self.parts.relationship_target()
            .ok_or_else(|| ValueError::invariant("worksheet relative target is missing"))?;
        let (workbook_part, sheets_child) = self.identity.workbook_sheets_indices()
            .ok_or_else(|| ValueError::invariant("worksheet slot workbook coordinates missing"))?;
        let (_, sheets, namespace) = self.identity.workbook_sheets_source(read.snapshot()).map_err(ValueError::invariant)?;
        let XmlNode::Element { name, children, .. } = sheets else {
            return Err(ValueError::invariant("worksheet slot sheets element missing"));
        };
        let sheets_prefix = self.identity.workbook_sheets_prefix(read.snapshot()).map_err(ValueError::invariant)?;
        let relationship_attributes = authored_worksheet_relationship_attributes(name);
        let relationships = &read.snapshot().opc.relationships.as_rows().get(self.relationship_owner)
            .ok_or_else(missing_storage)?.1;
        let relationship_index = self.neighbour_relationship.relationship_index().map_or_else(|| relationships.len(), |index| index + 1);
        let part_index = self.neighbour_part.part_index().map_or_else(|| read.snapshot().xml_parts.len(), |index| index + 1);
        let override_index = self.neighbour_override.index()
            .map_or_else(|| read.snapshot().opc.content_types.overrides.len(), |index| index + 1);
        let worksheet_count = self.collector.worksheet_count().ok_or_else(missing_storage)?;
        Ok(WorksheetAppendTarget {
            workbook_path, workbook_parent, relationship_target, relationship_attributes, workbook_part, sheets_child, physical_index: children.len(), relationship_index, part_index, override_index,
            worksheet_count, view_metadata_edits: self.view_metadata_edits,
            last_sheet_child: self.names.last_sheet_child, sheets_name: name, sheets_prefix, namespace,
        })
    }

    /// 📉 Quotes retirement of one real backing allocation.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        let release_bytes =
            if let Some(words) = &self.words {
                word_bytes(words.capacity())?
            } else {
                self.neighbour_path.as_ref().or(self.path.as_ref()).map_or(0, Vec::capacity)
            };
        if release_bytes == 0 {
            return Ok(RetirementDemand::default());
        }
        Ok(RetirementDemand {
            copy_bytes: size_of::<Stage>() + size_of::<Option<Vec<u64>>>(),
            release_bytes,
            depth: 1,
            ..Default::default()
        })
    }

    /// ♻️ Returns the numeric and path allocations even when the workbook changed after the command started.
    pub fn close_step(
        &mut self,
        read: &OriginalWorksheetRead,
        cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = self.close_demand()?;
        if demand.depth == 0 {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        }
        let binding = SourceBinding::capture(read, cx)?;
        if !cx.original_retirement_active() || !self.binding.is_some_and(|bound| bound.matches(binding)) {
            return Err(ValueError::invariant("worksheet slot retirement requires its initiating Store read").into());
        }
        close_original_source_effect_step(cx, demand, |effect| {
            let result = (|| -> Result<RetainedCloneStep, ValueError> {
                if !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if self.words.is_some() {
                    drop(self.words.take());
                } else if self.neighbour_path.is_some() {
                    drop(self.neighbour_path.take());
                } else {
                    drop(self.path.take());
                }
                self.stage = Stage::Closed;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1,
                    copied_bytes: demand.copy_bytes,
                    released_bytes: demand.release_bytes,
                    ..Default::default()
                }))
            })();
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        })
    }
}

fn word_bytes(count: usize) -> Result<usize, ValueError> {
    count.checked_mul(size_of::<u64>()).ok_or_else(|| ValueError::invariant("worksheet slot occupancy storage overflow"))
}

fn extend_zeros<T: Copy + Default>(buffer: &mut Vec<T>, count: usize, work: usize) -> Result<(), ValueError> {
    let end = buffer.len().saturating_add(work).min(count);
    if end > buffer.capacity() {
        return Err(missing_storage());
    }
    buffer.resize(end, T::default());
    Ok(())
}

fn missing_storage() -> ValueError {
    ValueError::invariant("worksheet slot has no admitted backing")
}
