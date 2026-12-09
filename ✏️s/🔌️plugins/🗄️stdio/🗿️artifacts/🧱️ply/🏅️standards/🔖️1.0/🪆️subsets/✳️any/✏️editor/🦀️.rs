//! ✏️ PLY editor — thin, kit-based editor surface (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1). `PlyAnyEditor`
//! implements `ArtifactEditor`, wiring the shared `MeshWindowKit` to a single Main window.

use crate::editor::ply::modes::edit;
use crate::editor::ply::modes::edit::windows::main;
use crate::standards::v1_0::subsets::any::schema::mutations::{PlyMutation};

use crate::standards::v1_0::subsets::any::schema::snapshot::PlySnapshot;
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::ToolJobFactoryError;
use semio_plugin::ToolOperationSpec;
use semio_plugin::EditorApp;
use semio_plugin::InteractiveJobClassification;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_stdio_contract::editing;

//#region 🔖️Dialect
pub const PLY_ANY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ply", standard: StandardId("1.0"), subset: SubsetId::ANY };
pub const PLY_ANY_DOCUMENT_SCHEMA: &str = "stdio.ply";
//#endregion 🔖️Dialect

//#region 🔖️Command
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum PlyAnyEditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample { example_id: String },
    EditSnapshot { event: editing::SnapshotEditEvent },
}

impl protocol::OpBinary for PlyAnyEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = PLY_ANY_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "PlyAnyEditCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "PlyAnyEditCommand", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };

const PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID];
const PLY_ANY_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.ply.tool-command.v1";
const PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;

fn ply_any_editor_example_snapshot(example_id: &str) -> PlySnapshot {
    if example_id == crate::examples::demo::ID {
        <PlySnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        PlySnapshot::default()
    }
}

fn ply_any_editor_command_id(command: &PlyAnyEditCommand) -> &'static str {
    if let PlyAnyEditCommand::EditSnapshot { event } = command { return event.action_id(); }
    match command {
        PlyAnyEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        _ => "other",
    }
}

fn ply_any_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<PlyAnyEditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) { return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| PlyAnyEditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit")))); }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(PlyAnyEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}

fn ply_any_editor_retained_extent(command: &PlyAnyEditCommand, _snapshot: &PlySnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, PlyAnyEditCommand::SetActiveExample { .. }).then_some(1)
}

fn ply_any_editor_retained_reduce(
    command: &PlyAnyEditCommand,
    _snapshot: &PlySnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<PlyAnyEditor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<PlyMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        PlyAnyEditCommand::SetActiveExample { example_id } => Ok(Emit {
            effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&ply_any_editor_example_snapshot(example_id), PLY_ANY_DOCUMENT_SCHEMA)],
            ..Default::default()
        }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}

struct PlyAnyEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}

impl PlyAnyEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for PlyAnyEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<PlyAnyEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<PlyAnyEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for PlyAnyEditorExampleFactory {
    type Owner = EditorApp<PlyAnyEditor>;
    const TOOL_IDS: &'static [&'static str] = PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = PLY_ANY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT];
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct PlyAnyEditor;

