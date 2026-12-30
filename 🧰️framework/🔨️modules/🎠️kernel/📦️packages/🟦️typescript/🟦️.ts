/** 📦️ `@semio-tech/framework-kernel` — the package entry of the `🎠️kernel` module: plugin runtime, leases, invocation responses, and playground boot. It lists the public names of the kernel children (each child owns one concern) and re-exports the modules the kernel has always fronted; domain code lives in the children, never here. */

//#region 🎠️Kernel
export { descriptorIoEntries, descriptorPackageAssets,
  descriptorPackageComponents,
  descriptorPackageMemory,
  fetchDescriptorManifest,
  fetchPackageDescriptor,
  PLUGIN_DESCRIPTOR_CODE_UNIT_CAPACITY,
  pluginDescriptorUrl } from "../../🛂️descriptor-admission/🟦️.ts";
export type { PluginPackageDescriptor } from "../../🛂️descriptor-admission/🟦️.ts";
export { PACKAGE_COMPONENT_ID, PACKAGE_COMPONENT_MAXIMUM, PackageComponentError, packageComponentForApp, readPackageComponents } from "../../🧩️package-components/🟦️.ts";
export type { PackageComponentDeclaration, PackageComponents } from "../../🧩️package-components/🟦️.ts";
export { createTurnOutcomeBroadcast } from "../../📡️turn-outcome-broadcast/🟦️.ts";
export type { TurnOutcome } from "../../📡️turn-outcome-broadcast/🟦️.ts";
export type { PluginDispatchHintV1, PluginWasmHandle } from "../../🪝️plugin-wasm-handle/🟦️.ts";
export { buildContributionsJson, consumedTopicsForApp, publishProgramContributionsInstalledV1, resolveLayoutForMode, scopeContributionsJson } from "../../🧾️contributions-json/🟦️.ts";
export type { ProgramContributionsInstalledV1 } from "../../🧾️contributions-json/🟦️.ts";
export { expandPluginRegistry, isActivatedOnDemand, onDemandActivationClosure, onDemandPluginEntries, requiredDependencies } from "../../🗂️plugin-registry/🟦️.ts";
export type { PluginDependency, PluginDependencyActivation, PluginRegistryEntry, VersionPin } from "../../🗂️plugin-registry/🟦️.ts";
export { admitOnDemandRequest, createOnDemandActivator, ON_DEMAND_STATUS_LABELS, onDemandStatusAnnouncement, onDemandStatusLabel, resolveOnDemandOwners } from "../../⏳️on-demand-activation/🟦️.ts";
export type { OnDemandActivationContext, OnDemandActivator, OnDemandActivatorOptions, OnDemandOutcome, OnDemandPhase, OnDemandRequest, OnDemandStatus, OnDemandUnavailableReason } from "../../⏳️on-demand-activation/🟦️.ts";
export { activateDocumentNodeKinds, documentActivationLabel, documentActivationNotice, documentExtensionOwners, DOCUMENT_ACTIVATION_LABELS, exampleDocumentText, guestActivationRequest, nodeKindRequests, ON_DEMAND_REQUEST_TOPIC, openDocumentAfterActivation, openExampleAfterActivation, scanNodeKinds } from "../../🧭️node-kind-trigger/🟦️.ts";
export type { DocumentActivationOptions, DocumentActivationReport, DocumentHandoffContext, OpenDocumentOptions, OpenDocumentResult, UnavailableNodeKind } from "../../🧭️node-kind-trigger/🟦️.ts";
export type {
  ArtifactContributionDescriptor,
  ContributedInferenceMetadata,
  ContributedMutationMetadata,
  ContributedMutationSemantics
} from "../../🔖️artifact-contribution/🟦️.ts";
export { AppRouter, SURFACE_FAULT_CODES } from "../../🧭️app-router/🟦️.ts";
export type { AppRouterManifest } from "../../🧭️app-router/🟦️.ts";
export { IO_ROUTE_MAX_HOPS, ioConfidenceFromRank, IoEntryGraph, ioIdentify, ioRun } from "../../🚪️io-router/🟦️.ts";
export type { IoConfidence, IoEntryConflict, IoEntryGraphPlugin, IoHopRunner, IoSniffRunner } from "../../🚪️io-router/🟦️.ts";
export {
  decodeOpeningConfigMutation,
  decodeOpeningPreferences,
  EMPTY_OPENING_PREFERENCES,
  foldOpeningPreferences,
  resolveOpeningApp
} from "../../📖️opening-resolver/🟦️.ts";
export type { DefaultApp, OpeningConfigMutation, OpeningPreferences } from "../../📖️opening-resolver/🟦️.ts";
export { artifactKindActivationOwner, creatableArtifactKinds, ON_ARTIFACT_CREATE_ACTIVATION_PREFIX, nodeKindActivationEvent, ON_ARTIFACT_KIND_ACTIVATION_PREFIX, ON_EXTENSION_REQUEST_ACTIVATION_PREFIX, ON_NODE_KIND_ACTIVATION_PREFIX } from "../../📚️plugin-catalog/🟦️.ts";
export type { PlaygroundCatalogTarget, PluginCatalog, PluginCatalogTarget, PluginHostConfig } from "../../📚️plugin-catalog/🟦️.ts";
export type {
  AppEvent,
  ArtifactDiff,
  EditRef,
  HybridLogicalTimestamp,
  InverseMutation,
  KernelMutation,
  UndoGroup,
  UndoPolicy
} from "../../🧬️mutation-vocabulary/🟦️.ts";
export { SemioFaultError, severityAsU8, severityFromU8 } from "../../🚨️fault/🟦️.ts";
export type { Diagnostic, Fault, FaultCause, FaultOrigin, FaultScope, Severity, TextSpan } from "../../🚨️fault/🟦️.ts";
export type { Effect, ServiceOperationPayloadV1 } from "@semio-tech/framework-effect";
export { MEDIA_EXPORT_BASE64_ENCODING, MEDIA_EXPORT_UTF8_ENCODING, mediaExportBytes, MediaExportEncodingError } from "../../🎬️media-export/🟦️.ts";
export {
  MEDIA_VIDEO_RENDER_CAPABILITY,
  VIDEO_RENDER_PROGRAM_MAXIMUM_EDGE,
  VIDEO_RENDER_PROGRAM_MAXIMUM_FPS,
  VIDEO_RENDER_PROGRAM_MAXIMUM_FRAMES,
  VIDEO_RENDER_PROGRAM_SCHEMA,
  videoRenderCropIsAdmitted,
  videoRenderDurationMilliseconds,
  videoRenderFrameCount,
  videoRenderImageUrlIsAdmitted,
  videoRenderPathIsWellFormed,
  videoRenderProgramFromWire,
  videoRenderProgramProblem
} from "../../⚡️effect/🎥️video-render-program/🟦️.ts";
export type {
  VideoRenderColor,
  VideoRenderImage,
  VideoRenderOp,
  VideoRenderPath,
  VideoRenderProgram,
  VideoRenderProgramErrorCode,
  VideoRenderRun,
  VideoRenderScene,
  VideoRenderTransform
} from "../../⚡️effect/🎥️video-render-program/🟦️.ts";
export { VideoRenderJobLedger } from "../../🧵️video-render-job/🟦️.ts";
export type {
  VideoRenderEncoderTier,
  VideoRenderJobEvent,
  VideoRenderJobEventErrorCode,
  VideoRenderJobOutcome,
  VideoRenderJobRow
} from "../../🧵️video-render-job/🟦️.ts";
export {
  BEGIN_IMPORT_PICK_ACTION_ID,
  FINISH_IMPORT_PICK_ACTION_ID,
  IMPORT_ARGUMENT_PICK_SEQUENCE,
  PickLifecycle,
  IMPORT_ARGUMENT_CHUNK,
  IMPORT_ARGUMENT_CHUNK_COUNT,
  IMPORT_ARGUMENT_INDEX,
  IMPORT_ARGUMENT_NAME,
  IMPORT_ARGUMENT_PAYLOAD,
  IMPORT_ARGUMENT_TOTAL,
  IMPORT_CHUNK_BYTES,
  IMPORT_ARGUMENT_RUN,
  BEGIN_FILE_IMPORT_STAGING_ACTION_ID,
  CANCEL_FILE_IMPORT_STAGING_ACTION_ID,
  importChunkArguments,
  importChunkWithIntegerCarriers,
  importPayloadChunks,
  planImportPayloadChunks
} from "../../🗄️file-open-import/🟦️.ts";
export type { ImportChunk, ImportPayloadPlan } from "../../🗄️file-open-import/🟦️.ts";
export {
  FRAMEWORK_RESERVED_JOB_KIND,
  JOB_PLACEMENTS,
  jobPlacementFromWireName,
  SPAWNED_JOB_DEADLINE_MS,
  SPAWNED_JOB_FUEL,
  SPAWNED_JOB_STEP_CEILING,
  spawnedJobCompletion,
  SpawnedJobDriveError
} from "../../⚡️effect/🛠️spawned-job/🟦️.ts";
export type { JobPlacement, SpawnedJobCompletion, SpawnedJobStep } from "../../⚡️effect/🛠️spawned-job/🟦️.ts";
export {
  mergeUiDirtyScopes,
  partitionRefreshWindowInstancesV1,
  resolveUiDirtyScope,
  uiDirtyScopeAsksForNothing,
  uiDirtyScopeWantsCatalogue,
  uiDirtyScopeWantsPanelBody,
  uiDirtyScopeWantsSection,
  uiDirtyScopeWantsWindowBody,
  windowLayoutWindowIdsV1
} from "../../🎯️ui-dirty-scope/🟦️.ts";
export type { UiDirtyScope, UiDirtySection } from "../../🎯️ui-dirty-scope/🟦️.ts";
export { HISTORY_REPROJECTION_LABELS, historyEntryKey, historyEntryLabelText, historyReprojectionStatus } from "../../🕰️history/🟦️.ts";
export type {
  HistoryEntry,
  HistoryMutationEntry,
  HistoryMutationMessage,
  HistoryPatch,
  HistoryReprojection,
  HistoryReprojectionKind,
  HistoryReprojectionStatus,
  HistoryTimeTravel,
  HistoryTimeTravelProblem,
  HistoryTimeTravelReview,
  HistoryTimeTravelStage,
  HistoryTransaction
} from "../../🕰️history/🟦️.ts";
export { faultNotice, FRAMEWORK_FAULT_NOTICE_LABELS, frameworkFaultNotice, HISTORY_NOTICE_LABELS, historyNotice } from "../../🏷️notice-labels/🟦️.ts";
export { parseInvocationResponse } from "../../🧮️invocation-response/🟦️.ts";
export type { InvocationResponse } from "../../🧮️invocation-response/🟦️.ts";
export {
  conflictResolutionAsU8,
  conflictResolutionFromU8,
  DEFAULT_MERGE_POLICY,
  mergePolicyAsU8,
  mergePolicyFromU8,
  MUTATION_APPLY_ERROR_SCHEMA,
  MUTATION_APPLY_ERROR_WIRE_PARITY_VECTOR
} from "../../🔄️merge-outcome/🟦️.ts";
export type {
  Conflict,
  ConflictId,
  ConflictKind,
  ConflictResolution,
  ConflictStatus,
  DispatchReport,
  EditMessages,
  MergePolicy,
  MergeReport,
  MutationApplyError,
  MutationMessage
} from "../../🔄️merge-outcome/🟦️.ts";
export { postPluginBackboneInbound, registerPluginBackboneRoute, relayPluginBackboneOutbound } from "../../🌉️plugin-backbone-routing/🟦️.ts";
export { activationEventEnvelope, activationReasonForAppId } from "../../🚦️activation-reason/🟦️.ts";
export type { ActivationReason } from "../../🚦️activation-reason/🟦️.ts";
export { DEFAULT_MAX_RESIDENT_ACTORS, defaultMemoryProbe, residentActorCapFromMemory } from "../../🧯️memory-pressure/🟦️.ts";
export type { MemoryProbe, MemoryProbeReading } from "../../🧯️memory-pressure/🟦️.ts";
export { RUNTIME_METRICS_PUBLISH_INTERVAL_MS, runtimeMetricsDue } from "../../⏱️runtime-metrics/🟦️.ts";
export type { RuntimeMetricsActorRow, RuntimeMetricsSnapshot } from "../../⏱️runtime-metrics/🟦️.ts";
export { ActivationRegistry, intersectCapabilityGrants } from "../../🎛️activation-registry/🟦️.ts";
export type { ActivationManifestEntry, ActivationRegistryOptions } from "../../🎛️activation-registry/🟦️.ts";
export {
  bundledPluginCacheVersionV1,
  createBundledPluginSource,
  createDevPluginSource,
  createExtensionSource,
  extensionRegistryFromCatalog,
  extensionSourceEventToPluginSourceEvent,
  multiplexPluginSources,
  PluginModuleUnavailableError
} from "../../🔌️plugin-source/🟦️.ts";
export type {
  PluginModuleAcquired,
  PluginModuleAcquisition,
  PluginModuleAcquisitionProgress,
  PluginSource,
  PluginSourceEvent,
  PluginSourceWatch
} from "../../🔌️plugin-source/🟦️.ts";
export {
  catalogPluginRegistryEntries,
  deferredPluginEntries,
  PlaygroundBootPlanner,
  PLUGIN_GRAPH_CHUNK_ROWS,
  pluginRegistryEntryOf,
  resolvePlaygroundBoot,
  resolvePlaygroundDefaultAppId,
  resolvePluginHostConfig,
  resolvePluginRegistryId
} from "../../🎮️playground-boot/🟦️.ts";
export type { PlaygroundBoot, PlaygroundBootSession } from "../../🎮️playground-boot/🟦️.ts";
export {
  orderPluginRegistryEntries,
  pluginDependents,
  PluginGraph,
  pluginGraphErrorMessage,
  resolvePluginLoadOrder,
  validatePluginDependencyGraph,
  versionSatisfies
} from "../../🕸️plugin-graph/🟦️.ts";
export type { PluginGraphError, PluginGraphNode } from "../../🕸️plugin-graph/🟦️.ts";
export { InstanceDirectory } from "../../📍️instance-directory/🟦️.ts";
export type { ArtifactInstanceRef } from "../../📍️instance-directory/🟦️.ts";
export { ArtifactContributionNotPermittedError, ArtifactInferenceRouter, ArtifactMutationRouter, ArtifactRouterConflictError } from "../../🧲️artifact-routers/🟦️.ts";
export type { ArtifactRouterOwnership } from "../../🧲️artifact-routers/🟦️.ts";

