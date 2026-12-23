//! 🌊️ OS flow family facade — re-exports the document, catalogue, registry, bridge, geometry and mesh producers.
//! Light/draw/brep operator packs are packaged extensions under ✏️s/🔌️plugins/🌊️flow.

extern crate self as flow_extension_sdk;

//#region 🔖️KernelModuleAliases
pub use semio_os_kernel::os_dsl;
pub use semio_os_kernel::os_pack;
pub use semio_os_kernel::os_spr;
/// 🧬️ Components still use former kernel path names (`crate::os_store` / `os_dsl` / `os_spr`).
pub use semio_os_kernel::os_store;
pub use semio_os_kernel::os_vcs;
pub use semio_framework_value_ordered::ordered::{OrderedMap, OrderedSet, LookupCursor, SharedOwner, OriginalOwnedEntry};
//#endregion 🔖️KernelModuleAliases

//#region 🔖️InfiniteAlias
/// ♾️ Flow components use `crate::infinite::{board,canvas}` paths.
pub use semio_os_infinite as infinite;
//#endregion 🔖️InfiniteAlias

//#region 🔖️DagCanvasNeural
pub use crate::infinite::board::ports::directed_dag as dag;
pub use semio_framework_canvas as canvas;
pub use neural_engine as neural;
//#endregion 🔖️DagCanvasNeural

pub use semio_os_flow_vcs::forms;
pub use semio_os_flow_operators::{artifact_nodes, authoring, bridge, catalogue, immediate_operator, registry};
pub use semio_os_flow_mesh as mesh;
pub use semio_os_flow_geometry as geometry;

/// 🌉️ Links the byte bridge so its `flow_bridge_*` exports reach the browser wasm.
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
extern crate semio_os_flow_wasm as _;


pub mod extensions {
    pub use semio_os_flow_operators::extensions::schema;
}

pub use semio_os_flow_drawing::{
    answer_drawing_scene_read, await_drawing_export, drawing_scene_answer_of, drawing_scene_deadline, expire_drawing_scene_read, take_drawing_exports, DRAWING_SCENE_NO_ANSWER, DRAWING_SCENE_PAGE_DEADLINE_MS, DRAWING_SCENE_PAGE_RETRIES,
    accept_drawing_scene_page, begin_drawing_scene_read, drawing_scene_json, drawing_scene_page, drawing_scene_page_of, drawing_scene_read, drawing_scene_request_json, follow_drawing_scene_page, next_drawing_scene_request, read_owned_drawing_scenes, retry_refused_drawing_scenes, evaluated_drawing_handles, forget_drawing_scene_read, refuse_drawing_scene, DrawingScenePage, DrawingSceneRead, DRAWING_SCENE_PAGE_BYTES,
    Affine2D, boolean_segments_json, decode_rectangle_projection, dispose_drawing, DrawingEngine, drawing_node_segments_json, DrawingFontFamily,
    DrawingHandle, DrawingKernel, DrawingKind, DrawingNode, DrawingPackRead, DrawingReadState, DrawingReadStep,
    DrawingScene, DrawingStore, DrawingTextDecimal, DrawingTextRead, DrawingTextSource, DrawingTextTransfer,
    DrawingTextTransferOutput, drawing_pack_quote, drawing_pack_step, drawing_text_quote, drawing_text_step,
    drawing_text_take, encode_rectangle_projection, export_pdf_json, export_svg_json, FillRule, FillStyle, GradientStop,
    LineCap, LineJoin, RectangleStroke, RectangleView, StrokeDash, RECTANGLE_PROJECTION_MAX_BYTES, STROKE_DASH_CAPACITY, render_scene_json,
    retain_drawing_handles, begin_drawing_claim, claim_drawing_handles, SceneNode, StrokeStyle, TextSceneView, with_drawing_kernel,
};

