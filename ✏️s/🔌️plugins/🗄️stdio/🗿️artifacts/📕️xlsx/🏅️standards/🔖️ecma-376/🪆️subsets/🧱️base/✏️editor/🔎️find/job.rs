//! ⚙️ Runs a cancellable retained search against the original worksheet.

use super::{discovery::{DiscoveryStep, FindDiscovery, FindPathBuffer}, scan::{FindScan, ScanStep}, selection, Pattern};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::WorksheetMergeAnchorCursor;
use semio_s_artifact_stdio_xlsx_base_commands::retained_source::effect::run_work;
use semio_plugin::{app::ArtifactOwnedToolJobContext, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, __job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext}}, ArtifactApp, ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolPublicationContract, ArtifactToolPublicationLane, Effect, Emit, ErasedToolJob, InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{marker::PhantomData, mem::size_of};

pub use super::view::{ACTION, GOTO_ACTION};
const STAGE: &str = "xlsx-find";
const PREVIEW: &[u8] = br#"{"en":"Searching worksheet","de":"Arbeitsblatt wird durchsucht"}"#;
const GOTO_PREVIEW: &[u8] = br#"{"en":"Locating worksheet cell","de":"Zelle wird lokalisiert"}"#;
const RAW_BYTES: usize = 4096;

/// 📥 Validates and retains the addressed worksheet and literal query.
pub fn parse(args: Option<&semio_framework_value::DslValue>) -> Result<XlsxEditorCommand, semio_plugin::Fault> {
    let sheet_name = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "sheetName")?;
    let sheet_id = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "sheetId")?;
    let query = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")?;
    if sheet_name.is_empty() || sheet_id.is_empty() || query.is_empty() || query.len() > 1020 || query.chars().count() > 255 {
        return Err(semio_plugin::Fault::from("invalid worksheet find request"));
    }
    Ok(XlsxEditorCommand::Find { sheet_name: sheet_name.into(), sheet_id: sheet_id.into(), query: query.into() })
}

/// 📍 Parses a worksheet-local A1 destination without changing or reading any cell value.
pub fn parse_goto(args: Option<&semio_framework_value::DslValue>) -> Result<XlsxEditorCommand, semio_plugin::Fault> {
    let sheet_name = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "sheetName")?;
    let sheet_id = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "sheetId")?;
    let reference = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")?;
    let locale = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "locale")?;
    let invalid = match locale.as_str() {
        "en" => "Enter one cell address, such as A1.",
        "de" => "Geben Sie eine einzelne Zelladresse ein, z. B. A1.",
        _ => return Err(semio_plugin::Fault::from("unsupported worksheet navigation locale")),
    };
    let (row, column) = super::selection::destination(&reference).ok_or_else(|| semio_plugin::Fault::from(invalid))?;
    if sheet_name.is_empty() || sheet_id.is_empty() {
        return Err(semio_plugin::Fault::from("invalid worksheet navigation request"));
    }
    Ok(XlsxEditorCommand::GoTo { sheet_name: sheet_name.into(), sheet_id: sheet_id.into(), row, column })
}

pub enum CellDestination<'a> { Find(&'a str), GoTo { row: u32, column: u32 } }
pub struct NavigationArguments<'a> { pub sheet_name: &'a str, pub sheet_id: &'a str, pub destination: CellDestination<'a> }
pub trait NavigationIntent { fn navigation_intent(&self) -> Option<NavigationArguments<'_>>; }
impl NavigationIntent for SnapshotEditingCommand<XlsxEditorCommand> {
    fn navigation_intent(&self) -> Option<NavigationArguments<'_>> {
        match self {
            Self::Native(XlsxEditorCommand::Find { sheet_name, sheet_id, query }) =>
                Some(NavigationArguments { sheet_name, sheet_id, destination: CellDestination::Find(query) }),
            Self::Native(XlsxEditorCommand::GoTo { sheet_name, sheet_id, row, column }) =>
                Some(NavigationArguments { sheet_name, sheet_id, destination: CellDestination::GoTo { row: *row, column: *column } }),
            _ => None,
        }
    }
}

