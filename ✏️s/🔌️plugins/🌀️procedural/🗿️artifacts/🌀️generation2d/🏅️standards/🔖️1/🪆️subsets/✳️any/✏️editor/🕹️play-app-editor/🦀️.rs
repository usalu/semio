//! 🕹️ Play app of the generation2d editor: the play app type and its `ArtifactEditor` implementation. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_procedural_2d_model::GENERATION2D_INTERACTION_DOMAIN;

//#region 🔖️Generation2dPlayApp
/// 📨️ The request id of a paste handed to the stepped route.
const PASTE_DISPATCH_REQUEST: u64 = 106;

/// 🧪️ Unit struct apart from `eval_session`: every former runtime field lives in [`Generation2dConfig`],
/// written through [`Generation2dConfigMutation`]s. The eval session is the one piece of state that is
/// neither document nor view — it is threaded into every command handler as the `app_commands!`
/// dispatch context.
#[derive(Default)]
pub struct Generation2dPlayApp;

/// 🎥️ Parses the flow-graph camera out of `command_from_action`'s nested `{viewport: {x, y, zoom}}` args
/// (`nodeGraphViewportActionArgs`, `🧱️elements/🕸️NodeGraph/🟦️.tsx`). An absent `viewport` decodes to the
/// identity camera, because `ActionDefinition::new("nodeGraphViewport", …)` declares no args and every
/// declared action must bridge from its own id under the shell's staged args alone. A present but malformed
/// one still faults: a camera the graph cannot express is never silently replaced by one it can.
fn parse_flow_viewport(args: &semio_framework_value::DslValue) -> Result<semio_os_kernel::Viewport2d, Fault> {
    let Some(value) = args.get("viewport").cloned() else { return Ok(semio_os_kernel::Viewport2d::default()) };
    semio_framework_value::FromValue::from_value(value).map_err(|error| Fault::from(format!("invalid nodeGraphViewport viewport: {error}")))
}

/// 🫧️ The one transient mutation replaces the whole preview text, so its admitted payload moves into the new transient.
fn generation2d_transient_footprint(_: &Generation2dTransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<Generation2dTransientMutation>()))
}

fn generation2d_transient_transfer(mutation: Generation2dTransientMutation) -> Generation2dTransient {
    let Generation2dTransientMutation::SetGenerationPreview(set) = mutation;
    Generation2dTransient { generation_preview_text: set.preview_text }
}