#[cfg(test)]
pub use semio_os_flow_operators::registry::drain_flow_extension_registry_retirements;
#[cfg(test)]
pub use semio_os_flow_operators::{FLOW_EXTENSION_REGISTRY_TEST_LOCK, lock_flow_extension_registry_for_test, test_flow_registry_retirement_step};
pub use semio_os_flow_operators::{
    CatalogueGroup, CatalogueItem, CatalogueSection, flow_app_catalogue, flow_app_catalogue_json,
    flow_app_catalogue_json_shared, flow_catalogue_sections, FLOW_EXTENSION_CONTRIBUTIONS_MAXIMUM_BYTES, FLOW_EXTENSION_CONTRIBUTIONS_MAXIMUM_PAGES, flow_extension_invocation_address, flow_extension_registry,
    flow_extension_registry_generation, FLOW_LOD_MODE_AUTOMATIC, flow_neuron_kind_info_map, flow_neuron_kind_infos_ref, FlowNeuronKindInfosRef, flow_neuron_kind_infos_json, flow_operator_catalogue_json,
    flow_operator_catalogue_records, flow_operator_registry, flow_palette_catalogue_sections, FlowAppCatalogue, FlowExtensionAddressMiss, FlowExtensionInfo,
    FlowExtensionManifestRejection, FlowExtensionSpec, host_flow_extension_contributions_pending_bytes, install_flow_extension, install_flow_extension_manifest, flow_conversion_between, flow_conversion_between_nodes, flow_conversion_for_types, flow_extension_changes, flow_extension_diagnostics, flow_extension_surfaces, flow_node_extension, stamp_flow_node_extension,
    installed_flow_extensions, installed_flow_extensions_shared, next_flow_extension_registry_retirement_demands, register_linked_flow_extension_installer, reset_host_flow_extension_contributions_pages,
    retire_flow_extension_registries_step, seed, seed_flow_eval_node_cache, sync_host_flow_extension_contributions, sync_host_flow_extension_contributions_page, uninstall_flow_extension, unregister_linked_flow_extension_installer,
};

pub use semio_os_flow_vcs::{
    FLOW_VCS_DEADLINE_MILLISECONDS, FLOW_VCS_FEATURES, FLOW_VCS_MAX_BYTES, FLOW_VCS_MAX_CONTROLS, FLOW_VCS_MAX_DEPTH, FLOW_VCS_MAX_EVENTS,
    FLOW_VCS_MAX_HISTORY, FLOW_VCS_MAX_ITEMS, FLOW_VCS_MAX_OPERATIONS, FLOW_VCS_MAX_OUTPUTS, FLOW_VCS_MAX_PAGES, FlowRetainedVcs,
    FlowSurfaceOwner, FlowVcsAuthority, FlowVcsCloseDemands, FlowVcsCloseFailure, FlowVcsClosePhase, FlowVcsCredits,
    FlowVcsFault, FlowVcsGrant, FlowVcsHandle, FlowVcsPage, FlowVcsPoll, FlowVcsResourceFingerprint,
    FlowVcsSource, forms_bridge,
};

pub use semio_os_flow_extensions::{
    admit_evaluation_failure, build_manifest_json, cancel_all_evaluations, cancel_evaluation, cancel_inference_evaluation, command_json, EVALUATE_ENVELOPE_SCHEMA,
    evaluate_function_json, evaluate_invoke_json, evaluate_json, EVALUATE_STEP_BUDGET, evaluate_step_envelope_cold, EVALUATE_STEP_WALL_MICROS,
    EvaluateRequest, evaluation_dependency_identity, evaluation_progress, evaluation_retirement_demands, evaluation_retirement_pending, EvaluationExternalResult,
    EvaluationFailure, EvaluationInputPreparation, EvaluationInvokeCursor, EvaluationReply, EvaluationRequestContextInput, EvaluationWire, ExtensionEvaluationResources,
    flow_extension_topic_contribution, flow_inference_dependency_json, FlowExtensionCommand, FlowExtensionContributes, FlowExtensionManifest, FlowExtensionSetting,
    FlowExtensionWidget, integer_setting_default, retire_cancelled_evaluations_close_step,
    extension_manifest, flow_extension_topic, FlowConversion, FlowControl, FlowControlKind, FlowDiagnosticCode, FlowDisplay, FlowDisplayKind, FlowExtensionDefinition, FlowExtensionDiagnostic, FlowExtensionMembers,
    FlowExtensionSurface, FlowTemplate, FlowTemplateRecord, FlowText, FlowTranslation, FlowTranslations,
};