struct FindWork { tool: &'static str, discovery: FindDiscovery, scan: Option<FindScan>, path: FindPathBuffer, destination: Option<WorksheetMergeAnchorCursor>, point: Option<super::visibility::VisibilityPointCursor>, point_target: Option<(u32,u32)>, point_settled: bool, start_captured: bool, start_candidate: Option<(u32,u32,Option<(u32,u32)>)>, start_result: Option<Option<(u32,u32)>> }

impl<A> ArtifactCommandWork<A> for FindWork
where A: ArtifactApp<Snapshot = XlsxSnapshot>, A::Command: NavigationIntent {
    fn tool_id(&self) -> &'static str { self.tool }
    fn extent(&self, command: &A::Command, _: &XlsxSnapshot, _: &protocol::InteractionState, _: Option<&ArtifactOwnedToolJobContext<A>>) -> Option<usize> { command.navigation_intent().map(|_| 1) }
    fn work_demands(&self, _: &ArtifactCommandInputs<'_, A>, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.discovery.read().is_none() { return self.discovery.demand(copy); }
        let mut demand = if self.tool == GOTO_ACTION { Self::goto_demand() }
        else if self.scan.is_none() { FindScan::birth_demand() }
        else if self.path.as_bytes().len() < self.scan.as_ref().map_or(0, FindScan::path_needed) { self.path.demand(self.scan.as_ref().map_or(0, FindScan::path_needed), copy)? }
        else { FindScan::step_demand() };
        demand.copy_bytes = demand.copy_bytes.max(Self::point_demand().copy_bytes);
        Ok(demand)
    }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        let args = input.command.navigation_intent().ok_or_else(|| ValueError::invariant("worksheet navigation command missing"))?;
        let preview = if self.tool == GOTO_ACTION { GOTO_PREVIEW } else { PREVIEW };
        let owner = input.snapshot_owner.ok_or_else(|| ValueError::invariant("find requires original workbook"))?;
        if self.discovery.read().is_none() {
            return Ok(match self.discovery.advance(&input.snapshot_read, owner, args.sheet_name, cx)? {
                DiscoveryStep::Waiting => ArtifactCommandWorkStep::Pending { stage: STAGE, preview },
                DiscoveryStep::Progress | DiscoveryStep::Complete => ArtifactCommandWorkStep::Progress { stage: STAGE, preview },
            });
        }
        if self.discovery.worksheet_relationship_id() != Some(args.sheet_id) { return Err(ValueError::invariant("worksheet navigation identity changed").into()); }
        let query = match args.destination {
            CellDestination::Find(query) => query,
            CellDestination::GoTo { row, column } => return self.resolve_goto(input, args.sheet_id, row, column, cx),
        };
        let read = self.discovery.read().ok_or_else(|| ValueError::invariant("find source missing"))?;
        let workbook = self.discovery.workbook_path().ok_or_else(|| ValueError::invariant("find workbook path missing"))?;
        if self.scan.is_none() && self.start_result.is_none() { return self.resolve_start(input, args.sheet_id, cx); }
        if self.scan.is_none() {
            let pattern = Pattern::new(query, false, false).ok_or_else(|| ValueError::invariant("invalid find query"))?;
            let part = self.discovery.worksheet_part_index().ok_or_else(|| ValueError::invariant("find worksheet missing"))?;
            let start = self.start_result.expect("find start resolved");
            let progressed = FindScan::receive(read, part, workbook, &pattern, start, &mut self.scan, cx)?;
            return Ok(if progressed { ArtifactCommandWorkStep::Progress { stage: STAGE, preview } } else { ArtifactCommandWorkStep::Pending { stage: STAGE, preview } });
        }
        if self.path.as_bytes().len() < self.scan.as_ref().map_or(0, FindScan::path_needed) {
            let before = cx.retained_progress();
            self.path.advance(self.scan.as_ref().map_or(0, FindScan::path_needed), cx)?;
            return Ok(if before != cx.retained_progress() { ArtifactCommandWorkStep::Progress { stage: STAGE, preview } } else { ArtifactCommandWorkStep::Pending { stage: STAGE, preview } });
        }
        let scan = self.scan.as_mut().ok_or_else(|| ValueError::invariant("find scan missing"))?;
        match scan.advance(read, workbook, self.path.as_bytes_mut(), cx)? {
            ScanStep::Waiting => Ok(ArtifactCommandWorkStep::Pending { stage: STAGE, preview }),
            ScanStep::Progress => Ok(ArtifactCommandWorkStep::Progress { stage: STAGE, preview }),
            ScanStep::NeedPathBytes(_) => Ok(ArtifactCommandWorkStep::Progress { stage: STAGE, preview }),
            ScanStep::Complete => {
                let mut emit = Emit::default();
                if let Some(cell) = scan.result(read, workbook, cx)? {
                    return self.publish_selection(input, cx.operation().0, args.sheet_id, cell.row, cell.col, cx);
                } else {
                    let locale = input.context.and_then(|context| context.view_state.as_ref()).map(|view| view.locale).ok_or_else(|| ValueError::invariant("find requires a localized view"))?;
                    let message = match locale { semio_ui_locale::Locale::En => "No match found", semio_ui_locale::Locale::De => "Keine Übereinstimmung gefunden" };
                    emit.effects.push(Effect::Notify { message: message.into() });
                }
                Ok(ArtifactCommandWorkStep::Complete(emit))
            },
        }
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        let reserved = cx.reserved_return_progress();
        let done = cx.with_original_retirement(|cx| {
            if self.scan.is_some() {
                let read = self.discovery.read().ok_or_else(|| ValueError::invariant("find close source missing"))?;
                return FindScan::close(&mut self.scan, read, cx);
            }
            if !self.path.is_empty() { self.path.close_step(cx)?; return Ok(false); }
            self.discovery.close_step(cx)?;
            Ok(self.empty())
        })?;
        let progress = cx.fresh_retained_progress_since(before, reserved)?;
        Ok(if done && self.empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(usize::MAX)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> { Ok(self.close_demand(copy)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(usize::MAX)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(usize::MAX)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.empty() }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
}
impl FindWork {
    fn new(tool: &'static str) -> Self {
        Self { tool, discovery: FindDiscovery::default(), scan: None, path: FindPathBuffer::default(), destination: None, point: None, point_target: None, point_settled: true, start_captured: false, start_candidate: None, start_result: None }
    }

    fn goto_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<WorksheetMergeAnchorCursor>>(), depth: 1, ..Default::default() }
    }

    fn resolve_goto<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        &mut self, input: &ArtifactCommandInputs<'_, A>, sheet_id: &str, row: u32, column: u32, cx: &mut StepContext<'_>,
    ) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        let read = self.discovery.read().ok_or_else(|| ValueError::invariant("go to worksheet source missing"))?;
        if !read.matches_turn(cx) || !read.current() {
            return Err(ValueError::invariant("go to worksheet source changed").into());
        }
        let part = self.discovery.worksheet_part_index().ok_or_else(|| ValueError::invariant("go to worksheet part missing"))?;
        let root = read.snapshot().xml_parts.get(part).and_then(|part| part.document.root.as_ref())
            .ok_or_else(|| ValueError::invariant("go to worksheet disappeared"))?;
        let demand = Self::goto_demand();
        let before = cx.retained_progress();
        run_work(cx, demand, |effect| {
            let result = (|| {
                let ceiling = effect.remaining_work_units()?.min(64);
                if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                let cursor = self.destination.get_or_insert_with(|| WorksheetMergeAnchorCursor::new(row, column));
                for unit in 0..ceiling {
                    if unit != 0 && !effect.performed(1)? { break; }
                    if cursor.advance(root, 1).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))?.1 {
                        break;
                    }
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        if let Some((anchor, _)) = self.destination.as_ref().and_then(WorksheetMergeAnchorCursor::result) {
            let (row, column) = anchor.unwrap_or((row, column));
            return self.publish_selection(input, cx.operation().0, sheet_id, row, column, cx);
        }
        Ok(if before != cx.retained_progress() {
            ArtifactCommandWorkStep::Progress { stage: STAGE, preview: GOTO_PREVIEW }
        } else {
            ArtifactCommandWorkStep::Pending { stage: STAGE, preview: GOTO_PREVIEW }
        })
    }

    fn resolve_start<A: ArtifactApp<Snapshot = XlsxSnapshot>>(&mut self, input: &ArtifactCommandInputs<'_, A>, sheet_id: &str, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if !self.point_settled { return Err(ValueError::invariant("worksheet navigation visibility source changed").into()); }
        let read = self.discovery.read().ok_or_else(|| ValueError::invariant("find source missing"))?;
        if !read.matches_turn(cx) || !read.current() { return Err(ValueError::invariant("find source changed").into()); }
        let part = self.discovery.worksheet_part_index().ok_or_else(|| ValueError::invariant("find worksheet missing"))?;
        let root = read.snapshot().xml_parts.get(part).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("find worksheet disappeared"))?;
        let demand = Self::point_demand();
        let before = cx.retained_progress();
        run_work(cx, demand, |effect| {
            let result = (|| {
                let ceiling = effect.remaining_work_units()?.min(64);
                if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.point_settled = false;
                if !self.start_captured {
                    self.start_candidate = selection::start_candidate(input.interaction, sheet_id, input.context.and_then(|context|context.view_state.as_ref()).and_then(|view|view.window_id.as_deref()));
                    self.start_captured = true;
                    if self.start_candidate.is_none() { self.start_result = Some(None); }
                } else if let Some((row,column,pick)) = self.start_candidate {
                    if self.point_target.is_some_and(|target| target != (row,column)) { return Err(ValueError::invariant("find start visibility source changed").with_retained_progress(progress)); }
                    if self.point.is_none() {
                        self.point = Some(super::visibility::VisibilityPointCursor::new(row,column).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))?);
                        self.point_target = Some((row,column));
                    }
                    let mut outcome = None;
                    for unit in 0..ceiling {
                        if unit != 0 && !effect.performed(1)? { break; }
                        if let Some(result) = self.point.as_mut().expect("point admitted").advance(root).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))? { outcome = Some(result); break; }
                    }
                    if let Some(result) = outcome {
                        self.start_result = Some(match result {
                            super::visibility::VisibilityPoint::Visible { row: visible_row, column: visible_column } if pick.is_none_or(|pick|pick == (visible_row,visible_column)) => Some((row,column)),
                            _ => None,
                        });
                        self.point = None; self.point_target = None;
                    }
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.point_settled = true;
        Ok(if before != cx.retained_progress() { ArtifactCommandWorkStep::Progress { stage: STAGE, preview: PREVIEW } } else { ArtifactCommandWorkStep::Pending { stage: STAGE, preview: PREVIEW } })
    }

    fn point_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<super::visibility::VisibilityPointCursor>>() + size_of::<Option<(u32,u32)>>() + size_of::<Option<(u32,u32,Option<(u32,u32)>)>>() + size_of::<Option<Option<(u32,u32)>>>() + 2*size_of::<bool>(), depth: 1, ..Default::default() }
    }

