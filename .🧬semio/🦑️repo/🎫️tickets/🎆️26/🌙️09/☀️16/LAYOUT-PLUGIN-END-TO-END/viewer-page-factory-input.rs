use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{ArtifactToolPublicationContract, ArtifactToolPublicationLane, HistoryView, InteractiveJobClassification, NoDraftMutation, ToolExecutionContract, ToolFactoryKey, ViewerApp};

const VIEW_PAGE_TOOL: &str = "setActivePage";
const VIEW_PAGE_TOOLS: &[&str] = &[VIEW_PAGE_TOOL];
const VIEW_PAGE_RAW_BYTES: usize = 8_192;

fn viewer_page_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(VIEW_PAGE_RAW_BYTES, 1, 1, 16_384, 7_500)
}

fn viewer_page_extent(_command: &LayoutViewCommand, _snapshot: &LayoutSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

fn viewer_page_reduce(
    command: &LayoutViewCommand,
    snapshot: &LayoutSnapshot,
    _config: &NoConfig,
    _history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<LayoutViewer>>>,
    _operation: &semio_plugin::AppOperationContext,
) -> Result<semio_plugin::Emit<LayoutMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    viewer_page_emit(command, snapshot, context.and_then(|value| value.view_state.as_deref()), context.and_then(|value| value.window_config.as_ref()))
}

struct ViewerPageFactory { keys: Vec<ToolFactoryKey> }
impl ViewerPageFactory {
    fn new(controller: &str) -> Self {
        Self { keys: VIEW_PAGE_TOOLS.iter().map(|tool| ToolFactoryKey::new(controller, *tool)).collect() }
    }
}
impl semio_plugin::ToolJobFactory for ViewerPageFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<LayoutViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<LayoutViewer>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "layout.viewer.page-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { viewer_page_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: VIEW_PAGE_RAW_BYTES, checkpoint_resume: false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for ViewerPageFactory {
    type Owner = ViewerApp<LayoutViewer>;
    const TOOL_IDS: &'static [&'static str] = VIEW_PAGE_TOOLS;
    const DOCUMENT_SCHEMA: &'static str = LAYOUT_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: VIEW_PAGE_TOOL, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ];
}
