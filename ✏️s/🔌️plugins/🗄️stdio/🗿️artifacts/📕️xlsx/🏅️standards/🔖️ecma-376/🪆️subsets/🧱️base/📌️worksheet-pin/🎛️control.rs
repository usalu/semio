//! 🎛️ Worksheet choice control and retained publication for one grid window.

use super::{
    WorksheetPin,
    config::{WorksheetPinOwner, addressed, current},
};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_os_kernel as protocol;
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::ToolJobFactory;
use semio_plugin::app::ArtifactOwnedToolJobContext;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{
    ActionArgDef, ActionDefinition, ActionDescriptor, ActionKind, AppOperationContext, ArtifactApp, ArtifactBoundedFirstStepProof, ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolPublicationContract,
    ArtifactToolPublicationLane, ConfigView, Emit, ErasedToolJob, Fault, InteractiveJobClassification, MeasureSelectItem, ToolExecutionContract, ToolFactoryKey, ViewModel, WindowKindDefinition, WindowMeasure,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::project_worksheet_index, snapshot::XlsxSnapshot};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::HashMap;
use std::marker::PhantomData;

pub const ACTION: &str = "set-worksheet-pin";
const FOLLOW: &str = "navigator";
const SHEET: &str = "sheet:";
const RAW_BYTES: usize = 4096;

pub fn definition(mut grid: WindowKindDefinition) -> WindowKindDefinition {
    let mut action = ActionDefinition::bounded_catalog(ACTION, LocalizedLabel::native("Displayed Worksheet", "Angezeigtes Arbeitsblatt"), ActionKind::View).describe(LocalizedLabel::native("Chooses which worksheet of the workbook the editor keeps on display, without changing any cell content.", "Legt fest, welches Arbeitsblatt der Arbeitsmappe im Editor angezeigt bleibt, ohne Zellinhalte zu verändern."))
        .with_args([ActionArgDef::text("value", LocalizedLabel::native("Worksheet", "Arbeitsblatt")).required()])
        .in_palette(false);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    grid.actions.push(action);
    grid
}

pub fn measures<C>(snapshot: &XlsxSnapshot, cfg: &ConfigView<'_, C>, view: &ViewModel, controller: &str) -> HashMap<String, Vec<WindowMeasure>> {
    measures_for(snapshot, cfg, view, controller, false)
}

/// 👁️ Limits the viewer's worksheet selector to visible sheets.
pub fn viewer_measures<C>(snapshot: &XlsxSnapshot, cfg: &ConfigView<'_, C>, view: &ViewModel, controller: &str) -> HashMap<String, Vec<WindowMeasure>> {
    measures_for(snapshot, cfg, view, controller, true)
}

fn measures_for<C>(snapshot: &XlsxSnapshot, cfg: &ConfigView<'_, C>, view: &ViewModel, controller: &str, visible_only: bool) -> HashMap<String, Vec<WindowMeasure>> {
    use semio_plugin::WindowConfigOwner;
    let Some(window) = view.window_id.as_ref().and_then(|id| view.window_instances.iter().find(|window| &window.id == id)) else { return HashMap::new() };
    if window.window_kind_id != WorksheetPinOwner::WINDOW_KIND_ID {
        return HashMap::new();
    }
    let sheets = if visible_only { super::viewer_worksheets(snapshot).ok() } else { project_worksheet_index(snapshot).ok() };
    let Some(sheets) = sheets else { return HashMap::new() };
    let (label, follow, unavailable) = match view.locale {
        Locale::De => ("Arbeitsblatt", "Navigator folgen", "Arbeitsblatt nicht verfügbar"),
        _ => ("Worksheet", "Follow Navigator", "Worksheet unavailable"),
    };
    let mut items = vec![MeasureSelectItem { id: FOLLOW.into(), value: FOLLOW.into(), label: follow.into() }];
    items.extend(sheets.iter().map(|(id, name)| {
        let value = format!("{SHEET}{id}");
        MeasureSelectItem { id: value.clone(), value, label: name.clone() }
    }));
    let value = current(cfg).and_then(|pin| pin.relationship_id.as_deref()).map_or_else(|| FOLLOW.into(), |id| format!("{SHEET}{id}"));
    if !items.iter().any(|item| item.value == value) {
        items.push(MeasureSelectItem { id: value.clone(), value: value.clone(), label: unavailable.into() });
    }
    HashMap::from([(
        window.id.clone(),
        vec![WindowMeasure::Select { id: "xlsx-displayed-worksheet".into(), label: Some(label.into()), value, items, on_change: ActionDescriptor { controller_id: controller.into(), action: ACTION.into(), args: None } }],
    )])
}

