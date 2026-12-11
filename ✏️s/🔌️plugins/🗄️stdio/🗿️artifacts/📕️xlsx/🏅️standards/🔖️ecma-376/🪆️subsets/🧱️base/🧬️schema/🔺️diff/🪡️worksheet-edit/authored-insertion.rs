//! 🔎 Validates the exact worksheet portion that the indexed edit can apply.
use super::{candidate_slot::WorksheetCandidateAllocation, indexed_insertion::WorksheetIndexedEdit};
use super::sparse_swap::{WorksheetChildrenStorage, WorksheetChildrenTarget, project_worksheet_parent, worksheet_parent_demand, worksheet_parent_work_demand};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildrenDiff as RetainedXmlChildrenDiff, XmlDiff as RetainedXmlDiff, XmlNodeDiff as RetainedXmlNodeDiff}, snapshot::XmlNode};
use semio_s_artifact_stdio_xml::schema::diff::retained_children_clone::{RetainedXmlCaptureContext, RetainedXmlCaptureProducer, RetainedXmlChildrenClone};
use semio_s_artifact_stdio_xml::schema::diff::retained_children_source::RetainedXmlChildrenSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalEffectAuthority, OriginalEffectReply, OriginalSourceTurnIssuerIdentity, RetainedCloneRef, RetainedOwnedProjectionAdmission, retained_clone_grant_admits}};
use semio_framework_value_edit::{IndexedEditKind,IndexedEditStep};
use semio_s_artifact_stdio_xlsx_base_vocabulary::revision::{WorksheetChildInsertion,WorksheetChildRemoval};

/// 📎 Extends physical worksheet access with the corresponding OPC identifier.
pub trait WorksheetPartStorage: WorksheetChildrenStorage {
    fn worksheet_part_count(&self) -> usize;
    fn worksheet_path(&self, part: usize) -> Option<&str>;
}

/// 📖 Exposes only the indexed XML modification’s identifier and pure document patch.
pub trait WorksheetPatchStorage {
    fn worksheet_modification_path(&self, modification: usize) -> Option<&str>;
    fn worksheet_modification_document(&self, modification: usize) -> Option<&RetainedXmlDiff>;
}

type SourceIdentity = (u64, usize, usize, usize);

/// 📍 Holds the matched parent, authored XML and physical coordinate for indexed staging.
pub struct BoundWorksheetEdit<'snapshot, 'diff> {
    pub parent: RetainedCloneRef<'snapshot, XmlNode>,
    pub node: RetainedCloneRef<'diff, XmlNode>,
    pub kind: IndexedEditKind,
    pub target: WorksheetChildrenTarget,
    pub index: usize,
    pub(crate) issuer: OriginalSourceTurnIssuerIdentity,
    pub progress: RetainedCloneProgress,
}

impl BoundWorksheetEdit<'_, '_> {
    /// 🪢 Lends the exact parent and current Store turn to the native capture producer.
    pub fn capture_context(&self, effect: &RetainedAllocationEffect<'_>) -> Result<RetainedXmlCaptureContext<'_>, ValueError> {
        let turn = effect.work_source_turn().ok_or_else(part_changed)?;
        if turn.issuer() != self.issuer { return Err(part_changed()); }
        Ok(RetainedXmlCaptureContext { parent: self.parent, turn })
    }

    /// 📏 Quotes the native retained alias to this exact parent’s children.
    pub fn children_alias_demand(
        &self, source: &RetainedXmlChildrenSource, alias: &RetainedOwnedProjectionAdmission<Vec<XmlNode>>,
    ) -> Result<RetirementDemand, ValueError> {
        source.demand(self.parent, alias)
    }

    pub fn children_alias_work(
        &self, source: &RetainedXmlChildrenSource, alias: &RetainedOwnedProjectionAdmission<Vec<XmlNode>>,
    ) -> Result<u64, ValueError> {
        source.work_demand(self.parent, alias)
    }

    /// 📥 Admits the native child alias using the bound parent and original XML witness.
    pub fn admit_children_alias(
        &self, source: &RetainedXmlChildrenSource, alias: &mut RetainedOwnedProjectionAdmission<Vec<XmlNode>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), self.children_alias_demand(source, alias)?)
                || effect.remaining_work_units()? < self.children_alias_work(source, alias)?
            {
                return Ok(None);
            }
            let mut answer = None;
            let completion = source.admit_into(self.parent, alias, effect, OriginalEffectReply::borrow(&mut answer)?)?;
            drop(completion);
            match answer.ok_or_else(|| ValueError::invariant("worksheet child alias admission left its synchronous reply pending"))?? {
                RetainedCloneStep::Complete(progress) => Ok(Some(progress)),
                RetainedCloneStep::Progress(progress) => Err(
                    ValueError::invariant("worksheet child alias admission lost its original grant").with_retained_progress(progress)
                ),
            }
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

/// 🧩 The structural operation and whether it also changes the following original cell.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WorksheetEditShape {
    pub kind: IndexedEditKind,
    pub successor_anchor: bool,
}

/// 🧭 Finds the unique original physical part for an authored row without building a path index.
pub struct WorksheetPartLookup {
    snapshot: SourceIdentity,
    diff: SourceIdentity,
    issuer: OriginalSourceTurnIssuerIdentity,
    modification: usize,
    part: usize,
    position: PartPathPosition,
    found: Option<usize>,
    finished: bool,
}