export {readDescriptorText,reportDescriptorProgress,DescriptorTextLimitError} from "../../📇️descriptor/📥️text/🟦️.ts";
export type {DescriptorTextPolicy,DescriptorProgress} from "../../📇️descriptor/📥️text/🟦️.ts";
export {readPackageReceiptIdentity} from "../../📇️descriptor/📦️package/🟦️.ts";
export type {PackageReceiptIdentity,PackageReceiptRequest,PackageReceiptSource} from "../../📇️descriptor/📦️package/🟦️.ts";
export {CLIPBOARD_TEXT_MAX_BYTES,CLIPBOARD_METADATA_MAX_WIRE_BYTES,CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES,CLIPBOARD_PASTE_MAX_WIRE_BYTES,clipboardJsonStringBytes} from "../../📋️clipboard/🟦️.ts";
export { PACKAGE_ASSET_DIRECTORIES, PACKAGE_ASSET_ROUTE, fetchPackageAssets, packageAssetMounts, packageAssetUrl, readPackageAssetDeclarations, sha256Hex } from "../../📦️package-assets/🟦️.ts";
export type { PackageAssetDeclaration } from "../../📦️package-assets/🟦️.ts";
export { KernelReturnContentFraming, type KernelReturnContentMetadata, type KernelReturnContentByte } from "../../📤️return/📦️content/🟦️.ts";
export { KernelReturnUiOperationHeader, type KernelReturnUiOperationFields, type KernelReturnUiFieldName } from "../../📤️return/📦️content/🟦️.ts";
export { resolveExternalSlots, hasExternalSlots, ensureContributorInstance, retireContributorInstances, type ExternalSlotResolverContext, type ExternalSlotContributor, type ContributorInstance } from "../../🧩️extensions/🟦️.ts";
//#endregion 🎠️Kernel