pub fn parse(args: Option<&DslValue>) -> Result<WorksheetPin, Fault> {
    let value = semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")?;
    let relationship_id = if value == FOLLOW { None } else { Some(value.strip_prefix(SHEET).filter(|id| !id.is_empty()).ok_or_else(|| Fault::from("invalid worksheet choice"))?.to_owned()) };
    Ok(WorksheetPin { relationship_id })
}

pub trait PinIntent {
    fn pin_intent(&self) -> Option<Option<&str>>;
}

impl PinIntent for semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand> {
    fn pin_intent(&self) -> Option<Option<&str>> {
        use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
        use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
        let SnapshotEditingCommand::Native(XlsxEditorCommand::SetWorksheetPin { relationship_id }) = self else { return None };
        Some(relationship_id.as_deref())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
pub enum ViewerPinCommand {
    Pin(WorksheetPin),
    OpenLink(super::open_link::OpenLinkIntent),
}

impl Default for ViewerPinCommand {
    fn default() -> Self { Self::Pin(WorksheetPin::default()) }
}

impl PinIntent for ViewerPinCommand {
    fn pin_intent(&self) -> Option<Option<&str>> {
        match self { Self::Pin(pin) => Some(pin.relationship_id.as_deref()), Self::OpenLink(_) => None }
    }
}

impl protocol::OpBinary for ViewerPinCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = &[ACTION, super::open_link::ACTION];

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(protocol::pack_rt::encode_wire_value(&self.to_value()))
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail: String| protocol::ProtocolError::Malformed { what: "worksheet pin command", offset: 0, detail };
        let value = protocol::pack_rt::decode_wire_value(bytes).map_err(|error| malformed(error.to_string()))?;
        Self::from_value(value).map_err(|error| malformed(error.to_string()))
    }
}

pub fn contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(RAW_BYTES, 1, 1, 16_384, 7_500)
}

pub struct WorksheetPinFactory<A> {
    keys: [ToolFactoryKey; 1],
    owner: PhantomData<fn() -> A>,
}

impl<A> WorksheetPinFactory<A> {
    pub fn new(controller: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller, ACTION)], owner: PhantomData }
    }
}

impl<A: ArtifactApp<Snapshot = XlsxSnapshot>> ToolJobFactory for WorksheetPinFactory<A>
where
    A::Command: PinIntent,
{
    type Payload = ArtifactRetainedCommandPayload<A>;
    type Job = ArtifactRetainedCommandJob<A>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        "stdio.xlsx.worksheet-pin-command.v1"
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RAW_BYTES, checkpoint_resume: false);
}

impl<A: ArtifactApp<Snapshot = XlsxSnapshot>> ArtifactOwnedToolJobFactory for WorksheetPinFactory<A>
where
    A::Command: PinIntent,
{
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = &[ACTION];
    const DOCUMENT_SCHEMA: &'static str = A::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: ACTION, lanes: &[ArtifactToolPublicationLane::WindowConfig] }];
}

pub fn proof<A: ArtifactApp<Snapshot = XlsxSnapshot>>(file: &'static str, controller: &'static str) -> ArtifactBoundedFirstStepProof
where
    A::Command: PinIntent,
{
    ArtifactBoundedFirstStepProof::new::<A>(file, controller, "WorksheetPinFactory", ACTION, A::DOCUMENT_SCHEMA, contract()).with_factory_type::<A, WorksheetPinFactory<A>>()
}