impl WorksheetPartLookup {
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Binds the exact Store snapshot and authored modification for lookup.
    pub fn receive<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>, modification: usize,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            if output.is_some() || diff.get().worksheet_modification_path(modification).is_none() { return Err(part_changed()); }
            let issuer = effect.work_source_turn().ok_or_else(part_changed)?.issuer();
            if !effect.performed(1)? { return Ok(None); }
            *output = Some(Self {
                snapshot: snapshot.reference_identity(), diff: diff.reference_identity(), issuer,
                modification, part: 0, position: PartPathPosition::Length, found: None, finished: false,
            });
            Ok(Some(part_progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the search cursor update or transfer of the finished part binding.
    pub fn demand(&self) -> RetirementDemand {
        let copy_bytes = if self.finished { 0 } else {
            std::mem::size_of::<Option<WorksheetPartBinding>>() + std::mem::size_of::<PartPathPosition>()
                + std::mem::size_of::<Option<usize>>() + std::mem::size_of::<usize>() + std::mem::size_of::<bool>()
        };
        RetirementDemand { copy_bytes, depth: usize::from(!self.finished), ..Default::default() }
    }

    /// ⏭ Checks one path boundary or byte and returns the binding only after checking all physical parts.
    pub fn advance<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &mut self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        output: &mut Option<WorksheetPartBinding>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if self.finished { return Ok(None); }
            let demand = self.demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            if self.snapshot != snapshot.reference_identity() || self.diff != diff.reference_identity()
                || effect.work_source_turn().ok_or_else(part_changed)?.issuer() != self.issuer || output.is_some()
            {
                return Err(part_changed());
            }
            if !effect.performed(1)? { return Ok(None); }
            if self.part == snapshot.get().worksheet_part_count() {
                let part = self.found.ok_or_else(part_changed)?;
                *output = Some(WorksheetPartBinding { snapshot: self.snapshot, diff: self.diff, issuer: self.issuer,
                    part, modification: self.modification, position: PartPathPosition::Matched });
                self.finished = true;
                return Ok(Some(part_progress(demand)));
            }
            let original = snapshot.get().worksheet_path(self.part).ok_or_else(part_changed)?;
            let authored = diff.get().worksheet_modification_path(self.modification).ok_or_else(part_changed)?;
            match self.position.compare(original, authored) {
                Some(PartPathPosition::Matched) if self.found.is_some() => return Err(ValueError::invariant("worksheet diff part has duplicate original paths")),
                Some(PartPathPosition::Matched) => {
                    self.found = Some(self.part);
                    self.part += 1;
                    self.position = PartPathPosition::Length;
                }
                Some(position) => self.position = position,
                None => {
                    self.part += 1;
                    self.position = PartPathPosition::Length;
                }
            }
            Ok(Some(part_progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

/// 🪪 Binds two original sources and compares their selected part paths one byte per turn.
pub struct WorksheetPartBinding {
    snapshot: SourceIdentity,
    diff: SourceIdentity,
    issuer: OriginalSourceTurnIssuerIdentity,
    part: usize,
    modification: usize,
    position: PartPathPosition,
}

/// 🧭 Position in the bounded comparison of the two UTF-8 part identifiers.
#[derive(Clone, Copy)]
pub enum PartPathPosition { Length, Byte(usize), Matched }

impl PartPathPosition {
    /// 🔎 Compares one byte or fixed boundary of the exact part identifiers.
    pub fn next(self, original: &str, authored: &str) -> Result<Self, ValueError> {
        self.compare(original, authored).ok_or_else(part_changed)
    }

    fn compare(self, original: &str, authored: &str) -> Option<Self> {
        match self {
            Self::Length if original.len() == authored.len() => Some(Self::Byte(0)),
            Self::Byte(index) if index == original.len() && index == authored.len() => Some(Self::Matched),
            Self::Byte(index) if original.as_bytes().get(index).is_some_and(|byte| Some(byte) == authored.as_bytes().get(index)) =>
                Some(Self::Byte(index + 1)),
            _ => None,
        }
    }
}

impl WorksheetPartBinding {
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Captures the actual Store sources before any part-path comparison.
    pub fn receive<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>, part: usize, modification: usize,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            let issuer = effect.work_source_turn().ok_or_else(part_changed)?.issuer();
            if output.is_some() || snapshot.get().worksheet_path(part).is_none() || diff.get().worksheet_modification_path(modification).is_none() {
                return Err(part_changed());
            }
            if !effect.performed(1)? { return Ok(None); }
            *output = Some(Self { snapshot: snapshot.reference_identity(), diff: diff.reference_identity(), issuer, part, modification, position: PartPathPosition::Length });
            Ok(Some(part_progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    pub fn advance_demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<PartPathPosition>(), depth: 1, ..Default::default() }
    }

    /// ⏭ Compares the selected input parts without cloning strings or scanning a vector.
    pub fn advance<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &mut self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.advance_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            if !self.matches(snapshot, diff, effect)? { return Err(part_changed()); }
            if self.is_matched() { return Ok(None); }
            let original = snapshot.get().worksheet_path(self.part).ok_or_else(part_changed)?;
            let authored = diff.get().worksheet_modification_path(self.modification).ok_or_else(part_changed)?;
            let next = self.position.next(original, authored)?;
            if !effect.performed(1)? { return Ok(None); }
            self.position = next;
            Ok(Some(part_progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes bounded classification of the edit in the matched worksheet part.
    pub fn edit_shape_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:std::mem::size_of::<Option<WorksheetEditShape>>(),depth:1,..Default::default()}
    }

    /// ⛽ Quotes original part authentication and fixed-depth worksheet delta inspection.
    pub const fn edit_shape_work()->u64{2*validation_work()+1}

    /// 🎟️ Selects one structural edit, optionally paired with its successor attribute change.
    pub fn project_edit_shape<S:WorksheetPartStorage,D:WorksheetPatchStorage>(
        &self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<(WorksheetEditShape,RetainedCloneProgress)>>{
        let before=effect.performed_work();
        let result=(||{
            let demand=Self::edit_shape_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::edit_shape_work()
                ||!effect.performed(1)?{return Ok(None);}
            if !self.is_matched()||!self.matches(snapshot,diff,effect)?{return Err(part_changed());}
            if !effect.performed(Self::edit_shape_work()-1)?{return Ok(None);}
            let root=snapshot.get().worksheet_root(self.part).ok_or_else(part_changed)?;
            let document=diff.get().worksheet_modification_document(self.modification).ok_or_else(part_changed)?;
            let(_,sheet,rows)=worksheet_delta(Some(root),document)?;
            let(delta,children)=if sheet.modified.is_empty(){(sheet,rows)}else{
                let(_,delta,cells)=descend(sheet,rows)?;
                (delta,cells)
            };
            let replacement=replacement_shape::replacement_edit(delta).is_ok();
            let successor_anchor=!delta.modified.is_empty()&&!replacement;
            let kind=if replacement {
                replacement_shape::discover_cell_replacement(root,document)?;
                IndexedEditKind::Modified
            }else if successor_anchor {
                match compound_anchor::discover_successor_anchor(root,document)?.action {
                    compound_anchor::CompoundWorksheetCellAction::Insert{..}=>IndexedEditKind::Added,
                    compound_anchor::CompoundWorksheetCellAction::Remove{..}=>IndexedEditKind::Removed,
                }
            }else if delta.removed.is_empty(){addition(delta,children.len())?;IndexedEditKind::Added}
                else{removal(delta,children)?;IndexedEditKind::Removed};
            Ok(Some((WorksheetEditShape{kind,successor_anchor},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📏 Quotes both original projections plus the authored insertion reply.
    pub fn insertion_demand<S, D>() -> RetirementDemand {
        let mut demand = source_demand();
        demand.copy_bytes += Self::part_projection_bytes::<S, D>();
        demand
    }

    /// ⛽ Quotes original ownership validation and the three retained projections.
    pub fn insertion_work<S, D>() -> Result<u64, ValueError> {
        source_work()?.checked_add(Self::part_projection_work::<S, D>()?).ok_or_else(part_changed)
    }

    /// 🪢 Projects only from the two bound sources after their exact part paths match.
    pub fn project_insertion<'a,S:WorksheetPartStorage,D:WorksheetPatchStorage>(
        &self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'a,D>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,WorksheetChildInsertion,RetainedCloneProgress)>>{
        self.project_bound_worksheet(snapshot,diff,Self::insertion_demand::<S,D>(),Self::insertion_work::<S,D>(),effect,project)
    }

    /// 📏 Quotes the matched worksheet and original removed-node projections.
    pub fn removal_demand<S,D>()->RetirementDemand{
        let mut demand=removal_source_demand();
        demand.copy_bytes+=Self::part_projection_bytes::<S,D>();
        demand
    }

    /// ⛽ Quotes original ownership validation and the three removal projections.
    pub fn removal_work<S,D>()->Result<u64,ValueError>{
        removal_source_work()?.checked_add(Self::part_projection_work::<S,D>()?).ok_or_else(part_changed)
    }

    /// 🔒 Projects the removed child from the matched original worksheet part.
    pub fn project_removal<'a,S:WorksheetPartStorage,D:WorksheetPatchStorage>(
        &self,snapshot:RetainedCloneRef<'a,S>,diff:RetainedCloneRef<'_,D>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,WorksheetChildRemoval,RetainedCloneProgress)>>{
        self.project_bound_worksheet(snapshot,diff,Self::removal_demand::<S,D>(),Self::removal_work::<S,D>(),effect,project_removal)
    }

    fn project_bound_worksheet<'snapshot,'diff,'child,S:WorksheetPartStorage,D:WorksheetPatchStorage,Site>(
        &self,snapshot:RetainedCloneRef<'snapshot,S>,diff:RetainedCloneRef<'diff,D>,demand:RetirementDemand,
        work:Result<u64,ValueError>,effect:&mut RetainedAllocationEffect<'_>,
        project:impl FnOnce(RetainedCloneRef<'snapshot,XmlNode>,RetainedCloneRef<'diff,RetainedXmlDiff>,&mut RetainedAllocationEffect<'_>)
            -> RetainedWorkOutcome<Option<(RetainedCloneRef<'child,XmlNode>,Site,RetainedCloneProgress)>>,
    )->RetainedWorkOutcome<Option<(RetainedCloneRef<'child,XmlNode>,Site,RetainedCloneProgress)>>{
        let before=effect.performed_work();
        let result=(||{
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work?||!effect.performed(1)?{
                return Ok(None);
            }
            if !self.is_matched()||!self.matches(snapshot,diff,effect)?{return Err(part_changed());}
            if snapshot.get().worksheet_root(self.part).is_none()||diff.get().worksheet_modification_document(self.modification).is_none(){
                return Err(part_changed());
            }
            if !effect.performed(Self::part_projection_work::<S,D>()?-1)?{return Ok(None);}
            let root=snapshot.project(self.part,|source|source.worksheet_root(self.part).expect("checked original worksheet root"));
            let document=diff.project(self.modification,|source|source.worksheet_modification_document(self.modification).expect("checked original worksheet patch"));
            let projection=RetainedCloneProgress{copied_bytes:Self::part_projection_bytes::<S,D>(),..Default::default()};
            match project(root,document,effect).result{
                Ok(Some((child,site,progress)))=>Ok(Some((child,site,projection.checked_add(progress)?))),
                Ok(None)=>Err(part_changed().with_retained_progress(projection)),
                Err(error)=>{
                    let progress=projection.saturating_add(error.retained_progress());
                    Err(error.with_retained_progress(progress))
                }
            }
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📏 Quotes authored and physical parent projections in one Store turn.
    pub fn sources_demand<S, D>() -> RetirementDemand {
        let mut demand = Self::insertion_demand::<S, D>();
        let parent = worksheet_parent_demand();
        demand.copy_bytes += parent.copy_bytes;
        demand.depth = demand.depth.max(parent.depth);
        demand
    }

    /// ⛽ Quotes the matched part, the physical coordinates and the original parent.
    pub fn sources_work<S, D>() -> Result<u64, ValueError> {
        Self::insertion_work::<S, D>()?.checked_add(worksheet_parent_work_demand() + 1).ok_or_else(part_changed)
    }

    /// 🧷 Lends both source references and the resolved vector position under the matched part binding.
    pub fn project_sources<'snapshot, 'diff, S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'snapshot, S>, diff: RetainedCloneRef<'diff, D>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<BoundWorksheetEdit<'snapshot, 'diff>>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::sources_demand::<S, D>())
                || effect.remaining_work_units()? < Self::sources_work::<S, D>()?
            {
                return Ok(None);
            }
            let Some((addition, site, mut progress)) = self.project_insertion(snapshot, diff, effect).result? else { return Ok(None); };
            if !effect.performed(1).map_err(|error| error.with_retained_progress(progress))? {
                return Err(part_changed().with_retained_progress(progress));
            }
            let (target, index) = match site {
                WorksheetChildInsertion::Row { sheet_data, row } =>
                    (WorksheetChildrenTarget::SheetData { part: self.part, sheet_data }, row),
                WorksheetChildInsertion::Cell { sheet_data, row, cell } =>
                    (WorksheetChildrenTarget::Row { part: self.part, sheet_data, row }, cell),
            };
            let parent = project_worksheet_parent(snapshot, target, effect).result
                .map_err(|error| {
                    let actual = progress.saturating_add(error.retained_progress());
                    error.with_retained_progress(actual)
                })?
                .ok_or_else(|| part_changed().with_retained_progress(progress))?;
            progress.copied_bytes += worksheet_parent_demand().copy_bytes;
            Ok(Some(BoundWorksheetEdit { parent, node:addition, kind:IndexedEditKind::Added, target, index, issuer:self.issuer, progress }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the original removed node and physical worksheet parent from the same part.
    pub fn removal_sources_demand<S,D>()->RetirementDemand{
        let mut demand=Self::removal_demand::<S,D>();
        let parent=worksheet_parent_demand();
        demand.copy_bytes+=parent.copy_bytes;
        demand.depth=demand.depth.max(parent.depth);
        demand
    }

    /// ⛽ Quotes original target validation and physical parent projection before removal.
    pub fn removal_sources_work<S,D>()->Result<u64,ValueError>{
        Self::removal_work::<S,D>()?.checked_add(worksheet_parent_work_demand()+1).ok_or_else(part_changed)
    }

    /// 🧷 Lends the original parent and removed node at the authored worksheet coordinate.
    pub fn project_removal_sources<'snapshot,S:WorksheetPartStorage,D:WorksheetPatchStorage>(
        &self,snapshot:RetainedCloneRef<'snapshot,S>,diff:RetainedCloneRef<'_,D>,effect:&mut RetainedAllocationEffect<'_>,
    )->RetainedWorkOutcome<Option<BoundWorksheetEdit<'snapshot,'snapshot>>>{
        let before=effect.performed_work();
        let result=(||{
            if !retained_clone_grant_admits(effect.grant(),Self::removal_sources_demand::<S,D>())
                ||effect.remaining_work_units()?<Self::removal_sources_work::<S,D>()?{return Ok(None);}
            let Some((node,site,mut progress))=self.project_removal(snapshot,diff,effect).result? else{return Ok(None)};
            if !effect.performed(1).map_err(|error|error.with_retained_progress(progress))?{
                return Err(part_changed().with_retained_progress(progress));
            }
            let(target,index)=match site{
                WorksheetChildRemoval::Row{sheet_data,row}=>(WorksheetChildrenTarget::SheetData{part:self.part,sheet_data},row),
                WorksheetChildRemoval::Cell{sheet_data,row,cell}=>(WorksheetChildrenTarget::Row{part:self.part,sheet_data,row},cell),
            };
            let parent=project_worksheet_parent(snapshot,target,effect).result
                .map_err(|error|{let actual=progress.saturating_add(error.retained_progress());error.with_retained_progress(actual)})?
                .ok_or_else(||part_changed().with_retained_progress(progress))?;
            progress.copied_bytes+=worksheet_parent_demand().copy_bytes;
            Ok(Some(BoundWorksheetEdit{parent,node,kind:IndexedEditKind::Removed,target,index,issuer:self.issuer,progress}))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    /// 📏 Quotes the matched parent projection and native XML source witness.
    pub fn children_source_demand<S, D>() -> RetirementDemand {
        Self::demand_with::<S, D>(RetainedXmlChildrenSource::birth_demand())
    }

    pub fn children_source_work<S, D>() -> Result<u64, ValueError> { Self::work_with::<S, D>(2) }

    /// 🎟️ Starts the XML source witness at the parent proved by this Store edit.
    pub fn receive_children_source<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        output: &mut Option<RetainedXmlChildrenSource>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        self.advance_with_sources(snapshot, diff, Self::children_source_demand::<S, D>(), Self::children_source_work::<S, D>(), effect,
            |sources, effect| RetainedXmlChildrenSource::receive(sources.parent, output, effect).result)
    }

    /// 📏 Quotes the matched parent projection and native clone owner.
    pub fn children_clone_demand<S, D>() -> RetirementDemand {
        Self::demand_with::<S, D>(RetainedXmlChildrenClone::birth_demand())
    }

    pub fn children_clone_work<S, D>() -> Result<u64, ValueError> {
        Self::work_with::<S, D>(RetainedXmlChildrenClone::birth_work()?)
    }

    /// 🌱 Starts the native clone only from an admitted alias to the same parent’s children.
    pub fn receive_children_clone<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        alias: &mut Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>, output: &mut Option<RetainedXmlChildrenClone>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        self.advance_with_sources(snapshot, diff, Self::children_clone_demand::<S, D>(), Self::children_clone_work::<S, D>(), effect,
            |sources, effect| RetainedXmlChildrenClone::receive(sources.parent, alias, output, effect).result)
    }

    /// 📏 Quotes movement of the prepared XML clone into its original capture producer.
    pub fn capture_demand<S, D>() -> RetirementDemand {
        Self::demand_with::<S, D>(RetirementDemand { copy_bytes: Self::capture_copy_bytes(), depth: 1, ..Default::default() })
    }

    fn capture_copy_bytes() -> usize {
        std::mem::size_of::<Option<RetainedXmlChildrenClone>>()
            + std::mem::size_of::<RetainedXmlCaptureProducer>()
            + std::mem::size_of::<Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>>()
    }

    pub fn capture_work<S, D>() -> Result<u64, ValueError> { Self::work_with::<S, D>(2) }

    /// 🎟️ Transfers the prepared native clone into the real original-effect capture authority.
    pub fn receive_capture_authority<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        clone: &mut Option<RetainedXmlChildrenClone>, output: &mut Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        self.advance_with_sources(snapshot, diff, Self::capture_demand::<S, D>(), Self::capture_work::<S, D>(), effect,
            |sources, effect| {
                if !effect.performed(1)? { return Ok(None); }
                let current = clone.as_ref().ok_or_else(part_changed)?;
                if output.is_some() || !current.matches_original(sources.parent, effect)? || !current.clone_ready() {
                    return Err(part_changed());
                }
                if !effect.performed(1)? { return Ok(None); }
                *output = Some(OriginalEffectAuthority::new(RetainedXmlCaptureProducer::new(clone.take().expect("checked capture clone"))));
                Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: Self::capture_copy_bytes(), ..Default::default() }))
            })
    }

    /// 📏 Quotes transferring the idle original producer out of its capture authority.
    pub fn capture_transfer_demand<S, D>() -> Result<RetirementDemand, ValueError> {
        Ok(Self::demand_with::<S, D>(OriginalEffectAuthority::<RetainedXmlCaptureProducer>::producer_transfer_demand()?))
    }

    pub fn capture_transfer_work<S, D>() -> Result<u64, ValueError> { Self::work_with::<S, D>(1) }

    /// 📤 Transfers the original producer once its active capture action has settled.
    pub fn transfer_capture<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        authority: &mut Option<OriginalEffectAuthority<RetainedXmlCaptureProducer>>, producer: &mut Option<RetainedXmlCaptureProducer>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let demand = match Self::capture_transfer_demand::<S, D>() {
            Ok(demand) => demand,
            Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 },
        };
        self.advance_with_sources(snapshot, diff, demand, Self::capture_transfer_work::<S, D>(), effect,
            |sources, effect| {
                let context = sources.capture_context(effect)?;
                OriginalEffectAuthority::transfer_producer(authority, &context, producer, effect).result
            })
    }

    /// 📏 Quotes the original producer’s return of the exact native clone.
    pub fn capture_handback_demand<S, D>() -> RetirementDemand {
        Self::demand_with::<S, D>(RetainedXmlCaptureProducer::handback_demand())
    }

    pub fn capture_handback_work<S, D>() -> Result<u64, ValueError> { Self::work_with::<S, D>(2) }

    /// 📦 Returns the native clone while retaining its original parent and close obligations.
    pub fn handback_capture<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        producer: &mut Option<RetainedXmlCaptureProducer>, clone: &mut Option<RetainedXmlChildrenClone>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        self.advance_with_sources(snapshot, diff, Self::capture_handback_demand::<S, D>(), Self::capture_handback_work::<S, D>(), effect,
            |sources, effect| RetainedXmlCaptureProducer::handback(producer, sources.parent, clone, effect).result)
    }

    /// 📏 Quotes source revalidation and the paid transfer of the captured vector.
    pub fn stage_demand<S, D>() -> RetirementDemand {
        Self::demand_with::<S, D>(WorksheetIndexedEdit::birth_demand())
    }

    /// ⛽ Quotes the exact source access and worksheet candidate placement.
    pub fn stage_work<S, D>() -> Result<u64, ValueError> {
        Self::work_with::<S, D>(WorksheetIndexedEdit::birth_work())
    }

    /// 🎟️ Starts the physical edit using the matched Store part and same-source capture.
    pub fn stage<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>,
        capture: &mut RetainedXmlChildrenClone, candidate: &mut Option<WorksheetCandidateAllocation>,
        output: &mut Option<WorksheetIndexedEdit>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        if effect.grant().maximum_items < WorksheetIndexedEdit::birth_item_demand() { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        self.advance_with_sources(snapshot, diff, Self::stage_demand::<S, D>(), Self::stage_work::<S, D>(), effect, |sources, effect| {
            WorksheetIndexedEdit::receive(sources.parent, sources.node, capture, candidate, sources.index, output, effect).result
        })
    }

    /// 📏 Quotes reborrowing the Store sources and one indexed planning turn.
    pub fn prepare_staged_demand<S, D>(insertion: &WorksheetIndexedEdit) -> Result<RetirementDemand, ValueError> {
        Ok(Self::demand_with::<S, D>(insertion.prepare_demand()?))
    }

    pub fn prepare_staged_work<S, D>(insertion: &WorksheetIndexedEdit) -> Result<u64, ValueError> {
        Self::work_with::<S, D>(insertion.prepare_work_demand())
    }

    /// 📐 Advances the staged worksheet plan using the same parent and authored node on every turn.
    pub fn prepare_staged<S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>, insertion: &mut WorksheetIndexedEdit,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<IndexedEditStep> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::prepare_staged_demand::<S, D>(insertion)?)
                || effect.remaining_work_units()? < Self::prepare_staged_work::<S, D>(insertion)?
            {
                return Ok(IndexedEditStep::Progress(Default::default()));
            }
            let Some(sources) = self.project_sources(snapshot, diff, effect).result? else {
                return Ok(IndexedEditStep::Progress(Default::default()));
            };
            let step = insertion.prepare(sources.parent, sources.node, effect).result.map_err(|error| {
                let actual = sources.progress.saturating_add(error.retained_progress());
                error.with_retained_progress(actual)
            })?;
            let progress = sources.progress;
            Ok(match step {
                IndexedEditStep::Progress(child) => IndexedEditStep::Progress(progress.checked_add(child)?),
                IndexedEditStep::Admitted(child) => IndexedEditStep::Admitted(progress.checked_add(child)?),
                IndexedEditStep::Refused(fault, child) => IndexedEditStep::Refused(fault, progress.checked_add(child)?),
            })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn demand_with<S, D>(mut child: RetirementDemand) -> RetirementDemand {
        let sources = Self::sources_demand::<S, D>();
        child.copy_bytes += sources.copy_bytes;
        child.depth = child.depth.max(sources.depth);
        child
    }

    fn work_with<S, D>(child: u64) -> Result<u64, ValueError> {
        Self::sources_work::<S, D>()?.checked_add(child).ok_or_else(part_changed)
    }

    fn advance_with_sources<'snapshot, 'diff, S: WorksheetPartStorage, D: WorksheetPatchStorage>(
        &self, snapshot: RetainedCloneRef<'snapshot, S>, diff: RetainedCloneRef<'diff, D>, demand: RetirementDemand, work: Result<u64, ValueError>,
        effect: &mut RetainedAllocationEffect<'_>,
        advance: impl FnOnce(BoundWorksheetEdit<'snapshot, 'diff>, &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work? { return Ok(None); }
            let Some(sources) = self.project_sources(snapshot, diff, effect).result? else { return Ok(None); };
            let progress = sources.progress;
            let child = advance(sources, effect)
                .map_err(|error| {
                    let actual = progress.saturating_add(error.retained_progress());
                    error.with_retained_progress(actual)
                })?
                .ok_or_else(|| part_changed().with_retained_progress(progress))?;
            Ok(Some(progress.checked_add(child)?))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn matches<S, D>(&self, snapshot: RetainedCloneRef<'_, S>, diff: RetainedCloneRef<'_, D>, effect: &RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        Ok(self.snapshot == snapshot.reference_identity() && self.diff == diff.reference_identity()
            && effect.work_source_turn().ok_or_else(part_changed)?.issuer() == self.issuer)
    }

    fn part_projection_bytes<S, D>() -> usize {
        RetainedCloneRef::<S>::projection_demand::<XmlNode>().copy_bytes
            + RetainedCloneRef::<D>::projection_demand::<RetainedXmlDiff>().copy_bytes
    }

    fn part_projection_work<S, D>() -> Result<u64, ValueError> {
        let root = RetainedCloneRef::<S>::projection_work_demand(1)?;
        let document = RetainedCloneRef::<D>::projection_work_demand(1)?;
        root.checked_add(document).and_then(|work| work.checked_add(1)).ok_or_else(part_changed)
    }

    /// 🪪 Checks that both original sources and their issuer still match this completed binding.
    pub fn authorizes_sources<S,D>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{Ok(self.is_matched()&&self.matches(snapshot,diff,effect)?)}

    /// 📍 Returns the uniquely matched physical part index.
    pub fn part_index(&self) -> Option<usize> { self.is_matched().then_some(self.part) }

    pub fn is_matched(&self) -> bool { matches!(self.position, PartPathPosition::Matched) }
}

fn part_progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn part_changed() -> ValueError { ValueError::invariant("worksheet diff part differs from its original snapshot part") }

#[path = "compound-anchor.rs"]
pub mod compound_anchor;
#[path = "replacement-shape.rs"]
pub mod replacement_shape;

/// 🧩 Borrows the authored node and resolves its physical site without copying XML.
pub struct AuthoredInsertion<'a> {
    pub authored: &'a XmlNode,
    pub site: WorksheetChildInsertion,
}

impl AuthoredInsertion<'_> {
    pub fn index(&self) -> usize {
        match self.site {
            WorksheetChildInsertion::Row { row, .. } => row,
            WorksheetChildInsertion::Cell { cell, .. } => cell,
        }
    }
}

/// ⛽ Quotes bounded examination through the deepest supported worksheet edit.
pub const fn validation_work() -> u64 { 6 }

/// 🧭 Checks the authored insertion against an independently issued physical target.
pub fn validate<'a>(
    root: Option<&XmlNode>, document: &'a RetainedXmlDiff, site: WorksheetChildInsertion,
) -> Result<AuthoredInsertion<'a>, ValueError> {
    let insertion = discover(root, document)?;
    if insertion.site != site { return Err(changed()); }
    Ok(insertion)
}

/// 🔎 Resolves a pure row or cell insertion from the original tree and the typed patch.
pub fn discover<'a>(root: Option<&XmlNode>, document: &'a RetainedXmlDiff) -> Result<AuthoredInsertion<'a>, ValueError> {
    let (sheet_data, sheet, rows) = worksheet_delta(root, document)?;
    if sheet.modified.is_empty() {
        let (row, authored) = addition(sheet, rows.len())?;
        return Ok(AuthoredInsertion { authored, site: WorksheetChildInsertion::Row { sheet_data, row } });
    }
    let (row, delta, cells) = descend(sheet, rows)?;
    let (cell, authored) = addition(delta, cells.len())?;
    Ok(AuthoredInsertion { authored, site: WorksheetChildInsertion::Cell { sheet_data, row, cell } })
}

/// 🧩 Borrows the exact original child named by one authored worksheet removal.
pub struct AuthoredRemoval<'a>{
    pub removed:&'a XmlNode,
    pub site:WorksheetChildRemoval,
}

/// 🔍 Resolves a pure row or cell removal without applying the document patch.
pub fn discover_removal<'a>(root:Option<&'a XmlNode>,document:&RetainedXmlDiff)->Result<AuthoredRemoval<'a>,ValueError>{
    let (sheet_data,sheet,rows)=worksheet_delta(root,document)?;
    if sheet.modified.is_empty(){
        let(row,removed)=removal(sheet,rows)?;
        return Ok(AuthoredRemoval{removed,site:WorksheetChildRemoval::Row{sheet_data,row}});
    }
    let(row,delta,cells)=descend(sheet,rows)?;
    let(cell,removed)=removal(delta,cells)?;
    Ok(AuthoredRemoval{removed,site:WorksheetChildRemoval::Cell{sheet_data,row,cell}})
}