    fn publish_selection<A: ArtifactApp<Snapshot = XlsxSnapshot>>(&mut self, input: &ArtifactCommandInputs<'_, A>, operation: u64, sheet_id: &str, row: u32, column: u32, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{XLSX_MAX_ROW, XLSX_MAX_COLUMN};
        if !(1..=XLSX_MAX_ROW).contains(&row) || column > XLSX_MAX_COLUMN {
            return Err(ValueError::invariant("worksheet navigation coordinate is out of range").into());
        }
        let context = input.context.ok_or_else(|| ValueError::invariant("worksheet navigation requires its originating context"))?;
        let view = context.view_state.as_ref().ok_or_else(|| ValueError::invariant("worksheet navigation requires its originating view"))?;
        let window = view.window_id.as_deref().ok_or_else(|| ValueError::invariant("worksheet navigation requires its originating window"))?;
        if !view.window_instances.iter().any(|instance| instance.id == window && instance.window_kind_id == crate::worksheet_pin::windows::WINDOW_KIND_ID)
            || context.window_config.as_ref().is_some_and(|config| config.window_id() != window)
        {
            return Err(ValueError::invariant("cell navigation requires its originating worksheet window").into());
        }
        if !self.point_settled || self.point_target.is_some_and(|target| target != (row,column)) { return Err(ValueError::invariant("worksheet navigation visibility source changed").into()); }
        let read = self.discovery.read().ok_or_else(|| ValueError::invariant("worksheet visibility source missing"))?;
        if !read.matches_turn(cx) || !read.current() { return Err(ValueError::invariant("worksheet visibility source changed").into()); }
        let part = self.discovery.worksheet_part_index().ok_or_else(|| ValueError::invariant("worksheet visibility part missing"))?;
        let root = read.snapshot().xml_parts.get(part).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("worksheet visibility root missing"))?;
        let demand = Self::point_demand();
        let before = cx.retained_progress();
        let mut outcome = None;
        run_work(cx, demand, |effect| {
            let result = (|| {
                let ceiling = effect.remaining_work_units()?.min(64);
                if ceiling == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.point_settled = false;
                if self.point.is_none() {
                    self.point = Some(super::visibility::VisibilityPointCursor::new(row,column).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))?);
                    self.point_target = Some((row,column));
                }
                let point = self.point.as_mut().expect("point admitted");
                for unit in 0..ceiling {
                    if unit != 0 && !effect.performed(1)? { break; }
                    if let Some(result) = point.advance(root).map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))? { outcome = Some(result); break; }
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.point_settled = true;
        let mut emit = Emit::default();
        match outcome {
            Some(super::visibility::VisibilityPoint::Visible { row: visible_row, column: visible_column }) => {
                emit.interaction_writes.push(selection::write(operation, window, sheet_id, row, column, visible_row, visible_column));
                Ok(ArtifactCommandWorkStep::Complete(emit))
            }
            Some(super::visibility::VisibilityPoint::Hidden) => {
                let message = match (self.tool == GOTO_ACTION, view.locale) {
                    (true, semio_ui_locale::Locale::En) => "The cell is hidden.",
                    (true, semio_ui_locale::Locale::De) => "Die Zelle ist ausgeblendet.",
                    (false, semio_ui_locale::Locale::En) => "No visible match found.",
                    (false, semio_ui_locale::Locale::De) => "Keine sichtbare Übereinstimmung gefunden.",
                };
                emit.effects.push(Effect::Notify { message: message.into() });
                Ok(ArtifactCommandWorkStep::Complete(emit))
            }
            None => Ok(if before != cx.retained_progress() { ArtifactCommandWorkStep::Progress { stage: STAGE, preview: if self.tool == GOTO_ACTION { GOTO_PREVIEW } else { PREVIEW } } } else { ArtifactCommandWorkStep::Pending { stage: STAGE, preview: if self.tool == GOTO_ACTION { GOTO_PREVIEW } else { PREVIEW } } }),
        }
    }

