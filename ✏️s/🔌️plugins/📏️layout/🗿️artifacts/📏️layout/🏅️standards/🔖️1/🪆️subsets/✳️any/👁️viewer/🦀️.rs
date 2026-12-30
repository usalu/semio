//! 👁️ Layout viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `LayoutViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<LayoutViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use crate::modes::view;
use crate::modes::view::windows::preview;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{LAYOUT_DIALECT, LAYOUT_DOCUMENT_SCHEMA};
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::app::InteractionView;
use semio_plugin::{ArtifactView, ArtifactViewer, ConfigView, Fault, NoConfig, NoConfigMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, ViewEmit, Viewer};
use semio_framework_2d_compute::EngineHandles;

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum LayoutViewCommand {
    #[dsl(key = "setActivePage")]
    SetActivePage { page_id: String },
    #[dsl(key = "setCamera")]
    SetCamera { #[dsl(block)] camera: semio_s_artifact_layout_layout_model::LayoutCamera },
}

impl Default for LayoutViewCommand {
    fn default() -> Self { Self::SetActivePage { page_id: String::new() } }
}

impl LayoutViewCommand {
    fn action_id(&self) -> &'static str {
        match self { Self::SetActivePage { .. } => VIEW_PAGE_TOOL, Self::SetCamera { .. } => VIEW_CAMERA_TOOL }
    }
}

impl protocol::OpBinary for LayoutViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = VIEW_PAGE_TOOLS;
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(key, _)| *key == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: "viewer page variant missing".into() })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut output = Vec::with_capacity(body.len() + 3);
        output.push(1);
        store::pack_rt::write_varint_u64(&mut output, ordinal as u64);
        output.extend_from_slice(&body);
        Ok(output)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        if reader.read_u8()? != 1 { return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: "viewer page format".into() }); }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: "viewer page variant".into() })?;
        let spec = (spec_fn.ordinary)();
        let (record, _) = store::pack_rt::decode_record_body(&bytes[reader.position()..], &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }

}

fn viewer_page_command(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<LayoutViewCommand, Fault> {
    match action {
        VIEW_PAGE_TOOL => {
            let page_id = args.and_then(|args| args.get("pageId").or_else(|| args.get("value"))).and_then(semio_framework_value::DslValue::as_str).ok_or_else(|| Fault::from("layout-viewer-page-required"))?;
            Ok(LayoutViewCommand::SetActivePage { page_id: page_id.into() })
        }
        VIEW_CAMERA_TOOL => {
            let value = args.and_then(|args| args.get("camera").or(Some(args))).ok_or_else(|| Fault::from("layout-viewer-camera-required"))?;
            let camera = <semio_s_artifact_layout_layout_model::LayoutCamera as semio_framework_value::FromValue>::from_value(value.clone()).map_err(|_| Fault::from("layout-viewer-camera-invalid"))?;
            Ok(LayoutViewCommand::SetCamera { camera })
        }
        _ => Err(Fault::from("layout-viewer-unknown-command")),
    }
}

fn viewer_page<'a>(snapshot: &'a LayoutSnapshot, active: &str) -> Option<&'a semio_s_artifact_layout_layout_model::Page> {
    snapshot.pages.iter().find(|page| page.id == active).or_else(|| snapshot.pages.first())
}

fn viewer_page_emit(
    command: &LayoutViewCommand,
    snapshot: &LayoutSnapshot,
    view: Option<&semio_plugin::ViewModel>,
    window: Option<&semio_plugin::WindowConfigSnapshot>,
) -> Result<semio_plugin::Emit<LayoutMutation, NoConfigMutation, semio_plugin::NoDraftMutation>, Fault> {
    let view = view.ok_or_else(|| Fault::from("layout-viewer-window-required"))?;
    let mut config = preview::config::from_snapshot(window);
    match command {
        LayoutViewCommand::SetActivePage { page_id } => {
            if !snapshot.pages.iter().any(|page| page.id == *page_id) { return Err(Fault::from("layout-viewer-page-missing")); }
            config.active_page_id = page_id.clone();
        }
        LayoutViewCommand::SetCamera { camera } => {
            if !camera.x.is_finite() || !camera.y.is_finite() || !camera.zoom.is_finite() || camera.zoom <= 0.0 { return Err(Fault::from("layout-viewer-camera-invalid")); }
            config.camera = camera.clone();
        }
    }
    let mutation = preview::config::addressed(view, config)?;
    Ok(semio_plugin::Emit { window_config_mutations: vec![mutation], ..Default::default() })
}