pub use semio_os_flow_host_edits::{FlowHostGhostWidgets, FlowHostPorts, FlowHostGumball, FlowHostScreenPointer, FlowHostClusters};
pub use semio_os_flow_host_core::{
    FLOW_SHARED_PAYLOAD_PART_SEPARATOR, FLOW_SHARED_PAYLOAD_PREFIX, FlowCoreError, FlowEvaluationStep, FlowHost, FlowHostClosePhase, FlowHostCloseRefusal, FlowHostCloseSlot, FlowHostScopeOutcome, FlowJsonField,
    FlowHostRetirement, FlowHostRetirementState, FlowWheelPlan, port_value_types_compatible, PortSide, resolve_flow_shared_payload,
    resolve_flow_shared_payload_parts, retire_flow_shared_payloads, widget_port_value_types,
};

pub use semio_os_flow_host_read::{
    FlowCurrentOutput, FlowCurrentOutputRead,
    FlowSourceRead, FlowSourceReadOwner, FlowSourceReadFailure, FlowSourceReadRequest, FlowSourceReadStep,
};

pub use semio_os_flow_host_session::{
    ExtensionEvaluateFault, flow_backed_node_graph_extras, flow_evaluation_fingerprint, flow_eval_inline_continuation_fits, FLOW_EVAL_INLINE_CONTINUATION_RESERVE_US, flow_eval_publication_for, flow_eval_publication_ledger,
    flow_eval_step_ledger, flow_eval_tick_budget, FLOW_EVAL_TICK_ELAPSED_CEILING_US, FLOW_EVAL_TICK_STEP_BUDGET, flow_host_with_session, flow_host_with_session_cold, FlowBackedNodeGraphExtras,
    FlowEvalPublication, FlowEvalPublicationLedger, FlowEvalSession, FlowEvalSessionState, FlowEvalWindowKey, FlowEvalWindowKeyWork, FlowEvalWindowKeyAdvance, FLOW_LEVEL_PAGE_LIMIT, FlowEvalStepLedger, FlowEvaluationWork, FlowEvaluationCompletion, FlowEvaluationPipeline, FlowEvaluationPrepared, FlowWorkPublication, original_window_latch, FlowPreviewMesh, FlowSnapshotIntakeFailure, io, merge_unanswered_eval_entries,
    NodeEvalStatus, preview_tessellate_node_hash, record_flow_eval_step,
    reset_flow_eval_publication_ledger, reset_flow_eval_step_ledger, retire_invocation_reply_cold, unserved_flow_operator_kinds, on_demand_node_kind_requests, ON_DEMAND_REQUEST_TOPIC, initial_flow_status_json,
};

pub use semio_os_flow_host_preview_status::{PreviewChainStatus, PreviewEvalOutcome, PreviewEvalPhase, PreviewEvalProgress, PreviewEvalStatus, PreviewTessellateOutcome, PreviewTessellatePhase, PreviewTessellateProgress, PreviewTessellateStatus, running_notices};

pub use semio_os_flow_host_invocation as invocation_publication;
pub use semio_os_flow_host_invocation::{FlowInvocationIdentity, FlowInvocationOrigin, FlowInvocationOriginLease};

pub use semio_os_flow_host_receiving::{FlowEvaluationReplyAddress, FlowEvaluationReplyIntakeSource, FlowEvaluationReplyReceiver, FlowPreviewCompletedAddress, FlowPreviewCompletedIntakeSource, FlowPreviewCompletedReceiver, FlowPreviewLedgerFold};

pub use semio_os_flow_host::{flow_label_nodes,flow_node_names,FlowPendingDispatchWork,FlowPendingDispatchStep,FlowOriginLookupWork,FlowOriginLookupOutcome,FlowAuthoringWork,FlowAuthoringRequest,FlowAuthoringOutcome,FlowAuthoringSerials,FlowTextCopyWork,FlowSynapseFieldsWork};

pub use semio_os_flow_host_read::FlowLayoutEntryWork;

pub use semio_os_flow_host_read::{OriginalTextOrdering,FlowTextOrderingWork};