impl ArtifactEditor for Generation2dPlayApp {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_procedural_2d_examples::demo::source()]
    }
    /// 📢️ The localized notices of the editor's own refusal codes (design §20.12): the preview evaluation's and the document-level
    /// ones.
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| semio_s_artifact_procedural_2d_preview_eval::preview_eval_fault_notices().iter().chain(semio_s_artifact_procedural_2d_model::generation2d_document_fault_notices()).cloned().collect());
        NOTICES.as_slice()
    }

    /// 🧩️ The loaded-parent child projection every archive load and maintenance swap asks for before a
    /// decoded document may replace the store. `Generation2dSnapshot` declares no child slot, so the
    /// projection is honestly empty; without it every replacement faulted with `editor did not declare
    /// a loaded-parent child projection`.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new(semio_s_artifact_procedural_2d_model::GENERATION2D_CHILD_PROJECTION), error.to_string()))
    }

    /// 🛍️ Publishes the whole registered flow operator catalogue once per app instance on the reserved
    /// `framework.section.catalogue` retained surface — never on the node-graph scene, whose fixed
    /// `UI_FIXED_BYTES` admission it exceeds threefold with the real `brep`/`math` sets installed
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1).
    fn app_catalogue_json() -> String {
        semio_os_flow::flow_app_catalogue_json()
    }

    type Snapshot = Generation2dSnapshot;
    type Mutation = Generation2dMutation;
    type Config = Generation2dConfig;
    type ConfigMutation = Generation2dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_s_artifact_procedural_2d_editor_presence::Generation2dPresence;
    type PresenceMutation = semio_s_artifact_procedural_2d_editor_presence::Generation2dPresenceMutation;
    type Transient = Generation2dTransient;
    type TransientMutation = Generation2dTransientMutation;

    type Command = Generation2dCommand;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant))
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_procedural_2d_host::generation2d_envelope_decode_owner_bundle())
    }

    /// 🧠️ One retained `FlowEvalSession` per app instance — see [`Generation2dInstanceOperationOwner`].
    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(Generation2dInstanceOperationOwner::new())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    const DIALECT: Dialect = GENERATION2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_2D_SCHEMA;

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(Generation2dArtifactStorePreparationFactory))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(Generation2dConfigPreparationFactory))
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(
            generation2d_transient_footprint,
            generation2d_transient_transfer,
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Generation2dTransient>::default()),
            std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Generation2dTransientMutation>::default()),
        )))
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        flow_window::config::register(registry)?;
        edit_preview::config::register(registry)?;
        generate_preview::config::register(registry)
    }

    /// 🧾️ BOTH factories' proofs, in registration order — `validate_tool_job_rows` matches this
    /// catalogue against the registered factories exactly.
    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        generation2d_bounded_first_step_tool_proofs()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Generation2dBoundedCommandJobFactory::new(&controller))?;
        registry.register(Generation2dFlowEvalJobFactory::new(&controller))?;
        registry.register(Generation2dGraphEditJobFactory::new(&controller))?;
        registry.register(Generation2dContributionsJobFactory::new(&controller))?;
        registry.register(Generation2dDrawingImportJobFactory::new(&controller))
    }

    /// 🎞️ `import-media` is the only reserved route generation2d owns. The framework registers the
    /// reserved factory but never a concrete importer, so every inbound `params:in` delivery is
    /// routed exclusively through this builder (`dispatch_import_media` →
    /// `build_artifact_reserved_media_job`); `copy`/`cut`/`paste` stay on the framework's own
    /// reserved factories.
    fn build_reserved_tool_job(source: &mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>, body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction:&mut semio_framework_job::OriginalConstructionAdmission,cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if body.is_some() { return semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>, Generation2dImportJob>(source,body,construction,cx); }
        let request = source.as_ref().ok_or_else(|| Fault::from("generation2d import requires its original request"))?;
        if request.tool_id.as_str() != GENERATION2D_IMPORT_TOOL_ID {
            return Ok(false);
        }
        if !request.raw_wire.is_empty() {
            return Err(Fault::from("generation2d import-media admits a decoded media value, never a wire payload").into());
        }
        let Some(ArtifactReservedToolInput::Media { .. }) = request.input.as_ref() else {
            return Err(Fault::from("generation2d import-media requires media input").into());
        };
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>, Generation2dImportJob>(source,body,construction,cx)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GENERATION2D_BOUNDED_TOOL_IDS.contains(&original.tool_id.as_str()) && !GENERATION2D_GRAPH_EDIT_TOOL_IDS.contains(&original.tool_id.as_str()) && !GENERATION2D_FLOW_EVAL_TOOL_IDS.contains(&original.tool_id.as_str()) && !GENERATION2D_CONTRIBUTIONS_TOOL_IDS.contains(&original.tool_id.as_str()) && !GENERATION2D_DRAWING_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the generation 2d command does not match its exact registered tool").into());
        }
        let tool_id = original.command.command_id();
        let contributions = GENERATION2D_CONTRIBUTIONS_TOOL_IDS.contains(&tool_id);
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Generation2dCommand::command_id, if contributions { GENERATION2D_CONTRIBUTIONS_RAW_BYTES } else if GENERATION2D_DRAWING_IMPORT_TOOL_IDS.contains(&tool_id) { GENERATION2D_DRAWING_IMPORT_RAW_BYTES } else if GENERATION2D_FLOW_EVAL_TOOL_IDS.contains(&tool_id) { GENERATION2D_FLOW_EVAL_RAW_BYTES } else if GENERATION2D_GRAPH_EDIT_TOOL_IDS.contains(&tool_id) { GENERATION2D_GRAPH_EDIT_RAW_BYTES } else { GENERATION2D_RETAINED_RAW_BYTES }, GENERATION2D_RETAINED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Generation2dPlayApp>>> { if contributions {
            Box::new(Generation2dContributionsWork { instance_owner: request.instance_operation_owner.clone(), consumed: false, proof_invalidated: false, registered: false, invalidation: Default::default() })
        } else if GENERATION2D_GRAPH_EDIT_TOOL_IDS.contains(&tool_id) {
            Box::new(Generation2dGraphEditWork { session: Generation2dSessionCommandWork::new(tool_id, request.instance_operation_owner.clone()), paste: None })
        } else if GENERATION2D_DRAWING_IMPORT_TOOL_IDS.contains(&tool_id) {
            Box::new(Generation2dDrawingImportWork::new(request.instance_operation_owner.clone()))
        } else if tool_id == "flowDrawTextResolve" {
            Box::new(text_preview::TextPreviewReplyWork::new(request.instance_operation_owner.clone()))
        } else if tool_id == "flowDrawTextScan" {
            Box::new(text_preview::scan::TextPreviewScanWork::new(request.instance_operation_owner.clone()))
        } else if GENERATION2D_DOCUMENT_IO_TOOL_IDS.contains(&tool_id) {
            Box::new(svg_file::Generation2dDocumentIoWork::new(tool_id, request.instance_operation_owner.clone()))
        } else if GENERATION2D_FLOW_EVAL_TOOL_IDS.contains(&tool_id) {
            Box::new(Generation2dFlowEvalWork { tool_id, instance_owner: request.instance_operation_owner.clone(), consumed: false,proof_captured:false,proof_token:None,receiver:None,closing:false })
        } else if GENERATION2D_PREVIEW_TOOL_IDS.contains(&tool_id) {
            Box::new(Generation2dGenerationCommandWork { tool_id, instance_owner: request.instance_operation_owner.clone(), consumed: false, form: Default::default() })
        } else {
            Box::new(Generation2dSessionCommandWork::new(tool_id, request.instance_operation_owner.clone()))
        } })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_artifact_procedural_2d_editor_config::schema::app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<Generation2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(::semio_framework_async::poll::resolve_ready(generation2d_io()))
    }

    /// 🏭️ The declared action producer prices a contributions push at its declared whole-pack ceiling and every other command at the ordinary runtime wire ceiling.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Generation2dCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(
            <Self as ArtifactEditor>::command_from_action,
            |command| match command {
                Generation2dCommand::SetContributions(_) => GENERATION2D_CONTRIBUTIONS_RAW_BYTES,
                Generation2dCommand::ImportDrawing(_) => GENERATION2D_DRAWING_IMPORT_RAW_BYTES,
                Generation2dCommand::NodeGraphEdit(_) => GENERATION2D_GRAPH_EDIT_RAW_BYTES,
                _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
            },
        ))
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if GENERATION2D_DRAWING_IMPORT_TOOL_IDS.contains(&action) { GENERATION2D_DRAWING_IMPORT_STAGING_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn command_id(command: &Generation2dCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `Generation2dCommand` — preserved verbatim from the
    /// pre-migration hand-rolled dispatch so React/wgpu callers that still speak the stringly
    /// `{action,args}` wire (rather than `OpBinary` bytes) keep working unchanged.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<semio_framework::Fault>) -> Result<Self::Command, Fault> {
        let mut original_fault=original_fault;if !matches!(action,"flowEvalResolve"|"flowDrawTextResolve"|"flowTessellateResolve"){if let Some(fault)=original_fault.take(){return Err(fault)}}
        let mut args=args.get_or_insert(semio_framework_value::DslValue::Null);
        let str_arg = |keys: &[&str]| -> Option<String> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_str()).map(str::to_string)) };
        let named_arg = |keys: &[&str]| -> Option<String> { str_arg(keys).filter(|value| !value.is_empty()) };
        let f64_arg = |keys: &[&str]| -> Option<f64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_f64())) };
        let u64_arg = |keys: &[&str]| -> Option<u64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_u64().or_else(|| value.as_f64().map(|number| number as u64)))) };
        let pointer_samples = || {
            args.get("samples")
                .and_then(semio_framework_value::DslValue::as_array)
                .map(|items| items.iter().filter_map(|item| { let pair = item.as_array()?; Some([pair.first()?.as_f64()?, pair.get(1)?.as_f64()?]) }).collect::<Vec<[f64; 2]>>())
                .unwrap_or_default()
        };
        let pointer_cancelled = || args.get("cancelled").and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false);
        fn original_reply_text(args:&mut semio_framework_value::DslValue,key:&str,required:bool)->Result<String,Fault>{
            let semio_framework_value::DslValue::Object(rows)=args else{return Err(Fault::from("original reply argument object is absent"))};let Some((_,source))=rows.iter_mut().find(|(name,_)|name==key)else{return if required{Err(Fault::from("original reply text is absent"))}else{Ok(String::new())}};if !matches!(source,semio_framework_value::DslValue::String(_)){return Err(Fault::from("original reply text has another type"))}let semio_framework_value::DslValue::String(value)=std::mem::replace(source,semio_framework_value::DslValue::Null)else{unreachable!()};Ok(value)
        }
        fn original_reply_output(args:&mut semio_framework_value::DslValue)->Result<semio_framework_value::DslValue,Fault>{let semio_framework_value::DslValue::Object(rows)=args else{return Err(Fault::from("original reply argument object is absent"))};rows.iter_mut().find(|(key,_)|key=="output").map(|(_,source)|std::mem::replace(source,semio_framework_value::DslValue::Null)).ok_or_else(||Fault::from("original reply output is absent"))}

        match action {
            "nodeGraphEdit" => {
                let paged: Option<String> = args.get("pastePages").and_then(semio_framework_value::DslValue::as_array).map(|pages| pages.iter().filter_map(semio_framework_value::DslValue::as_str).collect());
                let pasted = paged.map(|text| {
                    semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::object([
                        ("operation".to_string(), semio_framework_value::DslValue::String("paste".into())),
                        ("text".to_string(), semio_framework_value::DslValue::String(text)),
                        ("x".to_string(), semio_framework_value::DslValue::float(f64_arg(&["x"]).unwrap_or(0.0))),
                        ("y".to_string(), semio_framework_value::DslValue::float(f64_arg(&["y"]).unwrap_or(0.0))),
                    ])])
                });
                if pasted.is_none() {
                    semio_framework_tool_machine::node_graph_edit_rows(&args).map_err(Fault::from)?;
                }
                let operations = pasted.as_ref().or_else(|| args.get("operations")).map(semio_framework_pack_json::to_json_string).unwrap_or_else(|| "[]".into());
                let operations_json = match args.get("path") {
                    Some(path) => format!("{{\"path\":{},\"operations\":{operations}}}", semio_framework_pack_json::to_json_string(path)),
                    None => operations,
                };
                Ok(Generation2dCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations_json }))
            }
            "moveMediaNode" => Ok(Generation2dCommand::MoveMediaNode(move_media_node::MoveMediaNode { node_id: str_arg(&["nodeId", "node_id", "id"]).unwrap_or_default(), x: f64_arg(&["x"]).unwrap_or(0.0), y: f64_arg(&["y"]).unwrap_or(0.0) })),
            "addWidget" => Ok(Generation2dCommand::AddWidget(add_widget::AddWidget { kind: str_arg(&["kind"]).unwrap_or_else(|| "inputSlider".into()), neuron_kind: named_arg(&["neuronKind", "neuron_kind"]), format: named_arg(&["format"]), action: named_arg(&["action"]), x: f64_arg(&["x"]), y: f64_arg(&["y"]) })),
            "removeWidget" => Ok(Generation2dCommand::RemoveWidget(remove_widget::RemoveWidget { widget_id: str_arg(&["widgetId", "widget_id", "id"]).unwrap_or_default() })),
            "connectMediaPorts" => Ok(Generation2dCommand::ConnectMediaPorts(connect_media_ports::ConnectMediaPorts {
                source_node_id: str_arg(&["sourceNodeId", "source_node_id"]).unwrap_or_default(),
                source_port_id: str_arg(&["sourcePortId", "source_port_id"]).unwrap_or_default(),
                target_node_id: str_arg(&["targetNodeId", "target_node_id"]).unwrap_or_default(),
                target_port_id: str_arg(&["targetPortId", "target_port_id"]).unwrap_or_default(),
            })),
            "reorganize" => Ok(Generation2dCommand::Reorganize(reorganize::Reorganize {})),
            "addGeneration" => Ok(Generation2dCommand::AddGeneration(add_generation::AddGeneration {})),
            "removeGeneration" => Ok(Generation2dCommand::RemoveGeneration(remove_generation::RemoveGeneration { id: str_arg(&["id"]).unwrap_or_default() })),
            "renameGeneration" => Ok(Generation2dCommand::RenameGeneration(rename_generation::RenameGeneration { id: str_arg(&["id"]).unwrap_or_default(), name: str_arg(&["name"]).unwrap_or_default() })),
            "updateGenerationValues" => {
                let value = args.get("value").map_or(semio_framework_value::DslValue::Null, |entry| entry.clone());
                Ok(Generation2dCommand::UpdateGenerationValues(update_generation_values::UpdateGenerationValues {
                    generation_id: named_arg(&["generationId", "generation_id"]),
                    question_id: str_arg(&["questionId", "question_id"]).unwrap_or_default(),
                    field_index: args.get("fieldIndex").filter(|value| !matches!(value, semio_framework_value::DslValue::Null))
                        .map(|value| semio_framework_artifact_playbook_playbook::generation_field_index(value).ok_or_else(|| Fault::from("Invalid generation field index"))).transpose()?,
                    value,
                }))
            }
            "nodeGraphViewport" => Ok(Generation2dCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: parse_flow_viewport(&args)? })),
            "setShowMode" => Ok(Generation2dCommand::SetShowMode(set_show_mode::SetShowMode { value: str_arg(&["value", "showMode"]).unwrap_or_default() })),
            "setActiveExample" => Ok(Generation2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: str_arg(&["exampleId", "example_id", "id"]).unwrap_or_default() })),
            "generate" => Ok(Generation2dCommand::Generate(enter_generate::Generate {})),
            "setEvalOutputs" => Ok(Generation2dCommand::SetEvalOutputs(set_eval_outputs::SetEvalOutputs { outputs_json: str_arg(&["outputsJson", "outputs_json", "evalJson"]).unwrap_or_else(|| "{}".into()) })),
            "canvasPointerDown" => Ok(Generation2dCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown {})),
            "canvasPointerMove" => Ok(Generation2dCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { samples: pointer_samples() })),
            "canvasPointerUp" => Ok(Generation2dCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { cancelled: pointer_cancelled() })),
            "canvasWheel" => Ok(Generation2dCommand::CanvasWheel(canvas_wheel::CanvasWheel {})),
            "selectGeneration" => Ok(Generation2dCommand::SelectGeneration(select_generation::SelectGeneration { id: named_arg(&["id"]) })),
            "flowEvalTick" => Ok(Generation2dCommand::FlowEvalTick(semio_s_artifact_procedural_2d_preview_eval::FlowEvalTick {
                window_id: str_arg(&["windowId", "window_id"]).unwrap_or_default(),
                window_kind_id: str_arg(&["windowKindId", "window_kind_id"]).unwrap_or_default(),
            })),
            "flowDrawTextResolve" => {
                let output = original_reply_output(args)?;
                let request = std::mem::replace(args, semio_framework_value::DslValue::Null);
                let fault = original_fault.take().map(|fault| semio_framework_value::ToValue::to_value(&fault));
                Ok(Generation2dCommand::FlowDrawTextResolve(text_preview::FlowDrawTextResolve { output, request, fault }))
            }
            "flowDrawTextScan" => {
                let window_id = original_reply_text(args, "windowId", true)?;
                let window_kind_id = original_reply_text(args, "windowKindId", true)?;
                Ok(Generation2dCommand::FlowDrawTextScan(text_preview::scan::FlowDrawTextScan { window_id, window_kind_id }))
            }
            "flowEvalResolve" => Ok(Generation2dCommand::FlowEvalResolve(semio_s_artifact_procedural_2d_preview_eval::FlowEvalResolve::from_original_reply(args, original_fault))),
            "exportDocument" => Ok(Generation2dCommand::ExportDocument(export_document::ExportDocument { format: str_arg(&["format", "value"]).unwrap_or_else(|| GENERATION2D_SVG_FORMAT.into()) })),
            "importDrawingRequest" => Ok(Generation2dCommand::ImportDrawingRequest(import_drawing_request::ImportDrawingRequest {})),
            "importDrawing" => Ok(Generation2dCommand::ImportDrawing(import_drawing::ImportDrawing { name: str_arg(&["name"]).unwrap_or_default(), payload: str_arg(&["payload"]).unwrap_or_default() })),
            "setContributions" => Ok(Generation2dCommand::SetContributions(set_contributions::SetContributions {
                json: str_arg(&["json"]).unwrap_or_default(),
                page: u64_arg(&["page"]).unwrap_or_default(),
                page_count: u64_arg(&["pageCount", "page_count"]).unwrap_or(1),
            })),
            other => Err(Fault::from(format!(
                "action '{other}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — \
                 app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"
            ))),
        }
    }

    /// 🎮️ Every command runs its generated dispatch over a scratch session: no generation2d verb reads an ambient
    /// selection (`nodeGraphEdit` rows name every entity they edit, design §13.3).
    fn handle(
        command: &Generation2dCommand,
        doc: &ArtifactView<'_, Generation2dSnapshot>,
        cfg: &ConfigView<'_, Generation2dConfig>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation, Self::DraftMutation>, Fault> {
        let mut session = FlowEvalSession::new();
        let result = command.dispatch(doc, cfg, &mut session);
        close_flow_session(&mut session);
        result
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(MediaType { class: MediaClass::TwoD, form: MediaForm::Flow })
    }

    /// 📋️ The selected nodes and the wires between them.
    fn copy_fragment(doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        use semio_plugin::kernel::{ClipboardError, ClipboardFragment};
        let selected: Vec<String> = interaction.selection(GENERATION2D_INTERACTION_DOMAIN).ids.iter().cloned().collect();
        let copied = node_graph_edit::clipboard::copy(&doc.snapshot.host_snapshot, &selected).ok_or(ClipboardError::EmptySelection)?;
        if !node_graph_edit::clipboard::fits_clipboard(&copied) {
            return Err(ClipboardError::Refused(Fault::from("the selection is too large for the clipboard; copy fewer nodes / die Auswahl ist zu groß für die Zwischenablage; weniger Knoten kopieren")));
        }
        Ok(ClipboardFragment {
            schema: node_graph_edit::clipboard::GENERATION2D_CLIPBOARD_SCHEMA.into(),
            media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Flow },
            dsl_text: copied.text,
            pack_bytes: None,
            source_app: semio_s_artifact_procedural_2d_model::GENERATION2D_EDITOR_APP_ID.into(),
            label: format!("{} nodes / Knoten", copied.nodes),
        })
    }

    fn cut_operations(doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>, interaction: &InteractionView<'_>) -> Vec<Generation2dMutation> {
        let selected: Vec<String> = interaction.selection(GENERATION2D_INTERACTION_DOMAIN).ids.iter().cloned().collect();
        node_graph_edit::clipboard::cut(&doc.snapshot.host_snapshot, &selected).unwrap_or_default()
    }

    /// 📥️ Pastes onto the top level as one edit; a large fragment is re-dispatched to the stepped `nodeGraphEdit` route.
    fn paste_emit(doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        use node_graph_edit::clipboard::{paste, stepped_arguments, Pasted};
        match paste(&doc.snapshot.host_snapshot, &fragment.dsl_text, placement).map_err(semio_plugin::kernel::ClipboardError::ParseFailed)? {
            Pasted::Now(authored) => {
                let mut emit: Emit<Generation2dMutation, Generation2dConfigMutation, Self::DraftMutation> = Emit { artifact_mutations: authored.leaves, ..Default::default() };
                emit.effects.extend(node_graph_edit::notice_message(&authored.notices).map(|message| Effect::Notify { message }));
                Ok(emit)
            }
            Pasted::Stepped { pages, at } => Ok(Emit { effects: vec![Effect::DispatchAction { req: semio_plugin::RequestId(PASTE_DISPATCH_REQUEST), action: "nodeGraphEdit".into(), args: Some(stepped_arguments(pages, at)), delay_ms: 0 }], ..Default::default() }),
        }
    }

    /// 🕸️ `graph`'s `HierarchyProvider::Topology` — every top-level widget is a "node" (root unless
    /// nested in a `Widget::Cluster`'s own `tree.neurons`, where each nested `Neuron` becomes a "node"
    /// parented to its owning cluster's widget id — the DAG-parent-links transitive-hover source: hovering
    /// a Cluster's own tree item transitively covers every widget nested inside it). Synapses become
    /// "edge" targets, parented to nothing (edges are leaves, not containers).
    fn interaction_topology(doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        fn walk_neuron(neuron: &semio_framework_artifact_flow_flow::neural::Neuron, parent: String, ordered: &mut Vec<TopologyNode>) {
            ordered.push(TopologyNode { id: neuron.id.clone(), granularity: "node".into(), parent: Some(parent) });
            if let Some(tree) = &neuron.tree {
                for child in &tree.neurons {
                    walk_neuron(child, neuron.id.clone(), ordered);
                }
            }
        }
        let fixture = &doc.snapshot.host_snapshot;
        let mut ordered = Vec::new();
        for widget in &fixture.widgets {
            let id = semio_s_artifact_procedural_2d_model::widget_id(widget).to_string();
            ordered.push(TopologyNode { id: id.clone(), granularity: "node".into(), parent: None });
            if let semio_framework_artifact_flow_flow::Widget::Cluster { tree, .. } = widget {
                for child in &tree.neurons {
                    walk_neuron(child, id.clone(), &mut ordered);
                }
            }
        }
        for synapse in &fixture.synapses {
            ordered.push(TopologyNode { id: synapse.id.clone(), granularity: "edge".into(), parent: None });
        }
        let mut domains = std::collections::BTreeMap::new();
        domains.insert("graph".to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    /// ⏯️ Starts, finalizes or wakes the `previewEval` run for the attached preview windows
    /// ([`crate::preview_eval::preview_eval_run_effects`]), and owes every window whose target moved
    /// since it last evaluated — an undo, a redo or a remote edit lands with no local gesture to owe it.
    /// Before the first `Event::SurfaceVisible` the host has no roster (`view` is `None`), so nothing
    /// starts; a graph the live registry cannot serve starts nothing either, because only
    /// `setContributions` can move it.
    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, Generation2dSnapshot>, cfg: &ConfigView<'_, Generation2dConfig>, view: Option<&semio_plugin::ViewModel>) -> Vec<Effect> {
        let windows = generation2d_preview_windows(view);
        let unserved = if windows.is_empty() { Vec::new() } else { semio_os_flow::unserved_flow_operator_kinds(&doc.snapshot.host_snapshot, &semio_os_flow::flow_operator_registry()) };
        let servable = unserved.is_empty();
        let mut targets: Vec<PreviewEvalTarget> = windows.iter().map(|(_, _, target)| *target).collect();
        targets.sort_unstable();
        targets.dedup();
        let current: std::collections::BTreeMap<PreviewEvalTarget, u64> = targets.into_iter().map(|target| (target, generation2d_preview_digest(target, doc.snapshot, cfg, doc.provisional_generation()))).collect();
        owner
            .with_mut::<Generation2dInstanceOperationOwner, _>(|owner| {
                let (sessions, link) = owner.parts()?;
                let mut effects = semio_s_artifact_procedural_2d_preview_eval::preview_eval_run_effects(sessions, link, &windows, &current, doc.tool_run(), servable);
                effects.extend(semio_s_artifact_procedural_2d_preview_eval::on_demand_run_effects(link, unserved));
                Ok(effects)
            })
            .unwrap_or_default()
    }

    /// 🏃️ The `previewEval` run job: its hops read the retained sessions this instance's commands fold into.
    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        if request.tool_id != semio_s_artifact_procedural_2d_preview_eval::PREVIEW_EVAL_TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
            return Ok(None);
        }
        Ok(Some(Box::new(semio_s_artifact_procedural_2d_preview_eval::PreviewEvalRunJob::<Generation2dInstanceOperationOwner>::new(request.instance_owner, request.port, request.identity)?)))
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Generation2dSnapshot>, cfg: &ConfigView<'_, Generation2dConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let mut session = FlowEvalSession::new();
        let rendered = generation2d_render_body(body_key, doc, cfg, view_state, &GraphInteractionMarks::default(), &session, |_| None);
        close_flow_session(&mut session);
        rendered
    }

    /// 💚️ Resolves the live `graph` hover/selection once per render and threads it into every
    /// window body — the node graph paints the selected nodes.
    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Generation2dSnapshot>,
        cfg: &ConfigView<'_, Generation2dConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        if body_key == generate_preview::GENERATION2D_PLAY_BODY_GENERATE_PREVIEW {
            let labels = generation2d_labels(view_state);
            let window_config = generate_preview::config::current(cfg);
            return owner.inspect_original::<Generation2dInstanceOperationOwner, _>(|owner| {
                generate_preview::render_with_text(&window_config, transient.snapshot.generation_preview_text.as_deref(), labels, view_state.locale,
                    |handle| owner.rendered_text(doc, view_state, generate_preview::GENERATION2D_PLAY_WINDOW_GENERATE_PREVIEW, handle))
                    .map(semio_plugin::built_to_component_tree)
            }).map_err(|error| semio_plugin::PluginAssemblyError::new("generation2d.text-preview-owner", error.message))?
                .unwrap_or_else(|| Err(semio_plugin::PluginAssemblyError::new("generation2d.text-preview-owner", "instance preview owner is busy")));
        }
        let marks = GraphInteractionMarks::from_interaction(interaction);
        owner.inspect_original::<Generation2dInstanceOperationOwner, _>(|owner| {
            let session = owner.eval_session.as_ref().ok_or_else(|| semio_plugin::PluginAssemblyError::new("generation2d.eval-session-owner", "instance evaluation is closing"))?;
            generation2d_render_body(body_key, doc, cfg, view_state, &marks, session,
                |handle| owner.rendered_text(doc, view_state, edit_preview::GENERATION2D_PLAY_WINDOW_PREVIEW, handle))
        }).map_err(|error| semio_plugin::PluginAssemblyError::new("generation2d.eval-session-owner", error.message))?
            .unwrap_or_else(|| Err(semio_plugin::PluginAssemblyError::new("generation2d.eval-session-owner", "instance evaluation owner is busy")))

        })();
        rendered.map(Some).map_err(Into::into)
        }
    /// 🗂️ The marks-free entry point the framework still offers — every live right-click goes
    /// through `context_menu_with_request_context` instead, so this delegate builds the same menu
    /// against an empty selection.
    fn context_menu(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, Generation2dSnapshot>,
        cfg: &ConfigView<'_, Generation2dConfig>,
        view_state: &semio_plugin::ViewModel,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        Self::context_menu_body(request, doc, cfg, view_state, &GraphInteractionMarks::default(), registry)
    }

    /// 🍔️ `context_menu`'s interaction-aware twin — the one the runtime actually calls.
    /// `interaction` is the authoritative framework-owned `graph` selection, the same one
    /// `render_with_request_context` paints from.
    fn context_menu_with_request_context(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, Generation2dSnapshot>,
        cfg: &ConfigView<'_, Generation2dConfig>,
        view_state: &semio_plugin::ViewModel,
        interaction: &InteractionView<'_>,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        Self::context_menu_body(request, doc, cfg, view_state, &GraphInteractionMarks::from_interaction(interaction), registry)
    }

    /// 📤️ Declares `export_media`'s default document schema — pack-encodes `doc.snapshot`, wrapped
    /// `Structured{schema: Self::DOCUMENT_SCHEMA, json: base64}` — plus `"drawing:out"`.
    fn export_media(port: &str, doc: &ArtifactView<'_, Generation2dSnapshot>) -> Result<semio_plugin::Media, semio_plugin::MediaError> {
        match port {
            "drawing:out" => {
                let eval_json = semio_s_artifact_procedural_2d_io_text::snapshot::evaluate_generation_preview(&doc.snapshot.host_snapshot, &semio_framework_artifact_playbook_playbook::PlaybookValues::new());
                let layers_json = semio_s_artifact_procedural_2d_io_text::snapshot::generation_output_layers(&doc.snapshot.host_snapshot, &eval_json);
                Ok(semio_plugin::Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, payload: semio_plugin::MediaPayload::Structured { schema: "2d.drawing".into(), json: layers_json } })
            }
            "artifact:out" => {
                let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
                Ok(semio_plugin::Media {
                    media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Flow },
                    payload: semio_plugin::MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) },
                })
            }
            _ => Err(semio_plugin::MediaError::NotImplemented),
        }
    }

    /// 🧰️ `"params:in"`: a generic Data×Value JSON object `{widgetId: number}` — patches matching
    /// `InputSlider` widgets' `value` field, leaving unmatched keys/widget kinds untouched.
    fn import_media(port: &str, media: &semio_plugin::Media, doc: &ArtifactView<'_, Generation2dSnapshot>) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        if port != "params:in" {
            return Err(semio_plugin::MediaError::NotImplemented);
        }
        let semio_plugin::MediaPayload::Structured { json, .. } = &media.payload else {
            return Err(semio_plugin::MediaError::Payload(port.to_string(), "params:in expects a Structured JSON object payload".into()));
        };
        let parsed = semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_plugin::MediaError::Payload(port.to_string(), error.to_string()))?;
        let Some(object) = parsed.as_object() else {
            return Err(semio_plugin::MediaError::Payload(port.to_string(), "params:in payload must be a JSON object".into()));
        };
        let mut operations = Vec::new();
        for (widget_id_key, value) in object.iter() {
            let Some(number) = value.as_f64() else { continue };
            let Some(widget) = doc.snapshot.host_snapshot.widgets.iter().find(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget) == widget_id_key) else { continue };
            if let semio_framework_artifact_flow_flow::Widget::InputSlider { id, label, min, max, step, .. } = widget {
                operations.push(semio_s_artifact_procedural_2d_mut_widgets::replace_widget(semio_framework_artifact_flow_flow::Widget::InputSlider {
                    id: id.clone(),
                    label: label.clone(),
                    value: number,
                    min: *min,
                    max: *max,
                    step: *step,
                }));
            }
        }
        Ok(Emit::mutations(operations))
    }
}