use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{ArtifactToolPublicationContract, ArtifactToolPublicationLane, HistoryView, InteractiveJobClassification, NoDraftMutation, ToolExecutionContract, ToolFactoryKey, ViewerApp};

const VIEW_PAGE_TOOL: &str = "setActivePage";
const VIEW_CAMERA_TOOL: &str = "setCamera";
const VIEW_PAGE_TOOLS: &[&str] = &[VIEW_PAGE_TOOL, VIEW_CAMERA_TOOL];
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
        ArtifactToolPublicationContract { tool_id: VIEW_CAMERA_TOOL, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ];
}


//#region 🔖️Viewer
#[derive(Clone, Copy)]
pub struct LayoutViewer;

fn install_viewer_text_fonts(read: impl Fn(&str) -> Option<&'static [u8]>) -> Result<(), semio_s_artifact_layout_layout_engine::scene::text_fonts::TextFontsInstallError> {
    semio_s_artifact_layout_layout_engine::scene::text_fonts::install_package_text_fonts(read)
}

impl Default for LayoutViewer {
    fn default() -> Self {
        use semio_s_artifact_layout_layout_engine::scene::text_fonts::TextFontsInstallError;
        match install_viewer_text_fonts(semio_plugin::reactor::package_asset) {
            Ok(()) | Err(TextFontsInstallError::AlreadyInstalled | TextFontsInstallError::PackageAssetMissing { .. }) => {}
            Err(error) => eprintln!("[ERROR] layout viewer: the host's built-in text fonts were refused: {error}"),
        }
        Self
    }
}

impl ArtifactViewer for LayoutViewer {
    type Members = semio_s_artifact_layout_layout_host::LayoutDrawingMembers;
    type Snapshot = LayoutSnapshot;
    type Mutation = LayoutMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = LayoutViewCommand;

    const DIALECT: Dialect = LAYOUT_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = LAYOUT_DOCUMENT_SCHEMA;

fn command_id(command: &Self::Command) -> &'static str { command.action_id() }

fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
    if let Some(fault) = original_fault.take() { return Err(fault); }
    viewer_page_command(action, args.as_ref())
}

fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
    registry.register::<preview::config::ViewerPageOwner>()
}

fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
    let controller = registry.controller_id().to_string();
    registry.register(ViewerPageFactory::new(&controller))
}

fn build_tool_job(
    request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<ViewerApp<Self>>>,
    output: &mut Option<semio_plugin::ErasedToolJob>,
    _construction: &mut semio_plugin::__job::OriginalConstructionAdmission,
    cx: &mut semio_plugin::__job::StepContext<'_>,
) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    if !VIEW_PAGE_TOOLS.contains(&original.tool_id.as_str()) { return Ok(false); }
    if original.command.action_id() != original.tool_id { return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "viewer page command differs from its tool").into()); }
    let tool_id = original.command.action_id();
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, LayoutViewCommand::action_id, VIEW_PAGE_RAW_BYTES, 1, false, |_| BoundedArtifactCommandWork::new(tool_id, viewer_page_reduce, viewer_page_extent))
}

semio_plugin::bounded_first_step_tool_proofs! {
    owner: ViewerApp<LayoutViewer>,
    owner_file: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
    controller: "s.layout.layout@1/*#viewer",
    artifact_schema: "layout.layout",
    factory: "ViewerPageFactory",
    factory_type: ViewerPageFactory,
    contract: ToolExecutionContract::bounded_first_step(8_192, 1, 1, 16_384, 7_500),
    tools: ["setActivePage", "setCamera"]
}

fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, Vec<semio_plugin::WindowMeasure>> {
    let Some(id) = view.window_id.as_deref() else { return Default::default() };
    if !view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == preview::WINDOW_KIND_ID) { return Default::default(); }
    let config = preview::config::current(cfg);
    let Some(page) = viewer_page(doc.snapshot, &config.active_page_id) else { return Default::default() };
    let items = doc.snapshot.pages.iter().map(|page| semio_plugin::MeasureSelectItem { id: format!("layout-page-{}",page.id), value: page.id.clone(), label: page.name.clone() }).collect();
    let label = match view.locale { semio_plugin::Locale::De => "Seite", semio_plugin::Locale::En => "Page" };
    let measure = semio_plugin::WindowMeasure::Select { id: "page".into(), label: Some(label.into()), value: page.id.clone(), items, on_change: semio_plugin::ActionDescriptor { controller_id: "s.layout.layout@1/*#viewer".into(), action: VIEW_PAGE_TOOL.into(), args: None } };
    std::collections::HashMap::from([(id.to_owned(), vec![measure])])
}



    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_layout_layout_host::layout_envelope_decode_owner_bundle())
    }

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_s_artifact_layout_layout_host::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_layout_layout_host::restore_drawing_children(snapshot)
            .map_err(|error| Fault::from(format!("layout child projection failed: {error}")))
    }

    fn reference_birth()->Option<fn()->Result<LayoutSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document())
    })}

    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(Fault::from("layout-viewer-retained-route-required"))
    }

    type RenderWork = semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork;

    fn uses_render_work(body_key: &str) -> bool { body_key == preview::BODY_KEY }

    fn begin_render_work(
        body_key: &str,
        cx: &mut semio_plugin::__job::StepContext<'_>,
    ) -> Result<Option<Self::RenderWork>, semio_plugin::__job::OriginalTurnFailure> {
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::RenderWork>(), depth: 1, ..Default::default() };
        if !Self::uses_render_work(body_key) || cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) {
            return Ok(None);
        }
        let work = Self::RenderWork::new();
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(work))
    }

    fn mounted_job_prepare_snapshot_read(_operation: semio_plugin::AppRenderOperationContext, snapshot: &Self::Snapshot, _windows: &semio_plugin::WindowConfigOwnerRegistry, _window_transients: &semio_plugin::WindowTransientOwnerRegistry, _view: Option<&semio_plugin::ViewModel>, _grant: semio_framework_value::RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
        semio_plugin::MountedSnapshotReadPreparation { ready: snapshot.references_drawing(), ..Default::default() }
    }

    fn render_work_demand(work: &Self::RenderWork, maximum_body_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        work.demand(maximum_body_bytes)
    }

    fn render_with_work_context(
        work: &mut Self::RenderWork,
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        _body_key: &str,
        _source: &std::sync::Arc<Self::Snapshot>,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &InteractionView<'_>,
        cx: &mut semio_plugin::__job::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        if work.needs_inputs() {
            let config = preview::config::current(cfg);
            let input = semio_s_artifact_layout_layout_engine::render_work::CanvasRenderInput::preview(
                &config.active_page_id,
                [config.camera.x, config.camera.y, config.camera.zoom],
            );
            work.prepare(doc.snapshot, input).map_err(|_| semio_framework_value::ValueError::literal(
                semio_framework_value::ValueRefusalKind::InvalidValue, "layout viewer render preparation failed",
            ))?;
            cx.consume_fuel(1);
            return Ok(None);
        }
        if !work.advance(doc.snapshot, Some(doc), cx)? { return Ok(None); }
        work.take_tree(preview::SURFACE_ID, preview::canvas_name(view_state.locale)).map(Some).map_err(Into::into)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let node = match body_key {
            preview::BODY_KEY => preview::render(doc.snapshot, &preview::config::current(cfg), view_state.locale)?,
            _ => return semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(format!("Unknown body: {body_key}"))),
        };
        Ok(semio_plugin::built_to_component_tree(node))
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_layout_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(LAYOUT_DIALECT)
        .document(["semio", "layout"])
        .icon_id("layout")
        .mode_def(view::definition())
        .default_mode_id(view::LAYOUT_VIEW_MODE_VIEW)
        .window_kind_def(preview::definition())
        .default_layout(view::layout())
        .action_with(semio_plugin::ActionDefinition::bounded_catalog(
            VIEW_PAGE_TOOL,
            semio_ui_locale::LocalizedLabel::native("Set Active Page", "Aktive Seite festlegen"),
            semio_plugin::ActionKind::View,
        ).with_args(vec![semio_plugin::ActionArgDef::text("value", semio_ui_locale::LocalizedLabel::native("Page", "Seite")).required()]).in_palette(false))
        .action_with(semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::new(VIEW_CAMERA_TOOL, semio_ui_locale::LocalizedLabel::native("Set Camera", "Kamera festlegen"), semio_plugin::ActionKind::View, "camera") })
        .window_kind_action_refs(preview::WINDOW_KIND_ID, vec![VIEW_PAGE_TOOL.into(), VIEW_CAMERA_TOOL.into()])
        .action_audience(VIEW_CAMERA_TOOL, semio_plugin::CapabilityAudience::Chrome)
        .action_interactive_job(VIEW_CAMERA_TOOL, semio_plugin::InteractiveJobClassification::Migrated)
        .action_audience(VIEW_PAGE_TOOL, semio_plugin::CapabilityAudience::Chrome)
        .action_interactive_job(VIEW_PAGE_TOOL, semio_plugin::InteractiveJobClassification::Migrated)
        .build_definition()
}

//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🪢️TaxonomyMounts
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "🎭️modes/👁️view/🦀️.rs"]
    pub mod view;
}
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
//#endregion 🪢️TaxonomyMounts