pub fn build<A: ArtifactApp<Snapshot = XlsxSnapshot>>(request: &mut Option<ArtifactOwnedToolJobRequest<A>>, output: &mut Option<ErasedToolJob>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>
where
    A::Command: PinIntent,
{
    if !request.as_ref().is_some_and(|request| request.tool_id == ACTION) {
        return Ok(false);
    }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(
        request,
        output,
        cx,
        |command| if command.pin_intent().is_some() { ACTION } else { "" },
        RAW_BYTES,
        1,
        false,
        |_| BoundedArtifactCommandWork::new(ACTION, reduce::<A>, |_, _, _| Some(1)),
    )
}

fn reduce<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
    command: &A::Command,
    _snapshot: &XlsxSnapshot,
    _config: &A::Config,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&ArtifactOwnedToolJobContext<A>>,
    _operation: &AppOperationContext,
) -> Result<Emit<A::Mutation, A::ConfigMutation, A::DraftMutation>, Fault>
where
    A::Command: PinIntent,
{
    let relationship = command.pin_intent().ok_or_else(|| Fault::from("expected a worksheet pin command"))?;
    let view = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("a worksheet pin requires a grid window"))?;
    let pin = WorksheetPin { relationship_id: relationship.map(str::to_owned) };
    Ok(Emit {
        window_config_mutations: vec![addressed(view, pin)?],
        ui_scope: semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec!["framework.window.table".into()], panel_bodies: vec![], utilities: false, tools: false, engagements: true, measures: true, labels: false },
        ..Default::default()
    })
}

/// 🪟️ Registers the retained worksheet option for a read-only XLSX surface.
#[macro_export]
macro_rules! xlsx_worksheet_pin_viewer {
    (owner_file: $file:literal, controller: $controller:literal) => {
        fn command_id(command: &Self::Command) -> &'static str {
            match command {
                $crate::control::ViewerPinCommand::Pin(_) => $crate::control::ACTION,
                $crate::control::ViewerPinCommand::OpenLink(_) => $crate::open_link::ACTION,
            }
        }

        fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<semio_plugin::Fault>) -> Result<Self::Command, semio_plugin::Fault> {
            if let Some(fault) = original_fault.take() {
                return Err(fault);
            }
            match action {
                $crate::control::ACTION => $crate::control::parse(args.as_ref()).map($crate::control::ViewerPinCommand::Pin),
                $crate::open_link::ACTION => $crate::open_link::parse(args.as_ref()).map($crate::control::ViewerPinCommand::OpenLink),
                _ => Err(semio_plugin::Fault::from("unknown XLSX viewer action")),
            }
        }

        fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
            vec![
                $crate::control::proof::<semio_plugin::ViewerApp<Self>>($file, $controller),
                $crate::open_link_job::proof::<semio_plugin::ViewerApp<Self>>($file, $controller),
            ]
        }

        fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::ViewerApp<Self>>) -> Result<(), semio_plugin::Fault> {
            let factory = $crate::control::WorksheetPinFactory::<semio_plugin::ViewerApp<Self>>::new(registry.controller_id());
            registry.register(factory)?;
            registry.register($crate::open_link_job::OpenLinkFactory::<semio_plugin::ViewerApp<Self>>::new(registry.controller_id()))
        }

        fn build_tool_job(
            request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::ViewerApp<Self>>>,
            output: &mut Option<semio_plugin::ErasedToolJob>,
            _construction: &mut semio_plugin::__job::OriginalConstructionAdmission,
            cx: &mut semio_plugin::__job::StepContext<'_>,
        ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
            if request.as_ref().is_some_and(|request| request.tool_id == $crate::open_link::ACTION) {
                return $crate::open_link_job::build(request, output, cx);
            }
            $crate::control::build(request, output, cx)
        }
    };
}

#[cfg(test)]
mod viewer_command_tests {
    use super::*;
    use protocol::OpBinary;

    #[test]
    fn viewer_commands_round_trip_without_url_authority() {
        let commands = [
            ViewerPinCommand::Pin(WorksheetPin { relationship_id: Some("rId1".into()) }),
            ViewerPinCommand::OpenLink(super::super::open_link::OpenLinkIntent {
                instance: 7, revision: "a".repeat(64), window: "grid".into(), sheet: "rId1".into(), sheet_name: "Sheet 1".into(), source: "A1".into(),
            }),
        ];
        for command in commands {
            assert_eq!(ViewerPinCommand::decode_op(&command.encode_op().unwrap()).unwrap(), command);
        }
    }
}