    fn empty(&self) -> bool { self.scan.is_none() && self.path.is_empty() && self.discovery.is_empty() }
    fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.scan.is_some() { Ok(FindScan::birth_demand()) }
        else if !self.path.is_empty() { Ok(self.path.close_demand()) }
        else { self.discovery.close_demand(copy) }
    }
}

pub fn contract() -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(RAW_BYTES, 4096, 1, 1 << 20, 7500) }
pub struct CellNavigationFactory<A> { keys: [ToolFactoryKey; 2], owner: PhantomData<fn() -> A> }
impl<A> CellNavigationFactory<A> { pub fn new(controller: &str) -> Self { Self { keys: [ToolFactoryKey::new(controller, ACTION), ToolFactoryKey::new(controller, GOTO_ACTION)], owner: PhantomData } } }
impl<A> ToolJobFactory for CellNavigationFactory<A> where A: ArtifactApp<Snapshot = XlsxSnapshot>, A::Command: NavigationIntent {
    type Payload = ArtifactRetainedCommandPayload<A>;
    type Job = ArtifactRetainedCommandJob<A>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "stdio.xlsx.cell-navigation-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}
impl<A> ArtifactOwnedToolJobFactory for CellNavigationFactory<A> where A: ArtifactApp<Snapshot = XlsxSnapshot>, A::Command: NavigationIntent {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = &[ACTION, GOTO_ACTION];
    const DOCUMENT_SCHEMA: &'static str = A::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: ACTION, lanes: &[ArtifactToolPublicationLane::Interaction] },
        ArtifactToolPublicationContract { tool_id: GOTO_ACTION, lanes: &[ArtifactToolPublicationLane::Interaction] },
    ];
}
pub fn build<A>(request: &mut Option<ArtifactOwnedToolJobRequest<A>>, output: &mut Option<ErasedToolJob>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>
where A: ArtifactApp<Snapshot = XlsxSnapshot>, A::Command: NavigationIntent {
    let Some(tool) = request.as_ref().map(|request| match request.tool_id.as_str() {
        ACTION => ACTION,
        GOTO_ACTION => GOTO_ACTION,
        _ => "",
    }).filter(|tool| !tool.is_empty()) else { return Ok(false); };
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, |command| match command.navigation_intent().map(|args| args.destination) {
        Some(CellDestination::Find(_)) => ACTION,
        Some(CellDestination::GoTo { .. }) => GOTO_ACTION,
        None => "",
    }, RAW_BYTES, 1, false, |_| FindWork::new(tool))
}