impl Generation2dPlayApp {
    /// 🌀️ The ONE context-menu implementation — both `ArtifactEditor::context_menu` and
    /// `context_menu_with_request_context` funnel here.
    fn context_menu_body(
        request: &semio_plugin::ContextMenuRequest,
        doc: &ArtifactView<'_, Generation2dSnapshot>,
        _cfg: &ConfigView<'_, Generation2dConfig>,
        view_state: &semio_plugin::ViewModel,
        marks: &GraphInteractionMarks,
        registry: &semio_plugin::AppActionRegistry,
    ) -> Vec<semio_plugin::ContextMenuItemSpec> {
        use semio_plugin::{node_graph_delete_selection_spec, selection_domains_from_surface, Menu, NodeGraphDeleteDispatch};
        let labels = semio_plugin::resolve_labels::<Generation2dLabels>(view_state);
        let (selected_nodes, selected_edges) = marks.graph_selection_domains(&doc.snapshot.host_snapshot);
        let (nodes, edges) = selection_domains_from_surface(request.surface.as_ref(), &selected_nodes, &selected_edges);
        let mut menu = Menu::of(registry, view_state).action("addWidget").command("reorganize").action("generate");
        menu = menu.group("mode", |m| m.action("setShowMode"));
        menu = menu.group("create", |m| m.command("addGeneration"));
        menu = menu.group("methods", |m| m.action("selectGeneration"));
        menu.item(node_graph_delete_selection_spec(labels.delete_selection.as_str(), view_state, &nodes, &edges, NodeGraphDeleteDispatch::ViaNodeGraphEdit)).build()
    }
}
//#endregion 🔖️Generation2dPlayApp