impl ArtifactEditor for PlyAnyEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = PlySnapshot;
    type Mutation = PlyMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = PlyAnyEditCommand;

    const DIALECT: Dialect = PLY_ANY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = PLY_ANY_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.ply@1.0", extension: ".ply", media_type: "model/ply", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_ply_inferences::natural_file::encode_ply(snapshot).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        semio_s_artifact_stdio_ply_inferences::natural_file::decode_ply(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<PlyAnyEditor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.stdio.ply@1.0/*#editor",
        artifact_schema: "stdio.ply",
        factory: "PlyAnyEditorExampleFactory",
        factory_type: PlyAnyEditorExampleFactory,
        contract: ToolExecutionContract::bounded_first_step(PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(PlyAnyEditorExampleFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) { return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx); }
        if !PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if ply_any_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, ply_any_editor_command_id, PLY_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, ply_any_editor_retained_reduce, ply_any_editor_retained_extent))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn command_id(command: &Self::Command) -> &'static str { ply_any_editor_command_id(command) }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref(); ply_any_editor_command_from_action(action, args) }

    fn reference_birth()->Option<fn()->Result<PlySnapshot,semio_plugin::Fault>>{Some(||{
        Ok(PlySnapshot::default())
    })}

    fn handle(
        command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            PlyAnyEditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            PlyAnyEditCommand::SetActiveExample { example_id } => Ok(Emit {
                effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&ply_any_editor_example_snapshot(example_id), PLY_ANY_DOCUMENT_SCHEMA)],
                ..Default::default()
            }),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.ply@1.0/*#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, view_state.locale, "s.stdio.ply@1.0/*#editor", &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY)).map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source(doc, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor


impl editing::SnapshotEditingEditor for PlyAnyEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command { PlyAnyEditCommand::EditSnapshot { event } => Some(event), _ => None }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &crate::editor::ply::edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        use crate::standards::v1_0::subsets::any::schema::mutations::{insert_comment, remove_comment, set_row_property};
        use crate::standards::v1_0::subsets::any::schema::snapshot::PlyValue;
        if let Some(transform) = editing::Transform::from_event(event) {
            let transform = transform?;
            let Some(element) = snapshot.elements.iter().find(|element| element.name == "vertex") else { return Err(Fault::from("the file declares no vertex element to transform")) };
            let column = |name: &str| element.properties.iter().position(|property| property.name() == name);
            let number = |value: &PlyValue| match value { PlyValue::Float(float) => Some(f64::from(*float)), PlyValue::Double(double) => Some(*double), _ => None };
            let write = |like: &PlyValue, number: f64| match like { PlyValue::Float(_) => PlyValue::Float(number as f32), _ => PlyValue::Double(number) };
            let triple = |names: [&str; 3]| names.map(column).into_iter().collect::<Option<Vec<usize>>>();
            let positions = triple(["x", "y", "z"]);
            let normals = triple(["nx", "ny", "nz"]);
            if positions.is_none() { return Err(Fault::from("the vertex element has no x, y, z properties")); }
            let mut leaves = Vec::new();
            for (row_index, row) in element.rows.iter().enumerate() {
                for (columns, rotate) in [(positions.as_ref(), false), (normals.as_ref(), true)] {
                    let Some(columns) = columns else { continue };
                    let Some(input) = columns.iter().map(|column| row.values.get(*column).and_then(number)).collect::<Option<Vec<f64>>>() else { continue };
                    let input = [input[0], input[1], input[2]];
                    let output = if rotate { transform.direction(input) } else { transform.point(input) };
                    for (axis, column) in columns.iter().enumerate() {
                        leaves.push(PlyMutation::SetRowProperty(set_row_property::SetRowProperty { element_name: element.name.clone(), row_index, property_name: element.properties[*column].name().to_string(), value: write(&row.values[*column], output[axis]) }));
                    }
                }
            }
            return Ok(Some(leaves));
        }
        let editing::SnapshotEditEvent::SetValue { path, value } = event else { return Ok(None) };
        let segments: Vec<&str> = path.split('/').skip(1).collect();
        let fail = |message: String| Fault::from(message);
        match segments.as_slice() {
            ["comments", index] => {
                let index = index.parse::<usize>().map_err(|error| fail(error.to_string()))?;
                let semio_framework_value::DslValue::String(comment) = value else { return Err(fail("a comment is text".into())) };
                snapshot.comments.get(index).ok_or_else(|| fail(format!("comment {index} does not exist")))?;
                Ok(Some(vec![PlyMutation::RemoveComment(remove_comment::RemoveComment { index }), PlyMutation::InsertComment(insert_comment::InsertComment { index, comment: comment.clone() })]))
            }
            ["elements", element, "rows", row, "values", property, rest @ ..] if rest.len() <= 1 => {
                let (element, row, property) = (element.parse::<usize>().map_err(|e| fail(e.to_string()))?, row.parse::<usize>().map_err(|e| fail(e.to_string()))?, property.parse::<usize>().map_err(|e| fail(e.to_string()))?);
                let declared = snapshot.elements.get(element).ok_or_else(|| fail(format!("element {element} does not exist")))?;
                let current = declared.rows.get(row).and_then(|row| row.values.get(property)).ok_or_else(|| fail(format!("row {row} value {property} does not exist")))?;
                let property_name = declared.properties.get(property).ok_or_else(|| fail(format!("property {property} is not declared")))?.name().to_string();
                let prefix = format!("/elements/{element}/rows/{row}/values/{property}");
                let edited = editing::edited_subtree(&semio_framework_value::ToValue::to_value(current), &prefix, event).map_err(|error| fail(error.to_string()))?;
                let value = <PlyValue as semio_framework_value::FromValue>::from_value(edited).map_err(|error| fail(error.to_string()))?;
                Ok(Some(vec![PlyMutation::SetRowProperty(set_row_property::SetRowProperty { element_name: declared.name.clone(), row_index: row, property_name, value })]))
            }
            _ => Ok(None),
        }
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_ply_any_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(PLY_ANY_DIALECT).document(["stdio", "ply"]).icon_id("box").mode_def(edit::definition()).default_mode_id(edit::PLY_ANY_EDIT_MODE_ID).window_kind_def(main::definition()).window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition()).default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID)).command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(crate::examples::demo::ID, crate::examples::demo::label())], crate::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated)
        ;
    editing::snapshot_edit_commands_with(builder).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
use crate::{STDIO_PLY_DOCUMENT_SCHEMA};
pub use crate::schema::mutations::PlyMutation;
pub use crate::schema::snapshot::PlySnapshot;

pub fn native_codec() -> store::os_store::serialization::ArtifactCodec {
    let mut codec = store::artifact_codec::<PlySnapshot, PlyMutation>(STDIO_PLY_DOCUMENT_SCHEMA);
    codec.extension = "ply";
    codec
}
}
//#endregion 🧩️ArtifactItems5

//#region 🧩️ArtifactItems6
pub mod artifact_items_6 {
use crate::{artifact_kind};
use crate::{native_codec};

pub fn native_codecs() -> Vec<semio_s_artifact_stdio_contract::NativeCodecFactory> {
    vec![semio_s_artifact_stdio_contract::NativeCodecFactory { id: "stdio.native.ply.v1", artifact: "ply", kind: artifact_kind, codec: native_codec }]
}
}
//#endregion 🧩️ArtifactItems6

//#region 🧩️ArtifactItems7
pub mod artifact_items_7 {
use crate::{native_codecs};
use crate::{ARTIFACT_DEFINITION_SCHEMA};

pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::PluginAssemblyError> {
    let factories = native_codecs();
    let executables = semio_s_artifact_stdio_contract::native_codec_executables(ARTIFACT_DEFINITION_SCHEMA, &factories)?;
    semio_s_artifact_stdio_contract::definition_from_schema_with_executables(ARTIFACT_DEFINITION_SCHEMA, executables)
}
}
//#endregion 🧩️ArtifactItems7

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_ply_any_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::PlyAnyEditor>(&definition, &(<super::PlyAnyEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
