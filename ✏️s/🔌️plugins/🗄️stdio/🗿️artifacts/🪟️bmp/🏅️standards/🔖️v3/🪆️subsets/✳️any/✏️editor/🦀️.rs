//! ✏️ `bmp` editor (any) — `ArtifactEditor` surface built on the frozen
//! `ImageWindowKit` window kit (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.6).
//! Keeps the native image preview while retained Details actions publish typed artifact mutations.
//! MUST NOT be reached by the sibling `viewer` module (`policyViewerPurityBreaches`).

use crate::editor::bmp::modes::edit;
use crate::editor::bmp::modes::edit::windows::main;
use crate::standards::v_v3::subsets::any::schema::mutations::BmpMutation;

use crate::standards::v_v3::subsets::any::schema::snapshot::BmpSnapshot;
use crate::{BMP_DIALECT, STDIO_BMP_DOCUMENT_SCHEMA};
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::retained_command::{ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactBoundedFirstStepProof;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactStoreInitializationJob;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::ToolJobFactoryError;
use semio_plugin::ToolOperationSpec;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_stdio_contract::editing;

#[path = "🎭️modes/✏️edit/🎮️commands/🎨️paint-region/🦀️.rs"]
pub(crate) mod paint_region;

pub(crate) use semio_s_artifact_stdio_bmp_editor::editor::bmp::publication;

//#region 🔖️Command
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum BmpNativeEditCommand {
    PaintIndexedRegion(paint_region::PaintIndexedRegionCommand),
    PaintDirectRegion(paint_region::PaintDirectRegionCommand),
    /// 🎬️ Navbar example picker payload.
    SetActiveExample {
        example_id: String,
    },
}

impl protocol::OpBinary for BmpNativeEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = STDIO_BMP_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "bmp-edit-command", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "bmp-edit-command", offset: 0, detail: error.to_string() })
    }
}
semio_s_artifact_stdio_contract::snapshot_editing_command_roster!(BmpNativeEditCommand, [semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, paint_region::INDEXED_ACTION_ID, paint_region::DIRECT_ACTION_ID]);
pub type BmpEditCommand = editing::SnapshotEditingCommand<BmpNativeEditCommand>;
//#endregion 🔖️Command

const STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID];
const STDIO_BMP_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, paint_region::INDEXED_ACTION_ID, paint_region::DIRECT_ACTION_ID];
const STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.bmp.tool-command.v1";
const STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;
const STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };
fn bmp_editor_example_snapshot(example_id: &str) -> BmpSnapshot {
    if example_id == crate::examples::demo::ID {
        <BmpSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        BmpSnapshot::default()
    }
}
fn bmp_editor_native_command_id(command: &BmpNativeEditCommand) -> &'static str {
    match command {
        BmpNativeEditCommand::PaintIndexedRegion(_) => paint_region::INDEXED_ACTION_ID,
        BmpNativeEditCommand::PaintDirectRegion(_) => paint_region::DIRECT_ACTION_ID,
        BmpNativeEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    }
}
fn bmp_editor_command_id(command: &BmpEditCommand) -> &'static str {
    editing::snapshot_editing_command_id(command, bmp_editor_native_command_id)
}
fn bmp_editor_native_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<BmpNativeEditCommand, Fault> {
    match action {
        paint_region::INDEXED_ACTION_ID => Ok(BmpNativeEditCommand::PaintIndexedRegion(paint_region::PaintIndexedRegionCommand::from_action(args)?)),
        paint_region::DIRECT_ACTION_ID => Ok(BmpNativeEditCommand::PaintDirectRegion(paint_region::PaintDirectRegionCommand::from_action(args)?)),
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(BmpNativeEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not a BMP editor action"))),
    }
}
pub fn bmp_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<BmpEditCommand, Fault> {
    editing::snapshot_editing_command_from_action(action, args, bmp_editor_native_command_from_action)
}
fn bmp_editor_retained_extent(command: &BmpEditCommand, _snapshot: &BmpSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, BmpEditCommand::Native(BmpNativeEditCommand::SetActiveExample { .. })).then_some(1)
}
fn bmp_editor_retained_reduce(
    command: &BmpEditCommand,
    _snapshot: &BmpSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<BmpEditor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<BmpMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        BmpEditCommand::Native(BmpNativeEditCommand::SetActiveExample { example_id }) => {
            Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&bmp_editor_example_snapshot(example_id), STDIO_BMP_DOCUMENT_SCHEMA)], ..Default::default() })
        }
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}
struct BmpEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}
impl BmpEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl ToolJobFactory for BmpEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<BmpEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<BmpEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::bounded_first_step(STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for BmpEditorExampleFactory {
    type Owner = EditorApp<BmpEditor>;
    const TOOL_IDS: &'static [&'static str] = STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_BMP_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT];
}
const STDIO_BMP_PAINT_REGION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: paint_region::INDEXED_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: paint_region::DIRECT_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
];
const fn bmp_editor_paint_region_execution_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(paint_region::MAXIMUM_RAW_BYTES, 64, paint_region::CAPACITY.work_items() as u64, 65_536, 7_500)
}
struct BmpPaintRegionFactory {
    keys: Vec<ToolFactoryKey>,
}
impl BmpPaintRegionFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: paint_region::TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl ToolJobFactory for BmpPaintRegionFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<BmpEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<BmpEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        paint_region::PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        bmp_editor_paint_region_execution_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: paint_region::MAXIMUM_RAW_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for BmpPaintRegionFactory {
    type Owner = EditorApp<BmpEditor>;
    const TOOL_IDS: &'static [&'static str] = paint_region::TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_BMP_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = STDIO_BMP_PAINT_REGION_CONTRACTS;
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct BmpEditor;