fn worksheet_delta<'patch,'original>(
    root:Option<&'original XmlNode>,document:&'patch RetainedXmlDiff,
)->Result<(usize,&'patch RetainedXmlChildrenDiff,&'original [XmlNode]),ValueError>{
    if document.prolog.is_some()||document.epilog.is_some()||document.declaration.is_some()||document.doctype.is_some(){
        return Err(changed());
    }
    let delta=children_diff(document.root.as_ref().ok_or_else(changed)?)?;
    descend(delta,children(root)?)
}

/// 📏 Quotes the issued XML node reference and the discovered physical site.
pub fn source_demand() -> RetirementDemand {
    let mut demand = RetainedCloneRef::<RetainedXmlDiff>::projection_demand::<XmlNode>();
    demand.copy_bytes += std::mem::size_of::<WorksheetChildInsertion>();
    demand
}

/// ⛽ Quotes actual retained projection, including the bounded structural access.
pub fn source_work() -> Result<u64, ValueError> {
    RetainedCloneRef::<RetainedXmlDiff>::projection_work_demand(validation_work())
}

/// 🪢 Borrows the authored XML through its original retained diff.
pub fn project<'a>(
    root: RetainedCloneRef<'_, XmlNode>, document: RetainedCloneRef<'a, RetainedXmlDiff>, effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, WorksheetChildInsertion, RetainedCloneProgress)>> {
    let before = effect.performed_work();
    let result = (|| {
        let demand = source_demand();
        let work = source_work()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? {
            return Ok(None);
        }
        if effect.work_source_turn().is_none() {
            return Err(ValueError::invariant("worksheet insertion projection requires original Store work"));
        }
        let mut site = None;
        let turn = document.project_paid(0, validation_work(), work, effect.grant(), |patch| {
            let result = discover(Some(root.get()), patch).map(|insertion| {
                site = Some(insertion.site);
                insertion.authored
            });
            RetainedWorkOutcome { result, work: u128::from(validation_work()) }
        });
        let Some((node, mut progress)) = turn.result? else { return Err(changed()); };
        if turn.work != u128::from(work) {
            return Err(ValueError::invariant("worksheet insertion projection exceeded its admitted work").with_retained_progress(progress));
        }
        let site = site.ok_or_else(changed)?;
        progress.copied_bytes += std::mem::size_of::<WorksheetChildInsertion>();
        Ok(Some((node, site, progress)))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

/// 📏 Quotes the original removed-child reference and the physical removal site.
pub fn removal_source_demand()->RetirementDemand{
    let mut demand=RetainedCloneRef::<XmlNode>::projection_demand::<XmlNode>();
    demand.copy_bytes+=std::mem::size_of::<WorksheetChildRemoval>();
    demand
}

/// ⛽ Quotes actual retained projection of the removed child and authored coordinates.
pub fn removal_source_work()->Result<u64,ValueError>{
    RetainedCloneRef::<XmlNode>::projection_work_demand(validation_work())
}

/// 🪪 Projects the removed child from the exact original worksheet, under native Source.
pub fn project_removal<'a>(
    root:RetainedCloneRef<'a,XmlNode>,document:RetainedCloneRef<'_,RetainedXmlDiff>,effect:&mut RetainedAllocationEffect<'_>,
)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,WorksheetChildRemoval,RetainedCloneProgress)>>{
    let before=effect.performed_work();
    let result=(||{
        let demand=removal_source_demand();
        let work=removal_source_work()?;
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{
            return Ok(None);
        }
        if effect.work_source_turn().is_none(){return Err(changed());}
        let mut site=None;
        let turn=root.project_paid(0,validation_work(),work,effect.grant(),|original|{
            let result=discover_removal(Some(original),document.get()).map(|removal|{
                site=Some(removal.site);
                removal.removed
            });
            RetainedWorkOutcome{result,work:u128::from(validation_work())}
        });
        let Some((removed,mut progress))=turn.result? else{return Err(changed())};
        if turn.work!=u128::from(work){return Err(changed().with_retained_progress(progress));}
        progress.copied_bytes+=std::mem::size_of::<WorksheetChildRemoval>();
        Ok(Some((removed,site.ok_or_else(changed)?,progress)))
    })();
    RetainedWorkOutcome{result,work:effect.performed_work()-before}
}

fn descend<'patch, 'original>(
    delta: &'patch RetainedXmlChildrenDiff, original: &'original [XmlNode],
) -> Result<(usize, &'patch RetainedXmlChildrenDiff, &'original [XmlNode]), ValueError> {
    let [change] = delta.modified.as_slice() else { return Err(changed()); };
    if !delta.added.is_empty() || !delta.removed.is_empty() { return Err(changed()); }
    Ok((change.index, children_diff(&change.diff)?, children(original.get(change.index))?))
}

fn addition(delta: &RetainedXmlChildrenDiff, length: usize) -> Result<(usize, &XmlNode), ValueError> {
    let [added] = delta.added.as_slice() else { return Err(changed()); };
    if added.index > length || !delta.modified.is_empty() || !delta.removed.is_empty() { return Err(changed()); }
    Ok((added.index, &added.item))
}

fn removal<'a>(delta:&RetainedXmlChildrenDiff,original:&'a [XmlNode])->Result<(usize,&'a XmlNode),ValueError>{
    let [index]=delta.removed.as_slice() else{return Err(changed())};
    if !delta.added.is_empty()||!delta.modified.is_empty(){return Err(changed());}
    Ok((*index,original.get(*index).ok_or_else(changed)?))
}

fn children(node: Option<&XmlNode>) -> Result<&[XmlNode], ValueError> {
    match node {
        Some(XmlNode::Element { children, .. }) => Ok(children),
        _ => Err(changed()),
    }
}

fn children_diff(node: &RetainedXmlNodeDiff) -> Result<&RetainedXmlChildrenDiff, ValueError> {
    let RetainedXmlNodeDiff::Element(element) = node else { return Err(changed()); };
    let children = element.children.as_ref().ok_or_else(changed)?;
    if element.name.is_some() || element.attributes.is_some() { return Err(changed()); }
    Ok(children)
}

fn changed() -> ValueError {
    ValueError::invariant("worksheet diff must contain exactly one authenticated child edit in its target part")
}