impl ArtifactEditor for BmpEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = BmpSnapshot;
    type Mutation = BmpMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = BmpEditCommand;

    const DIALECT: Dialect = BMP_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_BMP_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.bmp@v3", extension: ".bmp", media_type: "image/bmp", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        crate::standards::v_v3::subsets::any::io::encode_bmp(snapshot).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        crate::standards::v_v3::subsets::any::io::decode_bmp(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    fn bounded_first_step_tool_proofs() -> Vec<ArtifactBoundedFirstStepProof> {
        const OWNER_FILE: &str = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        const CONTROLLER: &str = "s.stdio.bmp@v3/*#editor";
        let mut proofs = vec![ArtifactBoundedFirstStepProof::new::<EditorApp<BmpEditor>>(
            OWNER_FILE,
            CONTROLLER,
            "BmpEditorExampleFactory",
            semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
            "stdio.bmp",
            ToolExecutionContract::bounded_first_step(STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        )
        .with_factory_type::<EditorApp<BmpEditor>, BmpEditorExampleFactory>()];
        for tool_id in paint_region::TOOL_IDS {
            proofs.push(
                ArtifactBoundedFirstStepProof::new::<EditorApp<BmpEditor>>(OWNER_FILE, CONTROLLER, "BmpPaintRegionFactory", tool_id, "stdio.bmp", bmp_editor_paint_region_execution_contract())
                    .with_factory_type::<EditorApp<BmpEditor>, BmpPaintRegionFactory>(),
            );
        }
        proofs.extend(editing::snapshot_edit_bounded_first_step_proofs::<Self>(OWNER_FILE, CONTROLLER, "stdio.bmp"));
        proofs
    }
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(BmpEditorExampleFactory::new(registry.controller_id()))?;
        registry.register(BmpPaintRegionFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)
    }
    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) {
            return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx);
        }
        if paint_region::TOOL_IDS.contains(&original.tool_id.as_str()) {
            if bmp_editor_command_id(&original.command) != original.tool_id {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-bmp-paint-region-tool-mismatch").into());
            }
            
            let tool_id = paint_region::TOOL_IDS.iter().copied().find(|tool_id| *tool_id == original.tool_id).expect("checked BMP paint tool");
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, bmp_editor_command_id, paint_region::MAXIMUM_RAW_BYTES, paint_region::CAPACITY.work_items(), false, |request| paint_region::PaintRegionWork::new(tool_id));
        }
        if !STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if bmp_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, bmp_editor_command_id, STDIO_BMP_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, bmp_editor_retained_reduce, bmp_editor_retained_extent))
    }
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(publication::factory())
    }
    fn build_document_store_initialization_job(
        envelope: store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: protocol::ActorId,
    ) -> Result<ArtifactStoreInitializationJob<Self::Snapshot, Self::Mutation>, store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>> {
        Ok(semio_plugin::bounded_document_store_initialization_job::<_,_,::semio_os_kernel::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>(envelope, STDIO_BMP_DOCUMENT_SCHEMA, operation, generation, actor))
    }
    fn command_id(command: &Self::Command) -> &'static str {
        bmp_editor_command_id(command)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        bmp_editor_command_from_action(action, args)
    }

    fn reference_birth()->Option<fn()->Result<Self::Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(BmpSnapshot::default())
    })}

    fn handle(
        command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            BmpEditCommand::Edit(event) => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            BmpEditCommand::Native(BmpNativeEditCommand::SetActiveExample { example_id }) => {
                Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&bmp_editor_example_snapshot(example_id), STDIO_BMP_DOCUMENT_SCHEMA)], ..Default::default() })
            }
            BmpEditCommand::Native(BmpNativeEditCommand::PaintIndexedRegion(_) | BmpNativeEditCommand::PaintDirectRegion(_)) => Err(Fault::from("BMP region painting requires the cancellable retained route")),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.bmp@v3/*#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, view_state.locale, "s.stdio.bmp@v3/*#editor", &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY))
                .map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source(doc, view_state.locale)
                .map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor

impl editing::SnapshotEditingEditor for BmpEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command {
            BmpEditCommand::Edit(event) => Some(event),
            BmpEditCommand::Native(_) => None,
        }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &crate::editor::bmp::edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        use crate::schema::mutations::{BmpMutation, ReplaceSamples};
        use crate::schema::snapshot::{BmpNativeSample, BmpPixels, BmpRegion};
        if let Some(mutations) = palette_edit(event, snapshot)? { return Ok(Some(mutations)); }
        let editing::SnapshotEditEvent::SetValue { path, value: semio_framework_value::DslValue::Number(number) } = event else { return Ok(None) };
        let image = &snapshot.image;
        let value = u32::try_from(number.as_u64().ok_or_else(|| Fault::from("a BMP sample is an unsigned integer"))?).map_err(|_| Fault::from("a BMP sample is a 32-bit unsigned integer"))?;
        let at = |ordinal: usize| -> Result<BmpRegion, Fault> {
            let width = image.width as usize;
            if width == 0 || ordinal >= width * image.height as usize {
                return Err(Fault::from(format!("sample {ordinal} is outside the image")));
            }
            Ok(BmpRegion { x: (ordinal % width) as u32, y: (ordinal / width) as u32, width: 1, height: 1 })
        };
        match (&image.pixels, path.strip_prefix("/image/pixels/")) {
            (BmpPixels::Indexed { .. }, Some(rest)) => {
                let Some(ordinal) = rest.strip_prefix("indices/").and_then(|ordinal| ordinal.parse::<usize>().ok()) else { return Ok(None) };
                let index = u8::try_from(value).map_err(|_| Fault::from("a palette index is an 8-bit unsigned integer"))?;
                Ok(Some(vec![BmpMutation::ReplaceSamples(ReplaceSamples { region: at(ordinal)?, indices: vec![index], samples: Vec::new() })]))
            }
            (BmpPixels::Direct { samples }, Some(rest)) => {
                let Some((ordinal, field)) = rest.strip_prefix("samples/").and_then(|rest| rest.split_once('/')) else { return Ok(None) };
                let Ok(ordinal) = ordinal.parse::<usize>() else { return Ok(None) };
                let mut sample: BmpNativeSample = *samples.get(ordinal).ok_or_else(|| Fault::from(format!("sample {ordinal} is outside the image")))?;
                match field {
                    "red" => sample.red = value,
                    "green" => sample.green = value,
                    "blue" => sample.blue = value,
                    "alpha" => sample.alpha = value,
                    "reserved" => sample.reserved = value,
                    _ => return Ok(None),
                }
                Ok(Some(vec![BmpMutation::ReplaceSamples(ReplaceSamples { region: at(ordinal)?, indices: Vec::new(), samples: vec![sample] })]))
            }
            _ => Ok(None),
        }
    }
}

/// 🌈️ Palette gestures of the Details pane: a channel edit sets one entry, an insert adds an entry in front of a position (`-` appends) and a remove drops an entry no sample uses; the header's `colors_used` follows the palette length.
fn palette_edit(event: &editing::SnapshotEditEvent, snapshot: &BmpSnapshot) -> Result<Option<Vec<BmpMutation>>, Fault> {
    use crate::schema::mutations::{InsertPaletteEntry, RemovePaletteEntry, SetPaletteEntry};
    let image = &snapshot.image;
    let number = |value: &semio_framework_value::DslValue, what: &str| -> Result<u8, Fault> {
        let semio_framework_value::DslValue::Number(number) = value else { return Err(Fault::from(format!("a palette {what} is a number"))) };
        number.as_u64().and_then(|value| u8::try_from(value).ok()).ok_or_else(|| Fault::from(format!("a palette {what} is an 8-bit unsigned integer")))
    };
    let colors_used_for = |length: usize| -> u32 { if length == 1usize << image.profile.bits_per_pixel() { 0 } else { length as u32 } };
    let position = |rest: &str| -> Option<usize> { if rest == "-" { Some(image.palette.len()) } else { rest.parse::<usize>().ok() } };
    match event {
        editing::SnapshotEditEvent::SetValue { path, value } => {
            let Some(rest) = path.strip_prefix("/image/palette/") else { return Ok(None) };
            let Some((ordinal, channel)) = rest.split_once('/') else { return Ok(None) };
            let Ok(index) = ordinal.parse::<usize>() else { return Ok(None) };
            let entry = image.palette.get(index).ok_or_else(|| Fault::from(format!("palette entry {index} is absent")))?;
            let (mut red, mut green, mut blue, mut reserved) = (entry.r, entry.g, entry.b, entry.reserved);
            match channel {
                "r" => red = number(value, "channel")?,
                "g" => green = number(value, "channel")?,
                "b" => blue = number(value, "channel")?,
                "reserved" => reserved = number(value, "reserved byte")?,
                _ => return Ok(None),
            }
            Ok(Some(vec![BmpMutation::SetPaletteEntry(SetPaletteEntry { index: index as u32, red, green, blue, reserved })]))
        }
        editing::SnapshotEditEvent::InsertValue { path, value } => {
            let Some(index) = path.strip_prefix("/image/palette/").and_then(position) else { return Ok(None) };
            let semio_framework_value::DslValue::Object(fields) = value else { return Err(Fault::from("a palette entry is an object with r, g and b")) };
            let channel = |name: &str| fields.iter().find(|(key, _)| key == name).map(|(_, value)| number(value, "channel")).transpose();
            let (Some(red), Some(green), Some(blue)) = (channel("r")?, channel("g")?, channel("b")?) else { return Err(Fault::from("a palette entry needs r, g and b")) };
            let reserved = channel("reserved")?.unwrap_or(0);
            Ok(Some(vec![BmpMutation::InsertPaletteEntry(InsertPaletteEntry { index: index as u32, red, green, blue, reserved, colors_used: colors_used_for(image.palette.len() + 1) })]))
        }
        editing::SnapshotEditEvent::RemoveValue { path } => {
            let Some(index) = path.strip_prefix("/image/palette/").and_then(|rest| rest.parse::<usize>().ok()) else { return Ok(None) };
            Ok(Some(vec![BmpMutation::RemovePaletteEntry(RemovePaletteEntry { index: index as u32, colors_used: colors_used_for(image.palette.len().saturating_sub(1)) })]))
        }
        _ => Ok(None),
    }
}

//#region 🔖️Manifest
pub fn create_bmp_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(BMP_DIALECT)
        .document(["semio", "bmp"])
        .icon_id("image")
        .mode_def(edit::definition())
        .default_mode_id(edit::MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition())
        .default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID))
        .command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(crate::examples::demo::ID, crate::examples::demo::label())], crate::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated)
        .command(paint_region::indexed_command())
        .action_describe(
            paint_region::INDEXED_ACTION_ID,
            LocalizedLabel::native("Paints palette indices directly without color matching and keeps duplicate palette identities distinct.", "Malt Palettenindizes direkt ohne Farbabgleich und erhält doppelte Palettenidentitäten."),
        )
        .action_interactive_job(paint_region::INDEXED_ACTION_ID, InteractiveJobClassification::Migrated)
        .command(paint_region::direct_command())
        .action_describe(
            paint_region::DIRECT_ACTION_ID,
            LocalizedLabel::native("Paints declared direct-color channels while preserving unmasked sample bits and unrelated BMP bytes.", "Malt deklarierte Direktfarbkanäle und erhält unmaskierte Sample-Bits sowie unabhängige BMP-Bytes."),
        )
        .action_interactive_job(paint_region::DIRECT_ACTION_ID, InteractiveJobClassification::Migrated);
    editing::snapshot_edit_commands_with(builder).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems3
pub mod artifact_items_3 {
/// 📜 Schema-owned package definition.
pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("../../../../../📜️artifact-definition.json");
}
//#endregion 🧩️ArtifactItems3

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
use crate::{native_codecs, ARTIFACT_DEFINITION_SCHEMA};

pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::PluginAssemblyError> {
    let factories = native_codecs();
    let executables = semio_s_artifact_stdio_contract::native_codec_executables(ARTIFACT_DEFINITION_SCHEMA, &factories)?;
    semio_s_artifact_stdio_contract::definition_from_schema_with_executables(ARTIFACT_DEFINITION_SCHEMA, executables)
}
}
//#endregion 🧩️ArtifactItems4

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};

pub fn formats() -> Result<Vec<semio_plugin::io::FormatDescriptor>, semio_plugin::ArtifactDefinitionError> {
    semio_s_artifact_stdio_contract::format_descriptors(ARTIFACT_DEFINITION_SCHEMA)
}
}
//#endregion 🧩️ArtifactItems5

//#region 🧩️ArtifactItems6
pub mod artifact_items_6 {
use crate::{artifact_kind, STDIO_BMP_DOCUMENT_SCHEMA};
use crate::schema::mutations::BmpMutation;
use crate::schema::snapshot::BmpSnapshot;

/// 💾️ Durable native document codec; its pack schema hash is the SHA-256 of the binary snapshot protocol.
pub fn native_codec() -> store::os_store::serialization::ArtifactCodec {
    let mut codec = store::bare_artifact_codec::<BmpSnapshot, BmpMutation>(STDIO_BMP_DOCUMENT_SCHEMA);
    codec.extension = "bmp";
    codec.pack_schema_hash = semio_framework_hash::Sha256::digest(include_bytes!("../🚪️io/💾️binary/📸️snapshot/📡️.protocol.semio"));
    codec
}

/// 🧷️ The native factory the schema-owned codec binding resolves.
pub fn native_codecs() -> Vec<semio_s_artifact_stdio_contract::NativeCodecFactory> {
    vec![semio_s_artifact_stdio_contract::NativeCodecFactory { id: "stdio.native.bmp.v1", artifact: "bmp", kind: artifact_kind, codec: native_codec }]
}
}
//#endregion 🧩️ArtifactItems6

//#region 🧩️ArtifactItems7
pub mod artifact_items_7 {
use crate::{definition};
use crate::{formats};
use crate::{STDIO_BMP_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactKindSpec, semio_framework_artifact_reference::Dialect, semio_plugin::MediaClass, semio_plugin::MediaForm, semio_plugin::MediaType, semio_plugin::OsMediaCapability, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};
pub use crate::schema::mutations::BmpMutation;
pub use crate::schema::snapshot::BmpSnapshot;

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    semio_s_artifact_stdio_contract::runtime_assembly("bmp", definition()?, declaration)
}

/// 🧾️ The runtime `bmp` declares: its schema, format, inference descriptor, composers and document codec.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let formats = formats()?;
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(crate::schema::bmp_artifact_schema_descriptor())
        .formats(formats)
        .snapshot_inference::<crate::standards::v_v3::subsets::any::schema::inferences::BmpInference, _>(crate::standards::v_v3::subsets::any::schema::inferences::bmp_artifact_inference_descriptor())
        .composers(crate::standards::v_v3::subsets::any::io::io_registry::entries())
        .document_codec_bare::<BmpSnapshot, BmpMutation>(STDIO_BMP_DOCUMENT_SCHEMA, Dialect { artifact_kind: "s.stdio.bmp", standard: StandardId("v3"), subset: SubsetId("*") })
        .try_build()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "s.stdio.bmp".into(),
        label: semio_ui_locale::LocalizedLabel::native("Bmp", "Bmp"),
        source_format: STDIO_BMP_DOCUMENT_SCHEMA.into(),
        component_kind: "stdio".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        schema: STDIO_BMP_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems7

//#region 🧩️ArtifactItems8
pub mod artifact_items_8 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};
use crate::{definition};
use crate::{assembly};
use crate::{formats};
use crate::{native_codecs};

pub fn contribution() -> semio_s_artifact_stdio_contract::ArtifactContribution {
    semio_s_artifact_stdio_contract::ArtifactContribution { definition_constraint: None, identity: "bmp", schema: ARTIFACT_DEFINITION_SCHEMA, definition, assembly, formats, native_codecs }
}
}
//#endregion 🧩️ArtifactItems8

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{artifact_kind};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

//#region 🔖️Dialect
/// 🪪️ Surface coordinate(s) for this artifact — `artifact_kind` matches the schema descriptor
/// id above verbatim (never guessed); `standard`/`subset` match this file's own on-disk
/// `🏅️standards/🔖️.../🪆️subsets/✳️...` location. Lives at the artifact root (not under
/// `editor`/`viewer`) so a viewer file can read it without ever importing through the
/// sibling `editor` module.
pub const BMP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.bmp", standard: StandardId("v3"), subset: SubsetId("*") };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems9

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_bmp_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::BmpEditor>(&definition, &(<super::BmpEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
