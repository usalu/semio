import {cutCodePoints} from "../../../../../🚧️blockers/✂️text/🟦️.ts";
import directoryStorageSchema from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json" with {type:"json"};
import{readLauncherRefusalV1}from"../../🛰️agent/🩹️launcher-refusal/🟦️.ts";
import toolSetupSchema from "../../../🧰️tool-setup/🧬️schema/🔣️.json" with {type:"json"};
import processReadinessSchema from "../../🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🔣️.json" with {type:"json"};
import {observeSnapshotProgressV1,snapshotProgressProtocolV1} from "../../../📸️snapshot/📈️progress/🟦️.ts";
import {INODE_PRESSURE_V1} from "../../../🧹️cache-gc/🔢️inode-pressure/🟦️.ts";
import {toolHookSafePhaseV1,toolHookSafeParentPhaseV1} from "../../../🧰️tool-setup/⏱️hook-bound/🟦️.ts";
import {storeGateV1,type StoreGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {processPidExistsV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import{TERMINATION_POLICY_V1}from"../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import{parseToolsSetupAllV1,toolsStageArgumentsV1}from"../../../🧰️tool-setup/🎯️role-scope/🟦️.ts";
import {readyDiskRefusalStaysV1,readyStoppedNeedV1} from "./💽️stopped-growth/🟦️.ts";
import{toolsProgressPaths,recordToolsProgress,sampleToolsProgress,toolsGraceActive,toolsGraceDenial,currentToolsCheckpoint,type ToolsCheckpoint,type ToolsGraceDenial}from"./⏳️tools-grace/🟦️.ts";
import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {BUILD_HOLD_TEXTS_V1,BUILD_HOLDS_PROTOCOL_V1,buildHoldRowsForRootV1,selfReinstallBrakeOwnedV1,type BuildHoldCodeV1,type BuildHoldNameV1,type BuildHoldRowV1,selfReinstallBrakeV1,buildHoldVerdictForRootV1} from "../../../✋️holds/🟦️.ts";
import{readFreeSpaceV1,type FreeSpaceOptionsV1,type FreeSpaceUnknownReasonV1}from"../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import{volumeFactsTextV1}from"../../../🌡️host-capacity/🧹️disk-recovery/📊️volume-facts/🟦️.ts";
import{currentHostWardenMirrorV1,ensureHostWardenV1,readHostWardenCancelsSinceV1,readHostWardenStateV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import{formatHostWardenCancelLineV1,HOST_WARDEN_POLICY_V1,hostWardenHoldsV1,hostWardenSheddingV1,type HostWardenCancelV1,type HostWardenMirrorV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import{processCommandsV1,releaseBuildRunningV1,RELEASE_YIELD_POLICY_V1,remoteDemandYieldsV1,workerExecutingV1}from"../⏸️release-yield/🟦️.ts";
import{gateConsentBlockedV1,type ConsentBlockedFaultV1}from"../../../🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs";
import{createHash}from"node:crypto";
import{execFile,execFileSync,spawn}from"node:child_process";
import{closeSync,constants,existsSync,fstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,realpathSync,renameSync,rmSync,statSync,writeFileSync,writeSync,type BigIntStats}from"node:fs";
import{availableParallelism,homedir,hostname,tmpdir,totalmem}from"node:os";
import{delimiter,dirname,isAbsolute,join,relative,sep}from"node:path";
import{StringDecoder}from"node:string_decoder";
import{readToolSetupRefusalLineV1}from"../../../🧰️tool-setup/🛑️refusal/🟦️.ts";
import{nxFailedTaskTailsV1}from"../../../🔧️tools/🧶️nx/🪵️failure-tail/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{createPartitionCensusMirrorV1}from"./🧱️partition-census/🟦️.ts";
import{readyProjectRootsV1,readyScopeOwnersV1}from"./📇️project-scope/🟦️.ts";
import{readyBackgroundDiskDeferredV1,readReadyDiskWardenV1}from"./disk-warden.ts";
import{readyKeptFailureV1}from"./🥇️kept-failure/🟦️.ts";
import{READY_STARVED_POLICY_V1,readyStarvedBoundV1,readyStarvedFailureV1,readyStarvedPreemptionsV1,readyStarvedV1,readyStarvedWaitingV1,readyStarvationStatusV1,readyStarvationV1,type ReadyStarvationV1}from"./🥵️host-starved/🟦️.ts";
import{READY_DEFERRED_POLICY_V1,readyDeferredPersistingV1,readyDeferredRetryV1,readyPromotionDeferredV1}from"./🛌️promotion-deferred/🟦️.ts";
import{READY_FLUX_POLICY_V1,readyFluxAgeV1,readySourceInFluxV1,type ReadySourceInFluxV1}from"./🌬️source-in-flux/🟦️.ts";
import{readyRepeatReleasedV1,readyRepeatStampV1,readyRepeatWatchV1,readyRepeatWokenLineV1,readyRepeatShownV1,readyRepeatTextV1,readyRepeatWokenV1,readyRepeatedV1,type ReadyRepeatStampV1,type ReadyRepeatV1}from"./⏸️repeat-pause/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1}from"../../../🏛️sealed/🟦️.ts";
import{repositoryCommandKernelKeyV1}from"../../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import{fileURLToPath}from"node:url";
import{readyStageQuietLineV1,readyStageQuietV1,readyStageWatchV1,type ReadyStageWatchV1 as ReadyStageDigestWatchV1}from"./🧱️stage-quiet/🟦️.ts";
import{readyLockCoherentV1,readyLockHeldDigestV1,readyLockHoldTextV1,readyLockHoldTransitionV1,readyLockHoldV1,READY_LOCK_HOLD_POLICY_V1,type ReadyLockHoldV1}from"./🧷️lock-hold/🟦️.ts";
export{readyProjectRootsV1,readyScopeOwnersV1}from"./📇️project-scope/🟦️.ts";
import{repositoryHostFloorBytesV1}from"../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts";
import{createTicketGeneratedSweepV1,sweepTicketGeneratedV1}from"./🧹️ticket-generated/🟦️.ts";
import{createRealFleetCollectPickupV1}from"../../../🧺️fleet-collect/🔌️real/🟦️.ts";
import{createReadyShedV1}from"./🛟️shed/🟦️.ts";
import{createRealGreenHealV1}from"./🩹️green-heal/🔌️real/🟦️.ts";
import{GREEN_HEAL_POLICY_V1}from"./🩹️green-heal/🟦️.ts";
import{fleetHostReadingV1}from"../../../🧠️memory/🟨️.mjs";
import{READY_SLICE_REPORT_POLICY_V1,ownedSliceReportV1,prepareOwnedSliceReportV1}from"../../../🧠️memory/📋️slice-report/🏷️owner/🟦️.ts";
import{readRemoteExecutionHostViewV1,remoteExecutionOriginV1}from"../../🌡️load/🟦️.ts";
import{createPublishedGrantsSourceV1,PUBLISHED_GRANTS_FILE_V1,type PublishedGrantsV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🏆️published-grants/🟦️.ts";
import{createPublishedWaitersSourceV1,joinedReadV1,PUBLISHED_WAITERS_FILE_V1,type PublishedWaitersV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⏳️published-waiters/🟦️.ts";
import{startFleetMetricsV1}from"../📈️metrics/🟦️.ts";
import{createReadyStageClaimPublisherV1,readyStageEntitlementV1}from"../../🌡️load/🪑️stage-claim/🟦️.ts";
import{planCeilingMegabytesV1,readPlanPeersV1,readyPlanFundingLineV1,readyPlanFundingV1,readyPlanRefusalV1,type PlanFundingV1,type PlanPeerV1}from"./🧮️plan-funding/🟦️.ts";
import{PLAN_PRODUCER_POLICY_V1,createPlanProducerV1,planWantV1,readServerPlanPeersV1,realPlanProduceV1}from"./🏭️plan-producer/🟦️.ts";
import{offerPlanV1}from"./📤️plan-offer/🟦️.ts";
import{readGrants,readWaiters}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../🌡️host-capacity/🟦️.ts";
import{GRAPH_PLAN_GROWING_BASIS_POINTS_V1,type HostWaiterV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import{hostCapacityDirectoryV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import{cargoLargestPeakHintV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import type{RemoteExecutionSidecarContextV1}from"../🧰️shared/🟦️.ts";
import{createLoopLagWatchV1,createStallProfilerV1}from"../🧰️shared/🟦️.ts";
import{launcherVerdictV1,probeLauncherBinaryV1}from"../../../../../🚀️launcher/🔖️current/🟦️.ts";
import{mkdir,rename as renameFileV1,rm as removeFileV1,writeFile}from"node:fs/promises";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{readyNativeInputDigestV1,readyNativeInputTextV1,type ReadyNativeInputsV1}from"./🦀️native-source/🟦️.ts";
import{createReadyNativeScanV1}from"./🦀️native-source/📸️snapshot/🟦️.ts";
import{READY_SOURCE_ROOT_POLICY_V1,readySourceRootPathsV1}from"./📂️source-roots/🟦️.ts";
import{installedRepoGenerationV1,type ReadyFallbackV1}from"./🪂️sealed-fallback/🟦️.ts";
import staleBinaryContract from "../../../🌡️host-capacity/⌨️command/🏃️run/📖️texts/stale-contract.json" with {type:"json"};
import nativeBootstrap from"../../../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json"with{type:"json"};
import{readyWaitedMillisecondsV1,readyCodeStopV1,readyStaleWaitingV1,readyWaitLineV1,readyWaitingNowV1,readyCapacityWaitingV1,readyCapacityWaitLiveV1,readyProductLaneWaitTrackerV1,readyDeadlineV1,readyForgetTreeV1,readyStallTrackerV1,readyStalledV1,readyCpuOnlyStalledV1,readyGraphCounterTrackerV1,readyAbsoluteDeadlineV1,readyReadingLiveV1,readyStallCountV1,readyWardenHoldsV1,readyWardenWaitLineV1,readyWardenWaitLiveV1,readyWardenCancelOfStageV1,readyKillRowsV1,readyStopSenderV1,readyAdoptionClockV1,readyGrantWaitV1,readySliceSilentV1,readySliceMovedSignatureV1,readyIdentityV1,readyPinStageRootV1,readyStageProcessVerdictV1,readyConfirmProcessReplacementV1,readyKillTreeV1,readyLivenessV1,readyTreeCpuV1,readyLeaseVerdictV1,readyHolderRestartV1,readyStaleStopV1,readyStagePhaseV1,type ReadyPhaseV1,readyHolderWaitTrackerV1,readyHolderWaitOfV1,readyHolderCustodyV1,readyBackgroundReaderV1,readyForegroundBusyV1,type ReadyHolderWaitV1,type ReadyReadRecordV1,readyScaledTreePolicyV1,readyStallRestartV1,readyStepWatchV1,readyStepOverdueSecondsV1,type ReadyStepV1,type ReadyStepWatchCheckpointV1,readySemanticsV1,readySemanticsChangedV1,readyProcessStartSyncV1,readyProgressKeyV1,readyReadTableV1,readyReadTreeV1,readyTreeMembersV1,readyWindowsTreeSampleV1,readyWriteTreeV1,READY_TREE_POLICY_V1,READY_INSTALL_DOOR_POLICY_V1,readyInstallDoorCpuStepV1,readyInstallDoorCustodyV1,readyInstallDoorLineV1,readyInstallDoorReadV1,readyInstallDoorTreeCpuV1,readyInstallDoorWaitOfV1,readyProcessCommandV1,type ReadyInstallDoorCpuV1,type ReadyInstallDoorVerdictV1,type ReadyWindowsWatchdogSampleV1,type ReadyKnownV1,type ReadyProcessV1}from"./🌲️process-tree/🟦️.ts";
import{nativeRepoLayoutV1}from"../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import{CAS_RESERVE_FACTOR_V1}from"../../../🗄️cas/🧬️schema/🟦️.ts";
import{readySliceSampleDueV1,readySliceSampleV1}from"./🌲️process-tree/🔬️sample/🟦️.ts";
import{localMachineSpeedFactorV1,scaledMillisecondsV1}from"../../../🐢️speed/🟨️.mjs";
import{inspectTypescriptCompilerV1}from"../../../🚀️bootstrap/🔷️typescript-compiler/🟨️.mjs";
import{NATIVE_DIRECTORY_SHARED_READ_POLICY_V1,withNativeDirectorySharedReadV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import{discardDependencyGenerationsV1}from"../../../../⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts";
import{greenInstalledV1,greenRegistryVerifyV1}from"../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
import{observeReadyFitV1,readyFitUnknownVerbV1,readyFitFailureV1,type ReadyFitObservationV1}from"./🧲️fit/🟦️.ts";
import{greenContractsV1}from"../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import{greenAcceptedDigestsV1}from"../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts";
import{greenReceiptsV1,greenSelectV1,greenTripleV1,greenVerifiedV1,type GreenReceiptV1}from"../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import sealedPolicy from"../../../🏛️sealed/🔣️.json"with{type:"json"};
import greenSchema from"../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧬️schema/🔣️.json"with{type:"json"};
import cachePolicy from"../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"with{type:"json"};
import{readyManifestDigestV1}from"./📦️manifest-digest/🟦️.ts";
import{READY_HERD_POLICY_V1,readReadyHerdPeersV1,readyHerdV1,type ReadyHerdVerdictV1}from"./🦬️herd/🟦️.ts";
import{createSidecarCodeMirrorV1}from"../📇️code-record/🟦️.ts";
import{readBuildCountersV1,unitLedgerV1,type UnitCountKindV1,type UnitLedgerV1}from"../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📊️counters/🟦️.ts";
import{javascriptPublishedLockInputsV1}from"../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/📋️inputs/🟦️.ts";
import{READY_CONTAINMENT_POLICY_V1,readyContainmentLineV1,readyContainmentStatusV1,readyHeirsV1,readyKillRecorderV1,readyOwnerTokenV1,readyReapOrphansV1,readyRegistryEntriesV1,readyRegistryRootV1,readySharedPidsV1,readySampleDelayV1,readyStopV1,readyStoppedWindowsV1,readySweepRostersV1,type ReadyKillReasonV1,type ReadyContainmentResultV1,type ReadyContainmentV1,type ReadyPersonV1,type ReadyReapedV1,type ReadyWindowV1}from"./🌲️process-tree/🧹️containment/🟦️.ts";
import { resolveLanguageV1 } from "../../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";
import {readyDegradedReportV1,createRealReadyBlockerReporterV1,type ReadyBlockerOccurrenceV1} from "./📣️blocker-report/🟦️.ts";
import {readyStageCauseLineV1,readyStageCauseOfFailureV1,readyStageCauseOfRunV1,type ReadyStageCauseV1} from "./🔬️stage-cause/🟦️.ts";
import {createReadyProbesV1} from "./🩹️degraded/🔬️probe/🟦️.ts";
import {readyEarlyRepairV1,readyShownWaitV1,readyUnconfirmedProbesV1,type ReadyRepairWaitV1} from "./🚑️early-repair/🟦️.ts";
import {readyCarriedProbesV1,readyCarriedStatusV1,readyProofPublishedV1,readyProofReadV1,readyProofRoundV1,type ReadyProbeRoundV1,type ReadyProofV1} from "./🎒️carried-proof/🟦️.ts";
import {READY_DEGRADED_POLICY_V1,readyYieldBoundedV1,readyDegradedBlockedV1,readyDegradedV1,readyWithheldOfV1,readyOfferedOfV1,type ReadyDegradedV1,type ReadyDegradedVerdictV1} from "./🩹️degraded/🟦️.ts";
import{dependencyCapacityEvidenceV1,dependencyCapacityFitsV1,readDependencyCapacityV1,type DependencyCapacityObservationV1}from"./📦️dependency-capacity/🟦️.ts";
import { CATALOG_LANGUAGES_V1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";

/** 🚦️ The numbers of the readiness loop (see `./🧬️schema/🔣️.json`). */
export const READY_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
/** 🪜️ The stages in order: what each runs and what it depends on. */
export const READY_STAGES_V1=schema.definitions.Stages.const as readonly ReadyStageV1[];

/** 🧬️ The installation generation the `repo` command dispatches to (`current.json` of the native installation root), `undefined` when no installation records one. Lives with the fallback so the supervisor reads it without loading this module.
 * @see ./🪂️sealed-fallback/🟦️.ts */
export const readyInstalledGenerationV1=installedRepoGenerationV1;

/** 🧬️ Whether the stage that installs the binary was done for another generation than the installed one (a worker that never recorded one included): its product is not the binary that runs the stages after it, so the install runs again before any generator stage. A pure function.
 * @see ./🧪️tests/🧬️binary-generation/🟦️.ts */
export const readyBinaryStaleV1=(input:Readonly<{recorded:Readonly<{generation?:string}>|undefined;installed:string|undefined}>):boolean=>input.recorded!==undefined&&input.installed!==undefined&&input.recorded.generation!==input.installed;
/** 🎯️ The declared probes of the `workspace` stage: one target of a handful of projects of different kinds, so readiness reads their closure and never the whole workspace. */
export const READY_PROBES_V1=schema.definitions.Probes.const as Readonly<{version:1;target:string;projects:readonly Readonly<{name:string;kind:string}>[]}>;
/** 🧬️ The schema of `ready.json`. */
export const READY_STATUS_SCHEMA_V1=schema.definitions.Status;
/** 🩹️ The capabilities `origin` withholds right now (`degraded.capabilitiesWithheld` of its `ready.json` in `store`); a store that is not there or a file that cannot be read withholds nothing, the worker itself still decides authoritatively.
 * @see ./🩹️degraded/🟦️.ts */
export function readyWithheldOfStoreV1(store:string|undefined,origin:string):readonly string[]{
 if(store===undefined||store===""||!storeGateV1.open(store))return[];
 try{return readyWithheldOfV1(JSON.parse(readFileSync(join(store,"v1","origins",origin,READY_POLICY_V1.statusName),"utf8")));}catch{return[];}
}
/** 🏔️ Whether the readiness loop of `origin` is busy (see `readyForegroundBusyV1`), read from its `ready.json` in `store`; a store that is not there or a file that cannot be read says no, so a machine without a readiness loop (the group server) is never held back. */
export function readyForegroundBusyOfStoreV1(store:string|undefined,origin:string,nowMs:number=Date.now()):boolean{
 if(store===undefined||store===""||!storeGateV1.open(store))return false;
 try{return readyForegroundBusyV1(JSON.parse(readFileSync(join(store,"v1","origins",origin,READY_POLICY_V1.statusName),"utf8")),nowMs);}catch{return false;}
}
const P=READY_POLICY_V1,ZERO="0".repeat(64),sha=(text:string|Uint8Array):string=>createHash("sha256").update(text).digest("hex");

export type ReadyStageV1=Readonly<{name:string;kind:"bootstrap"|"repo";arguments:readonly string[];timeoutMilliseconds:number;inputs:readonly string[];bootstrapInput:boolean;dependencyInputs?:true;nativeSourceInputs?:true;sourceRoots?:readonly string[];installsBinary?:true;backgroundInstallation?:true;greenSource?:true;capacityPriority?:"speculative"}>;
export type ReadyPlatformV1="linux"|"macos"|"windows";
export type ReadyCodeV1="disk-warden-hard"|"case-capability"|"human-running"|"lease-held"|"memory-low"|"stage-failed"|"provider-missing"|"tooling-compiler"|"stage-timeout"|"stage-stalled"|"stage-stall-exhausted"|"stage-code-changed"|"stage-code-stale"|"stage-code-stale-waiting"|"supervisor-code-stale"|"stage-step-overdue"|"stage-holder-silent"|"store-full"|"dependency-capacity"|"host-room"|"source-transient"|"source-in-flux"|"promotion-deferred"|"host-starved"|"disk-short"|"disk-unmeasured"|"disk-collecting"|"disk-consumers"|"disk-unfit"|"loop-failed"|"status-invalid"|"spawn-failed"|"interrupted"|"memory-cancelled"|"disk-guard"|"server"|"release-build-running"|"fleet-building"|"plan-grant-wait"|"plan-fleet-wait"|"plan-fleet-unfundable"|"stale-launcher"|"plan-busy"|"replica-catching-up"|"replica-stalled"|"consent-blocked"|"stage-held";
export type ReadyReasonCodeV1="first-run"|"inputs-changed"|"previous-failed"|"stalled"|"code-changed"|"code-stale"|"code-stale-waiting"|"step-overdue"|"holder-silent"|"adopted"|"binary-missing"|"refreshing"|"refresh-exhausted"|"awaiting-release"|"awaiting-release-verb";
export type ReadyReasonV1=Readonly<{code:ReadyReasonCodeV1;en:string;de:string}>;
export type ReadyRefusalV1=Readonly<{code:ReadyCodeV1;en:string;de:string}>;
export type ReadyStateNameV1="ready"|"running"|"waiting"|"backoff"|"observing"|"server";
/** 🧯️ The failed attempt that a running attempt follows, as the record keeps it (`lastFailure` of the status schema). */
export type ReadyLastFailureV1=Readonly<{stage:string;atMs:number;exit:number|null;code:string;fault:string|null}>;
export type ReadyStatusV1={version:1;origin:string;host:string;platform:ReadyPlatformV1;pid:number;state:ReadyStateNameV1;digest:string;ready:boolean;stage:string|null;stageIndex:number;stageCount:number;attempts:number;exit:number|null;refusal:ReadyRefusalV1|null;reason:ReadyReasonV1|null;containment?:ReadyContainmentV1|null;consentBlocked?:ConsentBlockedFaultV1|null;peakMegabytes:number|null;tail:string[];fault?:string|null;lastFailure?:ReadyLastFailureV1|null;nextAttemptMs:number|null;readyMs:number|null;holds?:readonly ReadyStageHoldV1[];refreshing?:boolean;starvation?:ReturnType<typeof readyStarvationStatusV1>|null;degraded?:ReadyDegradedV1|null;generation?:string|null;fallback?:ReadyFallbackV1|null;startedMs:number;updatedMs:number};
type ReadyOwnedActivityV1=Readonly<{resource:string;counter:number}>;
type ReadyDeadlineStopV1="hard-cap"|"soft-cap-idle";
type ReadyStepOverdueEvidenceV1=Readonly<{seconds:number;bound:number;limit:number;quietMs:number}>;
type ReadyStopEvidenceV1=Readonly<{deadline?:ReadyDeadlineStopV1;toolsGraceDenial?:ToolsGraceDenial;stepOverdue?:ReadyStepOverdueEvidenceV1}>;
type ReadyTimingWatchdogV1=ReadyStopEvidenceV1&Readonly<{lastActivity?:ReadyOwnedActivityV1}>;
export type ReadyInodeBaselineV1=Readonly<{origin:string;stage:string;digest:string;device:string;total:number;free:number}>;
export type ReadyInodeGuardV1=Readonly<{baseline:ReadyInodeBaselineV1;free:number;floor:number}>;
export type ReadyTimingV1=Readonly<{inodeGuard?:ReadyInodeGuardV1;units?:UnitLedgerV1;watchdog?:ReadyTimingWatchdogV1;stage:string;startedMs:number;endedMs:number;seconds:number;exit:number|null;outcome:"ok"|"stage-failed"|"stage-timeout"|"stalled"|"spawn-failed"|"interrupted";peakMegabytes:number|null;growthMegabytes?:number|null;growthInodes?:number|null;attempts:number|null;digest:string|null;endEvidence?:ReadyEndEvidenceV1;signal?:string|null;sender?:string;stopBy?:Readonly<{supervisor:number;reason:string;atMs:number}>;cause?:ReadyStageCauseV1}>;
export type ReadyFailureV1=Readonly<{digest:string;stage:string;attempts:number;exit:number|null;signal?:string|null;code:ReadyCodeV1;nextAttemptMs:number;atMs:number;tail:readonly string[];fault?:string;tree?:string;stageDigest?:string;repeat?:ReadyRepeatV1}>;
/** 🧩️ The package a stage `tools` found missing, the manifest that declares the edge and how often the same fault met the same digest: it survives the success of other stages, so a sidecar restart cannot start the count again. */
export type ReadyProviderFaultRecordV1=Readonly<{digest:string;package:string;range:string;manifest:string;repeats:number}>;
/** 🧾️ The record of one passed stage: the digest it passed for, when, the installed generation of the binary it installed, and `invalidated` once a later look found its product no longer serving (another installed generation, a package its product lacks): the row stays as evidence of the success (`doneMs`) so the stage re-verifies as a refresh and the worker keeps its standing, but it no longer counts as current for any digest.
 * @see ./🧪️tests/🧠️amnesia/🟦️.ts */
export type ReadyStageRecordV1={digest:string;doneMs:number;generation?:string;invalidated?:true};

export type ReadyLocalStateV1={version:1;starvation?:ReadyStarvationV1;reported?:Readonly<Record<string,number>>;stages:Record<string,ReadyStageRecordV1>;appliedCompletions?:Readonly<Record<string,string>>;failure:ReadyFailureV1|null;provider?:ReadyProviderFaultRecordV1|null;attempts:number;peakMegabytes:number|null;readyMs:number|null;adopted:boolean;standing?:Readonly<{stage:string;atMs:number}>|null;early?:string;earlyFailures?:number;waiting?:ReadyRepairWaitV1};

/** 🖥️ The platform name of the fleet for a Node platform. */
export function readyPlatformV1(platform:NodeJS.Platform=process.platform):ReadyPlatformV1{return platform==="darwin"?"macos":platform==="win32"?"windows":"linux";}

/** 💡️ Why a stage is (re)started, with its text in English and German. */
export function readyReasonV1(code:ReadyReasonCodeV1,stage:string,attempts:number=0,verb:string=""):ReadyReasonV1{
 const fill=(language:"en"|"de"):string=>(schema.definitions.Reasons.const[language] as Record<string,string>)[code]!.replace("{stage}",stage).replace("{attempts}",String(attempts)).replace("{verb}",verb);
 return Object.freeze({code,en:fill("en"),de:fill("de")});
}

/** 🪦️ How a stage process ended in words of both languages: an exit status, the signal that ended it, or neither (the process vanished without leaving an exit file, so something outside the supervisor ended its wrapper). A pure function.
 * @see ./🧪️tests/🪦️ending */
export function readyEndingV1(exit:number|null,signal:string|null|undefined):Readonly<{en:string;de:string}>{
 if(exit!==null)return{en:`exit status ${exit}`,de:`Exit-Status ${exit}`};
 if(signal!==null&&signal!==undefined)return{en:`no exit status, ended by signal ${signal}`,de:`kein Exit-Status, durch das Signal ${signal} beendet`};
 return{en:"no exit status and no signal: the stage process vanished, the last lines of its log say how",de:"kein Exit-Status und kein Signal: der Stufenprozess verschwand, die letzten Zeilen seines Protokolls sagen wie"};
}

/** 🧾️ The bilingual reason line that closes the live log of a stage that failed (`ready-log-<stage>.txt`) after its cause line, so that a stage ending without a line of its own (a killed child, a refused grant, an exit 1 after a wait) is never silent there: the stage, the outcome code and how the process ended. A pure function.
 * @see ./🧪️tests/🧷️failure-log/🟦️.ts */
export function readyFailureReasonLineV1(stage:string,code:string,ending:Readonly<{en:string;de:string}>):string{
 return `stage ${stage} failed (${code}, ${ending.en}); the lines above are its last output, the cause line just above names its first real error / Stufe ${stage} fehlgeschlagen (${code}, ${ending.de}); die Zeilen darüber sind ihre letzte Ausgabe, die Ursachenzeile direkt darüber nennt ihren ersten echten Fehler`;
}

/** 🧷️ A failure log of the store (`ready-log-<stage>-failed.txt`, `-stalled.txt`, the live `ready-log-<stage>.txt` of a failed stage): its lines, then its closing lines (the cause line, the reason line), never more than `mirrorLines` in all. The failure lines of a run leave `mirrorClosingLines` free for the closing lines; output that is still longer loses its middle to one bilingual line that counts what was left out, so its head (provenance, first errors) and its last lines stay. A pure function.
 * @see ./🧪️tests/🧷️failure-log/🟦️.ts */
export function readyFailureLogV1(lines:readonly string[],closing:readonly string[]):string[]{
 const room=P.mirrorLines-closing.length;
 if(lines.length<=room)return [...lines,...closing];
 const head=Math.ceil((room-1)/2),tail=room-1-head,left=lines.length-head-tail;
 return [...lines.slice(0,head),`[...] ${left} lines left out / ${left} Zeilen ausgelassen`,...lines.slice(lines.length-tail),...closing];
}

/** 🧮️ The funding of a plan a stage failed to fund: the memory refusal in the evidence read against this machine's ceiling and the fresh peers of the store; `null` without a port or without such a refusal.
 * @see ./🧮️plan-funding/🟦️.ts */
export function readyPlanFundingOfV1(plan:ReadyPortsV1["plan"],lines:readonly string[]):PlanFundingV1|null{
 const refusal=plan===undefined?null:readyPlanRefusalV1(lines);
 return plan===undefined||refusal===null?null:readyPlanFundingV1({refusal,ceilingMegabytes:plan.ceilingMegabytes,self:plan.self,peers:plan.peers()});
}

/** 🔢️ The text fields of the three plan funding refusals: need, own and best ceiling, the peers able to fund the plan and the seconds until the next attempt. */
export function readyPlanFieldsV1(code:ReadyCodeV1,plan:ReadyPortsV1["plan"],lines:readonly string[]):Readonly<Record<string,string|number>>{
 const funding=code.startsWith("plan-")?readyPlanFundingOfV1(plan,lines):null;
 return funding===null?{}:{needed:funding.neededMegabytes,ceiling:funding.ceilingMegabytes,best:funding.bestMegabytes,peers:funding.candidates.join(", "),seconds:Math.round(funding.waitMilliseconds/1000)};
}

/** 🗣️ The refusal with its text in English and German. */
export function readyRefusalV1(code:ReadyCodeV1,fields:Readonly<Record<string,string|number|Readonly<{en:string;de:string}>>>={}):ReadyRefusalV1{
 const fill=(language:"en"|"de"):string=>((schema.definitions.Texts.const[language] as Record<string,string>)[code]??code).replace(/\{(\w+)\}/gu,(_all,name:string)=>{const value=fields[name];return String(value!==null&&typeof value==="object"?value[language]:value??"");});
 return Object.freeze({code,en:fill("en"),de:fill("de")});
}

/** ✋️ What `ready.json` says about one holdable stage: held or released, the verdict code and declared reason of the hold, and the cause in English and German. */
export type ReadyStageHoldV1=Readonly<{stage:string;state:"held"|"released";code:Exclude<BuildHoldCodeV1,"explicit"|"not-declared">|"entry-missing";reason:string|null;en:string;de:string}>;

/** 🪧️ Projects one hold as read into its status row. A holdable stage without an entry is held (`entry-missing`), so an older or partial hold file releases nothing. A pure function. @see ./🧬️schema/🔣️.json `StageHold` */
export function readyStageHoldV1(row:BuildHoldRowV1):ReadyStageHoldV1{
 const missing=row.code==="not-declared",code=(missing?"entry-missing":row.code) as ReadyStageHoldV1["code"];
 const fill=(language:"en"|"de"):string=>{
  const texts=BUILD_HOLD_TEXTS_V1[language],own=schema.definitions.HoldTexts.const[language] as Record<string,string>,problems=texts.problems as Record<string,string>;
  const template=code==="held"&&row.reason!==null?texts.reasons[row.reason]:problems[code]??own[code]??code;
  const fields:Record<string,string>={file:BUILD_HOLDS_PROTOCOL_V1.file,machine:BUILD_HOLDS_PROTOCOL_V1.machineFile.join("/"),detail:row.detail??""};
  return template.replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");
 };
 return Object.freeze({stage:row.name,state:row.held||missing?"held":"released",code,reason:row.reason,en:fill("en"),de:fill("de")});
}

/** 🔭️ The hold of every holdable stage of a plan as the checkout at `root` declares it right now, read at each call, so a release takes effect at the next decision without a restart.
 * @see ../../../✋️holds/🔣️holds.json */
export function readyStageHoldsV1(root:string,stages:readonly string[]):readonly ReadyStageHoldV1[]{
 return buildHoldRowsForRootV1(root,stages.filter((name):name is BuildHoldNameV1=>P.held.some(row=>row.stage===name))).map(readyStageHoldV1);
}

/** 📨️ Who ended a stage run, for the run record of `ready-timings.json`: the kind of the sender the supervisor decided on (`supervisor`, `deadline`, `warden`, `runner`, `outside`) and, when this supervisor stopped the stage itself, the reason, its pid and the time it wrote into the stage record before it sent the signal, so a census of stops needs no log parsing. A pure function. */
export const readyTimingSenderV1=(result:Pick<ReadyRunResultV1,"sender"|"stopBy">):Readonly<{sender?:string;stopBy?:Readonly<{supervisor:number;reason:string;atMs:number}>}>=>({...result.sender===undefined?{}:{sender:result.sender},...result.stopBy===undefined?{}:{stopBy:{supervisor:result.stopBy.supervisor,reason:result.stopBy.reason,atMs:result.stopBy.atMs}}});

/** #️⃣ Hashes each stage independently from its name, host platform and admitted input hashes, then combines the stage digests in bootstrap order. */
export function readyDigestsV1(input:Readonly<{platform:ReadyPlatformV1;hash:(path:string,stage:ReadyStageV1)=>string|undefined;stages?:readonly (ReadyStageV1&Readonly<{native?:ReadyNativeInputsV1}>)[]}>):Readonly<{digest:string;stages:readonly Readonly<{name:string;digest:string}>[]}>{
 const windows=input.platform==="windows",bootstrap=(windows?P.bootstrap.windows:P.bootstrap.unix).join("/");
 const nativeInputs=windows?[bootstrap,nativeBootstrap.definitions.RustupInstallation.const.windowsProcess]:[bootstrap];
 const stages=(input.stages??READY_STAGES_V1).map((stage:ReadyStageV1&Readonly<{native?:ReadyNativeInputsV1}>)=>{
  const paths=[...stage.inputs,...stage.bootstrapInput?nativeInputs:[]];
  const native=stage.native===undefined?"":`native\0${stage.native.state}\0${readyNativeInputDigestV1({hash:path=>input.hash(path,stage)},stage.native.paths)}\n`;
  const digest=sha(`${stage.name}\n${input.platform}\n${ZERO}\n`+paths.map(path=>`${path}\0${input.hash(path,stage)??"absent"}\n`).join("")+native);
  return{name:stage.name,digest};
 });
 return readyCombineDigestsV1(stages);
}

/** #️⃣ Combines the digests of the stages, in order, into the digest of the plan. */
export const readyCombineDigestsV1=(stages:readonly Readonly<{name:string;digest:string}>[]):Readonly<{digest:string;stages:readonly Readonly<{name:string;digest:string}>[]}>=>Object.freeze({digest:sha(stages.map(stage=>stage.digest).join("\n")),stages:Object.freeze([...stages])});

/** 🧪️ Hashes the bootstrap assets, executable locations and verification recipes consumed on the host. */
export function readyInputHashV1(path:string,content:string,platform:NodeJS.Platform=process.platform):string{
 try{
  if(path.endsWith("🥾️bootstrap/🧬️schema/🔣️.json")){
   const {definitions}=JSON.parse(content);
   const assets=definitions.Pins.const.assets.filter((asset:{platform:string})=>asset.platform===platform||asset.platform==="any");
   if(platform==="win32")return sha(JSON.stringify([assets,definitions.MsvcBootstrap?.const,definitions.WindowsNodeInstallation?.const]));
   const pinRows=new Set(content.split(/\r?\n/u).map(line=>line.trim().replace(/,$/u,"")));
   if(!assets.every((asset:unknown)=>pinRows.has(JSON.stringify(asset))))return sha(content);
   return sha(JSON.stringify(assets));
  }
  if(path.endsWith("🧰️tool-setup/🔣️.json")){
   type Locator={kind:string;windowsProgramDirectories?:string[]};
   type Tool={id:string;pin:unknown;probe?:unknown;locate:Locator[];setup:{kind:string}};
   type Step={id:string;kind:string;configuration:unknown;platforms:string[];timeoutSeconds:number;optional?:boolean};
   const doc=JSON.parse(content) as {groups:unknown;tools:Tool[];steps:Step[]};
   const tools=doc.tools.map(row=>{
    const locate=platform==="win32"?row.locate:row.locate.filter(entry=>entry.kind!=="bootstrap-node").map(({windowsProgramDirectories,...entry})=>entry);
    const setup=platform!=="win32"&&row.setup.kind==="bootstrap-node"?{...row.setup,kind:"bootstrap"}:row.setup;
    return [row.id,row.pin,row.probe,locate,setup];
   });
   const steps=doc.steps.filter(step=>step.platforms.includes(platform)).map(step=>[step.id,step.kind,step.configuration,step.timeoutSeconds,step.optional]);
   return sha(JSON.stringify({groups:doc.groups,tools,steps}));
  }
  if(path==="package.json"){const doc=JSON.parse(content) as {packageManager?:unknown;engines?:unknown;workspaces?:unknown};return sha(JSON.stringify({packageManager:doc.packageManager??null,engines:doc.engines??null,workspaces:doc.workspaces??null}));}
 }catch{}
 return sha(content);
}

/** ⏳️ The wait after the `attempts`-th failure in a row: it doubles from the initial wait to the maximum, grows by up to the jitter share (`unit` in [0,1), fixed per machine so the fleet does not retry in step) and never exceeds the maximum. */
export function readyBackoffV1(attempts:number,unit:number):number{
 const base=Math.min(P.backoffMaximumMilliseconds,P.backoffInitialMilliseconds*2**Math.max(0,attempts-1));
 return Math.min(P.backoffMaximumMilliseconds,Math.floor(base*(10000+Math.floor(unit*P.backoffJitterBasisPoints))/10000));
}

/** 💽️ The disk or quota that a failed stage reported as full, from the lines of its log: the errno (`EDQUOT` or `ENOSPC`) and the directory the lease store or a database could not create files in (see `storeFullPattern` of the schema; the message comes from the SQLite open explanation); `null` when no line says so. */
export function readyStoreFullV1(lines:readonly string[]):Readonly<{errno:string;path:string}>|null{
 const expression=new RegExp(P.storeFullPattern,"u");
 for(let index=lines.length-1;index>=0;index--){const found=expression.exec(lines[index]!);if(found!==null)return Object.freeze({errno:found[1]!,path:found[2]!});}
 return null;
}

/** 🪙️ The host commitment refusal in the lines of a failed stage: the volume of the host has too little free space above its floor (`insufficient-free-after-floor`) or running births hold the rest (`held-commitments`), with the measured megabytes (`hostRoomPattern` of the schema; the typed refusal of the commitment ledger carries the numbers as JSON); `null` when no line says so. A host below its floor is a disk condition, never a fault of the code.
 * @see ./🧪️tests/🪙️host-room/🟦️.ts */
export function readyHostRoomV1(lines:readonly string[]):Readonly<{reason:string;availableMegabytes:number;floorMegabytes:number;heldMegabytes:number}>|null{
 const expression=new RegExp(P.hostRoomPattern,"u"),megabytes=(text:string):number=>Math.floor(Number(text)/1048576);
 for(let index=lines.length-1;index>=0;index--){const found=expression.exec(lines[index]!);if(found!==null)return Object.freeze({reason:found[1]!,availableMegabytes:megabytes(found[2]!),floorMegabytes:megabytes(found[3]!),heldMegabytes:megabytes(found[4]!)});}
 return null;
}

/** 🖼️ The megabytes a cache image asked of the host volume, from the fault of a failed stage (`imageNeedPattern` of the schema: the typed refusal of the image opener says `needs <N> MiB but the host volume has only <M> MiB free`); `null` when the fault says nothing like it. The need of a stage is declared per stage and cannot know the size of the image its first command births, so the failure that proves it is the one place that does.
 * @see ./🧪️tests/💽️disk-recovery/🟦️.ts */
export function readyImageNeedMegabytesV1(fault:string|null|undefined):number|null{
 if(typeof fault!=="string")return null;
 const found=new RegExp(P.imageNeedPattern,"u").exec(fault),need=found===null?NaN:Number(found[1]);
 return Number.isSafeInteger(need)&&need>0?need:null;
}

/** 📦️ What a filesystem says it has free at a path: bytes available to the user and free inodes, `null` for a fact the platform does not report (Windows reports no inodes, a network share may report nothing). `freeBytes` is `null` exactly when the volume could not be measured, and then `unknown` says why: an unknown measurement is never read as zero bytes free. */
export type ReadyFilesystemFactsV1=Readonly<{freeBytes:number|null;freeInodes:number|null;totalBytes?:number|null;totalInodes?:number|null;unknown?:Readonly<{reason:FreeSpaceUnknownReasonV1;detail:string}>}>;
/** 🕳️ A path whose free space could not be measured, with the reason and a short detail. */
export type ReadyDiskUnknownV1=Readonly<{path:string;reason:string;detail:string}>;
/** 💽️ The first resource a stage lacks before it starts: the directory, `space` or `inodes`, what the stage needs and what is free (megabytes for `space`). */
export type ReadyDiskShortV1=Readonly<{path:string;resource:"space"|"inodes";needed:number;available:number;device?:string}>;

/** 🧾️ One consumer a short disk names: the writer, its root, the bytes it holds and the exact command that frees it. */
export type ReadyDiskConsumerV1=Readonly<{id:string;root:string;bytes:number;command:string}>;
/** 🧹️ What the collection for a waiting stage answered: whether the need fits now and, when it does not, the largest consumers that remain. */
export type ReadyDiskRecoveryV1=Readonly<{fits:boolean;consumers:readonly ReadyDiskConsumerV1[]}>;
/** 📐️ What a stage needs free, in megabytes and inodes, and where the number comes from: the declared estimate (`diskRequirements`) until the machine has measured the stage, then, once one run succeeded with a measured growth (the cold fill of the images, which counts every writer of the machine and is never a typical need), the upper median of the net growth of free space over the last finished runs (successful or failed) times the safety factor of the workspace scale family (read from the cas budget, not copied), never below the floor and never above `diskGrowth.measuredCeilingMegabytes` (the net growth of free space also counts every other writer of the machine, replica sync, caches of other stages, so a measured need is bounded by what one stage may plausibly write: the one measured run that grew 15.6 GB asked 31 GB of a 121 GB volume and kept a worker from ever starting) and never above `diskGrowth.ceilingPercent` of the volume (a volume of 60 GB never asks for more than a quarter of itself, so a stage can always start once the build-owned caches are collected; the floor of the need wins on a volume that small); the inodes the stage needs never exceed that share of the inode table either. A run that its supervisor stopped since the last success raises the need to at least what it had written (`💽️stopped-growth`), within the same ceilings: the disk guard once stopped a stage after 3,747 MB and the next start asked for 1,024.
 * @see ./💽️stopped-growth/🟦️.ts */
export function readyDiskNeedV1(stage:string,runs:readonly ReadyTimingV1[]=[],totalBytes?:number|null,totalInodes?:number|null,derivedInodes?:number|null,identity?:Readonly<{origin:string;device:string;digest:string}>):Readonly<{megabytes:number;inodes:number;source:"declared"|"measured"}>{
 const declared=(P.diskRequirements as Record<string,{megabytes:number;inodes:number}>)[stage]??P.diskDefaultRequirement;
 const ceiling=typeof totalBytes==="number"&&Number.isFinite(totalBytes)&&totalBytes>0?Math.max(P.diskGrowth.floorMegabytes,Math.floor(totalBytes/1048576*P.diskGrowth.ceilingPercent/100)):Infinity;
 const inodeCeiling=typeof totalInodes==="number"&&Number.isFinite(totalInodes)&&totalInodes>0?Math.max(P.diskDefaultRequirement.inodes,Math.floor(totalInodes*P.diskGrowth.ceilingPercent/100)):Infinity,inodes=Math.min(declared.inodes,inodeCeiling);
 const own=runs.filter(run=>run.stage===stage),derived=typeof derivedInodes==="number"&&Number.isFinite(derivedInodes)&&derivedInodes>0?Math.min(inodeCeiling,Math.max(P.diskDefaultRequirement.inodes,Math.ceil(derivedInodes))):inodes,upper=(key:"growthMegabytes"|"growthInodes"):number|null=>{
  const rows=own.filter(run=>(run.outcome==="ok"||run.outcome==="stage-failed")&&typeof run[key]==="number").slice(-P.diskGrowth.keptRuns).map(run=>run[key] as number).sort((first,second)=>first-second);
  return rows.length===0||!own.some(run=>run.outcome==="ok"&&typeof run[key]==="number")?null:rows[Math.floor(rows.length/2)]!;
 },guard=identity===undefined?0:readyInodeGuardNeedV1(stage,runs,totalInodes,identity),grownInodes=upper("growthInodes"),needInodes=grownInodes===null?derived:Math.min(inodeCeiling,declared.inodes,Math.max(P.diskDefaultRequirement.inodes,Math.ceil(grownInodes*CAS_RESERVE_FACTOR_V1))),median=upper("growthMegabytes");
 const stopped=readyStoppedNeedV1(stage,runs,CAS_RESERVE_FACTOR_V1,Math.ceil(readyDiskGuardFloorsV1({freeBytes:null,freeInodes:null,totalBytes:totalBytes??null}).bytes/1048576))??0;
 if(median===null)return Object.freeze({megabytes:Math.min(Math.max(declared.megabytes,Math.min(P.diskGrowth.measuredCeilingMegabytes,stopped)),ceiling),inodes:Math.max(needInodes,guard),source:"declared" as const});
 return Object.freeze({megabytes:Math.min(ceiling,P.diskGrowth.measuredCeilingMegabytes,Math.max(P.diskGrowth.floorMegabytes,stopped,Math.ceil(median*CAS_RESERVE_FACTOR_V1))),inodes:Math.max(needInodes,guard),source:"measured" as const});
}

/** 🧮️ Validates guarded net inode growth against the current stage and physical volume. */
export function readyInodeGuardNeedV1(stage:string,runs:readonly ReadyTimingV1[],total:number|null|undefined,identity:Readonly<{origin:string;device:string;digest:string}>):number{
 if(!Number.isSafeInteger(total)||total!<=0)return 0;
 const latest=[...runs].reverse().find(row=>row.stage===stage&&(row.outcome==="ok"||row.inodeGuard!==undefined));
 const guard=latest?.inodeGuard;if(latest?.outcome!=="interrupted"||guard===undefined||validateJsonSchemaSubset(schema.definitions.InodeGuard,guard,schema).length)return 0;
 const b=guard.baseline;if(b.stage!==stage||b.origin!==identity.origin||b.device!==identity.device||b.digest!==identity.digest||b.total!==total||b.free>b.total||guard.free>=guard.floor||guard.free>=b.free||guard.floor>b.total)return 0;
 return Math.min(Math.max(P.diskDefaultRequirement.inodes,Math.floor(total!*P.diskGrowth.ceilingPercent/100)),Math.ceil((b.free-guard.free+guard.floor)*CAS_RESERVE_FACTOR_V1));
}

/** 🔎️ The facts of the filesystem that holds `path` (its nearest existing ancestor when it is not there yet), from the one free-space question of the build system (`readFreeSpaceV1`: `statfs` on POSIX, `GetDiskFreeSpaceExW` on Windows, where the runtime's `statfs` answers a row of zeros). A volume that cannot be measured has `freeBytes` `null` and the reason; a filesystem that reports no inode table (NTFS, btrfs, some network shares) has `freeInodes` `null`, never 0. Disk quotas of a user are not visible to `statfs` (only project quotas of a directory are), so a quota shortage still shows as the write error that the stage classifier names.
 * @see ../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts
 * @see https://man7.org/linux/man-pages/man2/statfs.2.html */
export function readyFilesystemFactsV1(path:string,options?:Omit<FreeSpaceOptionsV1,"nearest">):ReadyFilesystemFactsV1{
 const facts=readFreeSpaceV1(path,{nearest:true,...options});
 return facts.known?Object.freeze({freeBytes:facts.availableBytes,freeInodes:facts.freeInodes,...facts.totalBytes===undefined?{}:{totalBytes:facts.totalBytes},...facts.totalInodes===undefined?{}:{totalInodes:facts.totalInodes}}):Object.freeze({freeBytes:null,freeInodes:null,unknown:Object.freeze({reason:facts.reason,detail:facts.detail})});
}

/** 🧮️ The inodes a stage creates before it has ever been measured, derived from its own input: the dependency generations hold about `entriesPerLockfileLine` entries per line of the lockfile of each scope (the root and every top-level folder with a `bun.lock`; calibrated on the six real generations of this repository, 3.20 to 3.52, rounded up), so the cold need is the sum of the lockfile lines times that factor. `null` for any other stage or when no lockfile is readable. A pure function of the workspace folder.
 * @see ./🧪️tests/💽️disk-recovery/🟦️.ts */
export function readyDerivedInodesV1(stage:string,root:string,owners?:readonly string[]|null):number|null{
 const rule=P.diskDerivation;
 if(stage!==rule.stage)return null;
 let lines=0;
 const count=(path:string):void=>{try{const bytes=readFileSync(path);let at=-1;while((at=bytes.indexOf(10,at+1))!==-1)lines++;}catch{}};
 const chosen=owners===undefined||owners===null?undefined:new Set(owners);
 if(chosen===undefined||chosen.has(P.scopeDerivation.rootOwner))count(join(root,rule.lockfile));
 try{for(const entry of readdirSync(root,{withFileTypes:true}))if(entry.isDirectory()&&!entry.name.startsWith(".")&&entry.name!=="node_modules"&&(chosen===undefined||chosen.has(entry.name)))count(join(root,entry.name,rule.lockfile));}catch{}
 return lines===0?null:Math.ceil(lines*rule.entriesPerLockfileLine);
}

/** 🔍️ The owners a stage of the plan was given by `--scope` flags, `null` when it runs every owner. */
export function readyScopesOfStageV1(stages:readonly ReadyStageV1[],name:string):readonly string[]|null{
 const row=stages.find(stage=>stage.name===name),flag=P.scopeDerivation.flag;
 if(row===undefined)return null;
 const owners=row.arguments.flatMap((argument,index)=>argument===flag&&row.arguments[index+1]!==undefined?[row.arguments[index+1]!]:[]);
 return owners.length===0?null:owners;
}
/** 🎯️ The dependency owners the stages of the plan need: the owner of a project folder is its first folder when that is an owner of the checkout, else the root; `null` (install every owner) when the plan names no projects, a project is not declared anywhere, or the owners are all of them. A pure function of the plan and the folder.
 * @see ./🧪️tests/🎯️scopes/🟦️.ts */
export async function readyDependencyScopesV1(root:string,stages:readonly ReadyStageV1[],signal?:AbortSignal):Promise<readonly string[]|null>{
 const rule=P.scopeDerivation,source=stages.find(stage=>stage.name===rule.from);
 if(source===undefined)return null;
 const names=source.arguments.flatMap(argument=>argument.startsWith(rule.projectsPrefix)?argument.slice(rule.projectsPrefix.length).split(",").filter(name=>name!==""):[]);
 if(names.length===0)return null;
 const folders=await readyProjectRootsV1(root,names,{signal});
 if(names.some(name=>!folders.has(name)))return null;
 const owners=await readyScopeOwnersV1(root,signal);
 if(owners===null)return null;
 const needed=new Set<string>([rule.rootOwner]);
 for(const name of names){const first=folders.get(name)!.split("/")[0]!;needed.add(owners.includes(first)?first:rule.rootOwner);}
 return needed.size===owners.length?null:Object.freeze([...needed].sort());
}
/** 🪜️ The stage plan of this checkout: the dependency stage installs only the owners the workspace stage needs (`--scope` once per owner), every other stage and a plan without a derivable owner set stay as declared. Stage digests are over the inputs, not the arguments, so a machine that is ready stays ready.
 * The stage `tools` of a fleet machine takes the role of the machine (`readyToolsRoleV1`) as its last argument, so a worker sets up the tool groups of a worker and the group server those of a server (`🧰️tool-setup/🎯️role-scope`); a machine outside a fleet group keeps `repo tools setup all`.
 * @see ./🧪️tests/🎯️scopes/🟦️.ts @see ./🧪️tests/🎭️role/🟦️.ts */
export async function readyStagesForRootV1(stages:readonly ReadyStageV1[],root:string,role?:string,signal?:AbortSignal):Promise<readonly ReadyStageV1[]>{
 const rule=P.scopeDerivation,owners=await readyDependencyScopesV1(root,stages,signal),scoped=role===undefined?stages:stages.map(stage=>stage.name==="tools"?{...stage,arguments:toolsStageArgumentsV1(stage.arguments,role)}:stage);
 if(owners===null)return scoped;
 return scoped.map(stage=>stage.name===rule.stage?{...stage,arguments:[...stage.arguments.filter(argument=>argument!=="--all"),...owners.flatMap(owner=>[rule.flag,owner])]}:stage);
}

/** 💽️ Whether the paths a stage writes to hold what it needs (`diskRequirements` of the schema, megabytes and inodes): the first resource that is short, `null` when all hold or nothing is known. Checked before the stage starts, so a full disk or an exhausted inode table is a typed refusal that names path, need and what is free, and not the raw database error the stage dies with half an hour later. A pure function of the facts provider.
 * @see ./🧪️tests/🔁️resume/🟦️.ts */
export function readyDiskShortV1(input:Readonly<{stage:string;paths:readonly string[];facts(path:string):ReadyFilesystemFactsV1|null;runs?:readonly ReadyTimingV1[];derivedInodes?:number|null;imageNeedMegabytes?:number|null;identity?(path:string):Readonly<{origin:string;device:string;digest:string}>|undefined}>):ReadyDiskShortV1|null{
 for(const path of input.paths){
  const facts=input.facts(path);if(facts===null)continue;
  const identity=input.identity?.(path),measured=readyDiskNeedV1(input.stage,input.runs,facts.totalBytes,facts.totalInodes,input.derivedInodes,identity),need=input.imageNeedMegabytes===undefined||input.imageNeedMegabytes===null?measured:{...measured,megabytes:Math.max(measured.megabytes,input.imageNeedMegabytes)};
  const floors=readyDiskGuardFloorsV1(facts),bytes=facts.freeBytes!==null&&Number.isFinite(facts.freeBytes)&&facts.freeBytes>=0?facts.freeBytes:null,inodes=facts.freeInodes!==null&&Number.isFinite(facts.freeInodes)&&facts.freeInodes>=0?facts.freeInodes:null;
  const neededMegabytes=typeof facts.totalBytes==="number"?Math.max(need.megabytes,Math.ceil(floors.bytes/1048576)):need.megabytes,neededInodes=typeof facts.totalInodes==="number"?Math.max(need.inodes,floors.inodes):need.inodes;
  if(bytes!==null&&bytes<neededMegabytes*1048576)return Object.freeze({path,resource:"space" as const,needed:neededMegabytes,available:Math.floor(bytes/1048576)});
  if(inodes!==null&&inodes<neededInodes)return Object.freeze({path,resource:"inodes" as const,needed:neededInodes,available:inodes,...identity===undefined?{}:{device:identity.device}});
 }
 return null;
}

/** 🧱️ The two floors of the disk guard on a volume: bytes (the larger of `diskGuard.floorMegabytes` and `floorBasisPoints` of the volume) and inodes (the larger of `floorInodes` and `floorInodeBasisPoints` of the table); an unmeasured total counts as zero, so the absolute floor remains. Shared by the runtime guard and by the admission of a stage, so no stage starts on a volume where the guard would stop it at once.
 * @see readyDiskGuardV1 @see readyDiskShortV1 */
export function readyDiskGuardFloorsV1(facts:ReadyFilesystemFactsV1):Readonly<{bytes:number;inodes:number}>{
 const rule=P.diskGuard,total=typeof facts.totalBytes==="number"?facts.totalBytes:0,totalInodes=typeof facts.totalInodes==="number"?facts.totalInodes:0;
 return Object.freeze({bytes:Math.max(rule.floorMegabytes*1048576,Math.floor(total*rule.floorBasisPoints/10000)),inodes:Math.max(rule.floorInodes,Math.floor(totalInodes*rule.floorInodeBasisPoints/10000))});
}

/** 🛑️ The volume that crossed the floor of the disk guard: the resource (`space` in megabytes, `inodes`), the path, what is free and the floor. */
export type ReadyDiskGuardHitV1=Readonly<{resource:"space"|"inodes";path:string;available:number;floor:number}>;
/** 🛑️ Whether the volume is nearly full: free bytes below the larger of `diskGuard.floorMegabytes` and `floorBasisPoints` of the volume, or free inodes below the larger of `floorInodes` and `floorInodeBasisPoints` of the table, `null` when it is fine or unknown. The floor lies below every stage need, so a stopped stage is not started again before the collectors made room. A running stage is checked against it every `checkMilliseconds`; a writer of ours therefore cannot take the last bytes of a worker, however long it is stuck.
 * @see ./🧪️tests/🛑️disk-guard/🟦️.ts */
export function readyDiskGuardV1(path:string,facts:ReadyFilesystemFactsV1|null):ReadyDiskGuardHitV1|null{
 if(facts===null)return null;
 const floors=readyDiskGuardFloorsV1(facts),floorBytes=floors.bytes,floorInodes=floors.inodes;
 if(typeof facts.freeBytes==="number"&&facts.freeBytes<floorBytes)return Object.freeze({resource:"space" as const,path,available:Math.floor(facts.freeBytes/1048576),floor:Math.ceil(floorBytes/1048576)});
 if(typeof facts.freeInodes==="number"&&facts.freeInodes<floorInodes)return Object.freeze({resource:"inodes" as const,path,available:facts.freeInodes,floor:floorInodes});
 return null;
}
/** 🗣️ The tail line of a stage the disk guard stopped, English and German, with the volume and its numbers. */
export function readyDiskGuardLineV1(hit:ReadyDiskGuardHitV1):string{
 const unit=hit.resource==="space"?"MB":"inodes";
 return `disk guard stopped the stage: ${hit.path} has ${hit.available} ${unit} free, floor ${hit.floor} ${unit} / Plattenwächter hat die Stufe angehalten: ${hit.path} hat ${hit.available} ${unit} frei, Untergrenze ${hit.floor} ${unit}`;
}
/** 🕳️ The paths a stage writes to whose free bytes could not be measured (the provider answered nothing, or `freeBytes` is `null`, not finite or negative): the stage starts anyway with a warning, because "unknown" is not "full"; the gate of the stage and the write error itself stay. A pure function of the facts provider. */
export function readyDiskUnknownV1(input:Readonly<{paths:readonly string[];facts(path:string):ReadyFilesystemFactsV1|null}>):readonly ReadyDiskUnknownV1[]{
 const rows:ReadyDiskUnknownV1[]=[];
 for(const path of input.paths){
  const facts=input.facts(path);
  if(facts===null)rows.push(Object.freeze({path,reason:"unreadable",detail:"-"}));
  else if(facts.freeBytes===null||!Number.isFinite(facts.freeBytes)||facts.freeBytes<0)rows.push(Object.freeze({path,reason:facts.unknown?.reason??"incoherent-row",detail:facts.unknown?.detail??String(facts.freeBytes)}));
 }
 return Object.freeze(rows);
}

/** 🗣️ The warning of a stage that starts although a path could not be measured: English and German. */
export function readyDiskUnmeasuredV1(stage:string,row:ReadyDiskUnknownV1):ReadyRefusalV1{
 return readyRefusalV1("disk-unmeasured",{stage,path:row.path,reason:row.reason,detail:row.detail});
}

/** 🗣️ The refusal of a stage that lacks disk: English and German with the unit of the resource. */
export function readyDiskRefusalV1(stage:string,short:ReadyDiskShortV1,consumers?:readonly ReadyDiskConsumerV1[]):ReadyRefusalV1{
 const fields={stage,path:short.path,resource:short.resource,unit:short.resource==="space"?"MB":"inodes",needed:short.needed,available:short.available,missing:Math.max(0,short.needed-short.available)};
 return consumers===undefined?readyRefusalV1("disk-short",fields):readyRefusalV1("disk-consumers",{...fields,consumers:consumers.map(row=>`${row.root} (${Math.round(row.bytes/1048576)} MB): \`${row.command}\``).join("; ")||"-"});
}
/** 🧹️ The refusal of a stage whose need is being freed right now by the collectors of the registry. */
export function readyDiskCollectingV1(stage:string,short:ReadyDiskShortV1):ReadyRefusalV1{
 return readyRefusalV1("disk-collecting",{stage,path:short.path,unit:short.resource==="space"?"MB":"inodes",needed:short.needed,available:short.available,missing:Math.max(0,short.needed-short.available)});
}

/** ⛔️ What a worker remembers once a collection proved its disk too small: when it was said, the free megabytes at that time and the largest consumers named then. */
export type ReadyDiskUnfitV1=Readonly<{atMs:number;availableMegabytes:number;consumers:readonly ReadyDiskConsumerV1[]}>;
/** 🩹️ What the repair of a stage's storage before it starts answered: how many images grew in place and, when an image cannot grow because the host volume lacks the free bytes of the larger envelope, the volume and the numbers (the worker is then unfit for the stage). */
export type ReadyHealV1=Readonly<{grown:number;unfit:Readonly<{path:string;neededMegabytes:number;availableMegabytes:number}>|null;}>;
/** 🗣️ The refusal of a worker whose disk cannot hold a stage even after every derivable cache was collected: it names the stage, the volume, the numbers, the largest consumers and when the machine is checked again. */
export function readyDiskUnfitRefusalV1(stage:string,short:ReadyDiskShortV1,consumers:readonly ReadyDiskConsumerV1[]):ReadyRefusalV1{
 return readyRefusalV1("disk-unfit",{stage,path:short.path,unit:short.resource==="space"?"MB":"inodes",needed:short.needed,available:short.available,missing:Math.max(0,short.needed-short.available),growth:P.unfitRecheckGrowthMegabytes,hours:Math.round(P.unfitRecheckMilliseconds/3600000),consumers:consumers.map(row=>`${row.root} (${Math.round(row.bytes/1048576)} MB): \`${row.command}\``).join("; ")||"-"});
}
/** 🔁️ Whether an unfit worker is looked at again: the free megabytes grew by `unfitRecheckGrowthMegabytes` since it was said, or `unfitRecheckMilliseconds` passed; nothing else retries a collection that found nothing to collect. A pure function. */
export function readyUnfitRecheckDueV1(unfit:Pick<ReadyDiskUnfitV1,"atMs"|"availableMegabytes">,availableMegabytes:number,nowMs:number):boolean{
 return availableMegabytes-unfit.availableMegabytes>=P.unfitRecheckGrowthMegabytes||nowMs-unfit.atMs>=P.unfitRecheckMilliseconds;
}

/** 🕳️ Whether the lines of a failed stage say that a write found no space left, in a form `storeFullPattern` does not cover (the operating system's own message: `No space left on device`, `os error 28`, `ENOSPC`, the Windows disk-full text; see `noSpacePatterns` of the schema), so that a full image, quota or workspace volume is recognised from any tool that reports it. */
export function readyNoSpaceV1(lines:readonly string[]):boolean{
 return readyStoreFullV1(lines)!==null||lines.some(line=>P.noSpacePatterns.some(pattern=>line.includes(pattern)));
}

/** 🩹️ The tail of a failed stage with the cause named: a database that "unable to open database file" while a path is out of space or inodes is a full disk, so the tail gets the line the classifier knows (`storeFullPattern`) for that path;  */
export function readyTailWithDiskCauseV1(tail:readonly string[],short:ReadyDiskShortV1|null):readonly string[]{
 return short!==null&&tail.some(line=>line.includes(P.sqliteOpenPattern))?[...tail,`No space left (ENOSPC) in ${short.path}: the disk`]:tail;
}

/** 🔏️ How long a failed Green stage waits before it is tried again when it failed only because this machine holds no fleet identity key to sign the receipt (`greenSignerRefusal` of the schema): `0` for every other ending (not a Green stage, a clean exit, another cause). The stage is neither accepted nor counted as failed.
 * @see ./🧪️tests/green-signer.test.ts */
export function readyGreenSignerDelayV1(green:boolean,exit:number|null,tail:readonly string[]):number{
 return green&&exit!==null&&exit!==0&&tail.some(line=>line.includes(P.greenSignerRefusal.pattern))?P.greenSignerRefusal.retryMilliseconds:0;
}

/** 🛡️ Whether the warden holds a stage that needs the memory floor and its learned need: both are charged together against the guard line, so a stage whose tree would cross the guard waits at level guard and a stage that fits does not.
 * @see ./🧪️tests/🧮️stage-need/warden-demand.test.ts */
export function readyStageWardenHoldsV1(state:Parameters<typeof hostWardenHoldsV1>[1],floorMegabytes:number,needMegabytes:number,nowMs:number):boolean{
 return hostWardenHoldsV1(HOST_WARDEN_POLICY_V1,state,floorMegabytes+needMegabytes,nowMs,"run");
}

/** 📈️ The peak a stage reached when the warden itself ended it: the largest peak among the warden-sent interruptions of its last `wardenPeakRuns` runs, `0` after a later success with a measured peak. Peaks of other senders and of other stages never count, so only an attributed warden stop raises the need of the retry.
 * @see ./🧪️tests/🧮️stage-need/resource-retry.test.ts */
export function readyWardenPeakMegabytesV1(stage:string,runs:readonly Readonly<{stage:string;outcome:string;sender?:string|null;peakMegabytes:number|null}>[]):number{
 const recent=runs.map((run,index)=>({run,index})).filter(row=>row.run.stage===stage).slice(-P.wardenPeakRuns),measured=(row:typeof recent[number]):boolean=>typeof row.run.peakMegabytes==="number"&&row.run.peakMegabytes>0;
 const settled=recent.filter(row=>row.run.outcome==="ok"&&measured(row)).at(-1)?.index??-1;
 return recent.filter(row=>row.index>settled&&row.run.outcome==="interrupted"&&row.run.sender==="warden"&&measured(row)).reduce((peak,row)=>Math.max(peak,row.run.peakMegabytes!),0);
}

/** 🪜️ Whether a stage may start now, distinguishing pressure that passes from a host too small for the learned need: the memory gate admits it (`admit`); the warden holds it or the first `memoryWaitMaximumMilliseconds` of low memory are not over (`wait`, transient pressure waits); after that wait the stage starts `degraded` with one job whenever the free memory still covers the floor without the learned need, so a small worker never stays refused for ever, and waits on only while even the bare floor is missing. A pure function that every language ports as written.
 * @see ./🧪️tests/🪜️memory-admission/🟦️.ts */
export function readyMemoryAdmissionV1(input:Readonly<{ok:boolean;heldByWarden:boolean;availableMegabytes:number|null;floorMegabytes:number;needMegabytes:number;lowMilliseconds:number}>):Readonly<{verdict:"admit"|"degraded"|"wait"}>{
 if(input.ok)return Object.freeze({verdict:"admit"});
 const bare=input.availableMegabytes===null||input.availableMegabytes>=input.floorMegabytes-input.needMegabytes;
 return Object.freeze({verdict:!input.heldByWarden&&input.lowMilliseconds>=P.memoryWaitMaximumMilliseconds&&bare?"degraded":"wait"});
}

/** 🧮️ How many jobs a stage's build tools may run at once: one fewer than the cores, and no more than the free memory pays for at `megabytesPerJob` each, at least one. */
export function readyJobsV1(input:Readonly<{cores:number;availableMegabytes:number|null;needMegabytes?:number;learnedNeedMegabytes?:number}>):number{
 const byCores=Math.max(1,Math.floor(input.cores)-1),bound=input.availableMegabytes===null?byCores:Math.max(1,Math.min(byCores,Math.floor(input.availableMegabytes/P.megabytesPerJob))),need=input.needMegabytes??0,learned=input.learnedNeedMegabytes??0;
 return learned>need&&need>0?Math.max(1,Math.floor(bound*need/learned)):bound;
}

/** 🌳️ The resident megabytes of a process and all its descendants from `pid,ppid,rss(KB)` rows. */
export function readyTreeMegabytesV1(rows:string,root:number):number{
 const parent=new Map<number,number>(),size=new Map<number,number>();
 for(const line of rows.split("\n")){const [pid,ppid,rss]=line.trim().split(/\s+/u).map(Number);if(Number.isInteger(pid)&&Number.isInteger(ppid)){parent.set(pid!,ppid!);size.set(pid!,Number.isFinite(rss)?rss!:0);}}
 let kilobytes=0;
 for(const [pid,rss] of size){for(let at:number|undefined=pid,depth=0;at!==undefined&&depth<64;at=parent.get(at),depth++)if(at===root){kilobytes+=rss;break;}}
 return Math.round(kilobytes/1024);
}

export type ReadyDecisionInputV1=Readonly<{server:boolean;digest:string;stages:readonly Readonly<{name:string;digest:string}>[];done:Readonly<Record<string,string>>;marker:boolean;repo:boolean;human:boolean;yield?:boolean;lease:"free"|"own"|"other";inflight:string|null;memoryOk:boolean;recent?:readonly string[];failure:Readonly<{digest:string;nextAttemptMs:number;code?:ReadyCodeV1;atMs?:number;tree?:string}>|null;tree?:Readonly<{stamp:string;changedMs:number}>|null;settleMilliseconds?:number;herd?:ReadyHerdVerdictV1["action"];planBusy?:boolean;foregroundBusy?:boolean;diskDeferred?:boolean;replicaBehind?:boolean;replicaStalled?:boolean;held?:readonly string[];now:number}>;
export type ReadyDecisionV1=Readonly<{action:"server"|"idle"|"mark"|"observe"|"wait"|"backoff"|"run";stageIndex:number;code:ReadyCodeV1|null;waitMilliseconds:number}>;

/** 🧱️ Whether the evidence lines of a failed stage name a source-level cause in the checkout: a missing or refused source file, import or module (the `sourceTransientPatterns` of the schema, `{root}` standing for the checkout root). A peer's half-finished edit looks like this and heals with the next change of the replicated tree, so it is no evidence about this machine.
 * @see ./🧬️schema/🔣️.json */
export function readySourceTransientV1(lines:readonly string[],root:string):boolean{
 const escaped=root.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&"),plain=lines.map(line=>line.replace(/\u001b\[[0-9;]*m/gu,""));
 return P.sourceTransientPatterns.some(pattern=>{if(root===""&&pattern.includes("{root}"))return false;const expression=new RegExp(pattern.replaceAll("{root}",escaped),"u");return plain.some(line=>expression.test(line));});
}

/** 🛑️ Whether a stage ended because another process stopped it, not because it failed: the stage process ended by a stop signal or its exit status, or its own evidence lines say that a stop signal reached the run (`externalStopSignals`, `externalStopExits`, `externalStopPatterns` of the schema). Such an end says nothing about this machine, so it is the `interrupted` class that keeps a Ready worker Ready, never the real evidence `stage-failed`.
 * @see ./🧬️schema/🔣️.json */
export function readyExternallyStoppedV1(result:Readonly<{exit:number|null;signal?:string|null;tail:readonly string[];failure?:readonly string[]}>):boolean{
 if(result.signal!==undefined&&result.signal!==null&&(P.externalStopSignals as readonly string[]).includes(result.signal)||result.exit!==null&&(P.externalStopExits as readonly number[]).includes(result.exit))return true;
 const plain=[...result.failure??[],...result.tail].map(line=>line.replace(/\u001b\[[0-9;]*m/gu,""));
 return P.externalStopPatterns.some(pattern=>{const expression=new RegExp(pattern,"u");return plain.some(line=>expression.test(line));});
}

/** ⏩️ The time the next attempt of a failed stage starts: a `source-transient` failure retries a debounce after the replicated tree changed since the stage started (the tree stamp differs from the one the failure recorded; a change during the run counts from the end of the run), never later than its back-off; any other failure, or an unchanged tree, keeps the back-off.
 * @see ./🧬️schema/🔣️.json */
export function readySourceRetryV1(failure:Readonly<{code?:ReadyCodeV1;atMs?:number;tree?:string;nextAttemptMs:number}>,tree:Readonly<{stamp:string;changedMs:number}>|null,stageUnchanged:boolean=false):number{
 if(failure.code===undefined||!readyTreeRetriesV1(failure.code)||failure.tree===undefined||tree===null||tree.stamp===failure.tree||stageUnchanged&&!readySourceCodeV1(failure.code))return failure.nextAttemptMs;
 const at=failure.atMs??0,debounced=Math.max(at,tree.changedMs)+P.sourceTransientDebounceMilliseconds;
 return Math.min(failure.nextAttemptMs,readySourceCodeV1(failure.code)?debounced:Math.max(debounced,at+P.sourceChangeRetryFloorMilliseconds));
}

/** 🌳️ Whether a failure with this code may start earlier than its back-off when the replicated tree changed: `source-transient` (a source-level cause by evidence) and the codes of `sourceChangeRetryCodes` (an unclassified stage failure, whose cause may be in the sources that changed; the retry waits `sourceChangeRetryFloorMilliseconds` after the failure so a tree that changes all the time cannot make the stage spin).
 * @see ./🧬️schema/🔣️.json */
/** 🌬️ Whether a failure code is a source-level cause by evidence: `source-transient` or `source-in-flux`, which both start again a debounce after the next change of the replicated tree. */
export const readySourceCodeV1=(code:ReadyCodeV1):boolean=>code==="source-transient"||code==="source-in-flux";
export const readyTreeRetriesV1=(code:ReadyCodeV1):boolean=>readySourceCodeV1(code)||(P.sourceChangeRetryCodes as readonly string[]).includes(code);

/** ⏭️ The held stages a turn passes over: those declared `passable`, except one already in flight, which is adopted like any other.
 * @see ./🧬️schema/🔣️.json `HeldStage`
 * @see ./🧪️tests/✋️held-stages/🔣️.json */
export const readyPassedOverV1=(held:readonly string[],inflight:string|null):readonly string[]=>held.filter(name=>name!==inflight&&P.held.some(row=>row.stage===name&&row.passable));

/** 🔢️ The stage a turn works on: the first stale one, the first stage when the `repo` binary is missing (the run starts again there) or when none is stale. With `recent` (the stages of a worker that is not ready yet whose last success is younger than `refreshMaximumAgeMilliseconds`) the chain moves forward: the first stale stage that is not recent comes first, a stale recent stage only when no other is stale, so a tree that changes all the time cannot send the chain back to an early stage whose earlier success still counts. A held stage that would come first this way gives way to an earlier stale stage that is not held.
 * @see ./🧬️schema/🔣️.json */
export const readyStaleIndexV1=(stages:readonly Readonly<{name:string;digest:string}>[],done:Readonly<Record<string,string>>,repo:boolean,recent?:readonly string[],held?:readonly string[]):number=>{const first=stages.findIndex(stage=>done[stage.name]!==stage.digest),forward=recent===undefined?-1:stages.findIndex(stage=>done[stage.name]!==stage.digest&&!recent.includes(stage.name)),next=forward>=0?forward:first,stale=held?.includes(stages[next]?.name??"")===true&&first<next&&!held.includes(stages[first]!.name)?first:next;return stale<0||!repo?0:stale;};

/** 🧷️ The first predecessor whose current digest has no durable completion. */
const readyMissingLaunchPredecessorV1=(stages:ReadyDecisionInputV1["stages"],index:number,done:Readonly<Record<string,string>>):string|undefined=>stages.slice(0,index).find(stage=>done[stage.name]!==stage.digest)?.name;

/** 🔗️ The earlier stages the stage at `index` needs: not the held ones the loop passes over, which no later stage needs, and not the stale ones a held stage blocks (itself and the stages that wait for it, `DegradedPolicy.stages`) unless it blocks this stage too. */
const readyLaunchRequiredV1=<Stage extends Readonly<{name:string;digest:string}>>(stages:readonly Stage[],index:number,done:Readonly<Record<string,string>>,held:readonly string[]):readonly Stage[]=>{const target=stages[index]?.name??"",passed=readyPassedOverV1(held,stages[index]?.name??null),waived=held.flatMap(name=>{const blocked=readyDegradedBlockedV1(name);return blocked.includes(target)?[]:blocked;});return stages.slice(0,index).filter(stage=>!passed.includes(stage.name)&&!(waived.includes(stage.name)&&done[stage.name]!==stage.digest));};

/** 🧾️ The predecessors a launch proof of the stage at `index` records (`readyLaunchRequiredV1`); `undefined` while one of them has no current completion.
 * @see ./🧪️tests/✋️held-stages/🔣️.json `proofs` */
export const readyLaunchPredecessorsV1=<Stage extends Readonly<{name:string;digest:string}>>(stages:readonly Stage[],index:number,done:Readonly<Record<string,string>>,held:readonly string[]):readonly Stage[]|undefined=>{const required=readyLaunchRequiredV1(stages,index,done,held);return readyMissingLaunchPredecessorV1(required,required.length,done)===undefined?required:undefined;};

/** 🔠️ Recognizes only owned fault detail or summary for the directory case-capability refusal. */
export function readyCaseCapabilityRefusalV1(lines:readonly string[]):boolean{
 const message=directoryStorageSchema.definitions.Protocol.const.refusals.caseInsensitive;
 return lines.some(line=>{
  const detail=/^\[DATA\] Fault detail \/ Fehlerdetail [a-f0-9]{8} (.+)$/u.exec(line);
  if(detail!==null){try{const rows:unknown=JSON.parse(detail[1]!);return Array.isArray(rows)&&rows.some(row=>row!==null&&typeof row==="object"&&"message" in row&&row.message===message);}catch{return false;}}
  const prefix=`Internal error: ${message} (reference `;
  return line.startsWith(prefix)&&/^[a-f0-9]{8}\)$/u.test(line.slice(prefix.length));
 });
}
/** ⏳️ Keeps a resource refusal for the same stage through unrelated source churn. */
export function readyFailureAppliesV1(failure:Readonly<{digest:string;stage?:string;code?:ReadyCodeV1;stageDigest?:string}>,digest:string,stage:string,stageDigest?:string):boolean{
 return failure.digest===digest||failure.stage===stage&&(failure.code!==undefined&&(P.resourceBackoffCodes as readonly string[]).includes(failure.code)||failure.stageDigest!==undefined&&failure.stageDigest===stageDigest);
}

/** 🎈️ The image megabytes the disk check of `stage` counts: those of the recorded failure only when that stage itself failed and the failure still applies to the measured inputs (`readyFailureAppliesV1`; inputs that cannot be measured keep the need); the failure of another stage, held or not, counts for nothing.
 * @see ./🧪️tests/💽️disk-recovery/image-need-stage.json */
export function readyStageImageNeedV1(failure:Readonly<{digest:string;stage:string;code?:ReadyCodeV1;stageDigest?:string;fault?:string}>|null,stage:string,measured:()=>Readonly<{digest:string;stages:readonly Readonly<{name:string;digest:string}>[]}>|undefined):number|null{
 const need=failure?.stage===stage?readyImageNeedMegabytesV1(failure.fault):null;
 if(failure===null||need===null)return null;
 const live=measured();
 return live===undefined||readyFailureAppliesV1(failure,live.digest,stage,live.stages.find(row=>row.name===stage)?.digest)?need:null;
}

/** 🔂️ The failed runs `stage` already has: the recorded count belongs to the stage of the recorded failure, so another stage has none yet; without a named stage the count is shown as recorded.
 * @see ./🧪️tests/🔂️stage-attempts/🔣️.json */
export function readyStageAttemptsV1(failure:Readonly<{stage:string}>|null,attempts:number,stage:string|undefined):number{
 return stage===undefined||failure?.stage===stage?attempts:0;
}

/** 🧱️ When a recorded failure lets its stage run again, or `null` when it holds nothing back at `nowMs`: a failure that still applies (the digest of the plan, a resource code or the digest of its own stage is the one it failed on) waits for its back-off (a source cause also for the change of the replicated tree, a plain stage failure only for a change of the stage's own inputs, see `readySourceRetryV1`); a failure whose stage inputs changed since (`stageDigest` known and different) retries at once but never earlier than `stageChangeRetryFloorMilliseconds` after the failure and never later than its back-off, so a stage whose inputs change all the time does not spin; any other failure holds nothing back.
 * @see ./🧬️schema/🔣️.json */
export function readyStageRetryV1(failure:Readonly<{digest:string;stage?:string;code?:ReadyCodeV1;stageDigest?:string;atMs?:number;tree?:string;nextAttemptMs:number}>,input:Readonly<{digest:string;stage:string;stageDigest?:string;tree:Readonly<{stamp:string;changedMs:number}>|null;nowMs:number}>):number|null{
 if(readyFailureAppliesV1(failure,input.digest,input.stage,input.stageDigest))return readySourceRetryV1(failure,input.tree,failure.stageDigest!==undefined&&failure.stageDigest===input.stageDigest);
 if(failure.stage===input.stage&&failure.stageDigest!==undefined&&input.stageDigest!==undefined&&failure.atMs!==undefined)return Math.min(failure.nextAttemptMs,failure.atMs+P.stageChangeRetryFloorMilliseconds);
 return null;
}

/** ⚖️ The whole decision of one turn: the group server never; every stage current with the marker and the `repo` binary there is ready and does nothing; current stages without the marker only write it; without the binary the run starts again at the first stage; a person running the setup or another runner holding the lease is observed; a stage already in flight (`inflight`, started by a former supervisor) is adopted at once: it already holds its memory and its back-off was served before it started, so waiting would only leave it unwatched; a recorded failure of the same digest waits for its back-off (a changed input is a new cause and retries at once); too little free memory waits; otherwise the first stale stage runs. A held stage (`held`) is never started, also not when its back-off ends: it waits (`stage-held`); only a run of it already in flight is adopted, and with another stage in flight that one is adopted. A supervisor restart that is merely deferred holds no stage back: a stage in flight is adopted by the restarted supervisor and the restart waits for it, so waiting for the restart first would only idle the worker. */
export function readyDecideV1(input:ReadyDecisionInputV1):ReadyDecisionV1{
 const act=(action:ReadyDecisionV1["action"],stageIndex:number,code:ReadyCodeV1|null,waitMilliseconds:number):ReadyDecisionV1=>Object.freeze({action,stageIndex,code,waitMilliseconds});
 if(input.server)return act("server",-1,"server",P.idlePollMilliseconds);
 const stale=input.stages.findIndex(stage=>input.done[stage.name]!==stage.digest);
 if(stale<0&&input.repo)return input.marker?act("idle",-1,null,P.idlePollMilliseconds):act("mark",-1,null,0);
 const index=readyStaleIndexV1(input.stages,input.done,input.repo,input.recent,input.held),held=input.held?.includes(input.stages[index]?.name??"")===true;
 if(input.human)return act("observe",index,"human-running",P.observePollMilliseconds);
 if(input.lease==="other")return act("observe",index,"lease-held",P.observePollMilliseconds);
 const adopted=held?input.stages.findIndex(stage=>stage.name===input.inflight):index;
 if(input.inflight!==null&&adopted>=0)return act("run",adopted,null,0);
 if(input.yield===true&&stale>=0&&input.repo)return act("idle",-1,null,P.idlePollMilliseconds);
 if(held)return act("wait",index,"stage-held",P.heldPollMilliseconds);
 if(input.failure!==null){const retry=readyStageRetryV1(input.failure,{digest:input.digest,stage:input.stages[index]!.name,stageDigest:input.stages[index]!.digest,tree:input.tree??null,nowMs:input.now});if(retry!==null&&retry>input.now)return act("backoff",index,null,input.failure.code!==undefined&&readyTreeRetriesV1(input.failure.code)&&(readySourceCodeV1(input.failure.code)||input.tree!=null)?Math.min(retry-input.now,P.sourceTransientPollMilliseconds):retry-input.now);}
 if(input.settleMilliseconds!==undefined&&input.settleMilliseconds>0)return act("wait",index,null,input.settleMilliseconds);
 if(input.planBusy===true)return act("wait",index,"plan-busy",P.memoryPollMilliseconds);
 if(input.replicaStalled===true)return act("wait",index,"replica-stalled",P.memoryPollMilliseconds);
 if(input.replicaBehind===true)return act("wait",index,"replica-catching-up",P.memoryPollMilliseconds);
 if(input.herd==="wait")return act("wait",index,"fleet-building",READY_HERD_POLICY_V1.pollMilliseconds);
 if(!input.memoryOk)return act("wait",index,"memory-low",P.memoryPollMilliseconds);
 if(input.diskDeferred===true)return act("wait",index,"disk-warden-hard",P.memoryPollMilliseconds);
 if(input.foregroundBusy===true)return act("wait",index,null,P.memoryPollMilliseconds);
 return act("run",index,null,0);
}

/** 🔁️ How many fleet events the replica of this machine has queued and not yet applied, read from the fresh attestation it publishes (`replicaAttestationFreshMilliseconds`): `null` when the replica is off, the record is missing, unreadable, stale or a plain record without a queue, since a stage then has nothing to wait for; a replica that is not in sync yet (`sync` false, a machine that just restarted or was rebaselined) with a queue is behind all the more, so its backlog counts too. Only `queue.checkout` counts, the queued events outside `.git/`: git objects are content-addressed and never block a checkout, so a backlog of them holds no stage. A machine that joined or was offline holds an incomplete checkout until the backlog is applied, so a stage that reads the checkout waits until the queue is empty (any queued event, since a half-applied tree is torn: new files beside old ones) instead of failing on files that are merely not there yet; `replicaBacklogEvents` is only the level from which the backlog counts as large (progress and information).
 * @see readyDecideV1 */
export function readyReplicaBacklogV1(record:string|undefined,now:number=Date.now()):number|null{
 if(record===undefined)return null;
 try{
  const value=JSON.parse(record) as {sync?:unknown;wallMs?:unknown;queue?:{checkout?:unknown}};
  const incoming=value.queue?.checkout;
  if(typeof value.wallMs!=="number"||now-value.wallMs>P.replicaAttestationFreshMilliseconds||typeof incoming!=="number"||!Number.isFinite(incoming))return null;
  return incoming>0?incoming:null;
 }catch{return null;}
}

/** 🐕️ The replica watchdog of the readiness loop: a replica whose attestation shows a backlog (`readyReplicaBacklogV1`) and whose queue and cursors did not change for `replicaStallMilliseconds` applies nothing (a latched store guard, a daemon on old code, a parked or blocked loop), so the wait for it is no longer "catching up" but a typed fault. `prior` is the reading the previous poll returned as `next`; no backlog (or a changed token) restarts the clock. A pure function.
 * @see readyReplicaBacklogV1 */
export function readyReplicaStallV1(prior:Readonly<{token:string;sinceMs:number}>|undefined,record:string|undefined,now:number=Date.now()):Readonly<{next:Readonly<{token:string;sinceMs:number}>|undefined;stalled:Readonly<{events:number;minutes:number}>|null}>{
 const events=readyReplicaBacklogV1(record,now);
 if(events===null||record===undefined)return {next:undefined,stalled:null};
 let token:string;
 try{const value=JSON.parse(record) as {queue?:unknown;cursors?:unknown};token=JSON.stringify([value.queue,value.cursors]);}catch{return {next:undefined,stalled:null};}
 const next=prior?.token===token?prior:{token,sinceMs:now},held=now-next.sinceMs;
 return {next,stalled:held>=P.replicaStallMilliseconds?{events,minutes:Math.floor(held/60000)}:null};
}

/** 🕰️ Whether a graph plan of this machine is queued or still growing towards its reservation (`GRAPH_PLAN_GROWING_BASIS_POINTS_V1` of the grant): a readiness stage then waits (`plan-busy`) instead of competing with it for memory.
 * @see readyDecideV1 */
export function readyLocalPlanBusyV1(directory:string,now:number=Date.now()):boolean{
 try{
  const policy=BUILD_HOST_CAPACITY_POLICY_V1;
  return readWaiters(directory,now,policy,undefined,false).some(row=>row.request.operation==="graph-plan")||readGrants(directory,now,policy,undefined,undefined,false).some(row=>row.operation==="graph-plan"&&(row.observedMegabytes===null||row.observedMegabytes*10000<row.reservedMegabytes*GRAPH_PLAN_GROWING_BASIS_POINTS_V1));
 }catch{return false;}
}

/** 🚏️ Detects older ordinary managed work in the existing live capacity waiter view. */
export function readyAgedWaiterV1(waiters:readonly HostWaiterV1[],now:number,aging:number):boolean{
 return waiters.some(row=>row.request.priority!=="lent"&&row.request.install!==true&&row.request.quiet!==true&&row.request.elastic!==true&&row.grow!==true&&row.upgrade!==true&&now-(row.request.queuedSinceMs??row.arrivedAtMs)>=aging);
}

/** ⏳️ Uses only bounded prior readiness evidence to defer a new installation, never a bootstrap repair. */
export function readyForegroundDeferV1(input:Readonly<{installed:boolean;marker:boolean;readyMs:number|null;now:number;installStage:boolean;staleLauncher:boolean;inflight:boolean;waiting:boolean;startedMs:number;maximum:number}>):boolean{
 return input.installed&&input.marker&&input.readyMs!==null&&input.now>=input.readyMs&&input.now-input.readyMs<=P.refreshMaximumAgeMilliseconds&&input.installStage&&!input.staleLauncher&&!input.inflight&&input.waiting&&input.now>=input.startedMs&&input.now-input.startedMs<input.maximum;
}

/** 🧱️ The signatures of a launcher older than the checkout: the launcher-only texts of `Policy.staleLauncherPatterns` and the marker of the typed stale binary contract refusal that every binary-versus-checkout contract refusal (Cargo ingress, capacity policy, any future one) carries, so a contract needs no message of its own here.
 * @see ../../../🌡️host-capacity/⌨️command/🏃️run/📖️texts/stale-contract.json */
export function readyStaleLauncherPatternsV1():readonly string[]{return[...P.staleLauncherPatterns,`[${staleBinaryContract.marker}]`];}

/** 🔩️ `repo` itself when a stage after `native` met the signature of a launcher older than the checkout (`Policy.staleLauncherPatterns`: the installed command refuses every command, so no later stage can repair it and only the bootstrap rebuilds it from the checkout), else the tools that the stage `tools` refused because the bootstrap owns them and they differ from their pin or are missing (a refusal with a pin, never one whose pin could not be resolved): only the stage `native` repairs them, so naming them is what sends the loop back to it. @see ../../../🧰️tool-setup/🛑️refusal/🟦️.ts */
export function readyBootstrapRefusalsV1(stage:string,lines:readonly string[]):readonly string[]{
 if(stage!=="native"&&stage!=="tools"&&lines.some(line=>readyStaleLauncherPatternsV1().some(pattern=>line.includes(pattern))))return["repo"];
 if(stage!=="tools")return[];
 const ids=new Set<string>();
 for(const line of lines){const row=readToolSetupRefusalLineV1(line);if(row!==undefined&&row.pin!=="-")ids.add(row.id);}
 return[...ids];
}

/** 🧲️ The first JSON object that starts after `at` in a failure line, read with balanced braces and strings, so the machine line of a refusal (`code key {"fault":"{...}","package":...}`) and the prose form of the product text both name their parts; `{}` when none parses. */
export function readyJsonObjectAfterV1(line:string,at:number):Record<string,unknown>{
 const open=line.indexOf("{",at);
 if(open<0)return{};
 let depth=0,quoted=false,escaped=false;
 for(let index=open;index<line.length;index++){
  const char=line[index]!;
  if(quoted){if(escaped)escaped=false;else if(char==="\\")escaped=true;else if(char==="\"")quoted=false;continue;}
  if(char==="\"")quoted=true;else if(char==="{")depth++;else if(char==="}"&&--depth===0){try{const row=JSON.parse(line.slice(open,index+1));return row!==null&&typeof row==="object"&&!Array.isArray(row)?row as Record<string,unknown>:{};}catch{return{};}}
 }
 return{};
}

/** 🧩️ The package, range and declaring manifest of the fault of a stage `tools` that found a package of a declared dependency edge missing in the dependency store (`Policy.providerMissingPattern`, the product's own fault text); a bare fault without the named parts reports `-` for each. `null` for any other failure. @see ../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts */
export function readyProviderFaultV1(stage:string,lines:readonly string[]):Readonly<{package:string;range:string;manifest:string}>|null{
 if(stage!=="tools")return null;
 const marker=[P.providerMissingPattern,P.providerMissingPatternDe,P.providerMissingKey],line=lines.find(row=>marker.some(text=>row.includes(text)));
 if(line===undefined)return null;
 const at=Math.min(...marker.map(text=>line.indexOf(text)).filter(index=>index>=0));
 const row=readyJsonObjectAfterV1(line,at);
 const text=(key:string):string=>typeof row[key]==="string"&&(row[key] as string).length>0?row[key] as string:"-";
 return{package:text("package"),range:text("range"),manifest:text("manifest")};
}

/** 🧩️ Whether the stage `tools` failed because a package that a declared dependency edge needs is missing from the dependency store: the store was verified current by its receipts, so only discarding them makes the stage `dependencies` look at the packages again. */
export function readyProviderMissingV1(stage:string,lines:readonly string[]):boolean{
 return readyProviderFaultV1(stage,lines)!==null;
}

/** 🔢️ How often the same fault (same package, same declaring manifest) met the same digest, this one included: 0 without a fault, 1 for a new fault or a changed digest. Read from the persistent record, so a restart of the sidecar does not start the count again. */
export function readyProviderRepeatsV1(input:Readonly<{before:ReadyProviderFaultRecordV1|null;digest:string;fault:Readonly<{package:string;manifest:string}>|null}>):number{
 const{before,digest,fault}=input;
 return fault===null?0:before!==null&&before.digest===digest&&before.package===fault.package&&before.manifest===fault.manifest?before.repeats+1:1;
}

/** 🛑️ Whether the same missing package met the same digest often enough (`Policy.providerRepeatLimit`) that the loop stops and reports one typed refusal naming the package and the declaring manifest instead of spinning. */
export function readyProviderRefusedV1(repeats:number):boolean{
 return repeats>=P.providerRepeatLimit;
}

/** 🔁️ Whether a missing package of the dependency store sends the loop back to the stage `dependencies`: the stage ran before and has not been sent back for this digest yet (a run that did not repair the store is not repeated at every attempt, the ordinary back-off of the failure judges it). */
export function readyProviderRerunV1(input:Readonly<{stage:string;lacking:boolean;dependencies:Readonly<{doneMs:number}>|undefined;sent:boolean}>):boolean{
 return input.stage==="tools"&&input.lacking&&input.dependencies!==undefined&&!input.sent;
}

/** 🔁️ Whether a refusal of bootstrap-owned tools sends the loop back to the stage `native`: the stage ran before and has not been sent back for this digest yet (a native run that did not repair the tool is not repeated at every attempt, the ordinary back-off of the failure judges it). */
export function readyBootstrapRerunV1(input:Readonly<{stage:string;ids:readonly string[];native:Readonly<{doneMs:number}>|undefined;sent:boolean}>):boolean{
 return input.stage!=="native"&&input.ids.length>0&&input.native!==undefined&&!input.sent;
}

/** 🩹️ Whether a failed stage ended on the signature of a launcher older than the checkout (`Policy.staleLauncherPatterns`): such a worker cannot run any gate action, so it must not stay Ready while only the bootstrap can heal it. A pure function.
 * @see ./🧪️tests/🩹️stale-launcher/🟦️.ts */
export function readyStaleLauncherV1(stage:string,lines:readonly string[]):boolean{
 return readyBootstrapRefusalsV1(stage,lines).includes("repo");
}

/** ⏳️ The wait before the stage `native` is sent back again for a stale launcher after it was sent back `count` times: the base grown by the factor per send-back and cut at the maximum (`Policy.launcherResend`). A pure function.
 * @see ./🧪️tests/🩹️stale-launcher/🟦️.ts */
export function readyLauncherResendMillisecondsV1(count:number):number{
 const row=P.launcherResend;
 return Math.min(row.maximumMilliseconds,row.baseMilliseconds*row.factor**Math.max(0,count-1));
}

/** 🔁️ Whether the bootstrap was already asked for the refused `ids` of this digest and must not be asked again now: a bootstrap-owned tool is asked once per digest, the launcher (`repo`) again after the growing wait of {@link readyLauncherResendMillisecondsV1}, so a launcher that one native run did not heal is not given up on and is not rebuilt in a tight loop. A pure function.
 * @see ./🧪️tests/🩹️stale-launcher/🟦️.ts */
export function readyBootstrapSentV1(input:Readonly<{ids:readonly string[];sent:Readonly<{atMs:number;count:number}>|undefined;now:number}>):boolean{
 if(input.sent===undefined)return false;
 return !input.ids.includes("repo")||input.now-input.sent.atMs<readyLauncherResendMillisecondsV1(input.sent.count);
}

/** 🩹️ Whether the refusal that the gate work of this worker met (`refusal`, written by the worker before it answered) carries the signature of a stale launcher and is news: newer than the last run of the stage `native` and than the failure already recorded for it. A pure function.
 * @see ./🧪️tests/🩹️stale-launcher/🟦️.ts */
export function readyLauncherRefusalPendingV1(input:Readonly<{refusal:Readonly<{atMs:number;message:string}>|null;nativeDoneMs:number|null;failureAtMs:number|null}>):boolean{
 const{refusal}=input;
 if(refusal===null||!readyStaleLauncherPatternsV1().some(pattern=>refusal.message.includes(pattern)))return false;
 return refusal.atMs>(input.nativeDoneMs??-Infinity)&&refusal.atMs>(input.failureAtMs??-Infinity);
}

/** 🔄️ The stages a worker that was ready re-verifies in the background while it stays ready: every stage whose own input digest changed, in bootstrap order, `null` when none is stale or the worker is not in a state to stay ready (no marker or `repo` binary, never ready, a recorded failure that is evidence about the machine itself (`tooling-compiler`: the installed tooling is wrong); a refresh that fails (`stage-failed`, a timeout, an exhausted stall budget, a full disk, an interruption, a spawn or loop failure) says something about the new inputs, not about the generation the worker still serves, so Ready is kept, the refusal stays visible and the retry back-off applies (`refreshKeepingFailureCodes`), a stale stage that was never verified here or last verified more than `refreshMaximumAgeMilliseconds` ago: old evidence is no evidence). A pure function.
 * @see ./🧪️tests/🔄️refresh/🟦️.ts */
export function readyRefreshV1(input:Readonly<{stages:readonly Readonly<{name:string;digest:string}>[];done:Readonly<Record<string,string>>;doneMs:Readonly<Record<string,number>>;now:number;marker:boolean;repo:boolean;readyMs:number|null;failure:unknown;standing?:ReadyStandingV1|null}>):readonly string[]|null{
 if(!input.marker||input.readyMs===null)return null;
 return readyRecentStaleV1(input);
}

/** 🧷️ The degraded failure a worker stood on: the failed stage and when it was last seen failing, kept in the local state so that a changed digest, which retires the failure record itself, does not make the worker lose Ready while the failed stage and its skipped stages cannot show recent success.
 * @see ./🩹️degraded/🟦️.ts */
export type ReadyStandingV1=Readonly<{stage:string;atMs:number}>;

/** 🧷️ The stages whose missing recent success does not keep a worker from staying ready: the failed stage and the stages it skips, for as long as the standing is younger than `refreshMaximumAgeMilliseconds`; none without a standing. A pure function.
 * @see ./🧪️tests/🔄️refresh/🟦️.ts */
export function readyStandingBlockedV1(standing:ReadyStandingV1|null|undefined,now:number):readonly string[]{
 return standing==null||!(now-standing.atMs<=P.refreshMaximumAgeMilliseconds)?[]:readyDegradedBlockedV1(standing.stage);
}

/** 🕰️ The stages whose input digest changed while every one of them has a recorded success younger than `refreshMaximumAgeMilliseconds`, in bootstrap order: `null` when none is stale, the `repo` binary is missing, a recorded failure is evidence about the machine itself (not one of `refreshKeepingFailureCodes`) or a stale stage was never verified here or only long ago. The shared evidence rule of staying ready (`readyRefreshV1`) and of becoming ready (`readyFirstV1`). A pure function.
 * @see ./🧪️tests/🌅️first-ready/🟦️.ts */
export function readyRecentStaleV1(input:Readonly<{stages:readonly Readonly<{name:string;digest:string}>[];done:Readonly<Record<string,string>>;doneMs:Readonly<Record<string,number>>;now:number;repo:boolean;failure:unknown;standing?:ReadyStandingV1|null}>):readonly string[]|null{
 if(!input.repo||input.failure!==null&&!(P.refreshKeepingFailureCodes as readonly string[]).includes((input.failure as {code?:string}).code??""))return null;
 const stale=input.stages.filter(stage=>input.done[stage.name]!==stage.digest),exempt=readyStandingBlockedV1(input.standing,input.now);
 if(stale.length===0||stale.some(stage=>!exempt.includes(stage.name)&&!(input.now-(input.doneMs[stage.name]??-Infinity)<=P.refreshMaximumAgeMilliseconds)))return null;
 return Object.freeze(stale.map(stage=>stage.name));
}

/** 🌅️ First ready by recent completion: a worker without the marker whose stale stages all have a recent success becomes ready the way a ready worker stays ready; the marker is written and the stale stages re-verify in the background (`refreshing`). Returns the stages to re-verify, `null` when the worker must first run a stage that never passed or passed long ago. A pure function.
 * @see ./🧪️tests/🌅️first-ready/🟦️.ts */
export function readyFirstV1(input:Readonly<{stages:readonly Readonly<{name:string;digest:string}>[];done:Readonly<Record<string,string>>;doneMs:Readonly<Record<string,number>>;now:number;marker:boolean;repo:boolean;failure:unknown;standing?:ReadyStandingV1|null}>):readonly string[]|null{
 return input.marker?null:readyRecentStaleV1(input);
}

/** 🧭️ The stages of a worker without the marker whose last success is recent: the stages that do not send the chain backwards (`readyStaleIndexV1`). A pure function.
 * @see ./🧪️tests/🌅️first-ready/🟦️.ts */
export function readyRecentNamesV1(input:Readonly<{stages:readonly Readonly<{name:string}>[];doneMs:Readonly<Record<string,number>>;now:number}>):readonly string[]{
 return Object.freeze(input.stages.filter(stage=>input.now-(input.doneMs[stage.name]??-Infinity)<=P.refreshMaximumAgeMilliseconds).map(stage=>stage.name));
}

/** 🔄️ A status patch of a stage that runs while the worker stays ready: working states say `ready` with `refreshing` and the stage, the refusal is dropped (a waiting patch keeps it when its code is one of `refreshKeepingWaitCodes`, the deferral by a hard disk watermark, or says that the disk is too small for the stage) and the reason names the refresh; a back-off of a transient failure keeps its refusal and stays ready, and every other state change clears `refreshing` (a back-off of a failure that left Ready is never patched, its stage is `null`). A pure function.
 * @see ./🧪️tests/🔄️refresh/🟦️.ts */
export function readyRefreshingPatchV1(patch:Partial<ReadyStatusV1>,stage:string|null):Partial<ReadyStatusV1>{
 if(patch.state===undefined)return patch;
 if(stage===null||patch.state==="ready"||patch.state==="server")return{...patch,refreshing:false};
 if(patch.state==="backoff"&&(patch.attempts??0)>=P.refreshFailuresBeforeNotReady)return{...patch,ready:false,refreshing:false,reason:readyReasonV1("refresh-exhausted",patch.stage??stage,patch.attempts)};
 if(patch.state==="backoff")return{...patch,state:"ready",ready:true,refreshing:true,reason:readyReasonV1("refreshing",patch.stage??stage)};
 return{...patch,state:"ready",ready:true,refreshing:true,refusal:patch.state==="waiting"&&patch.refusal!=null&&((P.refreshKeepingWaitCodes as readonly string[]).includes(patch.refusal.code)||readyDiskRefusalStaysV1(patch.refusal.code))?patch.refusal:null,reason:readyReasonV1("refreshing",patch.stage??stage)};
}

/** 🩹️ A status patch under degraded readiness: a blocked stage, or any stage while a held one leaves a proven capability, keeps the worker ready on its installed `repo` (a held one that leaves none is never ready); a confirmed dependency quota hold retains its refusal and clears the retry time.
 * @see ./🩹️degraded/🟦️.ts
 * @see ./🩹️degraded/🧪️tests/🟦️.ts */
export function readyDegradedPatchV1(patch:Partial<ReadyStatusV1>,verdict:ReadyDegradedVerdictV1|null):Partial<ReadyStatusV1>{
 if(verdict===null)return{...patch,degraded:null};
 if(verdict.serves===false)return patch.state===undefined||patch.state==="server"?{...patch,degraded:verdict.record}:{...patch,state:patch.state==="ready"?"waiting":patch.state,ready:false,refreshing:false,degraded:verdict.record};
 const kept=patch.state!==undefined&&patch.state!=="server"&&(verdict.serves===true||patch.state==="ready"||patch.stage==null||verdict.blocked.includes(patch.stage));
 if(!kept)return{...patch,degraded:verdict.record};
 const quotaHeld=patch.refusal?.code==="dependency-capacity"&&patch.nextAttemptMs===null;
 return{...patch,state:"ready",ready:true,refusal:quotaHeld?patch.refusal:null,refreshing:patch.state!=="ready",degraded:quotaHeld?{...verdict.record,nextAttemptMs:null}:verdict.record};
}

/** 🔒️ The one lease per machine in `<worktree>/.cache/f/ready/lease.json`: created exclusively, renewed by its holder, taken over only when its wall time is older than the stale limit or its process is gone, and the takeover itself goes through an exclusive directory so two takers cannot both win. */
export function createReadyLeaseV1(input:Readonly<{directory:string;owner:string;pid?:number;startMs?:number;now?:()=>number;alive?:(pid:number)=>boolean;startOf?:(pid:number)=>number|null|undefined}>):Readonly<{acquire():"own"|"other";renew():boolean;release():void;peek():"free"|"own"|"other";holder():Readonly<{pid:number;owner:string;ageMilliseconds:number}>|undefined}>{
 const now=input.now??Date.now,pid=input.pid??process.pid,file=join(input.directory,P.leaseName),takeover=join(input.directory,"takeover"),startMs=input.startMs??Math.round(Date.now()-process.uptime()*1000);
 const alive=input.alive??((other:number):boolean=>processPidExistsV1(other));
 const startOf=input.startOf??((other:number)=>readyProcessStartSyncV1(other));
 const read=():{owner:string;pid:number;startMs?:number;wallMs:number}|undefined=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
 const verdict=(lease:{pid:number;startMs?:number;wallMs:number}|undefined)=>{
  if(lease===undefined)return readyLeaseVerdictV1({lease,nowMs:now(),staleMs:P.leaseStaleMilliseconds,process:"gone"});
  const stale=now()-lease.wallMs>P.leaseStaleMilliseconds,running=stale?"alive":alive(lease.pid)?"alive":"gone";
  return readyLeaseVerdictV1({lease,nowMs:now(),staleMs:P.leaseStaleMilliseconds,process:running,processStartMs:running==="alive"&&!stale&&lease.startMs!==undefined?startOf(lease.pid):null});
 };
 const stale=(lease:{pid:number;startMs?:number;wallMs:number}|undefined):boolean=>verdict(lease).state==="free";
 const record=():string=>JSON.stringify({owner:input.owner,pid,startMs,wallMs:now()});
 const create=():boolean=>{try{writeFileSync(file,record(),{flag:"wx"});return true;}catch{return false;}};
 return Object.freeze({
  acquire(){
   mkdirSync(input.directory,{recursive:true});
   if(create())return"own";
   const held=read();
   if(held?.owner===input.owner){this.renew();return"own";}
   if(!stale(held))return"other";
   try{if(now()-statSync(takeover).mtimeMs>30000)rmSync(takeover,{recursive:true,force:true});}catch{}
   try{mkdirSync(takeover);}catch{return"other";}
   try{
    if(!stale(read()))return"other";
    rmSync(file,{force:true});
    return create()?"own":"other";
   }finally{rmSync(takeover,{recursive:true,force:true});}
  },
  renew(){if(read()?.owner!==input.owner)return false;try{const temporary=`${file}.${pid}.tmp`;writeFileSync(temporary,record());renameSync(temporary,file);return true;}catch{return false;}},
  release(){if(read()?.owner===input.owner)rmSync(file,{force:true});},
  peek(){const held=read();return stale(held)?"free":held!.owner===input.owner?"own":"other";},
  holder(){const held=read();return held===undefined||stale(held)?undefined:{pid:held.pid,owner:held.owner,ageMilliseconds:now()-held.wallMs};},
 });
}

/** 🧑️ The evidence of one turn about a person's setup: how long ago `human.json` was touched, the `{pid,startedMs}` the person's wrapper wrote into it (`null` for the empty file of an older wrapper), whether that process lives, whether an older wrapper's command is in the process list, and the file age by its creation time. */
export type ReadyHumanEvidenceV1=Readonly<{now:number;touchedAgeMilliseconds:number;birthAgeMilliseconds:number;record:Readonly<{pid:number;startedMs:number}>|null;pidAlive:boolean;legacyProcess:boolean}>;

/** 🧑️ Whether a person is running the setup, decided on evidence only: the marker must be touched within the fresh limit AND its owner must still be there (the recorded process lives and started less than the maximum ago; an empty marker of an older wrapper counts only while that wrapper's command is in the process list), so a marker left by a dead or hung process expires by itself instead of blocking the machine. */
export function readyHumanVerdictV1(evidence:ReadyHumanEvidenceV1):boolean{
 if(evidence.touchedAgeMilliseconds>=P.humanFreshMilliseconds)return false;
 if(evidence.record===null)return evidence.legacyProcess&&evidence.birthAgeMilliseconds<P.humanMaximumMilliseconds;
 return evidence.pidAlive&&evidence.now-evidence.record.startedMs<P.humanMaximumMilliseconds;
}

/** 🧾️ The `{pid,startedMs}` of a `human.json` written by the wrapper of a person (schema `Human`), `null` when the text is empty or not that record. */
export function readyHumanRecordV1(text:string):Readonly<{pid:number;startedMs:number}>|null{
 try{const row=JSON.parse(text) as {version?:unknown;pid?:unknown;startedMs?:unknown};return row.version===1&&Number.isSafeInteger(row.pid)&&(row.pid as number)>0&&Number.isSafeInteger(row.startedMs)&&(row.startedMs as number)>0?{pid:row.pid as number,startedMs:row.startedMs as number}:null;}catch{return null;}
}

/** 🗣️ The line in both languages that the background refresh of a stage waits for a release build. */
export function readyYieldLineV1(stage:string):string{
 const refusal=readyRefusalV1("release-build-running",{stage});
 return refusal.en+" / "+refusal.de;
}

/** 🧑️ Reads the evidence from `<directory>/human.json` and the process table (`ps` on Linux and macOS; an empty marker has no owner to find on Windows, so it never counts there) and decides with `readyHumanVerdictV1`. */
export function readyHumanActiveV1(directory:string,now:number=Date.now(),probe:Readonly<{alive?(pid:number):boolean;commands?():readonly string[]}>={}):boolean{
 try{
  const file=join(directory,P.humanName),stat=statSync(file),record=readyHumanRecordV1(readFileSync(file,"utf8"));
  const commands=probe.commands??processCommandsV1;
  return readyHumanVerdictV1({now,touchedAgeMilliseconds:now-stat.mtimeMs,birthAgeMilliseconds:now-stat.birthtimeMs,record,pidAlive:record!==null&&(probe.alive??alive)(record.pid),legacyProcess:record===null&&now-stat.mtimeMs<P.humanFreshMilliseconds&&commands().some(line=>line.includes(P.humanLegacyCommand))});
 }catch{return false;}
}

/** 🧠️ The stages that count as passed for their recorded digest: a row that was `invalidated` does not, it only stays as evidence of a success. A pure function.
 * @see ./🧪️tests/🧠️amnesia/🟦️.ts */
export const readyDoneV1=(stages:Readonly<Record<string,ReadyStageRecordV1>>):Record<string,string>=>Object.fromEntries(Object.entries(stages).filter(([,row])=>row.invalidated!==true).map(([name,row])=>[name,row.digest]));

/** 🧠️ The stage records after `names` were found not serving: their rows stay with `invalidated` and their `doneMs` (a restart, a new installed generation or a missing package of a stage never makes the loop forget that the stage passed, only a failing check ends readiness); a name without a row stays without one. A pure function.
 * @see ./🧪️tests/🧠️amnesia/🟦️.ts */
export const readyInvalidateV1=(stages:Readonly<Record<string,ReadyStageRecordV1>>,names:readonly string[]):Record<string,ReadyStageRecordV1>=>Object.fromEntries(Object.entries(stages).map(([name,row])=>[name,names.includes(name)?{...row,invalidated:true as const}:row]));

export const emptyReadyStateV1=():ReadyLocalStateV1=>({version:1,stages:{},failure:null,attempts:0,peakMegabytes:null,readyMs:null,adopted:false});

/** 📊️ Publishes validated Ready receipts on state changes and coalesces ordinary updates. Explicit heartbeats renew running or retry evidence at the slower heartbeat interval. Until the first publication that speaks of readiness the record is what `carried` still vouches for, the empty not-ready one once it does not.
 * @see ./🎒️carried-proof/🟦️.ts */
export function createReadyStatusV1(input:Readonly<{store:string|undefined;origin:string;platform?:ReadyPlatformV1;now?:()=>number;rename?:(from:string,to:string)=>void;writer?:ReadyStoreWriterV1;storeGate?:Pick<StoreGateV1,"open">;report?:(line:string)=>void;generation?:()=>string|undefined;carried?:()=>Partial<ReadyStatusV1>|null}>):Readonly<{update(patch:Partial<ReadyStatusV1>):void;heartbeat():void;flush():void;current():ReadyStatusV1}>{
 const now=input.now??Date.now,startedMs=now(),carried=():Partial<ReadyStatusV1>|null=>{try{return input.carried?.()??null;}catch{return null;}},first=carried();
 const empty:ReadyStatusV1={version:1,origin:input.origin,host:hostname(),platform:input.platform??readyPlatformV1(),pid:process.pid,state:"waiting",digest:ZERO,ready:false,stage:null,stageIndex:0,stageCount:READY_STAGES_V1.length,attempts:0,exit:null,refusal:null,reason:null,peakMegabytes:null,tail:[],nextAttemptMs:null,readyMs:null,startedMs,updatedMs:startedMs};
 let doc:ReadyStatusV1={...empty,...first},carrying=first!==null,written=0,timer:ReturnType<typeof setTimeout>|undefined,good:ReadyStatusV1|undefined,said="",pending=carrying;
 const write=():void=>{
  if(timer!==undefined)clearTimeout(timer);
  timer=undefined;
  if(input.store===undefined||input.store==="")return;
  if(input.writer===undefined&&!(input.storeGate??storeGateV1).open(input.store)){pending=true;return;}
  written=now();pending=false;
  try{
   let out:ReadyStatusV1&{beatMilliseconds:number}={...doc,...input.generation===undefined?{}:{generation:input.generation()??null},updatedMs:now(),beatMilliseconds:P.beatByState[doc.refreshing===true?"running":doc.state]};
   const problems=validateJsonSchemaSubset(READY_STATUS_SCHEMA_V1,out,schema);
   if(problems.length){
    const detail=cutCodePoints(JSON.stringify(problems),300),refusal={code:"status-invalid" as const,en:`the readiness record was refused by its own schema and is replaced by the last valid one: ${detail}`,de:`der Bereitschaftsstand wurde von seinem eigenen Schema abgelehnt und durch den letzten gültigen ersetzt: ${detail}`};
    const kept={...(good??{...doc,tail:[],reason:null,peakMegabytes:null}),updatedMs:now(),refusal,beatMilliseconds:P.beatByState[doc.refreshing===true?"running":doc.state]};
    if(said!==detail){said=detail;try{input.report?.(`${refusal.en} / ${refusal.de}`);}catch{}}
    if(validateJsonSchemaSubset(READY_STATUS_SCHEMA_V1,kept,schema).length)return;
    out=kept as typeof out;
   }else good=doc;
   const directory=join(input.store,"v1","origins",input.origin),file=join(directory,P.statusName),temporary=`${file}.${process.pid}.tmp`;
   const text=JSON.stringify(out);
   if(input.writer!==undefined){input.writer.write(file,text);return;}
   mkdirSync(directory,{recursive:true});writeFileSync(temporary,text);try{(input.rename??renameSync)(temporary,file);}catch{try{writeFileSync(file,text);}catch{}try{rmSync(temporary,{force:true});}catch{}}
  }catch{}
 };
 return Object.freeze({
  update(patch){
   if(patch.ready!==undefined)carrying=false;
   const changed=patch.state!==undefined&&patch.state!==doc.state||patch.stage!==undefined&&patch.stage!==doc.stage||patch.ready!==undefined&&patch.ready!==doc.ready||patch.refreshing!==undefined&&patch.refreshing!==doc.refreshing;
   doc={...doc,...patch,...patch.tail!==undefined&&patch.fault===undefined?{fault:null}:{}};
   if(changed||now()-written>=P.statusIntervalMilliseconds)write();
   else if(timer===undefined){timer=setTimeout(write,P.statusIntervalMilliseconds);timer.unref?.();}
  },
  heartbeat(){
   if(input.store!==undefined&&input.store!==""&&input.writer===undefined)storeGateV1.access(input.store);
   if(carrying&&carried()===null){carrying=false;doc=empty;pending=true;}
   const owes=doc.refreshing===true||!doc.ready&&(doc.state==="running"||doc.state==="backoff"||doc.state==="waiting");
   if(pending||owes&&now()-written>=P.statusHeartbeatMilliseconds)write();
  },
  flush(){write();},
  current:()=>doc,
 });
}

type ReadyEndEvidenceV1="exit-receipt"|"observed";
export type ReadyRunResultV1=Readonly<{preemptions?:number;starved?:true;watchdog?:ReadyTimingWatchdogV1;stage?:string;physicalEnd?:Readonly<{endedMs:number;endEvidence:ReadyEndEvidenceV1;digest:string|null}>;attribution?:"applied"|"known"|"unproven";launchDeferred?:true;containment?:ReadyContainmentResultV1;wardenCancel?:Pick<HostWardenCancelV1,"reason"|"kind"|"pid"|"megabytes">;sender?:string;stopBy?:Readonly<{supervisor:number;reason:ReadyStageStopV1;atMs:number}>;diskGuard?:ReadyDiskGuardHitV1;inodeGuard?:ReadyInodeGuardV1;signal?:string|null;stepOverdue?:Readonly<ReadyStepV1&{limit:number;quiet:number}>;holderSilent?:Readonly<{pid:number;command:string;seconds:number;door?:Readonly<{kind:"silent"|"gone"|"bound";waited:number;since:string}>}>;exit:number|null;timedOut:boolean;spawnFailed:boolean;cancelled:boolean;stalled:boolean;progressed?:boolean;codeChanged?:string;codeStale?:boolean;codeStaleWaiting?:boolean;detached:boolean;startedMs:number;peakMegabytes:number|null;tail:readonly string[];fault?:string;failure?:readonly string[]}>;
type ReadyLogMirrorV1=(stage:string,lines:readonly string[],owner?:string)=>void;
export type ReadyPortsV1=Readonly<{
 server:boolean;stages?:readonly ReadyStageV1[];holds?():readonly ReadyStageHoldV1[];now():number;sleep(milliseconds:number,signal:AbortSignal):Promise<void>;jitter:number;cores:number;
 digests():Promise<Readonly<{digest:string;stages:readonly Readonly<{name:string;digest:string}>[]}>>;
 state:Readonly<{read():ReadyLocalStateV1;write(state:ReadyLocalStateV1):void}>;
 proof?:Readonly<{read():ReadyProofV1|null;write(proof:ReadyProofV1):void}>;marker:Readonly<{exists():boolean;write():void}>;repoPresent():boolean;probes?():Readonly<Record<string,string|null>>|undefined;probeRound?():ReadyProbeRoundV1|undefined;offered?():readonly string[];generation?():string|undefined;human():boolean;fileAge?(relative:string):number|null;fileStamp?(relative:string):ReadyRepeatStampV1;implementation?():string|undefined;releaseBuild?(stage?:string):boolean;planBusy?():boolean;foregroundBusy?():boolean;diskWarden?():Readonly<{mode:string;enabled:boolean;level:string;volume?:Readonly<{partition:string;freeBytes:number}>;floor?:Readonly<{lookaheadBytes:number}>}>|null;replicaBacklog?():number|null;replicaStalled?():Readonly<{events:number;minutes:number}>|null;herd?(stage:string,digest:string,waitedMilliseconds:number):ReadyHerdVerdictV1;
 lease:ReturnType<typeof createReadyLeaseV1>;inflight?():string|null|undefined;recorded?():boolean;supersede?(stage:string):boolean;units?():Readonly<Record<UnitCountKindV1,number>>|null;
 memory(stage?:string):Readonly<{availableMegabytes:number|null;ok:boolean;floorMegabytes?:number;needMegabytes?:number;learnedNeedMegabytes?:number;heldByWarden?:boolean}>;plan?:Readonly<{ceilingMegabytes:number;self:string;peers():readonly PlanPeerV1[];want?(row:Readonly<{neededMegabytes:number;arguments:readonly string[]}>):void;offer?(request:Readonly<{arguments:readonly string[];signal:AbortSignal}>):Promise<number>}>;disk?(stage:string):ReadyDiskShortV1|null;diskUnknown?(stage:string):readonly ReadyDiskUnknownV1[];recover?(request:Readonly<{stage:string;short:ReadyDiskShortV1;signal:AbortSignal;report(line:string):void}>):Promise<ReadyDiskRecoveryV1>;sweep?(request:Readonly<{stage:string;neededMegabytes:number;inodeTarget?:Readonly<{path:string;needed:number;device?:string}>;signal:AbortSignal;report(line:string):void}>):Promise<ReadyDiskRecoveryV1>;freeMegabytes?():number|null;freeInodes?():number|null;launcherRefusal?():Readonly<{atMs:number;message:string}>|null;compiler?():Readonly<{en:string;de:string}>|null;discardDependencies?():Promise<Readonly<{receipts:number;generations:number}>>;
 cliFit?(attempts:number):Promise<ReadyFitObservationV1|undefined>;
 run(stage:ReadyStageV1,options:Readonly<{signal:AbortSignal;jobs:number;onLine(line:string):void;onStage?(stage:string,adopted:boolean):void;onActivity?():void;mirror?:ReadyLogMirrorV1;lend?:boolean;heal?:boolean}>):Promise<ReadyRunResultV1>;
 greenHeal?:Readonly<{claim():Readonly<{set:string;number:number}>|null;line(text:string):void;ended(run:Pick<ReadyRunResultV1,"exit"|"tail"|"timedOut"|"spawnFailed"|"cancelled">):unknown}>;
 heal?(request:Readonly<{stage:string;signal:AbortSignal;report(line:string):void}>):Promise<ReadyHealV1>;
 dependencyCapacity?:Readonly<{root:string;read(signal:AbortSignal):Promise<DependencyCapacityObservationV1|undefined>}>;
 tree?():string|null;root?:string;consent?():Promise<ConsentBlockedFaultV1|undefined>;
 status:Readonly<{update(patch:Partial<ReadyStatusV1>):void;heartbeat?():void;flush?():void;current?():ReadyStatusV1}>;supervisor?:Readonly<{started:string;current():string;startedMs:number;reload():void}>;
 mirror?:ReadyLogMirrorV1;blocker?(occurrence:ReadyBlockerOccurrenceV1):void;timing?(run:ReadyTimingV1):void;
 say(line:string):void;busy?(busy:boolean):void;steps?(delta:1|-1):void;draining?():boolean;drainGate?(atGate:boolean):void;
}>;

/** 💓️ Keeps the record `ready.json` alive on its own clock: every `intervalMilliseconds` it asks the status for a heartbeat, whatever the loop, the stage watch or a long step is doing, so the beat never depends on the work making progress (the status writes only when a beat is owed and due). Returns `stop`.
 * @see ./💓️beat/🟦️.ts the thread that proves the process alive when even this timer cannot run
 * @see ./🧪️tests/💓️liveness/🟦️.ts */
export function startReadyLivenessV1(status:Readonly<{heartbeat?():void}>,intervalMilliseconds:number,setTimer:(run:()=>void,milliseconds:number)=>unknown=(run,milliseconds)=>setInterval(run,milliseconds),clearTimer:(timer:unknown)=>void=timer=>clearInterval(timer as ReturnType<typeof setInterval>)):Readonly<{stop():void}>{
 const timer=setTimer(()=>{try{status.heartbeat?.();}catch{}},intervalMilliseconds);
 (timer as {unref?():void}|undefined)?.unref?.();
 return Object.freeze({stop(){clearTimer(timer);}});
}

/** 🔄️ When the supervisor reloads itself onto the code of the tree: at a boundary between two stages it compares the digest of its code now with the one it started with; a difference that stayed unchanged for `quietMilliseconds` (a tree still being edited is not loaded half-written), or that lasted `maximumDeferralMilliseconds`, makes it end with the restart exit status of its launcher, which starts it again from the tree; never sooner than `minimumIntervalMilliseconds` after its own start, so a tree that keeps changing cannot loop it. A pure function; `seen` is what the caller keeps between two looks.
 * @see ./🧪️tests/🔄️supervisor-reload/🟦️.ts, ./🧪️tests/🔄️supervisor-reload/🐍️.py the independent oracle */
export function readySupervisorReloadV1(input:Readonly<{started:string;current:string;seen:Readonly<{digest:string;sinceMs:number;firstMs:number}>|undefined;startedMs:number;nowMs:number;policy?:typeof P.supervisorReload}>):Readonly<{action:"same"|"settling"|"waiting"|"reload";seen:Readonly<{digest:string;sinceMs:number;firstMs:number}>|undefined}>{
 const policy=input.policy??P.supervisorReload;
 if(input.current===input.started)return{action:"same",seen:undefined};
 const seen=input.seen===undefined?{digest:input.current,sinceMs:input.nowMs,firstMs:input.nowMs}:input.seen.digest===input.current?input.seen:{digest:input.current,sinceMs:input.nowMs,firstMs:input.seen.firstMs};
 if(input.nowMs-input.startedMs<policy.minimumIntervalMilliseconds)return{action:"waiting",seen};
 return{action:input.nowMs-seen.sinceMs>=policy.quietMilliseconds||input.nowMs-seen.firstMs>=policy.maximumDeferralMilliseconds?"reload":"settling",seen};
}

/** 🔁️ The readiness loop that does not die: it runs the loop (`runReadyLoopV1`) and, when it throws (a store that cannot be written, a port that fails), says so in `ready.json` (refusal `loop-failed`, state `backoff`), waits the back-off of the failures in a row (they start again from one after a run that lasted `loopStableMilliseconds`) and starts the loop again, for as long as the signal does not abort. The state of the stages is on disk, so nothing is lost by the restart.
 * @see ./🧪️tests/🔁️resume/🟦️.ts */
export async function runReadyV1(ports:ReadyPortsV1,signal:AbortSignal):Promise<void>{
 let failures=0;
 while(!signal.aborted){
  const started=ports.now();
  try{await runReadyLoopV1(ports,signal);return;}
  catch(error){
   if(signal.aborted)return;
   failures=ports.now()-started>=P.loopStableMilliseconds?1:failures+1;
   const pause=readyBackoffV1(failures,ports.jitter),nextAttemptMs=ports.now()+pause,message=cutCodePoints(String((error as Error|undefined)?.message??error).replace(/\s+/gu," "),P.tailCharacters),seconds=Math.round(pause/1000);
   try{ports.status.update({state:"backoff",ready:false,refusal:readyRefusalV1("loop-failed",{message,seconds,count:failures}),nextAttemptMs});}catch{}
   try{const revoked=readyProofPublishedV1({proof:ports.proof?.read()??null,status:{ready:false},evidenceMs:null});if(revoked!==null)ports.proof?.write(revoked);}catch{}
   try{ports.say(`readiness loop failed (${message}), it starts again in ${seconds} s (try ${failures} in a row) / Bereitschaftsschleife fehlgeschlagen (${message}), sie startet in ${seconds} s neu (Versuch ${failures} in Folge)`);}catch{}
   while(!signal.aborted){
    const remaining=nextAttemptMs-ports.now();
    if(remaining<=0)break;
    await ports.sleep(Math.min(remaining,P.statusHeartbeatMilliseconds),signal);
    if(!signal.aborted&&ports.now()<nextAttemptMs)ports.status.heartbeat?.();
   }
  }
 }
}

/** 🔁️ The loop of one worker, turn by turn: reads the digest, decides (`readyDecideV1`), runs the first stale stage under the lease with cancellation (the signal stops the child and records nothing as failed), records the result in the local state and in `ready.json`, and writes the marker `.cache/f/native-bootstrap.done` after the last stage. A machine whose marker and `repo` binary exist but that never ran a stage here adopts the marker as the current digest, so a machine a person made ready is not set up again. The group server returns at once and writes nothing. A heal claim of the green heal watcher (`greenHeal`) makes the installing stage the heal run, so a role never has a second install beside its stage: a turn with nothing else to do runs that stage as a background refresh (or adopts its run in flight), every run of it carries the install source `heal`, and its terminal end (a clean exit, or a recorded failure) ends the claim; a stall restart, a pause or a detached run keeps the claim for the next run or the next role.
 * @see ./🩹️green-heal/🟦️.ts @see ./🧪️tests/🚪️heal-door/🟦️.ts */
async function runReadyLoopV1(ports:ReadyPortsV1,signal:AbortSignal):Promise<void>{
 if(ports.server)return;
 const plan=ports.stages??READY_STAGES_V1,names=plan.map(stage=>stage.name);
 const heldSaid=new Set<string>();
 let holds:readonly ReadyStageHoldV1[]=[];
 const consentSaid=new Set<string>(),stalls=new Map<string,number>(),warnedUnmeasured=new Set<string>(),swept=new Set<string>(),inodeSweptAt=new Map<string,number>(),inodeProgress=new Map<string,{path:string;tail:string[]}>(),backoffChecked=new Map<string,string>(),discarded=new Set<string>(),bootstrapSent=new Map<string,Readonly<{atMs:number;count:number}>>();
 const herdSince=new Map<string,number>(),herdSaid=new Set<string>(),unfit=new Map<string,ReadyDiskUnfitV1>(),unfitSaid=new Set<string>(),healedAt=new Map<string,number>(),healUnfit=new Map<string,Readonly<{atMs:number;availableMegabytes:number;short:ReadyDiskShortV1}>>();
 const discardDependencies=async(digest:string,why:Readonly<{key:string;en:string;de:string}>):Promise<void>=>{const key=`${why.key}:${digest}`;if(discarded.has(key)||ports.discardDependencies===undefined)return;discarded.add(key);try{const gone=await ports.discardDependencies();ports.say(`the dependency store verified current but ${why.en}: ${gone.receipts} synchronization receipt(s) and ${gone.generations} ready marker(s) discarded, the next dependencies stage rebuilds them / der Abhängigkeitsspeicher galt als aktuell, ${why.de}: ${gone.receipts} Synchronisationsbeleg(e) und ${gone.generations} Fertigmarkierung(en) verworfen, die nächste Stufe dependencies baut sie neu`);}catch{discarded.delete(key);}};
 const compilerWhy={key:"compiler",en:"lacks the tooling compiler",de:"es fehlt aber der Werkzeug-Compiler"},providerWhy={key:"provider",en:"lacks a package that a declared dependency edge needs",de:"es fehlt aber ein Paket, das eine deklarierte Abhängigkeitskante braucht"};
 const deferredSinceMs=new Map<string,Readonly<{since:number;last:number}>>(),releasesTried=new Set<string>(),waitingSaid=new Set<string>();
 let memoryLowSince:number|undefined,memoryWaitSaid=false,memoryDegradedSaid=false,yieldSaid=false,foregroundSaid=false,foregroundKey="",foregroundSince=undefined as number|undefined,refreshStage:string|null=null,treeSeen=null as Readonly<{stamp:string;changedMs:number}>|null,stageWatch=new Map<string,ReadyStageDigestWatchV1>(),quietSaid="";
 let yieldBoundSaid:number|null=null;
 const inherited=ports.offered?.();
 let degradedNow:ReadyDegradedVerdictV1|null=null,codeSeen:Parameters<typeof readySupervisorReloadV1>[0]["seen"],launchWaitSaid="",putOffSaid="";
 let starvationNow:ReadyStatusV1["starvation"],repeating:Readonly<{en:string;de:string}>|null=null,requested=true;
 const proven=():ReadyProofV1|null=>ports.proof?.read()??null,keep=(proof:ReadyProofV1|null):void=>{if(proof!==null)ports.proof?.write(proof);};
 let evidenceMs:number|null=null,waitNow:{failed?:string;files:number|null;untilMs:number|undefined}={files:null,untilMs:undefined};
 const status={update:(patch:Partial<ReadyStatusV1>):void=>{const shown={...readyShownWaitV1(patch,readyDegradedPatchV1(readyRefreshingPatchV1(patch,refreshStage),degradedNow),{...waitNow,fallback:readyReasonV1(waitNow.failed===patch.stage?"previous-failed":"inputs-changed",patch.stage??"-")}),...ports.holds===undefined?{}:{holds},...starvationNow===undefined?{}:{starvation:starvationNow}},told=repeating===null?shown:readyRepeatShownV1(shown,repeating);ports.status.update(told);if(told.ready!==undefined)keep(readyProofPublishedV1({proof:proven(),status:told,generation:ports.generation?.(),evidenceMs}));}};
 const step=<T>(work:Promise<T>):Promise<T>=>{ports.steps?.(1);return work.finally(()=>{ports.steps?.(-1);});};
 let renew:ReturnType<typeof setInterval>|undefined,stalledStage:string|undefined,stalledReason:ReadyReasonCodeV1="stalled",lastContainment:ReadyContainmentV1|null=null;
 const leave=():void=>{if(renew!==undefined)clearInterval(renew);renew=undefined;ports.lease.release();};
 try{
  while(!signal.aborted){
   while(ports.draining?.()===true&&!signal.aborted){ports.drainGate?.(true);await ports.sleep(P.pollMilliseconds*4,signal);}
   ports.drainGate?.(false);
   if(signal.aborted)break;
   if(ports.supervisor!==undefined){
    const look=readySupervisorReloadV1({started:ports.supervisor.started,current:ports.supervisor.current(),seen:codeSeen,startedMs:ports.supervisor.startedMs,nowMs:ports.now()});
    codeSeen=look.seen;
    if(look.action==="reload"){
     const minutes=Math.round((ports.now()-look.seen!.firstMs)/60000);
     ports.status.update({refusal:readyRefusalV1("supervisor-code-stale",{minutes})});ports.status.flush?.();
     ports.say(`the supervisor runs older code than the tree and ends between two stages, its launcher starts it again with the current code / der Aufseher führt älteren Code aus als der Baum und endet zwischen zwei Stufen, sein Starter startet ihn mit dem aktuellen Code neu`);
     ports.supervisor.reload();
     return;
    }
   }
   const {digest,stages}=await ports.digests(),binaryName=(ports.stages??READY_STAGES_V1).find(stage=>stage.installsBinary===true)?.name,installedNow=ports.generation?.(),stored=ports.state.read(),marker=ports.marker.exists(),repo=ports.repoPresent(),now=ports.now(),stamp=ports.tree?.()??null;
   if(stamp!==null&&treeSeen?.stamp!==stamp)treeSeen={stamp,changedMs:now};
   let state=stored,done:Record<string,string>=readyDoneV1(stored.stages);
   starvationNow=stored.starvation!==undefined?readyStarvationStatusV1(stored.starvation):starvationNow===undefined?undefined:null;
   const quota=stored.failure?.stage==="dependencies"&&ports.dependencyCapacity!==undefined?dependencyCapacityEvidenceV1(stored.failure.tail,ports.dependencyCapacity.root):undefined;
   if(quota&&stored.failure?.code==="stage-failed"){state={...stored,failure:{...stored.failure,code:"dependency-capacity"}};ports.state.write(state);}
   if(Object.keys(done).length===0&&marker&&repo){
    state={...stored,adopted:true,stages:Object.fromEntries(stages.map(stage=>[stage.name,{digest:stage.digest,doneMs:now,...stage.name===binaryName&&installedNow!==undefined?{generation:installedNow}:{}}])),readyMs:now};
    ports.state.write(state);done=Object.fromEntries(stages.map(stage=>[stage.name,stage.digest]));
   }
   if(done.dependencies!==undefined){const wrong=ports.compiler?.()??null;if(wrong!==null){const at=ports.now(),attempts=readyStageAttemptsV1(state.failure,state.attempts,"dependencies")+1,{dependencies:_dropped,...rest}=state.stages;state={...state,stages:rest,failure:{digest,stage:"dependencies",attempts,exit:null,code:"tooling-compiler",nextAttemptMs:at+readyBackoffV1(attempts,ports.jitter),atMs:at,tail:[wrong.en,wrong.de]},attempts};ports.state.write(state);delete done.dependencies;await discardDependencies(digest,compilerWhy);}}
   let fit=binaryName===undefined?undefined:await ports.cliFit?.(state.failure?.stage===binaryName?state.attempts:0);
   const holds_=fit!==undefined&&fit.installed!==null,flying=ports.inflight?.()??null,installing=flying!==null&&(flying===binaryName||flying==="native");
   if(holds_&&binaryName!==undefined){
    const outdated=Object.entries(state.stages).filter(([name,row])=>name!==binaryName&&row.invalidated!==true&&row.generation!==undefined&&installedNow!==undefined&&row.generation!==installedNow).map(([name])=>name);
    if(outdated.length>0){state={...state,stages:readyInvalidateV1(state.stages,outdated)};ports.state.write(state);for(const name of outdated)delete done[name];}
   }
   const awaitsRelease=():void=>{const why=readyReasonV1("awaiting-release",binaryName!);if(!waitingSaid.has("refused")){waitingSaid.add("refused");ports.say(`${why.en} / ${why.de}`);}};
   if(fit?.verdict==="adopt"&&!installing&&done[binaryName!]!==undefined){
    if(releasesTried.has(fit.release!))fit={...fit,verdict:"wait",release:null};
    else{state={...state,stages:readyInvalidateV1(state.stages,[binaryName!])};ports.state.write(state);delete done[binaryName!];}
   }
   if(fit?.verdict==="adopt")releasesTried.add(fit.release!);
   if(!installing&&(fit?.verdict==="fits"||fit?.verdict==="wait")){
    const digestNow=stages.find(stage=>stage.name===binaryName)?.digest,failed=state.failure?.stage===binaryName;
    if(digestNow!==undefined&&(failed||done[binaryName!]!==digestNow||state.stages[binaryName!]?.generation!==installedNow)){
     state={...state,stages:{...state.stages,[binaryName!]:{digest:digestNow,doneMs:now,...installedNow===undefined?{}:{generation:installedNow}}},...failed?{failure:null,attempts:0}:{}};
     ports.state.write(state);done[binaryName!]=digestNow;
    }
    const key=fit.differs.join("\n");
    if(fit.verdict==="wait"&&!waitingSaid.has(key)){waitingSaid.add(key);const why=readyReasonV1("awaiting-release",binaryName!);ports.say(`${why.en} / ${why.de}`);}
   }
   if(binaryName!==undefined&&done[binaryName]!==undefined&&readyBinaryStaleV1({recorded:state.stages[binaryName],installed:installedNow})){
    state={...state,stages:readyInvalidateV1(state.stages,[binaryName])};ports.state.write(state);delete done[binaryName];
    ports.say(`stage ${binaryName} was done for another installed generation than the one that runs now, so it installs the binary again before any generator stage runs / Stufe ${binaryName} wurde für eine andere installierte Generation erledigt als die jetzt laufende, daher installiert sie das Programm erneut, bevor eine Generatorstufe läuft`);
   }
   {const refused=ports.launcherRefusal?.()??null;
    if(holds_&&refused!==null&&refused.atMs>(state.stages.native?.doneMs??-Infinity))awaitsRelease();
    if(!holds_&&refused!==null&&readyLauncherRefusalPendingV1({refusal:refused,nativeDoneMs:state.stages.native?.doneMs??null,failureAtMs:state.failure?.code==="stale-launcher"?state.failure.atMs:null})){
     const at=ports.now(),before=bootstrapSent.get(digest),attempts=readyStageAttemptsV1(state.failure,state.attempts,"native")+1,{native:_native,...rest}=state.stages,wait=Math.max(readyBackoffV1(attempts,ports.jitter),before===undefined?0:before.atMs+readyLauncherResendMillisecondsV1(before.count)-at);
     bootstrapSent.set(digest,{atMs:at,count:(before?.count??0)+1});
     state={...state,stages:rest,failure:{digest,stage:"native",attempts,exit:null,code:"stale-launcher",nextAttemptMs:at+wait,atMs:at,tail:refused.message.split(/\r?\n/u).filter(line=>line!=="").slice(-P.tailLines)},attempts};ports.state.write(state);delete done.native;
     ports.say(`a gate action was refused on the signature of a launcher older than the checkout: this worker is not ready until native rebuilt it, next attempt in ${Math.round(wait/1000)} s / eine Gate-Aktion wurde mit der Signatur eines Launchers abgelehnt, der älter als der Arbeitsbaum ist: dieser Worker ist nicht bereit, bis native ihn neu gebaut hat, nächster Versuch in ${Math.round(wait/1000)} s`);
    }}
   const stampOf=ports.fileStamp??readyRepeatStampV1(ports.root??""),paused=():boolean=>state.failure?.repeat?.dueMs!==undefined&&state.failure.nextAttemptMs>now&&stages.find(stage=>stage.name===state.failure!.stage)?.digest===state.failure.stageDigest;
   const healClaim=ports.greenHeal?.claim()??null,asked=requested||ports.human()||healClaim!==null&&state.failure?.stage===GREEN_HEAL_POLICY_V1.command.stage;requested=false;
   if(paused()){const woken=asked?"request":readyRepeatWokenV1(state.failure!.repeat!,stampOf,ports.implementation?.());if(woken!==null){ports.say(readyRepeatWokenLineV1(state.failure!.stage,woken));state={...state,failure:readyRepeatReleasedV1(state.failure!,now,woken)};ports.state.write(state);}}
   repeating=paused()?readyRepeatTextV1(state.failure!):null;
   holds=ports.holds?.()??[];
   const held=holds.filter(row=>row.state==="held").map(row=>row.stage),passed=readyPassedOverV1(held,ports.inflight?.()??null),skipped=passed.filter(name=>stages.some(stage=>stage.name===name&&done[name]!==stage.digest));
   done={...done,...Object.fromEntries(stages.filter(stage=>passed.includes(stage.name)).map(stage=>[stage.name,stage.digest]))};
   const doneMs=Object.fromEntries(Object.entries(state.stages).map(([name,row])=>[name,row.doneMs])),first=readyFirstV1({stages,done,doneMs,now,marker,repo,failure:state.failure,standing:state.standing??null});
   if(first!==null){
    ports.marker.write();ports.state.write({...state,readyMs:now});
    ports.say(`every stage has a recorded success younger than ${Math.round(P.refreshMaximumAgeMilliseconds/3600000)} h: the worker is ready and re-verifies ${first.join(", ")} in the background / jede Stufe hat einen aufgezeichneten Erfolg, der jünger als ${Math.round(P.refreshMaximumAgeMilliseconds/3600000)} Std. ist: der Worker ist bereit und prüft ${first.join(", ")} im Hintergrund erneut`);
    continue;
   }
   const recentDone=marker?undefined:readyRecentNamesV1({stages,doneMs:Object.fromEntries(Object.entries(doneMs).filter(([name])=>state.stages[name]?.invalidated!==true)),now});
   refreshStage=readyRefreshV1({stages,done,doneMs,now,marker,repo,readyMs:state.readyMs,failure:state.failure,standing:state.standing??null})?.[0]??null;
   if(fit?.verdict==="adopt")refreshStage??=binaryName!;
   const hold=holds.find(row=>row.state==="held"&&!passed.includes(row.stage)&&row.stage!==(ports.inflight?.()??null)&&stages.some(stage=>stage.name===row.stage&&done[stage.name]!==stage.digest));
   const recorded=state.failure,applies=recorded!==null&&readyFailureAppliesV1(recorded,digest,recorded.stage,stages.find(stage=>stage.name===recorded.stage)?.digest),evidence=hold===undefined?applies:recorded?.stage===hold.stage;
   const own=hold===undefined?undefined:ports.probes?.(),round=ports.probeRound?.();
   keep(readyProofRoundV1(proven(),round));
   const probed=hold===undefined?undefined:readyCarriedProbesV1({proof:proven(),own,now,generation:installedNow});
   evidenceMs=hold===undefined?now:round!==undefined&&round.generation===installedNow?round.atMs:null;
   const known=hold===undefined?undefined:readyUnconfirmedProbesV1({probes:probed,early:state.early,stale:done[state.early??""]!==stages.find(stage=>stage.name===state.early)?.digest});
   degradedNow=readyDegradedV1({stages:stages.map(stage=>({name:stage.name,current:done[stage.name]===stage.digest})),failure:recorded===null||!evidence?null:{stage:recorded.stage,code:recorded.code,nextAttemptMs:recorded.nextAttemptMs,fault:recorded.fault??readyStageCauseOfFailureV1(recorded,ports.root).firstError,atMs:recorded.atMs},attempts:state.attempts,repoVerified:repo,now,...hold===undefined?{}:{hold,probes:known,offered:inherited}});
   if(degradedNow!==null&&degradedNow.serves!==false&&(state.standing?.stage!==degradedNow.record.stage||!(now-state.standing.atMs<P.standingRefreshMilliseconds))){state={...state,standing:{stage:degradedNow.record.stage,atMs:now}};ports.state.write(state);}
   const due=degradedNow!==null&&recorded!==null&&applies&&ports.blocker!==undefined&&recorded.stage===degradedNow.record.stage?readyDegradedReportV1({stage:recorded.stage,atMs:recorded.atMs,held:holds.some(row=>row.state==="held"&&row.stage===recorded.stage),...state.reported===undefined?{}:{reported:state.reported}}):null;
   if(due!==null&&degradedNow!==null&&recorded!==null)try{ports.blocker!({stage:degradedNow.record.stage,state:"degraded",code:recorded.code,attempts:degradedNow.record.attempts,exit:recorded.exit,cause:readyStageCauseOfFailureV1(recorded,ports.root),lines:[...degradedNow.record.fault===null?[]:[degradedNow.record.fault],...recorded.tail]});;state={...state,reported:due};ports.state.write(state);}catch{}
   const degradedHeld=degradedNow!==null&&!degradedNow.retryDue&&(degradedNow.serves!==false||stages.some(stage=>!degradedNow!.blocked.includes(stage.name)&&done[stage.name]!==stage.digest)),inflight=ports.inflight?.()??null,durable=done;
   if(degradedHeld&&(inflight===null||hold!==undefined&&!degradedNow!.blocked.includes(inflight)))done={...durable,...Object.fromEntries(stages.filter(stage=>degradedNow!.blocked.includes(stage.name)).map(stage=>[stage.name,stage.digest]))};
   const forward=readyStaleIndexV1(stages,done,repo,recentDone,held);
   const recent=readyLaunchPredecessorsV1(stages,forward,durable,held)===undefined?undefined:recentDone;
   const foregroundIndex=readyStaleIndexV1(stages,done,repo,recent,held),candidate=stages[foregroundIndex];
   const required=readyLaunchRequiredV1(stages,foregroundIndex,durable,held),missing=degradedHeld&&inflight===null&&candidate!==undefined&&done[candidate.name]!==candidate.digest?readyMissingLaunchPredecessorV1(required,required.length,durable):undefined;
   const launchWaitUntil=missing===undefined?null:degradedNow!.record.nextAttemptMs;
   if(missing!==undefined){
    const key=`${candidate!.name}:${missing}`;
    if(launchWaitSaid!==key){launchWaitSaid=key;ports.say(`stage ${candidate!.name} waits for a current completion of ${missing} / Stufe ${candidate!.name} wartet auf einen aktuellen Abschluss von ${missing}`);}
   }else launchWaitSaid="";
   const memory=ports.memory(names[readyStaleIndexV1(stages,done,repo,recent,held)]),lease=ports.lease.peek();
   if(memory.ok)memoryLowSince=undefined;else memoryLowSince??=ports.now();
   const memoryWaitedOut=!memory.ok&&ports.now()-memoryLowSince!>=(memory.heldByWarden===true?P.memoryHoldWaitMaximumMilliseconds:P.memoryWaitMaximumMilliseconds);
   const admission=readyMemoryAdmissionV1({ok:memory.ok,heldByWarden:memory.heldByWarden===true,availableMegabytes:memory.availableMegabytes,floorMegabytes:memory.floorMegabytes??P.memoryFloorMegabytes,needMegabytes:memory.needMegabytes??0,lowMilliseconds:memory.ok?0:ports.now()-memoryLowSince!});
   if(admission.verdict==="degraded"&&!memoryDegradedSaid){memoryDegradedSaid=true;const minutes=Math.round(P.memoryWaitMaximumMilliseconds/60000);ports.say(`memory admission has waited ${minutes} min with ${memory.availableMegabytes??"?"} MB free; the stage starts anyway with one job instead of waiting for ever / Speicherzulassung wartet seit ${minutes} Min. bei ${memory.availableMegabytes??"?"} MB frei; die Stufe startet mit einem Job, statt ewig zu warten`);}
   if(admission.verdict==="admit")memoryDegradedSaid=false;
   if(memoryWaitedOut&&admission.verdict==="wait"&&!memoryWaitSaid){memoryWaitSaid=true;const minutes=Math.round((memory.heldByWarden===true?P.memoryHoldWaitMaximumMilliseconds:P.memoryWaitMaximumMilliseconds)/60000);ports.say(memory.heldByWarden===true?`memory admission has waited ${minutes} min; the warden still holds the stage, so it continues waiting / Speicherzulassung wartet seit ${minutes} Min.; der Warden hält die Stufe weiterhin zurück, daher wartet sie weiter`:`memory admission has waited ${minutes} min; the stage continues waiting for sufficient memory / Speicherzulassung wartet seit ${minutes} Min.; die Stufe wartet weiter auf ausreichend Speicher`);}
   if(memory.ok)memoryWaitSaid=false;
   const wanted=refreshStage!==null&&ports.releaseBuild?.(refreshStage)===true,yielding=wanted&&readyYieldBoundedV1(degradedNow?.record,now,recorded?.stageDigest!==undefined&&stages.find(stage=>stage.name===recorded.stage)?.digest!==recorded.stageDigest);
   if(wanted&&!yielding&&yieldBoundSaid!==degradedNow!.record.nextAttemptMs){const{stage,nextAttemptMs,capabilitiesWithheld}=degradedNow!.record,minutes=Math.floor((now-nextAttemptMs!)/60000),withheld=capabilitiesWithheld.join(", ");yieldBoundSaid=nextAttemptMs;ports.say(`the retry of stage ${stage} is ${minutes} min overdue while this worker withholds ${withheld}: it no longer waits for a release build or other work / der neue Versuch der Stufe ${stage} ist seit ${minutes} Min. fällig, während dieser Worker ${withheld} zurückhält: er wartet nicht mehr auf einen Release-Build oder andere Arbeit`);}
   if(yielding&&!yieldSaid){yieldSaid=true;ports.say(readyYieldLineV1(refreshStage!));}else if(!yielding)yieldSaid=false;
   const herdStage=names[readyStaleIndexV1(stages,done,repo,recent,held)]!,herdKey=`${herdStage}:${digest}`,herdVerdict=ports.herd===undefined||ports.inflight?.()!=null?undefined:ports.herd(herdStage,digest,herdSince.has(herdKey)?now-herdSince.get(herdKey)!:0);
   if(herdVerdict?.action==="wait"){herdSince.set(herdKey,herdSince.get(herdKey)??now);const said=`${herdKey}:${herdVerdict.builder}`;if(!herdSaid.has(said)){herdSaid.add(said);ports.say(`stage ${herdStage} waits: ${herdVerdict.builder} builds it for this digest first and the fleet cache then serves its units (${herdVerdict.reason}) / Stufe ${herdStage} wartet: ${herdVerdict.builder} baut sie zuerst für diesen Digest und der Flotten-Cache liefert danach ihre Einheiten (${herdVerdict.reason})`);}}
   const replicaBacklog=ports.inflight?.()==null?ports.replicaBacklog?.()??null:null,replicaStall=replicaBacklog===null?null:ports.replicaStalled?.()??null;
   const settled=state.early!==undefined&&durable[state.early]===stages.find(stage=>stage.name===state.early)?.digest,drained=replicaBacklog===null;
   if(ports.inflight?.()==null&&(settled&&drained||state.earlyFailures!==undefined&&(settled||drained))){state={...state,earlyFailures:undefined,...settled&&drained?{early:undefined}:{}};ports.state.write(state);}
   const repair=readyEarlyRepairV1({stage:plan[foregroundIndex]?.name??"",probes:known,backlog:replicaBacklog,waiting:state.waiting,failures:state.earlyFailures??0,now});
   if(repair.waiting!==state.waiting){state={...state,waiting:repair.waiting};ports.state.write(state);}
   waitNow={failed:state.failure?.stage,files:replicaBacklog,untilMs:repair.untilMs};
   const key=`${plan[foregroundIndex]?.name}\0${stages[foregroundIndex]?.digest}`;
   if(key!==foregroundKey){foregroundKey=key;foregroundSince=undefined;}
   const foreground={installed:repo&&installedNow!==undefined,marker,readyMs:state.readyMs,now,installStage:plan[foregroundIndex]?.installsBinary===true||plan[foregroundIndex]?.backgroundInstallation===true,staleLauncher:state.failure?.code==="stale-launcher",inflight:ports.inflight?.()!=null,waiting:ports.foregroundBusy?.()===true,maximum:BUILD_HOST_CAPACITY_POLICY_V1.wait.agingMilliseconds};
   if(foregroundSince===undefined&&readyForegroundDeferV1({...foreground,startedMs:now}))foregroundSince=now;
   const deferForeground=foregroundSince!==undefined&&readyForegroundDeferV1({...foreground,startedMs:foregroundSince});
   const diskWarden=ports.diskWarden?.()??null,diskDeferred=readyBackgroundDiskDeferredV1({green:plan[foregroundIndex]?.greenSource===true,workspace:plan[foregroundIndex]?.name==="workspace",marker,repo,generation:installedNow!==undefined,prior:typeof state.readyMs==="number"&&state.readyMs>0,inflight:ports.inflight?.()!=null,mode:diskWarden?.mode??"",enabled:diskWarden?.enabled===true,level:diskWarden?.level??""});
   for(const row of stages)stageWatch.set(row.name,readyStageWatchV1(stageWatch.get(row.name),{digest:row.digest,doneDigest:durable[row.name],now}));
   const quietStage=stages[foregroundIndex]?.name,quietWatch=quietStage===undefined?undefined:stageWatch.get(quietStage),settleWait=ports.inflight?.()==null?readyStageQuietV1({watch:quietWatch,now}):0;
   if(settleWait>0){const said=`${quietStage}:${quietWatch!.digest}`;if(quietSaid!==said){quietSaid=said;ports.say(readyStageQuietLineV1(quietStage!,quietWatch!,now));}}else quietSaid="";
   const decided=readyDecideV1({server:false,digest,stages,done,...recent===undefined?{}:{recent},marker:marker||degradedHeld,repo,human:ports.human(),yield:yielding,foregroundBusy:deferForeground,diskDeferred,planBusy:inflight===null&&ports.planBusy?.()===true,replicaBehind:inflight===null&&replicaBacklog!==null&&!repair.due,replicaStalled:replicaStall!==null,settleMilliseconds:launchWaitUntil===null?settleWait:Math.max(settleWait,launchWaitUntil-now),lease,inflight,memoryOk:admission.verdict!=="wait",failure:degradedHeld&&degradedNow!.blocked.includes(state.failure?.stage??"")?null:state.failure,tree:treeSeen,...herdVerdict===undefined?{}:{herd:herdVerdict.action},held,now});
   const healIndex=names.indexOf(GREEN_HEAL_POLICY_V1.command.stage),decision:ReadyDecisionV1=healClaim!==null&&(decided.action==="idle"||decided.code==="stage-held"&&decided.stageIndex>healIndex)&&healIndex>=0&&!held.includes(GREEN_HEAL_POLICY_V1.command.stage)&&[null,GREEN_HEAL_POLICY_V1.command.stage].includes(inflight)?{action:"run",stageIndex:healIndex,code:null,waitMilliseconds:0}:decided;
   if(decision!==decided)refreshStage=names[healIndex]!;
   if(decision.action==="wait"&&decision.code===null&&deferForeground){if(!foregroundSaid){foregroundSaid=true;ports.say("an older managed request is waiting; background installation is deferred / eine ältere verwaltete Anfrage wartet; die Hintergrundinstallation wird verschoben");}}else foregroundSaid=false;
   const base:Partial<ReadyStatusV1>={digest,attempts:readyStageAttemptsV1(state.failure,state.attempts,names[decision.stageIndex]),peakMegabytes:state.peakMegabytes,readyMs:state.readyMs,stageCount:names.length,exit:state.failure?.exit??null,tail:[...state.failure?.tail??[]],fault:state.failure?.fault??null,containment:lastContainment,consentBlocked:null};
   const full=state.failure===null?null:readyStoreFullV1(state.failure.tail),room=state.failure===null?null:readyHostRoomV1(state.failure.tail),failure=state.failure!==null&&readyFailureAppliesV1(state.failure,digest,names[readyStaleIndexV1(stages,done,repo,recent,held)]!,stages[readyStaleIndexV1(stages,done,repo,recent,held)]!.digest)?quota&&state.failure.code==="dependency-capacity"?readyRefusalV1("dependency-capacity",{path:quota.root,used:Math.ceil(quota.usedBytes/1048576),cap:Math.floor(quota.maximumPhysicalBytes/1048576)}):readyRefusalV1(state.failure.code,{stage:state.failure.stage,ending:readyEndingV1(state.failure.exit,state.failure.signal),path:full?.path??"-",errno:full?.errno??"-",available:room?.availableMegabytes??"-",floor:room?.floorMegabytes??"-",held:room?.heldMegabytes??"-",reason:room?.reason??"-",count:READY_TREE_POLICY_V1.stallRestartMaximum,seconds:Math.round(P.sourceTransientDebounceMilliseconds/1000),...state.failure.code==="provider-missing"&&state.provider!=null?{package:state.provider.package,range:state.provider.range,manifest:state.provider.manifest,repeats:state.provider.repeats,hours:Math.round(P.providerRefusalMilliseconds/3600000)}:{},...state.failure.code==="promotion-deferred"?{seconds:Math.round(READY_DEFERRED_POLICY_V1.retryMilliseconds/1000),minutes:Math.round(READY_DEFERRED_POLICY_V1.persistMilliseconds/60000)}:{},...readyPlanFieldsV1(state.failure.code,ports.plan,state.failure.tail)}):null;
   const stage=decision.stageIndex>=0?names[decision.stageIndex]!:null;
   if(decision.action==="idle"){for(const name of skipped){const key=`${name}:passed:${holds.find(row=>row.stage===name)!.code}`;if(!heldSaid.has(key)){heldSaid.add(key);const line=readyRefusalV1("stage-held",{stage:name,reason:holds.find(row=>row.stage===name)!});ports.say(`${line.en} / ${line.de}`);}}leave();lastContainment=null;status.update({...base,state:"ready",ready:true,stage:null,stageIndex:0,refusal:skipped.length===0?null:readyRefusalV1("stage-held",{stage:skipped.join(", "),reason:holds.find(row=>row.stage===skipped[0])!}),reason:fit?.verdict==="wait"||holds_&&Object.entries(state.stages).some(([name,row])=>name!==binaryName&&row.generation!==undefined&&row.invalidated!==true)?readyReasonV1("awaiting-release",binaryName!):null,containment:null,nextAttemptMs:null,exit:null,tail:[]});}
   else if(decision.action==="mark"){ports.marker.write();continue;}
   else if(decision.action==="observe"||decision.action==="wait"){
    leave();
    const refusal=decision.code===null?failure:readyRefusalV1(decision.code,{stage:stage??"-",available:memory.availableMegabytes??"?",needed:memory.floorMegabytes??P.memoryFloorMegabytes,reason:decision.code==="stage-held"?holds.find(row=>row.stage===stage)!:schema.definitions.MemoryGateReasons.const[memory.heldByWarden?"warden":(memory.needMegabytes??0)>0&&memory.availableMegabytes!==null&&memory.availableMegabytes>=(memory.floorMegabytes??P.memoryFloorMegabytes)-memory.needMegabytes!?"need":"floor"],events:replicaStall?.events??replicaBacklog??0,minutes:replicaStall?.minutes??0,partition:diskWarden?.volume?.partition??"-",free:Math.floor((diskWarden?.volume?.freeBytes??0)/1048576),lookahead:Math.ceil((diskWarden?.floor?.lookaheadBytes??0)/1048576)});
    status.update({...base,...decision.code==="replica-stalled"&&refusal!==null?{fault:refusal.en}:{},state:decision.action==="observe"?"observing":"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal,nextAttemptMs:decision.code==="stage-held"?ports.now()+decision.waitMilliseconds:decision.action==="wait"?launchWaitUntil:null});
    if(decision.code==="stage-held"&&refusal!==null){const key=`${stage}:${stages[decision.stageIndex]!.digest}:${holds.find(row=>row.stage===stage)!.code}`;if(!heldSaid.has(key)){heldSaid.add(key);ports.say(`${refusal.en} / ${refusal.de}`);}}
   }
   else if(decision.action==="backoff"){
    leave();
    status.update({...base,state:"backoff",ready:false,stage,stageIndex:decision.stageIndex+1,refusal:failure,nextAttemptMs:state.failure!.nextAttemptMs});
    const failed=state.failure!,key=JSON.stringify([failed.digest,failed.stage,failed.atMs,failed.attempts]);
    if((stage==="tools"||stage==="dependencies")&&failed.stage===stage&&failed.code==="stage-failed"&&Number.isSafeInteger(failed.exit)&&failed.exit!==0&&(failed.signal??null)===null&&ports.disk!==undefined&&ports.sweep!==undefined&&ports.inflight?.()==null&&backoffChecked.get(stage)!==key&&ports.now()-(inodeSweptAt.get(stage)??-Infinity)>=P.inodeSweepRetryMilliseconds){
     try{
      if(ports.inflight?.()==null&&!signal.aborted&&ports.draining?.()!==true){
       const valid=(short:ReadyDiskShortV1|null):short is ReadyDiskShortV1=>short?.resource==="inodes"&&typeof short.path==="string"&&isAbsolute(short.path)&&Number.isSafeInteger(short.available)&&short.available>=0&&Number.isSafeInteger(short.needed)&&short.needed>short.available,measured=ports.disk(stage);
       if(!valid(measured))backoffChecked.set(stage,key);
       else if(ports.lease.acquire()!=="other"){
        const leaseLost=new AbortController(),sweepSignal=AbortSignal.any([signal,leaseLost.signal]);renew=setInterval(()=>{if(!ports.lease.renew())leaseLost.abort(refuseBuildV1("failed","remote-execution.readiness-lease-lost"));},P.leaseRenewMilliseconds);renew.unref?.();const current=ports.state.read().failure,matching=current!==null&&current.digest===failed.digest&&current.stage===failed.stage&&current.attempts===failed.attempts&&current.atMs===failed.atMs&&current.code===failed.code&&current.exit===failed.exit&&(current.signal??null)===(failed.signal??null)&&current.nextAttemptMs===failed.nextAttemptMs&&ports.now()<current.nextAttemptMs;const short=matching?ports.disk(stage):null;
        if(matching)backoffChecked.set(stage,key);
        if(matching&&valid(short)&&ports.inflight?.()==null&&!signal.aborted&&ports.draining?.()!==true){
        inodeSweptAt.set(stage,ports.now());let sweeping=true;const beat=setInterval(()=>{if(sweeping&&!signal.aborted)try{ports.status.heartbeat?.();}catch{}},P.statusHeartbeatMilliseconds);beat.unref?.();
        try{await step(ports.sweep({stage,neededMegabytes:0,inodeTarget:{path:short.path,needed:short.needed,...short.device===undefined?{}:{device:short.device}},signal:sweepSignal,report:line=>{if(sweeping&&!sweepSignal.aborted)ports.say(line);}}));}
        catch(error){if(!signal.aborted)ports.say(`collecting inodes during ${stage} backoff failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Inodes während der Wartezeit von ${stage} sammeln fehlgeschlagen`);}
        finally{sweeping=false;clearInterval(beat);}
        }
       }
      }
     }catch(error){if(!signal.aborted)ports.say(`measuring ${stage} backoff inodes failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Inodes während der Wartezeit von ${stage} messen fehlgeschlagen`);}
     finally{leave();}
    }
   }
   else if(decision.action==="run"){
    const diskStage=plan[decision.stageIndex]!.name;
    const putOff=refreshStage===diskStage&&ports.inflight?.()!==diskStage?ports.disk?.(diskStage)??null:null;
    if(putOff?.resource==="space"){
     leave();
     const refusal=readyDiskRefusalV1(diskStage,putOff),said=`${diskStage}:${putOff.needed}`;
     status.update({...base,state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal,nextAttemptMs:ports.now()+P.memoryPollMilliseconds});
     if(putOffSaid!==said){putOffSaid=said;ports.say(`${refusal.en} / ${refusal.de}`);}
     await ports.sleep(P.memoryPollMilliseconds,signal);
     continue;
    }
    putOffSaid="";
    if(diskStage==="dependencies"&&quota&&state.failure&&ports.dependencyCapacity&&ports.inflight?.()==null){
     const observed=await step(ports.dependencyCapacity.read(signal));
     if(signal.aborted)break;
     if(!dependencyCapacityFitsV1(observed,state.failure.atMs,ports.now())){
      leave();
      const current=observed&&observed.atMs>state.failure.atMs&&observed.atMs<=ports.now()?observed:undefined;
      const refusal=readyRefusalV1("dependency-capacity",{path:quota.root,used:Math.ceil((current?.bytes??quota.usedBytes)/1048576),cap:Math.floor((current?.maximumPhysicalBytes??quota.maximumPhysicalBytes)/1048576)});
      status.update({...base,state:"waiting",ready:false,stage:diskStage,stageIndex:decision.stageIndex+1,refusal,nextAttemptMs:null});
      await ports.sleep(P.observePollMilliseconds,signal);
      continue;
     }
    }
    if(ports.heal!==undefined&&ports.inflight?.()!==diskStage){
     const parked=healUnfit.get(diskStage),free=ports.freeMegabytes?.()??null;
     if(parked!==undefined&&(free!==null&&free-parked.availableMegabytes>=P.unfitRecheckGrowthMegabytes||ports.now()-parked.atMs>=P.unfitRecheckMilliseconds)){healUnfit.delete(diskStage);unfitSaid.delete("heal:"+diskStage);healedAt.delete(diskStage);}
     if(!healUnfit.has(diskStage)&&ports.now()-(healedAt.get(diskStage)??-Infinity)>=P.healRetryMilliseconds){
      healedAt.set(diskStage,ports.now());leave();
      status.update({...base,state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal:null,reason:null,tail:[],nextAttemptMs:null});
      const beat=setInterval(()=>{if(!signal.aborted)try{ports.status.heartbeat?.();}catch{}},P.statusHeartbeatMilliseconds);beat.unref?.();
      try{
       const healed=await step(ports.heal({stage:diskStage,signal,report:line=>{if(signal.aborted)return;ports.say(line);const progress=formatLogLineV1(line,P.tailCharacters);if(progress!=="")try{status.update({tail:[progress]});}catch{}}}));
       if(signal.aborted)break;
              if(healed.unfit!==null)healUnfit.set(diskStage,{atMs:ports.now(),availableMegabytes:healed.unfit.availableMegabytes,short:Object.freeze({path:healed.unfit.path,resource:"space" as const,needed:healed.unfit.neededMegabytes,available:healed.unfit.availableMegabytes})});
      }catch(error){if(signal.aborted)break;ports.say(`repairing the storage for stage ${diskStage} failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Speicher für Stufe ${diskStage} reparieren fehlgeschlagen`);}
      finally{clearInterval(beat);}
     }
     const parkedNow=healUnfit.get(diskStage);
     if(parkedNow!==undefined){
      const refusal=readyDiskUnfitRefusalV1(diskStage,parkedNow.short,[]);
      status.update({...base,state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal,tail:[],nextAttemptMs:ports.now()+P.memoryPollMilliseconds});
      if(!unfitSaid.has("heal:"+diskStage)){unfitSaid.add("heal:"+diskStage);ports.say(`${refusal.en} / ${refusal.de}`);}
      await ports.sleep(P.memoryPollMilliseconds,signal);
      continue;
     }
    }
    let short=ports.inflight?.()===diskStage?null:ports.disk?.(diskStage)??null,remaining:readonly ReadyDiskConsumerV1[]|undefined;
    if(ports.inflight?.()!==diskStage)for(const row of ports.diskUnknown?.(diskStage)??[]){const key=`${diskStage}\0${row.path}\0${row.reason}`;if(!warnedUnmeasured.has(key)){warnedUnmeasured.add(key);const warning=readyDiskUnmeasuredV1(diskStage,row);ports.say(`${warning.en} / ${warning.de}`);}}
    if(short===null){unfit.delete(diskStage);unfitSaid.delete(diskStage);}
    else if(unfit.has(diskStage)&&readyUnfitRecheckDueV1(unfit.get(diskStage)!,short.available,ports.now())){unfit.delete(diskStage);unfitSaid.delete(diskStage);}
    if(short!==null&&short.resource==="space"&&ports.recover!==undefined&&!unfit.has(diskStage)){
     leave();
     status.update({...base,state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal:readyDiskCollectingV1(diskStage,short),tail:[],nextAttemptMs:null});
     let recovering=true;
     const heartbeat=setInterval(()=>{if(recovering&&!signal.aborted)try{ports.status.heartbeat?.();}catch{}},P.statusHeartbeatMilliseconds);
     heartbeat.unref?.();
     try{
      const outcome=await step(ports.recover({stage:diskStage,short,signal,report:line=>{
       if(!recovering||signal.aborted)return;
       ports.say(line);
       const progress=formatLogLineV1(line,P.tailCharacters);
       if(progress!=="")try{status.update({tail:[progress]});}catch{}
      }}));
      if(signal.aborted)break;
      if(outcome.fits)short=ports.disk?.(diskStage)??null;else{remaining=outcome.consumers;unfit.set(diskStage,Object.freeze({atMs:ports.now(),availableMegabytes:short.available,consumers:outcome.consumers}));}
     }catch(error){
      if(signal.aborted)break;
      remaining=[];ports.say(`collecting space for stage ${diskStage} failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Platz für Stufe ${diskStage} sammeln fehlgeschlagen`);
     }finally{recovering=false;clearInterval(heartbeat);}
    }
    if(short===null){inodeSweptAt.delete(diskStage);inodeProgress.delete(diskStage);}
    else if(short.resource==="inodes"&&ports.sweep!==undefined&&ports.now()-(inodeSweptAt.get(diskStage)??-Infinity)>=P.inodeSweepRetryMilliseconds){
     inodeSweptAt.set(diskStage,ports.now());leave();
     ports.say(`stage ${diskStage} lacks inodes in ${short.path} (${short.available} free, ${short.needed} needed): collecting build-owned caches until the inode floor is met / Stufe ${diskStage} hat zu wenige Inodes in ${short.path} (${short.available} frei, ${short.needed} nötig): Build-eigene Caches werden bis zur Inode-Untergrenze bereinigt`);
     status.update({...base,state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal:readyDiskCollectingV1(diskStage,short),tail:[],nextAttemptMs:null});
     let sweeping=true;const progressTail:string[]=[];inodeProgress.set(diskStage,{path:short.path,tail:progressTail});
     const beat=setInterval(()=>{if(sweeping&&!signal.aborted)try{ports.status.heartbeat?.();}catch{}},P.statusHeartbeatMilliseconds);
     beat.unref?.();
     try{await step(ports.sweep({stage:diskStage,neededMegabytes:0,inodeTarget:{path:short.path,needed:short.needed,...short.device===undefined?{}:{device:short.device}},signal,report:line=>{if(sweeping&&!signal.aborted){ports.say(line);const progress=formatLogLineV1(line,P.tailCharacters);if(progress!=="")try{progressTail.push(progress);if(progressTail.length>P.tailLines)progressTail.shift();status.update({tail:progressTail.slice()});}catch{}}}}));}
     catch(error){if(signal.aborted)break;ports.say(`collecting inodes for stage ${diskStage} failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Inodes für Stufe ${diskStage} sammeln fehlgeschlagen`);}
     finally{sweeping=false;clearInterval(beat);}
     short=ports.disk?.(diskStage)??null;
    }
    if(short!==null){
     leave();
     const marked=unfit.get(diskStage),refusal=marked!==undefined?readyDiskUnfitRefusalV1(diskStage,short,marked.consumers):readyDiskRefusalV1(diskStage,short,remaining);
     const inodeTail=short.resource==="inodes"?inodeProgress.get(diskStage):undefined;
     status.update({...base,...inodeTail?.path===short.path?{tail:inodeTail.tail.slice()}:{},state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal,nextAttemptMs:ports.now()+P.memoryPollMilliseconds});
     if(marked===undefined||!unfitSaid.has(diskStage)){if(marked!==undefined)unfitSaid.add(diskStage);ports.say(`${refusal.en} / ${refusal.de}`);}
     await ports.sleep(P.memoryPollMilliseconds,signal);
     continue;
    }
    {const blocked=ports.inflight?.()!=null||ports.consent===undefined?undefined:await step(ports.consent());
     if(blocked!==undefined){
      leave();
      const refusal=readyRefusalV1("consent-blocked",{stage:stage??"-",binary:blocked.binary,folder:blocked.folder,cause:blocked.cause==="denied"?{en:"refused with EPERM",de:"mit EPERM verweigert"}:{en:"no answer, a consent dialog waits",de:"keine Antwort, eine Zustimmungsabfrage wartet"},step:blocked.userStep}),key=`${blocked.binary}:${blocked.cause}:${blocked.step}`;
      status.update({...base,state:"waiting",ready:false,stage,stageIndex:decision.stageIndex+1,refusal,consentBlocked:blocked,tail:[],nextAttemptMs:ports.now()+P.consentRecheckMilliseconds});
      if(!consentSaid.has(key)){consentSaid.add(key);ports.say(`${blocked.en} / ${blocked.de}`);}
      await ports.sleep(P.consentRecheckMilliseconds,signal);
      continue;
     }
     consentSaid.clear();}
    if(ports.lease.acquire()==="other"){status.update({...base,state:"observing",ready:false,stage,stageIndex:decision.stageIndex+1,refusal:readyRefusalV1("lease-held",{holder:ports.lease.holder?.()?.pid??"?"}),nextAttemptMs:null});await ports.sleep(P.observePollMilliseconds,signal);continue;}
    renew??=setInterval(()=>{ports.lease.renew();},P.leaseRenewMilliseconds);renew.unref?.();
    let row=plan[decision.stageIndex]!,turn=decision.stageIndex;
    const jobs=admission.verdict==="degraded"?1:readyJobsV1({cores:ports.cores,availableMegabytes:memory.availableMegabytes,...memory.needMegabytes===undefined?{}:{needMegabytes:memory.needMegabytes},...memory.learnedNeedMegabytes===undefined?{}:{learnedNeedMegabytes:memory.learnedNeedMegabytes}});
    const requestedReason=stalledStage===row.name?readyReasonV1(stalledReason,row.name):state.failure!==null&&state.failure.stage===row.name?readyReasonV1("previous-failed",row.name):!repo?readyReasonV1("binary-missing",row.name):stored.stages[row.name]!==undefined?readyReasonV1("inputs-changed",row.name):readyReasonV1("first-run",row.name);
    const startTree=ports.tree?.()??null,inflightStage=ports.inflight?.();
    let physicalStage=inflightStage??row.name,adopted=inflightStage!==undefined;
    const healRun=healClaim!==null&&physicalStage===GREEN_HEAL_POLICY_V1.command.stage;
    const reason=adopted?readyReasonV1("adopted",physicalStage):requestedReason;
    status.update({...base,state:"running",ready:false,stage:physicalStage,stageIndex:names.indexOf(physicalStage)+1,exit:null,tail:[],refusal:null,reason,containment:null,fault:null,lastFailure:state.failure===null?null:{stage:state.failure.stage,atMs:state.failure.atMs,exit:state.failure.exit,code:state.failure.code,fault:state.failure.fault??null},nextAttemptMs:null});
    const announceStart=(name:string)=>ports.say(`stage ${name} starts with ${jobs} job(s) / Stufe ${name} startet mit ${jobs} Job(s)`);
    if(adopted)ports.say(`${reason.en} / ${reason.de}`);else announceStart(physicalStage);
    if(adopted&&ports.supersede?.(physicalStage)===true)ports.say(`stage ${physicalStage} in flight is cancelled: a newer green generation is installed instead of compiling / Stufe ${physicalStage} in Ausführung wird abgebrochen: stattdessen wird eine neuere grüne Generation installiert`);
    const onStage=(name:string,isAdopted:boolean)=>{
     if(name===physicalStage&&isAdopted===adopted)return;
     physicalStage=name;adopted=isAdopted;
     const why=isAdopted?readyReasonV1("adopted",name):requestedReason;
     status.update({stage:name,stageIndex:names.indexOf(name)+1,reason:why,tail:[]});
     if(isAdopted)ports.say(`${why.en} / ${why.de}`);else announceStart(name);
    };
    const early=repair.due&&row.name===plan[foregroundIndex]?.name?row.name:state.early===row.name?undefined:state.early;
    if(ports.inflight?.()==null&&(early!==state.early||state.waiting!==undefined)){state={...state,early,waiting:undefined};ports.state.write(state);}
    ports.busy?.(true);stalledStage=undefined;
    const implementationAtStart=ports.implementation?.();
    const carried=ports.inflight?.()!==undefined||ports.recorded?.()===true,freeBefore=carried?null:ports.freeMegabytes?.()??null,inodesBefore=carried?null:ports.freeInodes?.()??null,unitsBefore=carried?null:ports.units?.()??null;
    let result:ReadyRunResultV1,watching=true;
    const onActivity=()=>{if(watching&&!signal.aborted)ports.status.heartbeat?.();};
    try{result=await ports.run(row,{signal,jobs,lend:refreshStage!==null,heal:healRun,onStage,onActivity,onLine:line=>{status.update({tail:[cutCodePoints(line,P.tailCharacters)]});if(healRun)ports.greenHeal?.line(line);},...ports.mirror===undefined?{}:{mirror:(...args)=>ports.mirror!(...args)}});}
    finally{watching=false;ports.busy?.(false);}
    const healEnded=():void=>{if(healRun&&!result.detached&&!signal.aborted&&(result.stage??row.name)===GREEN_HEAL_POLICY_V1.command.stage)try{void ports.greenHeal?.ended(result);}catch{}};
    if(result.launchDeferred){
     leave();
     status.update({...base,state:"waiting",ready:false,stage:row.name,stageIndex:decision.stageIndex+1,refusal:null,reason:null,tail:[...result.tail],nextAttemptMs:null});
     if(!signal.aborted)await ports.sleep(P.observePollMilliseconds,signal);
     continue;
    }
    const other=result.stage!==undefined&&result.stage!==row.name&&!result.detached&&!signal.aborted?plan.findIndex(stage=>stage.name===result.stage):null;
    if(other!==null&&(other<0||readyCleanExitV1(result))){
      lastContainment=result.containment===undefined?null:readyContainmentStatusV1({stage:result.stage!,...result.containment});
      const {endedMs,endEvidence,digest}=result.physicalEnd??{endedMs:ports.now(),endEvidence:"observed" as const,digest:null},adopted=readyTerminalOutcomeV1(result);
      ports.timing?.({stage:result.stage!,startedMs:result.startedMs,endedMs,seconds:Math.max(0,Math.round((endedMs-result.startedMs)/1000)),
       exit:result.exit,signal:result.signal??null,outcome:adopted,...adopted==="ok"?{}:{cause:readyStageCauseOfRunV1(result,adopted,endedMs,[],ports.root)},endEvidence,peakMegabytes:result.peakMegabytes,growthMegabytes:null,...result.inodeGuard===undefined?{}:{inodeGuard:result.inodeGuard,growthInodes:result.inodeGuard.baseline.free-result.inodeGuard.free},attempts:null,digest,...readyTimingSenderV1(result),...timingWatchdogV1(result.watchdog)});
      healEnded();continue;
     }
    if(other!==null){turn=other;row=plan[other]!;}
     if(!result.detached&&!signal.aborted)lastContainment=result.containment===undefined?null:readyContainmentStatusV1({stage:row.name,...result.containment});
    const recordedAttempts=state.attempts;state={...state,attempts:readyStageAttemptsV1(state.failure,recordedAttempts,row.name)};
    const stays=(next:ReadyFailureV1|null,count:number):Pick<ReadyLocalStateV1,"failure"|"attempts">=>{const previous=state.failure;return other!==null&&previous!==null&&readyKeptFailureV1({previous,next,applies:readyFailureAppliesV1(previous,digest,previous.stage,stages.find(stage=>stage.name===previous.stage)?.digest),order:names,degradingCodes:READY_DEGRADED_POLICY_V1.codes})===previous?{failure:previous,attempts:recordedAttempts}:{failure:next,attempts:count};};
    const peak=Math.max(state.peakMegabytes??0,result.peakMegabytes??0)||state.peakMegabytes;
    const wrong=row.name==="dependencies"&&readyCleanExitV1(result)?ports.compiler?.()??null:null;
    const stalledOut=result.stalled&&!result.timedOut&&!result.cancelled&&!signal.aborted,outcome=readyTerminalOutcomeV1(result,readyCleanExitV1(result)&&!(row.name==="native"&&!ports.repoPresent())&&wrong===null);
    const endedAt=result.physicalEnd?.endedMs??ports.now(),cause=readyStageCauseOfRunV1(result,outcome,endedAt,wrong===null?[]:[wrong.en],ports.root),causeLine=readyStageCauseLineV1(cause);
    const starved=outcome!=="ok"&&!result.detached&&!result.spawnFailed&&result.codeChanged===undefined&&result.holderSilent===undefined&&result.wardenCancel===undefined&&result.diskGuard===undefined&&!result.cancelled&&readyPlanRefusalV1([...result.failure??[],...result.tail])===null&&readyStarvedV1({speculative:row.capacityPriority==="speculative",lines:[...result.failure??[],...result.tail],exit:result.exit,preemptions:result.preemptions??0,bound:result.starved===true,stopped:result.timedOut||result.stalled||readyExternallyStoppedV1({exit:result.exit,signal:result.signal,tail:result.tail,...result.failure===undefined?{}:{failure:result.failure}})});
     if(!result.detached&&!signal.aborted&&(outcome!=="ok"||result.attribution===undefined||result.attribution==="applied")){
      const physical=result.physicalEnd,endedMs=endedAt;
      ports.timing?.({stage:row.name,startedMs:result.startedMs,endedMs,seconds:Math.max(0,Math.round((endedMs-result.startedMs)/1000)),
       ...readyTimingUnitsV1(unitsBefore,ports.units?.()??null),exit:result.exit,outcome,peakMegabytes:result.peakMegabytes,growthMegabytes:freeBefore===null?null:((free:number|null)=>free===null?null:Math.max(0,freeBefore-free))(ports.freeMegabytes?.()??null),
       ...result.inodeGuard===undefined?{}:{inodeGuard:result.inodeGuard},growthInodes:result.inodeGuard!==undefined?result.inodeGuard.baseline.free-result.inodeGuard.free:inodesBefore===null?null:((free:number|null)=>free===null?null:Math.max(0,inodesBefore-free))(ports.freeInodes?.()??null),
       attempts:state.attempts+(outcome==="ok"||starved?0:1),digest:physical===undefined?stages[turn]!.digest.slice(0,12):physical.digest,
       ...physical===undefined?{}:{endEvidence:physical.endEvidence,signal:result.signal??null},...readyTimingSenderV1(result),...timingWatchdogV1(result.watchdog),...outcome==="ok"?{}:{cause}});
     }
    if(result.detached||signal.aborted){const latest=ports.state.read();ports.state.write({...latest,peakMegabytes:Math.max(latest.peakMegabytes??0,peak??0)||latest.peakMegabytes});break;}
    if(starved){
     leave();
     const at=ports.now(),failedTail=[...result.tail],starvation=readyStarvationV1(state.starvation,row.name,at),failure=readyStarvedFailureV1<ReadyFailureV1>({count:starvation.count,previous:state.failure,next:{digest,stage:row.name,stageDigest:stages[turn]!.digest,attempts:state.attempts,exit:result.exit,signal:result.signal??null,code:"host-starved",nextAttemptMs:at,atMs:at,tail:failedTail.slice(-P.tailLines),...startTree===null?{}:{tree:startTree}},degradingCodes:READY_DEGRADED_POLICY_V1.codes,unit:ports.jitter});
     ports.state.write({...state,starvation,...stays(failure,state.attempts),peakMegabytes:peak});
     ports.mirror?.(`${row.name}-starved`,readyFailureLogV1(result.failure??failedTail,[causeLine]));
     ports.mirror?.(row.name,readyFailureLogV1(result.failure??failedTail,[causeLine,readyFailureReasonLineV1(row.name,"host-starved",readyEndingV1(result.exit,result.signal))]));
     const fill=(text:string)=>text.replace("{stage}",row.name).replace("{preemptions}",String(result.preemptions??0)).replace("{seconds}",String(Math.round((failure.nextAttemptMs-at)/1000)));
     ports.say(`${fill(READY_STARVED_POLICY_V1.texts.starved.en)} / ${fill(READY_STARVED_POLICY_V1.texts.starved.de)}`);
     healEnded();
     continue;
    }
    if(!stalledOut)stalls.delete(row.name);
    const stallCount=stalledOut&&result.codeChanged===undefined?readyStallCountV1(stalls.get(row.name)??0,result.progressed===true):0,stallVerdict=stallCount>0?readyStallRestartV1({consecutive:stallCount}):undefined,stallExhausted=stallVerdict?.action==="fail";
    if(stalledOut&&!stallExhausted){
     const waitingStale=result.codeStaleWaiting===true,byCode=result.codeChanged!==undefined&&!waitingStale,stale=result.codeStale===true,silent=byCode?undefined:result.holderSilent,recorded=result.watchdog?.stepOverdue;
     const over=byCode||silent!==undefined?undefined:result.stepOverdue??(readyValidStepEvidenceV1(recorded)?{text:"recorded read / aufgezeichneter Lesevorgang",seconds:recorded.seconds,bound:recorded.bound,limit:recorded.limit,quiet:Math.round(recorded.quietMs/1000)}:undefined);
     const minutes=Math.round((waitingStale?READY_TREE_POLICY_V1.staleWaitingMilliseconds:stale?READY_TREE_POLICY_V1.staleStageMilliseconds:byCode?READY_TREE_POLICY_V1.holderWaitRestartMilliseconds:READY_TREE_POLICY_V1.stallStopMilliseconds)/60000),pause=stallVerdict?.waitMilliseconds??0;
     if(stallCount>0)stalls.set(row.name,stallCount);
     stalledStage=row.name;stalledReason=waitingStale?"code-stale-waiting":stale?"code-stale":byCode?"code-changed":silent!==undefined?"holder-silent":over!==undefined?"step-overdue":"stalled";
     ports.mirror?.(`${row.name}-stalled`,readyFailureLogV1(result.failure??result.tail,[causeLine]));
     if(waitingStale)ports.say(`stage ${row.name} runs older code than this supervisor and only waited for ${minutes} min, its process tree was stopped, it starts again at once with the current code and keeps what it finished / Stufe ${row.name} führt älteren Code aus als dieser Aufseher und wartete nur ${minutes} Min., ihr Prozessbaum wurde beendet, sie startet sofort neu mit dem aktuellen Code und behält alles Fertige`);
     else if(stale)ports.say(`stage ${row.name} had run for at least ${minutes} min when its code changed (${result.codeChanged}), its process tree was stopped, it starts again at once with the new code and keeps what it finished / Stufe ${row.name} lief mindestens ${minutes} Min., als sich ihr Code änderte (${result.codeChanged}), ihr Prozessbaum wurde beendet, sie startet sofort neu mit dem neuen Code und behält alles Fertige`);
     else if(byCode)ports.say(`stage ${row.name} waited ${minutes} min for a named holder while its code changed (${result.codeChanged}), its process tree was stopped, it starts again at once with the new code / Stufe ${row.name} wartete ${minutes} Min. auf einen benannten Halter, während sich ihr Code änderte (${result.codeChanged}), ihr Prozessbaum wurde beendet, sie startet sofort neu mit dem neuen Code`);
     else if(silent?.door!==undefined)ports.say(readyInstallDoorLineV1(silent.door.kind,{stage:row.name,waited:silent.door.waited,pid:silent.pid,command:silent.command,since:silent.door.since,silent:silent.seconds,seconds:Math.round(pause/1000),count:stallCount,maximum:READY_TREE_POLICY_V1.stallRestartMaximum}));
     else if(silent!==undefined)ports.say(`stage ${row.name} waited for process ${silent.pid} (${silent.command}) that holds the dependency store but has not renewed its registration for ${silent.seconds} s, it may be blocked; its process tree was stopped, the stage starts again in ${Math.round(pause/1000)} s / Stufe ${row.name} wartete auf Prozess ${silent.pid} (${silent.command}), der den Abhängigkeitsspeicher hält, aber seine Anmeldung seit ${silent.seconds} s nicht erneuert hat und womöglich blockiert ist; ihr Prozessbaum wurde beendet, sie startet in ${Math.round(pause/1000)} s neu`);
     else if(over!==undefined)ports.say(`stage ${row.name} ran the step "${over.text}" for ${over.seconds} s although it declares ${over.bound} s (overdue on this machine after ${over.limit} s) and nothing else moved for ${over.quiet} s; its process tree was stopped, the stage starts again with the current code in ${Math.round(pause/1000)} s (stop ${stallCount} of ${READY_TREE_POLICY_V1.stallRestartMaximum}) / Stufe ${row.name} führte den Schritt "${over.text}" seit ${over.seconds} s aus, obwohl er ${over.bound} s erklärt (auf dieser Maschine überfällig nach ${over.limit} s), und nichts anderes bewegte sich seit ${over.quiet} s; ihr Prozessbaum wurde beendet, die Stufe startet in ${Math.round(pause/1000)} s mit dem aktuellen Code neu (Stopp ${stallCount} von ${READY_TREE_POLICY_V1.stallRestartMaximum})`);
     else ports.say(`stage ${row.name} showed nothing new for ${minutes} min, its process tree was stopped, it starts again in ${Math.round(pause/1000)} s (stop ${stallCount} of ${READY_TREE_POLICY_V1.stallRestartMaximum}) / Stufe ${row.name} zeigte ${minutes} Min. nichts Neues, ihr Prozessbaum wurde beendet, sie startet in ${Math.round(pause/1000)} s neu (Stopp ${stallCount} von ${READY_TREE_POLICY_V1.stallRestartMaximum})`);
     status.update({...base,state:"waiting",ready:false,stage:row.name,stageIndex:turn+1,exit:result.exit,tail:[...result.tail],refusal:waitingStale?readyRefusalV1("stage-code-stale-waiting",{stage:row.name,minutes}):stale?readyRefusalV1("stage-code-stale",{stage:row.name,minutes,file:result.codeChanged!}):byCode?readyRefusalV1("stage-code-changed",{stage:row.name,minutes,file:result.codeChanged!}):silent!==undefined?readyRefusalV1("stage-holder-silent",{stage:row.name,minutes,pid:silent.pid,command:silent.command,silent:silent.seconds,seconds:Math.round(pause/1000),count:stallCount,maximum:READY_TREE_POLICY_V1.stallRestartMaximum}):over!==undefined?readyRefusalV1("stage-step-overdue",{stage:row.name,step:over.text,seconds:over.seconds,bound:over.bound,limit:over.limit,quiet:over.quiet,pause:Math.round(pause/1000),count:stallCount,maximum:READY_TREE_POLICY_V1.stallRestartMaximum}):readyRefusalV1("stage-stalled",{stage:row.name,minutes,seconds:Math.round(pause/1000),count:stallCount,maximum:READY_TREE_POLICY_V1.stallRestartMaximum}),containment:lastContainment,nextAttemptMs:pause>0?ports.now()+pause:null});
     leave();
     if(pause>0)await ports.sleep(pause,signal);
     continue;
    }
    if(stallExhausted)stalls.delete(row.name);
    if(state.starvation?.stage===row.name&&!result.cancelled&&result.wardenCancel===undefined&&(readyCleanExitV1(result)||!readyExternallyStoppedV1({exit:result.exit,signal:result.signal,tail:result.tail,...result.failure===undefined?{}:{failure:result.failure}}))){const {starvation:_ended,...rest}=state,{starvation:_saved,...kept}=ports.state.read();state=rest;ports.state.write(kept);}
    const binaryMissing=row.name==="native"&&result.exit===0&&!ports.repoPresent();
    if(readyCleanExitV1(result)&&!binaryMissing&&wrong===null){
      healEnded();
      if(result.attribution!==undefined)continue;
     const heldFailure=state.failure!==null&&state.failure.stage!==row.name&&readyFailureAppliesV1(state.failure,digest,state.failure.stage,stages.find(stage=>stage.name===state.failure!.stage)?.digest);
     const written:ReadyLocalStateV1={...state,stages:{...state.stages,[row.name]:{digest:stages[turn]!.digest,doneMs:ports.now(),...row.name===binaryName&&ports.generation?.()!==undefined?{generation:ports.generation()!}:{}}},failure:heldFailure?state.failure:null,...state.standing!=null&&readyDegradedBlockedV1(state.standing.stage).every(blocked=>blocked===row.name||done[blocked]===stages[names.indexOf(blocked)]!.digest)?{standing:null}:{},...row.name==="tools"?{provider:null}:{},attempts:heldFailure?recordedAttempts:0,peakMegabytes:peak};
     swept.delete(row.name);
     if(turn===names.length-1){ports.marker.write();written.readyMs=ports.now();}
     ports.state.write(written);
     if(ports.plan!==undefined)await step(offerPlanV1({stage:row.name,kind:row.kind,arguments:row.arguments,peakMegabytes:result.peakMegabytes,ceilingMegabytes:ports.plan.ceilingMegabytes,signal,...ports.plan.offer===undefined?{}:{offer:ports.plan.offer},say:line=>{if(!signal.aborted)ports.say(line);}}));
     continue;
    }
    const signerWait=wrong===null&&!result.cancelled&&!result.timedOut?readyGreenSignerDelayV1(row.greenSource===true,result.exit,[...result.failure??[],...result.tail]):0;
    if(signerWait>0){
     leave();
     ports.mirror?.(`${row.name}-failed`,readyFailureLogV1(result.failure??result.tail,[causeLine,readyFailureReasonLineV1(row.name,"stage-failed",readyEndingV1(result.exit,result.signal))]));
     const fill=(text:string)=>text.replace("{stage}",row.name).replace("{seconds}",String(Math.round(signerWait/1000)));
     ports.say(`${fill(P.greenSignerRefusal.texts.en)} / ${fill(P.greenSignerRefusal.texts.de)}`);
     await ports.sleep(signerWait,signal);
     continue;
    }
    const dependencyQuota=row.name==="dependencies"&&ports.dependencyCapacity!==undefined&&wrong===null&&result.exit!==null&&result.exit!==0&&result.signal==null&&!result.cancelled&&!result.timedOut&&!result.spawnFailed&&result.diskGuard===undefined&&result.wardenCancel===undefined?dependencyCapacityEvidenceV1([...result.failure??[],...result.tail],ports.dependencyCapacity.root):undefined;
    if(dependencyQuota===undefined&&wrong===null&&!result.cancelled&&!result.timedOut&&!swept.has(row.name)&&ports.sweep!==undefined&&readyNoSpaceV1(result.tail)){
     swept.add(row.name);leave();
     ports.mirror?.(`${row.name}-failed`,readyFailureLogV1(result.failure??result.tail,[causeLine,readyFailureReasonLineV1(row.name,"store-full",readyEndingV1(result.exit,result.signal))]));
     const neededMegabytes=readyDiskNeedV1(row.name,[]).megabytes;
     ports.say(`stage ${row.name} ran out of space: collecting every build-owned cache once, then retrying once / Stufe ${row.name} hat keinen Platz mehr: alle vom Build besessenen Caches werden einmal bereinigt, danach genau ein neuer Versuch`);
     status.update({...base,state:"waiting",ready:false,stage:row.name,stageIndex:turn+1,refusal:readyDiskCollectingV1(row.name,{path:readyStoreFullV1(result.tail)?.path??"-",resource:"space",needed:neededMegabytes,available:ports.freeMegabytes?.()??0}),tail:[],nextAttemptMs:null});
     try{await step(ports.sweep({stage:row.name,neededMegabytes,signal,report:line=>{if(!signal.aborted)ports.say(line);}}));}
     catch(error){if(signal.aborted)break;ports.say(`collecting space for stage ${row.name} failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Platz für Stufe ${row.name} sammeln fehlgeschlagen`);}
     continue;
    }
    const baseTail=wrong!==null?[wrong.en,wrong.de]:readyTailWithDiskCauseV1(result.tail,result.tail.some(line=>line.includes(P.sqliteOpenPattern))?ports.disk?.(row.name)??null:null),failedTail=baseTail;
    const torn=state.early===row.name&&!readyCleanExitV1(result)&&!result.timedOut&&!result.spawnFailed&&!result.cancelled&&result.diskGuard===undefined&&result.wardenCancel===undefined&&readyStoreFullV1(failedTail)===null;
    if(torn)state={...state,earlyFailures:(state.earlyFailures??0)+1};
    const fluxLines=[...result.failure??[],...failedTail],flux:ReadySourceInFluxV1|null=dependencyQuota===undefined&&wrong===null&&!result.timedOut&&!result.spawnFailed&&result.diskGuard===undefined&&!result.cancelled&&result.wardenCancel===undefined&&readyStoreFullV1(failedTail)===null?readySourceInFluxV1(fluxLines,ports.root??"",{ageOf:ports.fileAge??readyFluxAgeV1(ports.root??"",ports.now()),treeAgeMs:treeSeen===null?null:Math.max(0,ports.now()-treeSeen.changedMs)}):null;
    const deferred=dependencyQuota===undefined&&flux===null&&wrong===null&&!result.timedOut&&!result.spawnFailed&&result.diskGuard===undefined&&!result.cancelled&&result.wardenCancel===undefined&&readyStoreFullV1(failedTail)===null&&readyPromotionDeferredV1(result.exit,[...result.failure??[],...failedTail]);
    const attempts=flux!==null||torn||deferred?state.attempts:state.attempts+1,code:ReadyCodeV1=wrong!==null?"tooling-compiler":stallExhausted?"stage-stall-exhausted":result.timedOut?"stage-timeout":result.spawnFailed?"spawn-failed":result.diskGuard!==undefined?"disk-guard":result.cancelled?"interrupted":result.wardenCancel!==undefined?"memory-cancelled":dependencyQuota!==undefined?"dependency-capacity":readyStoreFullV1(failedTail)!==null?"store-full":readyHostRoomV1(failedTail)!==null?"host-room":readyCaseCapabilityRefusalV1([...result.failure??[],...failedTail,...result.fault===undefined?[]:[result.fault]])?"case-capability":flux!==null||torn?"source-in-flux":deferred?"promotion-deferred":readySourceTransientV1([...result.failure??[],...failedTail],ports.root??"")?"source-transient":readyExternallyStoppedV1({exit:result.exit,signal:result.signal,tail:failedTail,...result.failure===undefined?{}:{failure:result.failure}})?"interrupted":"stage-failed",at=ports.now();
    const wardenLines=result.wardenCancel===undefined?[]:(["en","de"] as const).map(language=>formatHostWardenCancelLineV1(language,result.wardenCancel!));
    const funding=code==="stage-failed"?readyPlanFundingOfV1(ports.plan,[...result.failure??[],...failedTail]):null;
    if(funding!==null&&funding.action!=="grant-wait")try{ports.plan?.want?.({neededMegabytes:funding.neededMegabytes,arguments:row.arguments});}catch{}
    const next:ReadyFailureV1={digest,stage:row.name,stageDigest:stages[turn]!.digest,attempts,exit:result.exit,signal:result.signal??null,code:funding?.code??(code==="stage-failed"&&readyStaleLauncherV1(row.name,[...result.failure??[],...failedTail])?"stale-launcher":code),nextAttemptMs:code==="promotion-deferred"?readyDeferredRetryV1(at):at+(code==="case-capability"?P.capabilityRetryMilliseconds:funding?.waitMilliseconds??readyBackoffV1(result.exit===P.retryExit||code==="memory-cancelled"||code==="disk-guard"||code==="interrupted"?1:attempts,ports.jitter)),atMs:at,tail:[...failedTail,...funding===null?[]:[readyPlanFundingLineV1(funding)],...wardenLines,...dependencyQuota===undefined||failedTail.includes(dependencyQuota.line)?[]:[dependencyQuota.line]].slice(-P.tailLines),...result.fault===undefined?{}:{fault:result.fault},...startTree===null?{}:{tree:startTree}};
    const evidence=[...result.failure??[],...failedTail],owned=code==="stage-failed"?readyBootstrapRefusalsV1(row.name,evidence):[],rerun=readyBootstrapRerunV1({stage:row.name,ids:owned,native:state.stages.native,sent:readyBootstrapSentV1({ids:owned,sent:bootstrapSent.get(digest),now:at})});
    const fault=code==="stage-failed"?readyProviderFaultV1(row.name,evidence):null,before=state.provider??null,repeats=readyProviderRepeatsV1({before,digest,fault}),refused=readyProviderRefusedV1(repeats);
    const refetch=!refused&&readyProviderRerunV1({stage:row.name,lacking:fault!==null,dependencies:state.stages.dependencies,sent:repeats>1}),settled:ReadyFailureV1=refused?{...next,code:"provider-missing",nextAttemptMs:at+P.providerRefusalMilliseconds}:next;
    const counted=readyRepeatedV1({previous:state.failure,...state.failure===null?{}:{previousSummary:readyStageCauseOfFailureV1(state.failure,ports.root).summary},next:settled,summary:cause.summary,startedMs:result.startedMs,watched:readyRepeatWatchV1([...evidence,...result.fault===undefined?[]:[result.fault]],ports.root??"",stampOf),...implementationAtStart===undefined?{}:{implementation:implementationAtStart},pausable:!torn&&!rerun&&!refetch&&result.exit!==P.retryExit}),retryAt=rerun||refetch?at+readyBackoffV1(1,ports.jitter):counted.nextAttemptMs;
    const provider:ReadyProviderFaultRecordV1|null=fault===null?before:{digest,package:fault.package,range:fault.range,manifest:fault.manifest,repeats};
    if(rerun||refetch){
     if(rerun)bootstrapSent.set(digest,{atMs:at,count:(bootstrapSent.get(digest)?.count??0)+1});
     const rest=readyInvalidateV1(state.stages,[...rerun?["native"]:[],...refetch?["dependencies"]:[]]);
     ports.state.write({...state,stages:rest,...stays({...counted,nextAttemptMs:retryAt},attempts),provider,peakMegabytes:peak});
     if(rerun)ports.say(`stage ${row.name} refused ${owned.join(", ")}, which only the stage native installs: native runs again before ${row.name} / Stufe ${row.name} hat ${owned.join(", ")} abgelehnt, das nur die Stufe native installiert: native läuft vor ${row.name} erneut`);
     if(refetch)ports.say(`stage ${row.name} found a package of a declared dependency edge missing in the dependency store: dependencies runs again before ${row.name} / Stufe ${row.name} fand ein Paket einer deklarierten Abhängigkeitskante im Abhängigkeitsspeicher fehlend: dependencies läuft vor ${row.name} erneut`);
    }
    else ports.state.write({...state,...stays(counted,attempts),provider,peakMegabytes:peak});
    healEnded();
    const verb=fit===undefined?null:readyFitUnknownVerbV1(evidence);
    if(verb!==null){const why=readyReasonV1("awaiting-release-verb",row.name,0,verb);status.update({reason:why});ports.say(`${why.en} / ${why.de}`);}
    if(readyFitFailureV1({holds:holds_,verdict:fit?.verdict??null,installing:row.name===binaryName,stale:readyStaleLauncherPatternsV1().some(pattern=>evidence.some(line=>line.includes(pattern))),unknownVerb:verb})==="wait"){
     ports.state.write({...state,stages:{...state.stages,[row.name]:{digest:stages[turn]!.digest,doneMs:at,...installedNow===undefined?{}:{generation:installedNow}}},...stays(null,0),provider,peakMegabytes:peak});
     awaitsRelease();
    }
    if(refused&&fault!==null)ports.say(`stage ${row.name} refused: package ${fault.package} (${fault.range}) declared by ${fault.manifest} is missing in the dependency store for the ${repeats}th time in a row; no further attempt before the inputs change or ${Math.round(P.providerRefusalMilliseconds/3600000)} h have passed / Stufe ${row.name} verweigert: Paket ${fault.package} (${fault.range}), deklariert von ${fault.manifest}, fehlt zum ${repeats}. Mal in Folge im Abhängigkeitsspeicher; kein weiterer Versuch, bevor sich die Eingaben ändern oder ${Math.round(P.providerRefusalMilliseconds/3600000)} h vergangen sind`);
    if(wrong!==null)await discardDependencies(digest,compilerWhy);
    if(refetch)await discardDependencies(digest,providerWhy);
    const mirrored=wrong!==null?next.tail:result.failure??next.tail,reported=[...result.fault===undefined?[]:[result.fault],...wrong!==null?next.tail:[...result.failure??[],...failedTail]];
    ports.mirror?.(`${row.name}-failed`,readyFailureLogV1(mirrored,[causeLine]));
    ports.mirror?.(row.name,readyFailureLogV1(mirrored,[causeLine,readyFailureReasonLineV1(row.name,code,readyEndingV1(result.exit,result.signal))]));
    const deferredKey=`${row.name}:${digest}`,known=deferredSinceMs.get(deferredKey),deferredSince=deferred?known!==undefined&&at-known.last<=3*READY_DEFERRED_POLICY_V1.retryMilliseconds?known.since:at:undefined;
    if(deferred)deferredSinceMs.set(deferredKey,{since:deferredSince!,last:at});else deferredSinceMs.delete(deferredKey);
    if(!deferred||readyDeferredPersistingV1(deferredSince!,at))try{ports.blocker?.({stage:row.name,state:flux!==null?"in-flux":deferred?"deferred":"failed",code:settled.code,attempts,exit:result.exit,cause,lines:reported,...flux===null?{}:{file:flux.file,errorCode:flux.code}});}catch{}
    if(flux!==null){const fill=(text:string)=>text.replace("{stage}",row.name).replace("{code}",flux.code).replace("{file}",flux.file).replace("{minutes}",String(Math.max(1,Math.round(flux.ageMs/60000)))).replace("{quiet}",String(Math.round(READY_FLUX_POLICY_V1.settleMilliseconds/1000)));ports.say(`${fill(READY_FLUX_POLICY_V1.texts.flux.en)} / ${fill(READY_FLUX_POLICY_V1.texts.flux.de)}${ports.generation?.()===undefined?"":` (generation ${ports.generation()})`}`);}
    if(deferred){const fill=(text:string)=>text.replace("{stage}",row.name).replace("{seconds}",String(Math.round(READY_DEFERRED_POLICY_V1.retryMilliseconds/1000)));ports.say(`${fill(READY_DEFERRED_POLICY_V1.texts.deferred.en)} / ${fill(READY_DEFERRED_POLICY_V1.texts.deferred.de)}`);}
    if(code==="dependency-capacity"&&dependencyQuota){
     const refusal=readyRefusalV1(code,{path:dependencyQuota.root,used:Math.ceil(dependencyQuota.usedBytes/1048576),cap:Math.floor(dependencyQuota.maximumPhysicalBytes/1048576)});
     ports.say(`${refusal.en} / ${refusal.de}`);
    }else ports.say(`stage ${row.name} failed (${code}, ${readyEndingV1(result.exit,result.signal).en}), next attempt in ${Math.round((retryAt-at)/1000)} s / Stufe ${row.name} fehlgeschlagen (${readyEndingV1(result.exit,result.signal).de}), nächster Versuch in ${Math.round((retryAt-at)/1000)} s`);
    if(counted.repeat?.dueMs!==undefined){const line=readyRepeatTextV1(counted);ports.say(`${line.en} / ${line.de}`);}
    leave();
    continue;
   }
   else leave();
   const retryWake=decision.action==="idle"&&degradedNow?.record.nextAttemptMs!=null?Math.max(0,degradedNow.record.nextAttemptMs-ports.now()):Infinity,remaining=Math.min(decision.action==="backoff"?decision.waitMilliseconds-Math.max(0,ports.now()-now):decision.waitMilliseconds,retryWake,paused()?P.idlePollMilliseconds:Infinity);
   if(decision.action==="backoff"&&remaining<=0)continue;
   if(decision.code==="stage-held"||decision.action==="idle"&&skipped.length>0){
    const sight=(answers:ReturnType<NonNullable<ReadyPortsV1["probes"]>>,finishedMs:number|undefined):string=>JSON.stringify([readyCarriedProbesV1({proof:proven(),own:answers,now:ports.now(),generation:ports.generation?.()}),finishedMs]);
    const until=ports.now()+remaining,seen=JSON.stringify(holds),sighted=hold===undefined?"":sight(own,round?.atMs);
    while(!signal.aborted&&ports.draining?.()!==true&&ports.now()<until&&JSON.stringify(ports.holds?.()??[])===seen&&(hold===undefined||sight(ports.probes?.(),ports.probeRound?.()?.atMs)===sighted)){await ports.sleep(Math.min(until-ports.now(),P.statusHeartbeatMilliseconds),signal);if(!signal.aborted&&ports.now()<until)ports.status.heartbeat?.();}
    continue;
   }
   await ports.sleep(Math.max(250,Math.min(remaining,P.idlePollMilliseconds)),signal);
  }
 }finally{leave();}
}

const isServer=(origin:string,group:string|undefined):boolean=>group!==undefined&&group!==""&&origin===`${group}${P.serverSuffix}`;
/** 🧭️ Whether the arguments of a stage are `repo tools setup all` with or without a known role. */
export const readyToolsStageArgumentsV1=(args:readonly string[]):boolean=>{try{parseToolsSetupAllV1(args);return true;}catch{return false;}};
/** 🎭️ The role a fleet machine plays for the tool stage: `server` for the group server, `worker` for every other origin of a group, none for a machine outside a group (a developer machine sets up every tool). */
export const readyToolsRoleV1=(origin:string,group:string|undefined):"server"|"worker"|undefined=>group===undefined||group===""?undefined:isServer(origin,group)?"server":"worker";

/** 🏷️ Whether this origin is the group server of its group, which is never set up by this service. */
export function readyIsServerV1(origin:string,group:string|undefined):boolean{return isServer(origin,group);}

function stagePathV1(environment:Readonly<Record<string,string|undefined>>,root:string,home:string):NodeJS.ProcessEnv{
 const windows=process.platform==="win32",entries=[...P.pathDirectories.map(entry=>join(home,...entry.split("/"))),...windows?P.systemPath.windows:P.systemPath.unix,...(environment.PATH??"").split(delimiter)].filter(Boolean);
 const env:NodeJS.ProcessEnv={...environment,PATH:[...new Set(entries)].join(delimiter),HOME:environment.HOME??home,SEMIO_WORKSPACE_ROOT:root,[P.languageEnvironment]:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],environment).language,[P.capacityPriorityEnvironment]:P.capacityPriority,[P.faultDetailEnvironment]:P.faultDetailEnabled};
 for(const name of P.droppedEnvironment)delete env[name];
 for(const name of Object.keys(env))if(P.droppedEnvironmentPrefixes.some(prefix=>name.startsWith(prefix)))delete env[name];
 if(!windows&&env.LC_ALL===undefined&&(env.LANG===undefined||!/utf-?8/iu.test(env.LANG)))env.LANG=P.locale[readyPlatformV1() as "macos"|"linux"];
 return env;
}

/** 🪄️ The environment a stage command of this machine runs in (the tool directories on the path, the checkout as workspace root, the language, no dropped variable): what the checkout test worker gives `repo test-file` so it runs under the same environment as the stages that made the machine Ready. */
export const readyStageEnvironmentV1=(environment:Readonly<Record<string,string|undefined>>,root:string,home:string):NodeJS.ProcessEnv=>stagePathV1(environment,root,home);

const launcherVerdictMemoV1=new Map<string,boolean>();

/** 🩺️ Whether the binary at `path` is a launcher as current as this checkout requires: its `--version` names a launcher version of at least `minimumLauncher`, so a bootstrap seed never qualifies. The verdict is kept per file identity (size and modification time).
 * @see ../../../../../🚀️launcher/🔖️current/🟦️.ts */
function currentLauncherBinaryV1(path:string,environment:Readonly<Record<string,string|undefined>>,probe:(program:string)=>string|undefined):boolean{
 const stat=statSync(path),key=`${path}\0${stat.size}\0${stat.mtimeMs}`,known=launcherVerdictMemoV1.get(key);
 if(known!==undefined)return known;
 const verdict=launcherVerdictV1(probe(path)??""),current=verdict.current&&!verdict.seed;
 launcherVerdictMemoV1.set(key,current);
 return current;
}

/** 🔎️ The `repo` binary of the account: the first of its tool directory and the launcher directory whose launcher is current for this checkout (on Windows the launcher lives in `%LOCALAPPDATA%\\semio\\launcher\\bin` and is linked into `~/.local/bin` only later), `undefined` when none is. A seed or older launcher in either directory loses to a current one, whatever the order of the directories. */
export function readyRepoBinaryV1(home:string,environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,probe:(program:string)=>string|undefined=program=>probeLauncherBinaryV1(program,environment)):string|undefined{
 const windows=platform==="win32",name=windows?P.repoNames.windows:P.repoNames.unix;
 const directories=[...(windows?P.repoDirectories.windows:P.repoDirectories.unix).map(entry=>join(home,...entry.split("/"))),...windows&&environment[P.launcherEnvironment]!==undefined?[join(environment[P.launcherEnvironment]!,"semio","launcher","bin")]:[]];
 return directories.map(directory=>join(directory,name)).filter(path=>existsSync(path)).find(path=>currentLauncherBinaryV1(path,environment,probe));
}

type ReadyStageCommandV1=Readonly<{command:string;args:readonly string[];env:NodeJS.ProcessEnv}>;
type ReadyStageLaunchV1=Readonly<{version:1;platform:ReadyPlatformV1;digest:string;recipe:string;prerequisites:readonly Readonly<{stage:string;digest:string;doneMs:number;completion?:string}>[]}>;
type ReadyStageCompletionV1=Readonly<{refresh?():Promise<void>;capture(stage:ReadyStageV1,recipe:string):ReadyStageLaunchV1|undefined;apply(flight:ReadyInflightV1,endedMs:number,result:ReadyRunResultV1):NonNullable<ReadyRunResultV1["attribution"]>}>;

/** 🧊️ Sends the required-only scope to the tools readiness command alone. */
export function readyToolWarmEnvironmentV1(stage:ReadyStageV1,environment:Readonly<Record<string,string|undefined>>):NodeJS.ProcessEnv{const policy=toolSetupSchema.definitions.WarmScope.const,env={...environment};delete env[policy.environment];delete env[processReadinessSchema.policy.environment];if(stage.name==="tools"&&stage.kind==="repo"&&readyToolsStageArgumentsV1(stage.arguments))env[policy.environment]=policy.required;if(stage.name==="workspace"&&stage.kind==="repo"&&stage.arguments[0]==="run-many")env[processReadinessSchema.policy.environment]=processReadinessSchema.policy.enabled;return env;}

/** 🟢️ The environment that makes every stage that runs the install (`greenSource`: the bootstrap stage `native` through its own `repo run repo-mcp:install`, and the stage `repo-mcp`) take the newest green generation of the fleet before it compiles anything, nothing for every other stage. A machine therefore compiles only when the fleet holds no receipt that matches the contract files of its checkout. The heal run of the green heal watcher (`heal`) carries the source `heal` instead: it compiles and publishes the generation of its claim.
 * @see ../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts */
export const readyStageSourceEnvironmentV1=(stage:Pick<ReadyStageV1,"greenSource">,heal:boolean=false):Record<string,string>=>{const green=greenSchema.definitions.Policy.const;return heal?{[green.sourceEnvironment]:green.sourceHeal}:stage.greenSource===true?{[green.sourceEnvironment]:green.sourceGreen}:{};};

/** 🌱️ The environment that makes the command of a `repo` stage run the newest settled tree (`promotion.stage` of the sealed policy), nothing for a bootstrap stage; the marker is no part of the recipe digest, so adopting it re-runs no stage.
 * @see ../../../🏛️sealed/🧬️schema/🔣️.json `promotion.stage` */
export const readyStagePromotionEnvironmentV1=(stage:Pick<ReadyStageV1,"kind">):Record<string,string>=>stage.kind==="repo"?{[sealedPolicy.promotion.stage.environment]:sealedPolicy.promotion.stage.value}:{};

/** 🧯️ The environment of a stage launch under the holds, read from the checkout at this launch: while the self-reinstall or the native stage is held for this machine, every `repo` the stage starts is told not to replace itself, whatever the environment of the loop says (the installed `repo` honours no other switch); while the native stage, which installs the toolchains, is held, no `rustup` a stage starts installs a missing one.
 * @see ./🧪️tests/✋️held-stages/🟦️.ts */
const readyStageBrakeV1=(root:string,environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>=>{const native=readyStageHoldsV1(root,["native"]).some(row=>row.state==="held"),braked=selfReinstallBrakeV1(native||buildHoldVerdictForRootV1(root,"self-reinstall").held,environment);return native?{...braked,RUSTUP_AUTO_INSTALL:"0"}:braked;};

/** 🧰️ The command, arguments and environment of one stage (a `repo` stage also carries the sealed promotion's stage marker, `promotion.stage`: its command runs the newest settled tree and falls back to the previous snapshot when that tree does not promote): a stage of kind `bootstrap` runs the bootstrap script in install-only mode (`REPO_BOOTSTRAP_INSTALL_ONLY=1`: toolchains, then the verified native `repo`, rebuilt from the checkout when the installed one cannot run, and nothing of the stages that follow), a `repo` stage runs the installed binary. Every stage gets the self-reinstall brake of the declared holds, read at this spawn (`selfReinstallBrakeForRootV1`): on a held fleet machine an installed `repo` that the checkout outgrew starts no background reinstall. @see ../../../✋️holds/🔣️holds.json */
export function readyStageCommandV1(stage:ReadyStageV1,root:string,home:string,environment:Readonly<Record<string,string|undefined>>,lend:boolean=false,heal:boolean=false):ReadyStageCommandV1|undefined{
 const env=readyToolWarmEnvironmentV1(stage,stagePathV1(environment,root,home)),windows=process.platform==="win32";
 delete env[snapshotProgressProtocolV1.environment];
 if(stage.name==="workspace"&&stage.kind==="repo")env[snapshotProgressProtocolV1.environment]=snapshotProgressProtocolV1.enabled;
 Object.assign(env,readyStageSourceEnvironmentV1(stage,heal));
 if(stage.capacityPriority!==undefined)env[P.capacityPriorityEnvironment]=stage.capacityPriority;
 else if(lend)env[P.capacityPriorityEnvironment]=RELEASE_YIELD_POLICY_V1.demand.lendPriority;
 if(stage.kind==="repo"){
  Object.assign(env,readyStagePromotionEnvironmentV1(stage));
  const command=readyRepoBinaryV1(home,environment);
  return command===undefined?undefined:{command,args:stage.arguments,env:readyStageBrakeV1(root,env)};
 }
 const script=join(root,...(windows?P.bootstrap.windows:P.bootstrap.unix));
 env.REPO_BOOTSTRAP_INSTALL_ONLY="1";
 return windows?{command:"powershell.exe",args:["-NoProfile","-ExecutionPolicy","Bypass","-File",script,...stage.arguments],env:readyStageBrakeV1(root,env)}:{command:"bash",args:[script,...stage.arguments],env:readyStageBrakeV1(root,env)};
}

/** 🧾️ The recipe digest of a stage launch: what it runs and in which environment, without the variables that only say how it is scheduled or who publishes its product (the capacity priority, the sealed stage marker, the snapshot progress switch, the install source, the self-reinstall and toolchain brakes of a held machine), so a heal run of a stage proves the same completion as its ordinary run. */
export function readyStageRecipeV1(stage:ReadyStageV1,launch:ReadyStageCommandV1):string{
 const braked=selfReinstallBrakeOwnedV1(launch.env),environment=Object.keys(launch.env).filter(name=>name!==P.capacityPriorityEnvironment&&name!==sealedPolicy.promotion.stage.environment&&name!==snapshotProgressProtocolV1.environment&&name!==greenSchema.definitions.Policy.const.sourceEnvironment&&name!=="RUSTUP_AUTO_INSTALL"&&!braked.includes(name)).sort().flatMap(name=>launch.env[name]===undefined?[]:[[name,launch.env[name]]]);
 return sha(JSON.stringify([1,stage.name,stage.kind,stage.arguments,stage.timeoutMilliseconds,stage.inputs,stage.bootstrapInput,process.execPath,launch.command,launch.args,environment]));
}

function sameReadyLaunchV1(left:ReadyStageLaunchV1,right:ReadyStageLaunchV1):boolean{
 return left.platform===right.platform&&left.digest===right.digest&&left.recipe===right.recipe&&left.prerequisites.length===right.prerequisites.length&&left.prerequisites.every((row,index)=>{
  const other=right.prerequisites[index]!;
  return row.stage===other.stage&&row.digest===other.digest&&row.doneMs===other.doneMs&&row.completion===other.completion;
 });
}

function writeReadyLocalRecordV1(file:string,value:unknown):void{
 mkdirSync(dirname(file),{recursive:true});
 const temporary=file+"."+process.pid+".tmp";
 try{writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,file);}
 catch(error){try{rmSync(temporary,{force:true});}catch{}throw error;}
}

/** 🧮️ The `units` of a timing row: what the stage run did with compile units (restored from this machine, restored from the fleet, compiled, stored, not shared), the growth of the unit counters between its start and its end; nothing when either reading is missing (an adopted run has no start reading), so a row never claims a count nobody measured.
 * @see ../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📊️counters/🟦️.ts */
export const readyTimingUnitsV1=(before:Readonly<Record<UnitCountKindV1,number>>|null,after:Readonly<Record<UnitCountKindV1,number>>|null):{units?:UnitLedgerV1}=>before===null||after===null?{}:{units:unitLedgerV1(before,after)};
const timingWatchdogV1=(watchdog:ReadyTimingWatchdogV1|undefined)=>watchdog===undefined?{}:{watchdog};
const readyTimingWatchdogV1=(lastActivity:ReadyOwnedActivityV1|undefined,evidence:ReadyStopEvidenceV1)=>timingWatchdogV1(lastActivity===undefined&&evidence.deadline===undefined&&evidence.stepOverdue===undefined?undefined:{...lastActivity===undefined?{}:{lastActivity},...evidence});
const readyTerminalOutcomeV1=(result:ReadyRunResultV1,ok=readyCleanExitV1(result)):ReadyTimingV1["outcome"]=>ok?"ok":result.timedOut?"stage-timeout":result.stalled&&!result.cancelled?"stalled":result.spawnFailed?"spawn-failed":result.cancelled||result.starved||result.wardenCancel!==undefined||readyExternallyStoppedV1(result)?"interrupted":"stage-failed";
const readyCleanExitV1=(result:ReadyRunResultV1):boolean=>result.exit===0&&result.signal==null&&!result.detached&&!result.timedOut&&!result.spawnFailed&&!result.cancelled&&!result.stalled;

const alive=(pid:number):boolean=>processPidExistsV1(pid);

/** 🧬️ Whether the process of a stage in flight is alive as that stage's process: its pid exists and the creation time of the process there is not another one than the stage was spawned with (a reused pid is another process and the stage is gone). */
const stageProcessAliveV1=(directory:string,row:Readonly<{stage:string;pid:number;startedMs:number}>,read:(pid:number)=>number|null=readyProcessStartSyncV1):boolean=>alive(row.pid)&&readyStageProcessVerdictV1(row,readyReadTreeV1(directory,row.stage)?.root,read(row.pid))=="same";

/** 🧾️ The record of the stage in flight, `<worktree>/.cache/f/ready/running.json`: which stage, which process group, when it started, where its exit file and log are. */
type ReadyWatchdogV1=Readonly<{
 toolsGrace?:ToolsCheckpoint|null;
 version:1;owner:string;peakMegabytes:number;progressAt:number;cpuSince?:number;stallAt:number;watchedAt:number;unwatchedMilliseconds:number;armedAt:number;progressKey:string|null;phase:ReadyPhaseV1;phaseAt:number;offset:number;
 seen:readonly string[];step:ReadyStepWatchCheckpointV1;holderSince:number|null;holderEvidence:string|null;
 graphCounter?:number;snapshotCompleted?:number;semantics:Readonly<Record<string,string|null>>;cpu:readonly (readonly [number,number])[];windows?:ReadyWindowsWatchdogSampleV1;lastActivity?:ReadyOwnedActivityV1;
}>;
type ReadyStageStopV1=Extract<ReadyKillReasonV1,"stall"|"overdue"|"restart"|"timeout"|"cancel"|"starved">;
export type ReadyInflightV1=Readonly<{inodeBaseline?:ReadyInodeBaselineV1;inodeGuard?:ReadyInodeGuardV1;stage:string;pid:number;startedMs:number;exitFile:string;log:string;supervisor?:number;code?:string;watchdog?:ReadyWatchdogV1;launch?:ReadyStageLaunchV1;stop?:ReadyStageStopV1;stopBy?:Readonly<{supervisor:number;reason:ReadyStageStopV1;atMs:number}>}>&ReadyStopEvidenceV1;

function readInflightV1(file:string):ReadyInflightV1|undefined{
 try{
  const fd=openSync(file,"r");
  try{
   const stat=fstatSync(fd);
   if(!stat.isFile()||stat.size>P.watchdogRecordBytes)return undefined;
   return JSON.parse(readFileSync(fd,"utf8")) as ReadyInflightV1;
  }finally{closeSync(fd);}
 }catch{return undefined;}
}

const readyPhysicalLaunchV1=(flight:ReadyInflightV1):ReadyStageLaunchV1|undefined=>flight.launch!==undefined&&!validateJsonSchemaSubset(schema.definitions.StageLaunch,flight.launch,schema).length?flight.launch:undefined;
const readyRecordedStageStopV1=(flight:ReadyInflightV1):ReadyStageStopV1|undefined=>flight.stop!==undefined&&schema.definitions.StageStop.enum.includes(flight.stop)&&readyPhysicalLaunchV1(flight)!==undefined?flight.stop:undefined;
const readyValidStepEvidenceV1=(step:ReadyStepOverdueEvidenceV1|undefined):step is ReadyStepOverdueEvidenceV1=>step!==undefined&&!validateJsonSchemaSubset(schema.definitions.StepOverdueEvidence,step,schema).length&&step.seconds>=step.limit&&step.limit>=step.bound;
const readyRecordedStopEvidenceV1=(flight:ReadyInflightV1,stop:ReadyStageStopV1|undefined):ReadyStopEvidenceV1=>{
 if(stop==="timeout"&&flight.deadline!==undefined&&schema.definitions.DeadlineStop.enum.includes(flight.deadline)){
  const denial=flight.toolsGraceDenial;
  return{deadline:flight.deadline,...flight.stage==="tools"&&flight.deadline==="hard-cap"&&denial!==undefined&&schema.definitions.ToolsGraceDenial.enum.includes(denial)?{toolsGraceDenial:denial}:{}};
 }
 if(stop==="overdue"&&readyValidStepEvidenceV1(flight.stepOverdue))return{stepOverdue:flight.stepOverdue};
 return{};
};
const readyStoppedForStallV1=(stop:ReadyStageStopV1|undefined):boolean=>stop==="stall"||stop==="overdue"||stop==="restart";

function readyPhysicalEndV1(flight:ReadyInflightV1,observedMs:number,exitMs?:number):NonNullable<ReadyRunResultV1["physicalEnd"]>{
 const ended=exitMs!==undefined&&exitMs>=flight.startedMs&&exitMs<=observedMs;
 const digest=readyPhysicalLaunchV1(flight)?.digest.slice(0,12)??null;
 return {endedMs:ended?exitMs:observedMs,endEvidence:ended?"exit-receipt":"observed",digest};
}

const watchdogOwnerV1=(inflight:ReadyInflightV1):string=>sha(JSON.stringify([inflight.stage,inflight.pid,inflight.startedMs]));

function restoredWatchdogV1(inflight:ReadyInflightV1,now:number,policy:typeof READY_TREE_POLICY_V1):ReadyWatchdogV1|undefined{
 const row=inflight.watchdog;
 if(row===undefined||validateJsonSchemaSubset(schema.definitions.Watchdog,row,schema).length||row.owner!==watchdogOwnerV1(inflight))return undefined;
 const times=[row.progressAt,row.stallAt,row.watchedAt,row.phaseAt,row.step.movedAt,row.holderSince];
 if(times.some(at=>at!==null&&(at<inflight.startedMs||at>now))||row.armedAt<inflight.startedMs||row.armedAt>now+2*P.samplerMilliseconds+P.pollMilliseconds||
  row.seen.length>policy.stallSeenMaximum||row.step.seen.length>policy.stallSeenMaximum)return undefined;
 if(row.toolsGrace!==undefined&&row.toolsGrace!==null&&!currentToolsCheckpoint(row.toolsGrace,inflight.startedMs,now)){const {toolsGrace:_invalid,...retained}=row;return retained;}
 return row;
}

/** 💾️ Writes a file in the store so a reader never sees half of it: a temporary file renamed over the target; where the rename is refused (Windows with an open reader, a network share) the text is written to the target directly and the temporary file is removed, so a mirror never goes stale and no `.tmp` is left. */
export function readyWriteStoreFileV1(file:string,text:string,rename:(from:string,to:string)=>void=renameSync):void{
 const temporary=`${file}.${process.pid}.tmp`;
 writeFileSync(temporary,text);
 try{rename(temporary,file);}catch{try{writeFileSync(file,text);}catch{}try{rmSync(temporary,{force:true});}catch{}}
}

let readyStoreTemporaryId=0;

/** 🗃️ Publishes the latest pending text for each file through a private temporary path. Timed-out operations still occupy a per-file slot until their I/O and cleanup settle. A timed-out rename loses its temporary file before the next publication can proceed. A direct fallback that has already started must settle before a newer record can be written. `flush` waits for the publication queue. The deadline runs on `setTimer`, by default a timer that does not keep the process alive.
 * @see ./🧪️tests/🗃️store-writer/🟦️.ts */
export function createReadyStoreWriterV1(input:Readonly<{rename?:(from:string,to:string)=>Promise<void>;write?:(file:string,text:string)=>Promise<void>;remove?:(file:string)=>Promise<void>;deadlineMilliseconds?:number;setTimer?:(run:()=>void,milliseconds:number)=>unknown;clearTimer?:(timer:unknown)=>void}>={}):ReadyStoreWriterV1{
 type Slot={text:string|undefined;running:boolean;inFlight:number;resume:(()=>void)|undefined};
 const rename=input.rename??renameFileV1,write=input.write??writeFile,remove=input.remove??((file:string)=>removeFileV1(file,{force:true})),deadline=input.deadlineMilliseconds??P.storeWriteDeadlineMilliseconds,setTimer=input.setTimer??((run:()=>void,milliseconds:number):unknown=>{const timer=setTimeout(run,milliseconds);timer.unref?.();return timer;}),clearTimer=input.clearTimer??((timer:unknown):void=>clearTimeout(timer as ReturnType<typeof setTimeout>)),slots=new Map<string,Slot>(),waiting:(()=>void)[]=[];
 let pending=0;
 const run=async(file:string,slot:Slot):Promise<void>=>{
  while(slot.text!==undefined){
   if(slot.inFlight>=P.storeWriteConcurrencyPerFile)await new Promise<void>(done=>{slot.resume=done;});
   const text=slot.text,temporary=`${file}.${process.pid}-${(++readyStoreTemporaryId).toString(16)}.tmp`;
   slot.text=undefined;
   slot.inFlight++;
   let expired=false,publishing=false,directWrite:Promise<void>|undefined;
   const attempt=(async():Promise<void>=>{
    try{
     await mkdir(dirname(file),{recursive:true});
     if(expired)return;
     await write(temporary,text);
     if(!expired){
      publishing=true;
      try{await rename(temporary,file);return;}
      catch{
       if(!expired){directWrite=write(file,text).catch(()=>undefined);await directWrite;}
      }
     }
    }catch{}
    try{await remove(temporary);}catch{}
   })().finally(()=>{
    slot.inFlight--;
    const resume=slot.resume;
    slot.resume=undefined;
    resume?.();
    if(!slot.running&&slot.inFlight===0)slots.delete(file);
   });
   let expire:unknown;
   const finished=await Promise.race([attempt.then(()=>true),new Promise<false>(done=>{expire=setTimer(()=>done(false),deadline);})]);
   clearTimer(expire);
   if(!finished){
    expired=true;
    if(!publishing)continue;
    await directWrite;
    try{await remove(temporary);}catch{await attempt;}
   }
  }
  slot.running=false;
  if(slot.inFlight===0)slots.delete(file);
  if(--pending===0)for(const done of waiting.splice(0))done();
 };
 return Object.freeze({
  write(file:string,text:string):void{
   const slot=slots.get(file)??{text:undefined,running:false,inFlight:0,resume:undefined};
   slot.text=text;
   if(slot.running)return;
   slots.set(file,slot);
   slot.running=true;
   pending++;
   void run(file,slot);
  },
  flush:()=>pending===0?Promise.resolve():new Promise<void>(done=>{waiting.push(done);}),
  pending:()=>pending,
 });
}
export type ReadyStoreWriterV1=Readonly<{write(file:string,text:string):void;flush():Promise<void>;pending():number}>;

/** 🪞️ Keeps the host warden alive and mirrors its state to the group store as `v1/origins/<origin>/memory.json` (schema `Mirror` of the warden: the state as written, or `{"version":1,"atMs":<now>,"absent":true}` when no fresh state exists), so the coordinator sees available memory, swap, level and interventions per worker without the scheduler. `tick` runs the cheap warden ensure, then writes at most every `memoryMirrorMilliseconds` and at once when the level or an intervention counter changed; it answers whether it wrote. `grants` and `waiters` are written beside it, each on its own: a failing one costs no other.
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json */
export function createReadyMemoryMirrorV1(input:Readonly<{store:string|undefined;origin:string;now?:()=>number;ensure?:()=>unknown;current?:(nowMs:number)=>HostWardenMirrorV1;write?:(file:string,text:string)=>void;writer?:ReadyStoreWriterV1;grants?:Readonly<{latest():PublishedGrantsV1|undefined;refresh():Promise<void>}>;waiters?:Readonly<{latest():PublishedWaitersV1|undefined;refresh():Promise<void>}>}>):Readonly<{tick():boolean}>{
 const now=input.now??Date.now,ensure=input.ensure??(()=>ensureHostWardenV1()),current=input.current??(at=>currentHostWardenMirrorV1(undefined,at)),write=input.write??(input.writer!==undefined?(file:string,text:string)=>{input.writer!.write(file,text);}:(file:string,text:string)=>{if(!storeGateV1.open(input.store))return;mkdirSync(dirname(file),{recursive:true});readyWriteStoreFileV1(file,text);});
 let lastKey:string|undefined,lastAt=-Infinity,grantsAt=-Infinity;
 return Object.freeze({tick():boolean{
  try{ensure();}catch{}
  if(input.store===undefined||input.store==="")return false;
  try{
   const at=now();
   if(at-grantsAt>=P.memoryMirrorMilliseconds){grantsAt=at;for(const source of[input.grants,input.waiters])void source?.refresh().catch(()=>undefined);}
   const record=current(at),key="absent"in record?"absent":`${record.level}|${record.counters.suspended}|${record.counters.resumed}|${record.counters.cancelled}`;
   if(key===lastKey&&at-lastAt<P.memoryMirrorMilliseconds)return false;
   write(join(input.store,"v1","origins",input.origin,P.memoryMirrorName),JSON.stringify(record));
   lastKey=key;lastAt=at;
   const grants=input.grants?.latest();
   if(grants!==undefined)try{write(join(input.store,"v1","origins",input.origin,PUBLISHED_GRANTS_FILE_V1),JSON.stringify(grants));}catch{}
   const waiters=input.waiters?.latest();
   if(waiters!==undefined)try{write(join(input.store,"v1","origins",input.origin,PUBLISHED_WAITERS_FILE_V1),JSON.stringify(waiters));}catch{}
   return true;
  }catch{return false;}
 }});
}

/** 🧾️ The schema names refusal and plan-guard lines whose diagnostic fields need the larger log tail budget. */
const longRefusalPatternsV1=P.longRefusalPatterns.map(pattern=>new RegExp(pattern,"u")),errorLinesV1=P.mirrorErrorPatterns.map(pattern=>new RegExp(pattern,"u"));

/** 📜️ The whole lines a stage wrote to its log since `offset` (at most the last four mebibytes of it; a half line stays for the next call), with the offset after them: the supervisor sees every line once, however much the stage prints between two looks, so a marker such as the first line of the tasks is never lost to the tail window. */
function logSinceV1(log:string,offset:number):Readonly<{lines:string[];offset:number}>{
 try{
  const size=statSync(log).size,from=size<offset?0:Math.max(offset,size-4194304);
  if(size<=from)return{lines:[],offset:Math.min(offset,size)};
  const buffer=Buffer.alloc(size-from),handle=openSync(log,"r");
  try{readSync(handle,buffer,0,buffer.length,from);}finally{closeSync(handle);}
  const end=buffer.lastIndexOf(10);
  if(end<0)return{lines:[],offset:from};
  return{lines:buffer.subarray(0,end).toString("utf8").split(/\r?\n/u),offset:from+end+1};
 }catch{return{lines:[],offset};}
}


const readyActivityResourceV1=new RegExp(schema.definitions.OwnedActivity.properties.resource.pattern,"u");
const readyActivityCounterV1=/^([A-Za-z-]+(?::[A-Za-z-]+)*):([1-9][0-9]{0,15})(?:\/[1-9][0-9]{0,3}:canonical:[0-9]{1,4}:changed:[0-9]{1,4})?$/u;

/** 📍️ Retains the latest productive counter from the bounded batch of complete stage log lines. */
function readyOwnedActivityV1(lines:readonly string[],last:ReadyOwnedActivityV1|undefined):ReadyOwnedActivityV1|undefined{
 for(const line of lines){
  if(line.length>P.refusalLineCharacters||!line.startsWith("[script] {"))continue;
  let row:{stage?:string;activity?:{resource?:string;mode?:string;elapsedMs?:number}}|null;
  try{row=JSON.parse(line.slice(9));}catch{continue;}
  if(row?.stage!=="running"||typeof row.activity?.resource!=="string"||(row.activity.mode!=="shared"&&row.activity.mode!=="exclusive")||
   typeof row.activity.elapsedMs!=="number"||!Number.isFinite(row.activity.elapsedMs)||row.activity.elapsedMs<0)continue;
  const matched=readyActivityCounterV1.exec(row.activity.resource);
  if(matched===null||!readyActivityResourceV1.test(matched[1]!))continue;
  const resource=matched[1]!,counter=Number(matched[2]);
  if(Number.isSafeInteger(counter)&&(last?.resource!==resource||counter>last.counter))last={resource,counter};
 }
 return last;
}

/** 🗂️ Recovers structured tool refusals from a failed stage using bounded buffers and complete lines. */
function toolFailureEvidenceV1(stage:string,log:string):string[]{
 if(stage!=="tools")return[];
 const lines=new Map<string,string>(),buffer=Buffer.alloc(P.failureEvidenceChunkBytes),decoder=new StringDecoder("utf8");
 let carry="",phase:string|undefined;
 try{
  const handle=openSync(log,"r");
  try{
   const size=fstatSync(handle).size;
   for(let position=0;position<size;){
    const bytes=readSync(handle,buffer,0,Math.min(size-position,buffer.length),position);
    if(bytes===0)break;
    position+=bytes;
    const current=(carry+decoder.write(buffer.subarray(0,bytes))).split(/\r?\n/u);
    carry=current.pop()!;
    if(carry.length>P.refusalLineCharacters)carry="\0";
    for(const line of current){
     phase=toolHookSafePhaseV1("tectonic","verify",line)??toolHookSafeParentPhaseV1(line)??phase;
     const row=readToolSetupRefusalLineV1(line);
     if(row===undefined)continue;
     if(lines.has(row.id)||lines.size<P.failureEvidenceLines)lines.set(row.id,line);
    }
   }
  }finally{closeSync(handle);}
 }catch{}
 return phase===undefined?[...lines.values()]:[...[...lines.values()].slice(0,Math.max(0,P.failureEvidenceLines-1)),phase];
}

/** 🧯️ The last `count` (the Nx summary policy bound by default) lines of the own output of every task that the Nx footer of the stage log names as failed, each under a bilingual header line (Nx hides nothing of a failed task, but a flood of progress rows pushes its text out of the failure window and out of `ready.json`'s tail, so it is cut from the whole window of the log and appended whole); empty when the log has no Nx footer or cannot be read. */
function failedTaskTailLinesV1(log:string,count?:number):string[]{
 try{
  const size=statSync(log).size,readFrom=Math.max(0,size-P.failureWindowBytes),buffer=Buffer.alloc(size-readFrom),handle=openSync(log,"r");
  let countRead:number;
  try{countRead=readSync(handle,buffer,0,buffer.length,readFrom);}finally{closeSync(handle);}
  return nxFailedTaskTailsV1(buffer.subarray(0,countRead).toString("utf8"),count).flatMap(row=>[`[nx] failed task ${row.task}, its last ${row.lines.length} output lines / Fehlgeschlagene Aufgabe ${row.task}, ihre letzten ${row.lines.length} Ausgabezeilen`,...row.lines]);
 }catch{return[];}
}

/** 🎯️ The first error or fault line of a stage log, whole: the first line of the highest-ranked `faultPatterns` entry that the failure window holds (`Internal error` before `[DATA] Fault detail` before any other error row), so the cause survives the stack frames and progress rows that follow it and `ready.json` can name it in `fault`; empty when the log names none.
 * @see ./🧪️tests/🎯️fault */
export function faultOfV1(log:string):Readonly<{fault?:string}>{
 try{
  const size=statSync(log).size,readFrom=Math.max(0,size-P.failureWindowBytes-1),buffer=Buffer.alloc(size-readFrom),handle=openSync(log,"r");
  let countRead:number;
  try{countRead=readSync(handle,buffer,0,buffer.length,readFrom);}finally{closeSync(handle);}
  return readyFaultLineV1(buffer.subarray(0,countRead).toString("utf8").split(/\r?\n/u));
 }catch{return{};}
}

/** 🎯️ The pure choice of `faultOfV1` over already split lines. */
export function readyFaultLineV1(lines:readonly string[]):Readonly<{fault?:string}>{
 for(const pattern of P.faultPatterns.map((source:string)=>new RegExp(source,"u"))){
  const line=lines.find(candidate=>pattern.test(candidate));
  if(line!==undefined)return{fault:cutCodePoints(line,P.refusalLineCharacters)};
 }
 return{};
}

/** 🧷️ The lines that tell why a stage failed (`errors` puts the first `mirrorErrorLines` error lines of the window, whole, and a count of the lines left out before the last ones, so that the cause stays visible when a flood of other lines follows it): the last `failureWindowBytes` of its log without the machine rows and the heartbeat sentences of `failureNoise` (a flood of them after the failure text, or before it, is no cover), the last `count` of them cut to `width`; a log that has nothing else keeps its own last lines. */
function failureLinesV1(log:string,count:number,width:number,evidence:readonly string[],errors:boolean=false):string[]{
 try{
  const size=statSync(log).size,readFrom=Math.max(0,size-P.failureWindowBytes-1),buffer=Buffer.alloc(size-readFrom),handle=openSync(log,"r");
  let countRead:number;
  try{countRead=readSync(handle,buffer,0,buffer.length,readFrom);}finally{closeSync(handle);}
  const input=buffer.subarray(0,countRead),boundary=size>P.failureWindowBytes?input.indexOf(10):-1;
  if(size>P.failureWindowBytes&&boundary<0)return [...evidence];
  const all=input.subarray(boundary+1).toString("utf8").split(/\r?\n/u).filter(line=>line!==""&&!evidence.includes(line)),noise=P.failureNoise.map(pattern=>new RegExp(pattern,"u")),quiet=all.filter(line=>!noise.some(expression=>expression.test(line)));
  const retained=quiet.length>0?quiet:all,keep=Math.max(0,count-evidence.length),earlier=retained.slice(0,Math.max(0,retained.length-keep));
  const first=errors?earlier.filter(line=>errorLinesV1.some(expression=>expression.test(line))).slice(0,P.mirrorErrorLines):[];
  const head=first.length===0?[]:[...first.map(line=>cutCodePoints(line,P.refusalLineCharacters)),`[...] ${earlier.length-first.length} earlier lines left out / ${earlier.length-first.length} frühere Zeilen ausgelassen`];
  return [...head,...retained.slice(Math.max(0,retained.length-keep+head.length)).map(line=>formatLogLineV1(line,width)),...evidence];
 }catch{return [...evidence];}
}

/** 💥️ The error line of a crash of the stage wrapper itself in the end of a stage log: a runtime crash banner (`Bun v…`, `Node.js v…`) preceded by an error line and a stack that names the wrapper, `null` without one. A wrapper that crashed is a fault of the wrapper code, never an outside SIGKILL or memory pressure. A pure function.
 * @see ./🏃️wrapper/💥️crash/🟦️.ts
 * @see ./🧪️tests/🪦️vanished */
export function readyWrapperCrashOfV1(lines:readonly string[]):string|null{
 const banner=lines.findLastIndex(line=>/^(?:Bun|Node\.js) v\d/u.test(line));
 if(banner<0)return null;
 const before=lines.slice(Math.max(0,banner-16),banner);
 const error=before.findLastIndex(line=>/^(?:[A-Za-z]*Error|AssertionError): /u.test(line));
 return error>=0&&before.slice(error).some(line=>line.includes("/🏃️wrapper/"))?before[error]!.slice(0,P.refusalLineCharacters):null;
}

/** 🪦️ The line that says a stage process vanished: no exit file, no signal; names the crash of the wrapper itself when the log ends in one (`readyWrapperCrashOfV1`), the stop this supervisor recorded before the grace kill (the cause), or says it sent none, so a SIGKILL from outside is told from the supervisor's own stop and from a fault of the wrapper. A pure function.
 * @see ./🧪️tests/🪦️vanished */
export const readyVanishedLineV1=(pid:number,lastSeenSeconds:number,stop:Readonly<{supervisor:number;reason:string}>|undefined,crash:string|null=null):string=>crash!==null?`the stage process ${pid} is gone: its wrapper crashed (${crash}) before it wrote an exit file, so the cause is a fault of the wrapper code, not an outside SIGKILL or memory pressure; it was last seen alive ${lastSeenSeconds} s ago / Der Stufenprozess ${pid} ist weg: sein Wrapper ist abgestürzt (${crash}), bevor er eine Exit-Datei schrieb, die Ursache ist also ein Fehler im Wrapper-Code, weder ein SIGKILL von außen noch Speicherdruck; zuletzt lebend gesehen vor ${lastSeenSeconds} s`:`the stage process ${pid} is gone: it left no exit file and no signal was recorded, so its wrapper was ended without a chance to write the end; ${stop===undefined?"this supervisor sent no signal, so it was a SIGKILL from a person or a program, the system under memory pressure, or a restart of the machine":`this supervisor (process ${stop.supervisor}) stopped its tree for the reason "${stop.reason}" and the wrapper died to the grace kill before it wrote the exit file, so the cause is that stop, not memory pressure`}; it was last seen alive ${lastSeenSeconds} s ago / Der Stufenprozess ${pid} ist weg: er hinterließ keine Exit-Datei und es wurde kein Signal festgehalten, sein Wrapper wurde also beendet, ohne das Ende schreiben zu können; ${stop===undefined?"dieser Aufseher sandte kein Signal, es war also ein SIGKILL einer Person oder eines Programms, das System unter Speicherdruck oder ein Neustart der Maschine":`dieser Aufseher (Prozess ${stop.supervisor}) hat seinen Baum aus dem Grund "${stop.reason}" angehalten und der Wrapper starb am Gnaden-Kill, bevor er die Exit-Datei schrieb, die Ursache ist also dieses Anhalten, kein Speicherdruck`}; zuletzt lebend gesehen vor ${lastSeenSeconds} s`;

/** 🪦️ The line that says the process table gave the stage pid another start time twice in a row: the recorded and the seen start, the tolerance and how long the table read took, so a slow table can be told from a reused pid. */
const changedLineV1=(pid:number,recordedMs:number,seenMs:number,firstMs:number,toleranceMs:number,tableMs:number):string=>`process ${pid} stands in the process table with a start time ${Math.round(Math.abs(seenMs-recordedMs)/1000)} s away from the recorded one (recorded ${new Date(recordedMs).toISOString()}, seen ${new Date(seenMs).toISOString()} and before ${new Date(firstMs).toISOString()}, tolerance ${Math.round(toleranceMs/1000)} s, the last table read took ${Math.round(tableMs/1000)} s) in two reads in a row, so it is judged another process that reused the pid and the stage is ended / Prozess ${pid} steht mit einer um ${Math.round(Math.abs(seenMs-recordedMs)/1000)} s abweichenden Startzeit in der Prozesstabelle (festgehalten ${new Date(recordedMs).toISOString()}, gesehen ${new Date(seenMs).toISOString()} und zuvor ${new Date(firstMs).toISOString()}, Toleranz ${Math.round(toleranceMs/1000)} s, das letzte Lesen der Tabelle dauerte ${Math.round(tableMs/1000)} s) in zwei Lesungen hintereinander, er gilt daher als anderer Prozess mit wiederverwendeter pid und die Stufe wird beendet`;

/** 🪦️ The line that names the signal that ended a stage process (the wrapper records it; a bare exit status cannot tell a kill from a failure). */
const exitSignalLineV1=(signal:string):string=>`the stage process was ended by signal ${signal} / Der Stufenprozess wurde durch das Signal ${signal} beendet`;

const formatLogLineV1=(line:string,width:number):string=>cutCodePoints(line,longRefusalPatternsV1.some(pattern=>pattern.test(line))?P.refusalLineCharacters:width);
const analysisTailV1=(log:string):string[]=>logTailV1(log,60,P.refusalLineCharacters);

/** 🪞️ The live mirror of a stage log: the last `mirrorLines` lines without the machine rows and heartbeat sentences of `failureNoise`, so a stage that waits for hours keeps its last real words in the mirror instead of a wall of `still running after N s`, followed by the newest raw line, which shows that the stage still lives. */
export function mirrorLinesV1(log:string):string[]{
 const last=logTailV1(log,1,P.mirrorLineCharacters)[0],full=failureLinesV1(log,P.mirrorLines,P.mirrorLineCharacters,[]);
 return last===undefined||full.at(-1)===last?full:[...failureLinesV1(log,P.mirrorLines-1,P.mirrorLineCharacters,[]),last];
}

function logTailV1(log:string,count:number=P.tailLines,width:number=P.tailCharacters):string[]{
 try{
  const handle=openSync(log,"r");
  try{
   const size=fstatSync(handle).size,start=Math.max(0,size-P.tailBytes-1),buffer=Buffer.alloc(size-start);
   const input=buffer.subarray(0,readSync(handle,buffer,0,buffer.length,start)),clipped=size>P.tailBytes,boundary=clipped?input.indexOf(10):-1;
   if(clipped&&boundary<0)return[];
   return input.subarray(boundary+1).toString("utf8").split(/\r?\n/u).filter(line=>line!=="").slice(-count).map(line=>formatLogLineV1(line,width));
  }finally{closeSync(handle);}
 }catch{return[];}
}

/** 🧹️ What a stage runner needs to find the orphans of earlier tries: the lease registry folder of the user, the windows of this worker's stopped tries and the working window of a person. */
export type ReadyOrphanPortsV1=Readonly<{registryRoot:string;windows():readonly ReadyWindowV1[];human():ReadyPersonV1|null}>;

/** 🧬️ The digest of the code this supervisor runs: the sha256 over every source and schema file below this module directory (tests excluded, sorted by path), read once per process. A stage records it at its start (`code` of its in-flight record); a stage whose record differs, or carries none while another supervisor adopted it, runs older code than the supervisor that watches it. */
let moduleCodeV1:string|undefined;
export function readyModuleCodeV1():string{return moduleCodeV1??=readyModuleCodeNowV1();}

/** 🧬️ The digest of the code below this module directory as the tree holds it now (not cached): the supervisor compares it with `readyModuleCodeV1`, the digest it started with, between two stages. */
export function readyModuleCodeNowV1():string{
 const hash=createHash("sha256"),walk=(directory:string,prefix:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true}).sort((left,right)=>left.name<right.name?-1:1)){if(entry.name==="🧪️tests")continue;const path=prefix+entry.name;if(entry.isDirectory())walk(join(directory,entry.name),path+"/");else if(/\.(?:ts|json|mjs)$/u.test(entry.name))try{const data=readFileSync(join(directory,entry.name));hash.update(`${path}\0${data.length}\0`);hash.update(data);}catch{}}};
 try{walk(import.meta.dir,"");}catch{}
 return hash.digest("hex").slice(0,12);
}

type ReadyStageInputV1=Readonly<{lend?:boolean;heal?:boolean;door?:string;origin?:string;code?:string;completion?:ReadyStageCompletionV1;root:string;environment:Readonly<Record<string,string|undefined>>;stage:ReadyStageV1;signal:AbortSignal;jobs:number;home?:string;onLine(line:string):void;onStage?(stage:string,adopted:boolean):void;onActivity?():void;mirror?:ReadyLogMirrorV1;facts?:(path:string)=>ReadyFilesystemFactsV1|null;tree?:typeof READY_TREE_POLICY_V1;orphans?:ReadyOrphanPortsV1;containment?:typeof READY_CONTAINMENT_POLICY_V1;speed?:number;table?:(root:number)=>Promise<string|null>;now?:()=>number}>;
const readyInodeDeviceV1=(path:string):string|undefined=>{if(process.platform==="win32")return undefined;try{return String(statSync(path,{bigint:true}).dev);}catch{return undefined;}};
const readyInodeBaselineV1=(origin:string|undefined,stage:string,digest:string,root:string,facts?:ReadyStageInputV1["facts"]):ReadyInodeBaselineV1|undefined=>{
 const path=machinePathV1(root,".cache"),device=readyInodeDeviceV1(path),row=(facts??readyFilesystemFactsV1)(path);
 if(origin===undefined||device===undefined||row===null||!Number.isSafeInteger(row.freeInodes)||!Number.isSafeInteger(row.totalInodes)||row.freeInodes!<0||row.totalInodes!<=0||row.freeInodes!>row.totalInodes!)return undefined;
 const baseline={origin,stage,digest,device,total:row.totalInodes!,free:row.freeInodes!};return validateJsonSchemaSubset(schema.definitions.InodeBaseline,baseline,schema).length?undefined:baseline;
};
const readyInodeGuardMatchesV1=(guard:ReadyInodeGuardV1,flight:ReadyInflightV1,origin:string|undefined,root:string,facts?:ReadyStageInputV1["facts"]):boolean=>{
 const launch=readyPhysicalLaunchV1(flight),current=launch===undefined?undefined:readyInodeBaselineV1(origin,flight.stage,launch.digest,root,facts),b=guard.baseline;
 return current!==undefined&&!validateJsonSchemaSubset(schema.definitions.InodeGuard,guard,schema).length&&b.origin===current.origin&&b.stage===current.stage&&b.digest===current.digest&&b.device===current.device&&b.total===current.total&&b.free<=b.total&&guard.free<guard.floor&&guard.free<b.free&&guard.floor<=b.total;
};
const readyInodeGuardWitnessV1=(flight:ReadyInflightV1,origin:string|undefined,root:string,facts:ReadyStageInputV1["facts"],hit:ReadyDiskGuardHitV1):ReadyInodeGuardV1|undefined=>{
 if(hit.resource!=="inodes"||flight.inodeBaseline===undefined)return undefined;const guard={baseline:flight.inodeBaseline,free:hit.available,floor:hit.floor};return readyInodeGuardMatchesV1(guard,flight,origin,root,facts)?guard:undefined;
};

type ReadyStageObserverV1=Pick<ReadyStageInputV1,"onLine"|"mirror"|"onStage"|"onActivity">;
type ReadyStageWatchV1={stage:string;stop:AbortController;observers:Set<ReadyStageObserverV1>;result:Promise<ReadyRunResultV1>;line?:string;physical?:Readonly<{stage:string;adopted:boolean}>;snapshot?:()=>ReadyRunResultV1};
const readyStageWatchesV1=new Map<string,ReadyStageWatchV1>();
const detachedReadyStageV1=(startedMs:number=Date.now(),tail:readonly string[]=[],peakMegabytes:number|null=null):ReadyRunResultV1=>({exit:null,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:true,startedMs,peakMegabytes,tail});
const sameReadyFlightV1=(left:ReadyInflightV1|undefined,right:ReadyInflightV1):boolean=>left?.stage===right.stage&&left.pid===right.pid&&left.startedMs===right.startedMs&&left.exitFile===right.exitFile;

function followReadyStageV1(watch:ReadyStageWatchV1,input:ReadyStageInputV1):Promise<ReadyRunResultV1>{
 const observer={onLine:input.onLine,mirror:input.mirror,onStage:input.onStage,onActivity:input.onActivity};
 return new Promise((finish,fail)=>{
  const leave=()=>{input.signal.removeEventListener("abort",detach);return watch.observers.delete(observer);};
  const detach=()=>{
   if(!leave())return;
   const result=watch.snapshot?.()??detachedReadyStageV1();
   if(watch.observers.size===0)watch.stop.abort();
   finish(result);
  };
  watch.observers.add(observer);
  input.signal.addEventListener("abort",detach,{once:true});
  void watch.result.then(result=>{if(leave())finish(result);},error=>{if(leave())fail(error);});
  if(input.signal.aborted)detach();
  else if(!watch.stop.signal.aborted){if(watch.physical)observer.onStage?.(watch.physical.stage,watch.physical.adopted);if(watch.line!==undefined)observer.onLine(watch.line);}
 });
}

/** 🏃️ Runs one stage, or adopts the one already in flight, as a process of its own that outlives this one: a detached wrapper (`./🏃️wrapper/🟦️.ts`) starts `bash <bootstrap> setup` with `SKIP_REPO_BOOTSTRAP=1` (PowerShell with `-SkipRepoBootstrap` on Windows) or the `repo` binary of the account, with the account's tool directories on PATH, the language of the machine, the fleet variables and no cache override, `CARGO_BUILD_JOBS` and `MAKEFLAGS` bounded by `jobs`, its output in `.cache/f/ready/<stage>.log` (the file descriptor belongs to the stage, so no supervisor restart loses a line; the log of the try before stays as `<stage>.previous.log`, and a failure is mirrored with its provenance and without the machine rows, see `failureLinesV1`); the record `running.json` lets a restarted runner (the agent restarts for new code every few minutes, and a stage takes longer) wait for the same process instead of killing it. The runner polls for the exit file, the resident size of the process tree (the peak), the last output lines, the timeout and the cancel request (a file `.cache/f/ready/cancel`, which ends the whole process group: SIGTERM, SIGKILL after the grace). Aborting `signal` only stops waiting (`detached: true`), the stage goes on. */
export async function runReadyStageV1(input:ReadyStageInputV1):Promise<ReadyRunResultV1>{
 if(input.signal.aborted)return detachedReadyStageV1();
 const directory=machinePathV1(input.root,...P.directory);
 mkdirSync(directory,{recursive:true});
 const key=realpathSync(directory);
 while(!input.signal.aborted){
  let watch=readyStageWatchesV1.get(key);
  if(watch===undefined){
   const stop=new AbortController(),observers=new Set<ReadyStageObserverV1>();
   const line=(text:string):void=>{owned.line=text;for(const observer of observers)observer.onLine(text);};
   const mirror:ReadyLogMirrorV1=(...args)=>{for(const observer of observers)observer.mirror?.(...args);};
   const onStage=(stage:string,adopted:boolean)=>{delete owned.line;owned.physical={stage,adopted};for(const observer of observers)observer.onStage?.(stage,adopted);};
   const onActivity=()=>{for(const observer of observers)observer.onActivity?.();};
   const owned:ReadyStageWatchV1={stage:input.stage.name,stop,observers,result:Promise.resolve().then(()=>runOwnedReadyStageV1({...input,signal:stop.signal,onLine:line,mirror,onStage,onActivity},directory,owned)).finally(()=>{if(readyStageWatchesV1.get(key)===owned)readyStageWatchesV1.delete(key);})};
   readyStageWatchesV1.set(key,watch=owned);
  }
  const result=await followReadyStageV1(watch,input);
  if(input.signal.aborted||result.launchDeferred)return result;
  if(!result.detached&&input.completion!==undefined)return {...result,stage:watch.stage,...readyCleanExitV1(result)&&result.attribution===undefined?{attribution:"unproven"}:{}};
  if(!result.detached&&watch.stage===input.stage.name)return result;
 }
 return detachedReadyStageV1();
}

async function runOwnedReadyStageV1(input:ReadyStageInputV1,directory:string,watch:ReadyStageWatchV1):Promise<ReadyRunResultV1>{
 const clock=input.now??Date.now;
 if(input.signal.aborted)return detachedReadyStageV1();
 const speed=input.speed??localMachineSpeedFactorV1(input.environment);
 const windows=process.platform==="win32",home=input.home??homedir(),inflightFile=join(directory,P.inflightName),cancelFile=join(directory,P.cancelName);
 const failed=(line:string,spawnFailed:boolean):ReadyRunResultV1=>({exit:null,timedOut:false,spawnFailed,cancelled:false,stalled:false,detached:false,startedMs:clock(),peakMegabytes:null,tail:[line]});
 const contain=input.containment??READY_CONTAINMENT_POLICY_V1,lines:string[]=[],say=(line:string):void=>{lines.push(line);input.onLine(line);},earlier={reaped:[] as ReadyReapedV1[],survivors:[] as ReadyKnownV1[]};
 const ownerOf=(stage:string,startedMs:number):string=>readyOwnerTokenV1(input.root,stage,startedMs);
 const spare=(table:readonly ReadyProcessV1[]):ReadonlySet<number>=>input.orphans===undefined?new Set<number>():readySharedPidsV1(readyRegistryEntriesV1(input.orphans.registryRoot,contain),table,contain);
 const sweepRosters=async():Promise<void>=>{const swept=await readySweepRostersV1({directory,say,policy:contain,owner:ownerOf,spare});earlier.reaped.push(...swept.reaped);earlier.survivors.push(...swept.survivors);};
 const reapRegistry=async(stage:Readonly<{root:ReadyKnownV1;known:readonly ReadyKnownV1[]}>|null,kind:"registry"|"holder",stageName=input.stage.name):Promise<ReadyContainmentResultV1>=>input.orphans===undefined?{reaped:[],survivors:[]}:readyReapOrphansV1({registryRoot:input.orphans.registryRoot,root:input.root,windows:input.orphans.windows(),human:input.orphans.human(),stage,stageName,kind,directory,spare,say,policy:contain,explain:lines=>input.mirror?.(`${stageName}-containment`,lines)});
 let record=readInflightV1(inflightFile);
 if(record!==undefined)watch.stage=record.stage;
 if(record!==undefined&&!stageProcessAliveV1(directory,record)&&!existsSync(record.exitFile)){
  const physicalEnd=readyPhysicalEndV1(record,clock());
  input.mirror?.(record.stage,mirrorLinesV1(record.log),ownerOf(record.stage,record.startedMs));
  let stop:ReadyStageStopV1|undefined,evidenceAtStop:ReadyStopEvidenceV1={};
  if(sameReadyFlightV1(readInflightV1(inflightFile),record)){
   await sweepRosters();
   const held=readInflightV1(inflightFile);
   if(held!==undefined&&sameReadyFlightV1(held,record)){
    stop=readyRecordedStageStopV1(held);
    evidenceAtStop=readyRecordedStopEvidenceV1(held,stop);
    rmSync(inflightFile,{force:true});
   }
  }
  const failure=failed("the process of the stage vanished without an exit status / der Prozess der Stufe verschwand ohne Exit-Status",false);
  const observed=restoredWatchdogV1(record,clock(),input.tree??readyScaledTreePolicyV1(speed));
  const evidence=toolFailureEvidenceV1(record.stage,record.log);
  return {...failure,...readyTimingWatchdogV1(observed?.lastActivity,evidenceAtStop),timedOut:stop==="timeout",cancelled:stop==="cancel",stalled:readyStoppedForStallV1(stop),...stop==="starved"?{starved:true as const}:{},startedMs:record.startedMs,physicalEnd,peakMegabytes:observed?.peakMegabytes||null,tail:[...failureLinesV1(record.log,P.tailLines-failure.tail.length,P.tailCharacters,evidence),...failure.tail],...faultOfV1(record.log),failure:[...failureLinesV1(record.log,P.mirrorLines-P.mirrorClosingLines-failure.tail.length,P.mirrorLineCharacters,evidence),...failure.tail],containment:{reaped:earlier.reaped,survivors:earlier.survivors}};
 }
 if(record===undefined){await sweepRosters();const swept=await reapRegistry(null,"registry");earlier.reaped.push(...swept.reaped);earlier.survivors.push(...swept.survivors);record=readInflightV1(inflightFile);if(record!==undefined)watch.stage=record.stage;}
 const wait=async(inflight:ReadyInflightV1,fresh=false):Promise<ReadyRunResultV1>=>new Promise<ReadyRunResultV1>((finish,fail)=>{
  input.onStage?.(inflight.stage,!fresh);
  const owns=()=>sameReadyFlightV1(readInflightV1(inflightFile),inflight);
  const stage=watch.stage===input.stage.name?input.stage:READY_STAGES_V1.find(row=>row.name===watch.stage)??input.stage;
  const stageTimeout=scaledMillisecondsV1(stage.timeoutMilliseconds,speed);
   const owner=ownerOf(inflight.stage,inflight.startedMs),mirror=()=>input.mirror?.(inflight.stage,mirrorLinesV1(inflight.log),owner);
   if(!fresh)prepareOwnedSliceReportV1(input.root,owner);
  const stop=readyRecordedStageStopV1(inflight);
  let evidenceAtStop=readyRecordedStopEvidenceV1(inflight,stop);
  let timedOut=stop==="timeout",cancelled=stop==="cancel",stalled=readyStoppedForStallV1(stop),tick=0,last="",killed=stop!==undefined,preemptions=0,preemptionOffset=0,starved=stop==="starved",known:readonly ReadyKnownV1[]=readyReadTreeV1(directory,inflight.stage)?.processes??[],sampling=false,silentSampled=false,codeFile:string|undefined,codeStale=false,codeStaleWaiting=false,codeCheckedAt=0,workedAt=clock(),waitingNow=false,finishing=false,reaping=false,reapedAt=0,nextSample=0,sampledAt=clock(),watching=true;
  const treePolicy=input.tree??readyScaledTreePolicyV1(speed),observedAt=clock(),prior=restoredWatchdogV1(inflight,observedAt,treePolicy);
  const olderCode=inflight.code===undefined?inflight.supervisor!==undefined&&inflight.supervisor!==process.pid:inflight.code!==(input.code??readyModuleCodeV1()),workTracker=readyStallTrackerV1(treePolicy),semanticsAtStart=prior?.semantics??readySemanticsV1(input.root,treePolicy,sha),tracker=readyStallTrackerV1(treePolicy,prior?.seen),graphCounter=readyGraphCounterTrackerV1(treePolicy,prior?.graphCounter),stepWatch=readyStepWatchV1(treePolicy,prior?.step),holder=readyHolderWaitTrackerV1(treePolicy,prior?.holderSince);
  const needsProbe=!fresh&&(prior===undefined||prior.armedAt===inflight.startedMs&&(windows?prior.windows?.cpu.length??0:prior.cpu.length)===0);
  const armedAt=needsProbe?observedAt+2*P.samplerMilliseconds+P.pollMilliseconds:prior?.armedAt??inflight.startedMs;
  let awaitingProbe=observedAt<armedAt;
  const stageClaim=(()=>{try{return input.environment.SEMIO_FLEET_STORE_ROOT?createReadyStageClaimPublisherV1({directory:hostCapacityDirectoryV1(input.environment),stage:inflight.stage,pid:inflight.pid,totalMegabytes:Math.round(totalmem()/1048576),lends:input.lend===true,runs:()=>{try{return(JSON.parse(readFileSync(join(directory,P.timingsName),"utf8")) as {runs:ReadyTimingV1[]}).runs;}catch{return[];}}}):undefined;}catch{return undefined;}})();
  stageClaim?.observe(0);
  let peak=prior?.peakMegabytes??0,progressKey=prior?.progressKey??null,progressAt=prior?.progressAt??inflight.startedMs,cpuSince=prior?.cpuSince,stallAt=prior?.stallAt??inflight.startedMs,unwatched=prior===undefined?0:prior.unwatchedMilliseconds+Math.max(0,observedAt-prior.watchedAt),
   phase=prior?.phase??null,phaseAt=prior?.phaseAt??inflight.startedMs,phaseOffset=prior?.offset??0,holderEvidence=prior?.holderEvidence??null,
   lastActivity=prior?.lastActivity,snapshotCompleted=prior?.snapshotCompleted??0,cpuBefore:ReadonlyMap<number,number>=new Map(prior?.cpu),windowsBefore=windows?prior?.windows:undefined,dirty=prior===undefined||needsProbe,lastWrite=0;
  const recordActivity=(lines:readonly string[]):boolean=>{
   lastActivity=readyOwnedActivityV1(lines,lastActivity);
   if(stage.name!=="workspace"||stage.kind!=="repo"||phase==="executing")return false;
   const next=observeSnapshotProgressV1(lines,snapshotCompleted);
   if(next===snapshotCompleted)return false;
   snapshotCompleted=next;lastActivity={resource:snapshotProgressProtocolV1.resource,counter:next};return true;
  };
  if(prior===undefined&&!fresh){
   const recent=analysisTailV1(inflight.log).filter(line=>!line.startsWith(snapshotProgressProtocolV1.prefix)),key=readyProgressKeyV1(recent.slice(-P.tailLines)),fed=logSinceV1(inflight.log,0);
   recordActivity(fed.lines);
   phase=readyStagePhaseV1(fed.lines,phase,treePolicy);phaseOffset=fed.offset;progressKey=key===null?null:sha(key);
   tracker.observe(recent);graphCounter.observe(recent);
   progressAt=stallAt=readyAdoptionClockV1({startedMs:inflight.startedMs,observedMs:observedAt});
   stepWatch.observe(recent,stallAt);
  }
  let reportedActivityAt=stallAt;
  let psPending=false;
  const checkpoint=(force=false):void=>{
   if(!watching||!force&&clock()-lastWrite<(dirty?P.watchdogWriteMilliseconds:P.watchdogIdleWriteMilliseconds))return;
   lastWrite=clock();
   try{
    const held=readInflightV1(inflightFile);
    if(held===undefined||!sameReadyFlightV1(held,inflight))return;
    const watchdog:ReadyWatchdogV1={version:1,owner:watchdogOwnerV1(inflight),peakMegabytes:peak,progressAt,...cpuSince===undefined?{}:{cpuSince},stallAt,watchedAt:clock(),unwatchedMilliseconds:unwatched,armedAt,progressKey,phase,phaseAt,offset:phaseOffset,seen:tracker.snapshot(),step:stepWatch.snapshot(),holderSince:holder.snapshot(),holderEvidence,semantics:semanticsAtStart,...graphCounter.snapshot()<0?{}:{graphCounter:graphCounter.snapshot()},...snapshotCompleted>0?{snapshotCompleted}:{},cpu:cpuBefore.size<=P.watchdogCpuMaximum?[...cpuBefore]:[],...windowsBefore===undefined?{}:{windows:windowsBefore},...lastActivity===undefined?{}:{lastActivity},...toolsPaths===undefined?{}:{toolsGrace}};
    const text=JSON.stringify({...held,watchdog});
    if(Buffer.byteLength(text)>P.watchdogRecordBytes)return;
    const temporary=inflightFile+"."+process.pid+".tmp";
    try{writeFileSync(temporary,text);renameSync(temporary,inflightFile);dirty=false;}finally{rmSync(temporary,{force:true});}
    if(!killed&&!finishing&&!input.signal.aborted&&stallAt>reportedActivityAt){reportedActivityAt=stallAt;input.onActivity?.();}
   }catch{}
  };
  let realAt=progressAt;const moved=(now=clock()):void=>{stallAt=now;progressAt=now;realAt=now;unwatched=0;cpuSince=undefined;dirty=true;};const movedByCpu=(now=clock()):void=>{const since=cpuSince??now,real=realAt;moved(now);realAt=real;cpuSince=since;workedAt=now;};let linesAt=clock();let capacityWaitSince:number|null=null;const productLaneWait=readyProductLaneWaitTrackerV1(treePolicy);let wardenWaitSince:number|null=null;let staleWaitingCounter=-1;let waitedSeeded=false;let sliceSeen="";let tickedStepSeconds=-1;
  const holderLines=treePolicy.holderWaitPatterns.map(pattern=>new RegExp(pattern,"u")),left=new Map<number,ReadyKnownV1>(earlier.survivors.map(row=>[row.pid,row])),reaped:ReadyReapedV1[]=[...earlier.reaped];
  let pinnedRoot=readyPinStageRootV1(inflight,[],readyReadTreeV1(directory,inflight.stage)?.root);
  const rootOf=():ReadyKnownV1=>pinnedRoot;
   const toolsEligible=stage.name==="tools"&&stage.kind==="repo"&&readyToolsStageArgumentsV1(stage.arguments)&&
    readyPhysicalLaunchV1(inflight)!==undefined&&treePolicy.hardCapMultiplier===4&&!Object.hasOwn(treePolicy.stageHardCapMultipliers,"tools");
   const toolsPaths=toolsEligible?toolsProgressPaths(input.root,input.orphans?.registryRoot??readyRegistryRootV1(input.environment,process.platform,home)):undefined;
   let toolsGrace=prior?.toolsGrace??null;
   let toolsSampling=false;
   const observeToolsGrace=(table:readonly ReadyProcessV1[]):void=>{
    const now=clock();
    if(toolsPaths===undefined||toolsSampling||now-inflight.startedMs<4*stageTimeout-treePolicy.stallMilliseconds)return;
    const sample=readyIdentityV1(rootOf(),table)==="same"?sampleToolsProgress({...toolsPaths,owner,started:inflight.startedMs,now,
     tolerance:contain.edgeToleranceMilliseconds,members:known.filter(row=>row.pid!==inflight.pid)}):Promise.resolve(undefined);
    toolsSampling=true;
    void sample.then(value=>{toolsGrace=recordToolsProgress(toolsGrace,value,clock());dirty=true;},()=>undefined).finally(()=>{toolsSampling=false;});
   };
  checkpoint();
  let overdueStep:Readonly<ReadyStepV1&{limit:number;quiet:number}>|undefined,aliveAt=clock(),confirming=false,killReason:ReadyStageStopV1=stop??"stall",inspecting=false,inspectedAt=0,silentHolder:ReadyRunResultV1["holderSilent"];const yielded=new Set<number>();
  const doorDirectory=input.door??(()=>{try{return nativeRepoLayoutV1(process.platform,home,input.environment.LOCALAPPDATA??"").root as string;}catch{return undefined;}})(),doorCommands=new Map<number,string>();
  let doorVerdict:ReadyInstallDoorVerdictV1|undefined,doorCpu:ReadyInstallDoorCpuV1|null=null,doorInspecting=false,doorInspectedAt=0,lastPs:string|undefined;
  const recorder=(reason:ReadyKillReasonV1)=>readyKillRecorderV1({directory,stage:inflight.stage,owner:ownerOf(inflight.stage,inflight.startedMs),reason,seconds:Math.round(treePolicy.stallStopMilliseconds/1000),say,policy:contain});
  const progressEvery=Math.max(1,Math.round(P.progressMilliseconds/P.pollMilliseconds)),sampleEvery=Math.max(1,Math.round(P.samplerMilliseconds/P.pollMilliseconds)),mirrorEvery=Math.max(1,Math.round(P.mirrorMilliseconds/P.pollMilliseconds)),diskEvery=Math.max(1,Math.round(P.diskGuard.checkMilliseconds/P.pollMilliseconds));
  let settling:Promise<void>|undefined,diskHit:ReadyDiskGuardHitV1|undefined;
  const settle=():Promise<void>=>settling??=(async()=>{
   if(!owns())return;
   const result=await readyStopV1({root:rootOf(),known,policy:contain,grace:killed?P.graceMilliseconds:contain.terminateGraceMilliseconds,spare,record:recorder(killed?killReason:"settle"),...windows?{}:{group:inflight.pid}});
   for(const row of result.survivors)left.set(row.pid,row);
   if(!owns())return;
   if(result.survivors.length===0){if(result.verified)readyForgetTreeV1(directory,inflight.stage);return;}
   readyWriteTreeV1(directory,inflight.stage,rootOf(),result.survivors,clock());
   for(const row of result.survivors)say(readyContainmentLineV1("survivor",{pid:row.pid,name:row.name??"?",passes:result.passes}));
  })();
  const kill=(reason:ReadyStageStopV1,evidence:ReadyStopEvidenceV1={},inodeGuard?:ReadyInodeGuardV1):boolean=>{
   if(killed||!watching)return false;
   checkpoint(true);
   const held=readInflightV1(inflightFile);
   if(held===undefined||!sameReadyFlightV1(held,inflight))return false;
   const stopBy={supervisor:process.pid,reason,atMs:clock()};
   if(held.launch!==undefined)try{writeReadyLocalRecordV1(inflightFile,{...held,stop:reason,...evidence,stopBy,...inodeGuard===undefined?{}:{inodeGuard}});}catch(error){failWatch(error);return false;}
   else try{writeReadyLocalRecordV1(inflightFile,{...held,stopBy});}catch{}
   killed=true;killReason=reason;evidenceAtStop=evidence;void settle().catch(failWatch);return true;
  };
  const readRecord=():ReadyReadRecordV1|undefined=>{try{const value=JSON.parse(readFileSync(machinePathV1(input.root,...treePolicy.readRecord),"utf8")) as Partial<ReadyReadRecordV1>;return Number.isSafeInteger(value.runner)&&Number.isFinite(value.startedMs)&&(value.reason==="request"||value.reason==="refresh")?{reason:value.reason,runner:value.runner!,read:value.read??null,startedMs:value.startedMs!,status:value.status??null,endedMs:value.endedMs??null}:undefined;}catch{return undefined;}};
  const wardenHeld=():boolean=>{try{const now=clock(),state=readHostWardenStateV1(undefined,now);return state?.hold===true&&state.atMs<=now;}catch{return false;}};
  const wardenLive=():boolean=>readyWardenWaitLiveV1({phase,owned:watching&&owns()&&alive(inflight.pid),hold:wardenHeld(),sinceMs:wardenWaitSince,logWrittenMs:(()=>{try{return statSync(inflight.log).mtimeMs;}catch{return null;}})(),nowMs:clock(),policy:treePolicy});
  const inspect=async(named:ReadyHolderWaitV1,waiting:number):Promise<void>=>{
   const read=await readyReadTableV1();
   if(read.state==="unknown")return;
   const table=read.table,entries=input.orphans===undefined?[]:readyRegistryEntriesV1(input.orphans.registryRoot,contain),entry=entries.filter(row=>row.pid===named.pid).sort((left,right)=>right.startedAtMs-left.startedAtMs)[0],verdict=readyHolderCustodyV1({wait:named,entry,table,nowMs:clock(),policy:treePolicy});
   if(killed||!watching||!owns())return;
   silentHolder=verdict.kind==="silent"?{pid:named.pid,command:named.command,seconds:Math.round(verdict.silentMs/1000)}:undefined;
   if(verdict.kind==="progressing"||verdict.kind==="gone"){
    const evidence=sha(JSON.stringify([named.pid,named.since,verdict.kind,verdict.kind==="gone"?null:entry?.updatedAtMs??named.seconds]));
    if(evidence!==holderEvidence){holderEvidence=evidence;moved();}
   }
   if(verdict.kind!=="progressing"&&verdict.kind!=="silent"||waiting<treePolicy.holderYieldMilliseconds||yielded.has(named.pid))return;
   const reader=readyBackgroundReaderV1({record:readRecord(),holder:named.pid,table,self:process.pid,policy:treePolicy});
   if(reader===undefined)return;
   yielded.add(named.pid);
   const seconds=Math.round(waiting/1000),record=readyKillRecorderV1({directory,stage:inflight.stage,owner:ownerOf(inflight.stage,inflight.startedMs),reason:"yield",seconds,say,policy:contain});
   say(readyContainmentLineV1("yielded-reader",{stage:inflight.stage,seconds,pid:named.pid,name:named.command.slice(0,80),reason:reader.reason}));
   await readyKillTreeV1({root:reader.root,known:[],signal:"SIGTERM",table,spare:new Set<number>(),record});
   setTimeout(()=>{void readyKillTreeV1({root:reader.root,known:[],signal:"SIGKILL",spare:new Set<number>(),record});},P.graceMilliseconds).unref();
  };
  const inspectDoor=async(waited:number):Promise<void>=>{
   const read=await readyReadTableV1();
   if(read.state==="unknown"||doorDirectory===undefined||killed||!watching||!owns())return;
   const files=readyInstallDoorReadV1(doorDirectory),holder=files.holder,now=clock();
   if(holder!==null){const cpuMs=readyInstallDoorTreeCpuV1(windows?{pid:holder.pid,table:read.table}:{pid:holder.pid,rows:lastPs??""});if(cpuMs!==null)doorCpu=readyInstallDoorCpuStepV1(doorCpu,{pid:holder.pid,cpuMs,nowMs:now});}
   doorVerdict=readyInstallDoorCustodyV1({waitedSeconds:waited,files,table:read.table,cpu:doorCpu,nowMs:now,policy:treePolicy});
   if(holder===null||doorVerdict.kind==="progressing"||doorVerdict.kind==="unknown"){if(silentHolder?.door!==undefined)silentHolder=undefined;return;}
   const row=read.table.find(each=>each.pid===holder.pid),command=doorCommands.get(holder.pid)??readyProcessCommandV1(holder.pid,read.table)??"?";
   doorCommands.set(holder.pid,command);
   silentHolder={pid:holder.pid,command,seconds:Math.round(doorVerdict.silentMs/1000),door:{kind:doorVerdict.kind,waited,since:row===undefined?"?":new Date(row.startMs).toISOString()}};
  };
   const done=(result:ReadyRunResultV1):void=>{if(result.detached)checkpoint(true);else mirror();watching=false;clearInterval(timer);input.signal.removeEventListener("abort",detach);const full=result.detached?result:{...result,containment:{reaped:[...reaped],survivors:[...left.values()]},...silentHolder!==undefined&&result.stalled?{holderSilent:silentHolder}:{},...overdueStep!==undefined&&result.stalled?{stepOverdue:overdueStep}:{},...result.stalled?{progressed:stallAt>inflight.startedMs}:{}};finish(codeFile===undefined||result.detached?full:{...full,codeChanged:codeFile,...codeStale?{codeStale:true}:{},...codeStaleWaiting?{codeStaleWaiting:true}:{}});};
  const watchedMs=clock(),stamp=(milliseconds:number):string=>new Date(milliseconds).toISOString();
  const provenance=():string=>{const started=inflight.supervisor,same=started===process.pid;return same?`stage ${inflight.stage} (process ${inflight.pid}) started ${stamp(inflight.startedMs)} and watched by supervisor ${process.pid} / Stufe ${inflight.stage} (Prozess ${inflight.pid}) gestartet ${stamp(inflight.startedMs)} und von Aufseher ${process.pid} überwacht`:`stage ${inflight.stage} (process ${inflight.pid}) started ${stamp(inflight.startedMs)} by supervisor ${started??"?"}, adopted by supervisor ${process.pid} at ${stamp(watchedMs)} / Stufe ${inflight.stage} (Prozess ${inflight.pid}) gestartet ${stamp(inflight.startedMs)} von Aufseher ${started??"?"}, übernommen von Aufseher ${process.pid} um ${stamp(watchedMs)}`;};
  const ending=(signal:string|null,why?:string,extra:readonly string[]=[]):Readonly<{tail:string[];failure:string[];fault?:string}>=>{const note=[...signal!==null?[exitSignalLineV1(signal)]:why===undefined?[]:[why],...extra],evidence=toolFailureEvidenceV1(inflight.stage,inflight.log);return{...faultOfV1(inflight.log),tail:[...failureLinesV1(inflight.log,P.tailLines-note.length,P.tailCharacters,evidence),...failedTaskTailLinesV1(inflight.log,P.failedTaskSummaryLines),...note],failure:[provenance(),...failureLinesV1(inflight.log,P.mirrorLines-P.mirrorClosingLines-1-note.length,P.mirrorLineCharacters,evidence,true),...failedTaskTailLinesV1(inflight.log),...note]};};
  const snapshot=()=>detachedReadyStageV1(inflight.startedMs,logTailV1(inflight.log),peak>0?peak:null);
  watch.snapshot=snapshot;
  const detach=():void=>{if(!killed&&!finishing)done(snapshot());};
  const failWatch=(error:unknown):void=>{watching=false;clearInterval(timer);input.signal.removeEventListener("abort",detach);fail(error);};
  const speculative=stage.capacityPriority==="speculative",countPreemptions=():void=>{if(!speculative)return;const fed=logSinceV1(inflight.log,preemptionOffset);preemptionOffset=fed.offset;preemptions+=readyStarvedPreemptionsV1(fed.lines);};
  const complete=(result:ReadyRunResultV1,containTree:boolean,endedMs?:number):void=>{
   finishing=true;stageClaim?.clear();countPreemptions();
   if(speculative)result={...result,preemptions,...starved?{starved:true as const}:{}};
   if(!killed&&owns())recordActivity(logSinceV1(inflight.log,phaseOffset).lines);
   result={...result,...diskHit===undefined?{}:{diskGuard:diskHit,tail:[...result.tail,readyDiskGuardLineV1(diskHit)]},...readyTimingWatchdogV1(lastActivity,evidenceAtStop),physicalEnd:readyPhysicalEndV1(inflight,clock(),endedMs)};
   const fresh=input.completion!==undefined&&readyCleanExitV1(result)?input.completion.refresh?.():undefined;
   const publish=()=>{
    try{
     if(owns()){
      const terminal=readInflightV1(inflightFile),guard=terminal?.inodeGuard;
      if(endedMs!==undefined&&endedMs>=inflight.startedMs&&endedMs<=clock()&&terminal?.stop==="cancel"&&terminal.stopBy?.reason==="cancel"&&Number.isSafeInteger(terminal.stopBy.atMs)&&terminal.stopBy.atMs>=inflight.startedMs&&terminal.stopBy.atMs<=endedMs&&guard!==undefined&&terminal.inodeBaseline!==undefined&&JSON.stringify(guard.baseline)===JSON.stringify(terminal.inodeBaseline)&&readyInodeGuardMatchesV1(guard,inflight,input.origin,input.root,input.facts))result={...result,cancelled:true,inodeGuard:guard,diskGuard:{resource:"inodes",path:machinePathV1(input.root,".cache"),available:guard.free,floor:guard.floor}};
      if(input.completion!==undefined&&readyCleanExitV1(result)){
       const attribution=endedMs===undefined||endedMs<inflight.startedMs||readInflightV1(inflightFile)?.stop!==undefined?"unproven":input.completion.apply(inflight,endedMs,result);
       result={...result,attribution};
      }
      if(result.exit===0&&!containTree)readyForgetTreeV1(directory,inflight.stage);
      rmSync(inflightFile,{force:true});rmSync(inflight.exitFile,{force:true});
     }
     done(result);
    }catch(error){failWatch(error);}
   };
   if(!containTree&&fresh===undefined){publish();return;}
   void Promise.all([containTree?settle():undefined,fresh]).then(publish,failWatch);
  };
   const sampleTree=(maximum?:number):void=>{sampling=true;void readyReadTableV1(maximum,undefined,undefined,windows||maximum!==undefined?input.signal:undefined).then(read=>{
    sampling=false;if(maximum!==undefined)probeUntil=0;nextSample=clock()+readySampleDelayV1(clock()-inflight.startedMs,contain);
    if(killed||!watching||finishing||!owns()||read.state==="unknown")return;
    const table=read.table;
    pinnedRoot=readyPinStageRootV1(inflight,table,pinnedRoot);
    const root=rootOf(),tolerance=treePolicy.toleranceMilliseconds,identity=readyIdentityV1(root,table,tolerance);
    if(maximum!==undefined&&identity!=="same"){toolsGrace=recordToolsProgress(toolsGrace,undefined,clock());dirty=true;}
    if(table.length===0)return;
    if(identity==="reused"&&!existsSync(inflight.exitFile)&&!confirming){
     confirming=true;const first=table.find(row=>row.pid===root.pid)!,confirmationBegan=clock();
     void readyReadTableV1(undefined,undefined,undefined,input.signal).then(secondRead=>{
      confirming=false;if(!watching||finishing||killed||!owns()||existsSync(inflight.exitFile)||secondRead.state==="unknown")return;
      const second=secondRead.table;
      const again=readyConfirmProcessReplacementV1(root,first,second,tolerance);if(again===undefined)return;
      const why=changedLineV1(root.pid,root.startMs,again.startMs,first.startMs,tolerance,clock()-confirmationBegan);
      complete({exit:null,signal:null,timedOut,spawnFailed:false,cancelled,stalled,detached:false,startedMs:inflight.startedMs,peakMegabytes:peak>0?peak:null,...ending(null,why)},true);
     });return;
    }
    known=readyTreeMembersV1(table,root,[...known,...readyHeirsV1({table,previous:[root,...known],sinceMs:sampledAt})],tolerance);sampledAt=clock();observeToolsGrace(table);readyWriteTreeV1(directory,inflight.stage,root,known,sampledAt);
     if(windows&&!existsSync(cancelFile)){
      const sample=readyWindowsTreeSampleV1({table,root:root.pid,members:known,previous:windowsBefore,maximum:P.watchdogCpuMaximum,minimumCpuMilliseconds:treePolicy.livenessCpuMilliseconds});
      if(sample!==undefined){
       windowsBefore=sample.checkpoint;
       if(sample.progress)movedByCpu();
       if(sample.megabytes!==null)stageClaim?.observe(sample.megabytes,holder.snapshot()!==null);
       const peakChanged=sample.megabytes!==null&&sample.megabytes>peak;
       if(peakChanged)peak=sample.megabytes!;
       dirty||=sample.changed||peakChanged;
       checkpoint(peakChanged);
      }
     }
    });};
   const probeNow=clock(),probeLimit=2*P.pollMilliseconds;
   let probeUntil=!fresh&&!killed&&toolsPaths!==undefined&&probeNow-progressAt<=treePolicy.stallMilliseconds&&
    toolsGraceActive(toolsGrace,{stage:stage.name,started:inflight.startedMs,now:probeNow,soft:stageTimeout,quiet:treePolicy.stallMilliseconds,sampleLimit:treePolicy.stallMilliseconds})?
    Math.min(probeNow+probeLimit,inflight.startedMs+5*stageTimeout):0;
   if(probeUntil>probeNow)sampleTree(probeUntil-probeNow);
  const stopSenderV1=(ended:string,endedAt:number,received:readonly {signal:string;atMs:number}[]|undefined,sent:readonly {signal:string;reason:string;atMs:number}[]|undefined)=>{
   let kills:ReturnType<typeof readyKillRowsV1>=[],warden:Parameters<typeof readyStopSenderV1>[0]["warden"];
   try{const file=join(directory,contain.killRecordName),size=statSync(file).size,fd=openSync(file,"r");try{const length=Math.min(size,treePolicy.senderRecordBytes),buffer=Buffer.alloc(length);readSync(fd,buffer,0,length,size-length);kills=readyKillRowsV1(buffer.toString("utf8"),inflight.startedMs);}finally{closeSync(fd);}}catch{}
   try{const row=readyWardenCancelOfStageV1(readHostWardenCancelsSinceV1(inflight.startedMs),inflight.pid);if(row!==undefined)warden={atMs:row.atMs,kind:row.kind,reason:row.reason,megabytes:row.megabytes};}catch{}
   const stopBy=readInflightV1(inflightFile)?.stopBy;
   return readyStopSenderV1({ended,stagePid:inflight.pid,endedMs:endedAt,observer:process.pid,kills,...stopBy===undefined?{}:{stopBy},...received===undefined?{}:{received},...sent===undefined?{}:{sent},...warden===undefined?{}:{warden}},treePolicy);
  };
  const wardenEnd=():Pick<ReadyRunResultV1,"wardenCancel">=>{try{const row=readyWardenCancelOfStageV1(readHostWardenCancelsSinceV1(inflight.startedMs),inflight.pid);return row===undefined?{}:{wardenCancel:{reason:row.reason,kind:row.kind,pid:row.pid,megabytes:row.megabytes}};}catch{return{};}};
  const timer=setInterval(()=>{
   tick++;
   if(finishing)return;
   if(!killed&&tick%diskEvery===0){const path=machinePathV1(input.root,".cache"),hit=readyDiskGuardV1(path,(input.facts??readyFilesystemFactsV1)(path));if(hit!==null&&kill("cancel",{},readyInodeGuardWitnessV1(inflight,input.origin,input.root,input.facts,hit))){diskHit=hit;say(readyDiskGuardLineV1(hit));}}
   if(existsSync(inflight.exitFile)){
    let exit:number|null=null,spawnFailed=false,signal:string|null=null,endedMs:number|undefined,received:readonly {signal:string;atMs:number}[]|undefined,sent:readonly {signal:string;reason:string;atMs:number}[]|undefined;
     try{
      const row=JSON.parse(readFileSync(inflight.exitFile,"utf8")) as {exit:number|null;signal?:string|null;spawnFailed:boolean;endedMs?:number;received?:{signal:string;atMs:number}[];sent?:{signal:string;reason:string;atMs:number}[]};
      exit=row.exit;spawnFailed=row.spawnFailed;signal=row.signal??null;
      if(!validateJsonSchemaSubset(schema.definitions.Exit,row,schema).length){endedMs=row.endedMs;received=row.received;sent=row.sent;}
     }catch{}
    const ended=exit===0?null:signal??(exit===null?null:(P.externalStopExits as readonly number[]).includes(exit)?`exit status ${exit}`:readyExternallyStoppedV1({exit,signal:null,tail:analysisTailV1(inflight.log)})?`a stop signal inside the stage (exit status ${exit})`:null);
    const sender=ended===null?undefined:stopSenderV1(ended,endedMs??clock(),received,sent);
    const recordedStop=sender?.kind==="supervisor"?readInflightV1(inflightFile)?.stopBy:undefined,stoppedBy=!killed&&signal!==null?recordedStop:undefined;
    if(stoppedBy!==undefined){timedOut=stoppedBy.reason==="timeout";cancelled=stoppedBy.reason==="cancel";stalled=readyStoppedForStallV1(stoppedBy.reason);starved=stoppedBy.reason==="starved";killed=true;}
    return complete({exit,signal,timedOut,spawnFailed,cancelled,stalled,detached:false,startedMs:inflight.startedMs,peakMegabytes:peak>0?peak:null,...exit===0||killed?{}:wardenEnd(),...sender===undefined||sender.kind==="none"?{}:{sender:sender.kind},...recordedStop===undefined?{}:{stopBy:recordedStop},...exit===0?{tail:logTailV1(inflight.log)}:ending(signal,undefined,sender===undefined||sender.kind==="none"?[]:[sender.line])},killed||signal!==null,endedMs);
   }
   if(!alive(inflight.pid)){
    if(existsSync(inflight.exitFile))return;
    const stopRecord=readInflightV1(inflightFile)?.stopBy,why=readyVanishedLineV1(inflight.pid,Math.round((clock()-aliveAt)/1000),killed?stopRecord:undefined,killed?null:readyWrapperCrashOfV1(analysisTailV1(inflight.log)));
    return complete({exit:null,signal:null,timedOut,spawnFailed:false,cancelled,stalled,detached:false,startedMs:inflight.startedMs,peakMegabytes:peak>0?peak:null,...killed&&stopRecord!==undefined?{sender:"supervisor",stopBy:stopRecord}:{},...ending(null,why)},true);
   }
   aliveAt=clock();
    if(tick%mirrorEvery===0)mirror();
    if(tick%mirrorEvery===0&&!killed){
     let held=false;try{held=readyWardenHoldsV1(currentHostWardenMirrorV1(undefined,clock()) as never,new Set([inflight.pid,...known.map(member=>member.pid)]));if(held)moved();}catch{}
     try{const slot=ownedSliceReportV1(input.root,ownerOf(inflight.stage,inflight.startedMs));if(slot!==undefined&&statSync(slot.file).size<=P.sliceReport.fileBytes){const report=JSON.parse(readFileSync(slot.file,"utf8"));if(!silentSampled&&!killed&&phase==="reading"&&readySliceSampleDueV1(report,clock(),inflight.startedMs)&&alive(report.pid)){silentSampled=true;void readySliceSampleV1({pid:report.pid,silentSeconds:Math.round((clock()-report.atMs)/1000)}).then(lines=>{if(lines.length>0)input.mirror?.(inflight.stage+"-sample",lines);});}const sliceSignature=readySliceMovedSignatureV1(report,inflight.startedMs);if(sliceSignature!==null&&sliceSignature!==sliceSeen){sliceSeen=sliceSignature;moved();}if(readyGrantWaitV1(report,clock(),treePolicy))moved();else if(!held&&!wardenLive()&&phase==="reading"&&clock()>=armedAt&&clock()-linesAt>=treePolicy.sliceSilentMilliseconds&&readySliceSilentV1(report,clock(),inflight.startedMs,treePolicy)){stalled=true;kill("stall");}}}catch{}
    }
   const probeEnded=awaitingProbe&&clock()>=armedAt;if(probeEnded)awaitingProbe=false;
   if(tick%progressEvery===0||!fresh&&tick===1||probeEnded){const recent=analysisTailV1(inflight.log).filter(line=>!line.startsWith(snapshotProgressProtocolV1.prefix));productLaneWait.observe(recent,clock());const doorWaited=readyInstallDoorWaitOfV1(recent);if(doorWaited===undefined){if(!killed){doorVerdict=undefined;if(silentHolder?.door!==undefined)silentHolder=undefined;}}else if(!killed&&!doorInspecting&&clock()-doorInspectedAt>=treePolicy.holderCheckMilliseconds){doorInspecting=true;doorInspectedAt=clock();void inspectDoor(doorWaited).catch(()=>undefined).finally(()=>{doorInspecting=false;});}const line=formatLogLineV1(recent.at(-1)??"",P.tailCharacters),raw=readyProgressKeyV1(recent.slice(-P.tailLines)),key=raw===null?null:sha(raw);if(key!==null&&key!==progressKey){progressKey=key;progressAt=clock();dirty=true;}if(line!==""&&line!==last){last=line;input.onLine(line);}if([tracker.observe(recent),graphCounter.observe(recent)].some(Boolean)){linesAt=clock();moved();}if([workTracker.observe(recent.filter(text=>!readyWaitLineV1(text,treePolicy))),graphCounter.snapshot()>staleWaitingCounter].some(Boolean)){workedAt=clock();staleWaitingCounter=graphCounter.snapshot();}waitingNow=readyWaitingNowV1(recent,treePolicy);if(readyCapacityWaitingV1(recent,treePolicy)){capacityWaitSince??=clock();}else capacityWaitSince=null;if(recent.slice(-treePolicy.capacityWaitLookbackLines).some(line=>readyWardenWaitLineV1(line,treePolicy))&&wardenHeld()){wardenWaitSince??=clock();}else wardenWaitSince=null;if(waitingNow&&!waitedSeeded){waitedSeeded=true;const waited=readyWaitedMillisecondsV1(recent.at(-1)??"");if(waited!==null)workedAt=Math.min(workedAt,clock()-waited);}const since=holder.snapshot(),waiting=holder.observe(recent,clock()),fed=logSinceV1(inflight.log,phaseOffset),seenPhase=readyStagePhaseV1(fed.lines,phase,treePolicy);if(phaseOffset!==fed.offset||since!==holder.snapshot())dirty=true;phaseOffset=fed.offset;if(!killed&&recordActivity(fed.lines)){workedAt=clock();moved(workedAt);}if(!killed&&!inspecting&&holder.snapshot()!==null&&clock()-inspectedAt>=treePolicy.holderCheckMilliseconds){const named=readyHolderWaitOfV1(recent,treePolicy);if(named!==undefined){inspecting=true;inspectedAt=clock();void inspect(named,waiting).catch(()=>undefined).finally(()=>{inspecting=false;});}}if(seenPhase!==phase){if(phase!==null||seenPhase!=="reading")phaseAt=clock();phase=seenPhase;dirty=true;}const watched=stepWatch.observe(recent,clock());if(!killed&&watched.step!==undefined&&watched.step.seconds<=watched.step.bound&&watched.step.seconds>tickedStepSeconds){tickedStepSeconds=watched.step.seconds;moved();}else if(watched.step===undefined)tickedStepSeconds=-1;if(!killed&&clock()>=armedAt&&phase!=="executing"&&watched.overdue&&watched.step!==undefined){
     const {seconds,bound}=watched.step,limit=readyStepOverdueSecondsV1(bound,treePolicy),stepOverdue={seconds,bound,limit,quietMs:watched.quietMs};
     if(kill("overdue",readyValidStepEvidenceV1(stepOverdue)?{stepOverdue}:{})){overdueStep={...watched.step,limit,quiet:Math.round(watched.quietMs/1000)};stalled=true;}
    }if(!killed&&watching&&!reaping&&input.orphans!==undefined&&clock()-reapedAt>=contain.holderReapMilliseconds&&recent.some(line=>holderLines.some(expression=>expression.test(line)))&&owns()){reaping=true;reapedAt=clock();void reapRegistry({root:rootOf(),known},"holder",inflight.stage).then(swept=>{reaped.push(...swept.reaped);for(const row of swept.reaped)left.delete(row.pid);for(const row of swept.survivors)left.set(row.pid,row);}).finally(()=>{reaping=false;});}const codeVerdict=():ReturnType<typeof readyCodeStopV1>=>readyCodeStopV1({holderWaitMs:waiting,phase,phaseAgeMs:clock()-phaseAt,quietMs:clock()-progressAt,policy:treePolicy});if(!killed&&codeVerdict()!==null&&clock()-codeCheckedAt>=treePolicy.codeCheckMilliseconds){codeCheckedAt=clock();const why=codeVerdict(),file=readySemanticsChangedV1(input.root,semanticsAtStart,treePolicy,sha);if(file!==null&&why!==null){codeFile=file;codeStale=why==="stale";stalled=true;kill("restart");}}}
   if(clock()>=nextSample&&!sampling&&!killed)sampleTree();
   let peakChanged=false;
   if(!windows&&!psPending&&(tick%sampleEvery===0||!fresh&&tick===1)){psPending=true;const sampled=(error:unknown,stdout:string):void=>{psPending=false;const rows={status:error===null?0:1,stdout};if(rows.status===0){lastPs=rows.stdout;const observedPeak=readyTreeMegabytesV1(rows.stdout,inflight.pid);if(observedPeak>peak){peak=observedPeak;peakChanged=dirty=true;}stageClaim?.observe(observedPeak,holder.snapshot()!==null);const cpu=readyTreeCpuV1(rows.stdout,inflight.pid,known.map(member=>member.pid));if(!killed&&readyLivenessV1(cpuBefore,cpu,treePolicy))movedByCpu();if(cpu.size!==cpuBefore.size||[...cpu].some(([pid,spent])=>cpuBefore.get(pid)!==spent))dirty=true;cpuBefore=cpu;if(peakChanged&&!killed)checkpoint(true);}};if(input.table===undefined)execFile("ps",["-A","-o","pid=,ppid=,rss=,time="],{encoding:"utf8",timeout:P.samplerMilliseconds*4,maxBuffer:268435456},(error,stdout)=>sampled(error,stdout));else void input.table(inflight.pid).then(stdout=>sampled(stdout===null?1:null,stdout??""),()=>sampled(1,""));}
   checkpoint(peakChanged);
   if(!killed&&clock()>=armedAt&&readyStaleWaitingV1({older:olderCode,waiting:waitingNow,quietMs:clock()-workedAt,policy:treePolicy})){codeFile="code digest";codeStaleWaiting=true;stalled=true;kill("restart");}
   const wardenLiveNow=wardenLive();if(wardenLiveNow)moved();
   const logWrittenMs=(()=>{try{return statSync(inflight.log).mtimeMs;}catch{return null;}})(),capacityLive=readyCapacityWaitLiveV1({sinceMs:capacityWaitSince,logWrittenMs,nowMs:clock(),policy:treePolicy}),doorLive=doorVerdict?.kind==="progressing"&&logWrittenMs!==null&&clock()-logWrittenMs<READY_INSTALL_DOOR_POLICY_V1.freshMilliseconds,waitingLive=capacityLive||productLaneWait.live(clock())||wardenLiveNow||doorLive,liveRead=waitingLive||readyReadingLiveV1({phase,record:phase==="reading"?readRecord():undefined,alive});
   if(!killed&&clock()>=armedAt&&(readyStalledV1(clock()-stallAt-unwatched,treePolicy,liveRead)||!waitingLive&&readyCpuOnlyStalledV1(cpuSince,clock(),treePolicy))){stalled=true;kill("stall");}
   const elapsed=clock()-inflight.startedMs;
   if(speculative&&!killed&&tick%progressEvery===0&&clock()>=armedAt){countPreemptions();if(readyStarvedBoundV1({preemptions,elapsedMs:elapsed,waiting:readyStarvedWaitingV1(logTailV1(inflight.log)),totalMilliseconds:scaledMillisecondsV1(READY_STARVED_POLICY_V1.totalMaximumMilliseconds,speed)})!==null)starved=kill("starved");}
   if(elapsed>stageTimeout){
    const verdict=readyDeadlineV1({stage:stage.name,elapsedMs:elapsed,softMs:stageTimeout,sinceProgressMs:waitingLive?0:clock()-realAt,policy:treePolicy}),now=clock();
    const denial=verdict==="timeout"?toolsGraceDenial(toolsGrace,{stage:stage.name,eligible:toolsPaths!==undefined,progressing:now-progressAt<=treePolicy.stallMilliseconds,started:inflight.startedMs,now,
     soft:stageTimeout,quiet:treePolicy.stallMilliseconds,sampleLimit:2*contain.slowSampleMilliseconds+P.pollMilliseconds}):undefined;
    if(verdict==="timeout"&&denial!==undefined&&now>=probeUntil){
     timedOut=true;kill("timeout",{deadline:"hard-cap",...inflight.stage!=="tools"?{}:{toolsGraceDenial:denial}});
    }else if(verdict==="stalled"&&now>=armedAt){timedOut=true;kill("timeout",{deadline:"soft-cap-idle"});}
   }
   if(watching&&existsSync(cancelFile)&&owns()){cancelled=true;kill("cancel");if(killed)rmSync(cancelFile,{force:true});}
  },P.pollMilliseconds);
  input.signal.addEventListener("abort",detach,{once:true});
  if(input.signal.aborted)detach();
  if(killed)void settle().catch(failWatch);
 });
 if(record!==undefined)return wait(record);
 if(input.signal.aborted)return detachedReadyStageV1();
 const invocation=readyStageCommandV1(input.stage,input.root,home,input.environment,input.lend===true,input.heal===true);
 if(invocation===undefined)return failed("no repo binary below "+home+" / kein repo-Programm unter "+home,true);
 await input.completion?.refresh?.();
 if(input.signal.aborted)return detachedReadyStageV1();
 const launch=input.completion?.capture(input.stage,readyStageRecipeV1(input.stage,invocation));
 if(input.completion!==undefined&&launch===undefined){
  const stage=input.stage.name;
  return {...detachedReadyStageV1(clock(),[`stage ${stage} waits for a current launch proof / Stufe ${stage} wartet auf einen aktuellen Startbeleg`]),launchDeferred:true};
 }
 const inodeBaseline=launch===undefined?undefined:readyInodeBaselineV1(input.origin,input.stage.name,launch.digest,input.root,input.facts);
  const {command,args,env}=invocation,startedMs=clock(),owner=ownerOf(input.stage.name,startedMs);
 env.CARGO_BUILD_JOBS=String(input.jobs);env.MAKEFLAGS="-j"+input.jobs;env[contain.ownerEnvironment]=owner;env[TERMINATION_POLICY_V1.ledgerEnvironment]=join(machinePathV1(input.root,...P.directory),contain.killRecordName);
 const log=join(directory,`${input.stage.name}.log`),exitFile=join(directory,`${input.stage.name}-${startedMs}-${process.pid}.exit`);
 rmSync(exitFile,{force:true});rmSync(cancelFile,{force:true});
 let child:ReturnType<typeof spawn>;
 try{renameSync(log,`${log.slice(0,-4)}${P.previousLogSuffix}`);}catch{}
 const handle=openSync(log,"w");
 if(lines.length>0)writeSync(handle,`${lines.join("\n")}\n`);
  const reportGrant=prepareOwnedSliceReportV1(input.root,owner);
  if(reportGrant!==undefined)env[READY_SLICE_REPORT_POLICY_V1.grantEnvironment]=reportGrant;
 try{child=spawn(process.execPath,[join(import.meta.dir,"🏃️wrapper","🟦️.ts"),...launch===undefined?[]:["--launch-record="+inflightFile],"--deadline="+readyAbsoluteDeadlineV1({stage:input.stage.name,startedMs,softMs:scaledMillisecondsV1(input.stage.timeoutMilliseconds,speed),policy:input.tree??readyScaledTreePolicyV1(speed)}),exitFile,command,...args],{cwd:input.root,env,stdio:["ignore",handle,handle],detached:true,windowsHide:true});}
 catch(error){closeSync(handle);return Promise.resolve(failed(String((error as Error).message).slice(0,P.tailCharacters),true));}
 closeSync(handle);
 child.on("error",()=>undefined);child.unref();
 if(child.pid===undefined)return Promise.resolve(failed(`${command} could not be started / ${command} konnte nicht gestartet werden`,true));
 const started:ReadyInflightV1={...inodeBaseline===undefined?{}:{inodeBaseline},stage:input.stage.name,pid:child.pid,startedMs,exitFile,log,supervisor:process.pid,code:input.code??readyModuleCodeV1(),...launch===undefined?{}:{launch}};
 try{writeReadyLocalRecordV1(inflightFile,started);}catch(error){try{child.kill();}catch{}throw error;}
 return wait(started,true);
}

/** 🌡️ The pressure signals a host shows right now: the kernel pressure level, a swap-out rate above zero, a growing compressor. Each raises the floor of `readyMemoryFloorMegabytesV1`; none shows on a calm machine. */
export type ReadyMemorySignalsV1=Readonly<{pressure?:"normal"|"warn"|"critical";swapOut?:boolean;compressorGrowth?:boolean}>;

/** 🧮️ The free memory a stage needs to start on a host of `hostMegabytes`: a small measured reserve, `memoryFloorShareBasisPoints` of the machine but never below `memoryFloorMinimumMegabytes` nor above `memoryFloorMegabytes`, raised only while real pressure signals show (`memoryFloorPressure`: the warn or critical level, a swap-out rate above zero, compressor growth), so file cache and compressible memory, which the sampler already counts as available, are never reserved up front. A host of unknown size (0) keeps the declared cap.
 * @see ./🧪️tests/🧮️early-admission/🟦️.ts */
export function readyMemoryFloorMegabytesV1(hostMegabytes:number,signals:ReadyMemorySignalsV1={}):number{
 if(!Number.isFinite(hostMegabytes)||hostMegabytes<=0)return P.memoryFloorMegabytes;
 const base=Math.min(P.memoryFloorMegabytes,Math.max(P.memoryFloorMinimumMegabytes,Math.floor(hostMegabytes*P.memoryFloorShareBasisPoints/10000))),raise=P.memoryFloorPressure,points=(signals.pressure==="critical"?raise.criticalBasisPoints:signals.pressure==="warn"?raise.warnBasisPoints:0)+(signals.swapOut===true?raise.swapOutBasisPoints:0)+(signals.compressorGrowth===true?raise.compressorBasisPoints:0);
 return base+Math.floor(hostMegabytes*points/10000);
}

/** 🌡️ The counters of a macOS `vm_stat` text that show pressure: the cumulative swap-outs and the pages the compressor occupies, with the page size; `undefined` for a text without them. */
export function readyVmCountersV1(text:string):Readonly<{swapouts:number;compressorMegabytes:number}>|undefined{
 const page=/page size of (\d+) bytes/u.exec(text),swapouts=/^Swapouts:\s+(\d+)\./mu.exec(text),compressor=/^Pages occupied by compressor:\s+(\d+)\./mu.exec(text);
 if(page===null||swapouts===null||compressor===null)return undefined;
 return{swapouts:Number(swapouts[1]),compressorMegabytes:Math.floor(Number(compressor[1])*Number(page[1])/1048576)};
}

/** 🌡️ The signals two `vm_stat` samples show: swap-out when the cumulative swap-outs grew, compressor growth when the compressor holds at least `memoryFloorPressure.compressorGrowthMegabytes` more than before. The first sample (no earlier one) shows none. A pure function that every language ports as written.
 * @see ./🧪️tests/🧮️early-admission/🟦️.ts */
export function readyVmSignalsV1(before:ReturnType<typeof readyVmCountersV1>,after:ReturnType<typeof readyVmCountersV1>):ReadyMemorySignalsV1{
 if(before===undefined||after===undefined)return{};
 return{...after.swapouts>before.swapouts?{swapOut:true}:{},...after.compressorMegabytes-before.compressorMegabytes>=P.memoryFloorPressure.compressorGrowthMegabytes?{compressorGrowth:true}:{}};
}

/** 🌡️ The pressure signals of this machine now: on macOS the kernel pressure level (`kern.memorystatus_vm_pressure_level`: 1 normal, 2 warn, 4 critical) and the swap-out and compressor deltas of `vm_stat` since the last read, read at most every `memoryMirrorMilliseconds`; `{}` where nothing can be read. */
export function readyMemorySignalsNowV1(read:(command:string,args:readonly string[])=>string=(command,args)=>execFileSync(command,[...args],{encoding:"utf8",timeout:P.memoryMirrorPollMilliseconds})):ReadyMemorySignalsV1{
 if(process.platform!=="darwin")return{};
 const at=Date.now();
 if(signalsCache===undefined||at-signalsCache.at>=P.memoryMirrorMilliseconds){
  let level="",counters:ReturnType<typeof readyVmCountersV1>;
  try{level=read("sysctl",["-n","kern.memorystatus_vm_pressure_level"]).trim();}catch{}
  try{counters=readyVmCountersV1(read("vm_stat",[]));}catch{}
  const vm=readyVmSignalsV1(signalsCache?.counters,counters);
  signalsCache={at,counters,signals:{...level==="4"?{pressure:"critical" as const}:level==="2"?{pressure:"warn" as const}:{},...vm}};
 }
 return signalsCache.signals;
}
let signalsCache:{at:number;counters:ReturnType<typeof readyVmCountersV1>;signals:ReadyMemorySignalsV1}|undefined;

/** 🧮️ The memory the whole tree of a stage is expected to hold, measured and not declared: the entitlement of the stage claim (the percentile of the peaks of its completed earlier runs, with the largest peak hint the Cargo brokers of the machine left (`hintMegabytes`, see `cargoLargestPeakHintV1`) counted as one more completed run, plus the margin, never above `maximumShareBasisPoints` of the machine), `0` while no run of the stage completed, so a first run waits for the floor only. The start gate of the loop needs this much free beside the floor (`readyMemoryFloorMegabytesV1`), so the warden is not the only guard of a build tree that grows to several times its first grant.
 * @see ./🧪️tests/🧮️stage-need/🟦️.ts, ../../🌡️load/🪑️stage-claim/🟦️.ts */
export function readyStageNeedLearnedMegabytesV1(input:Readonly<{totalMegabytes:number;stage:string;runs:readonly Readonly<{stage:string;outcome:string;peakMegabytes:number|null}>[];hintMegabytes?:number}>):number{
 const runs=input.hintMegabytes===undefined?input.runs:[...input.runs,{stage:input.stage,outcome:"ok",peakMegabytes:input.hintMegabytes}];
 if(!runs.some(run=>run.stage===input.stage&&run.outcome==="ok"&&run.peakMegabytes!==null&&Number.isFinite(run.peakMegabytes)&&run.peakMegabytes>0))return 0;
 return readyStageEntitlementV1({totalMegabytes:input.totalMegabytes,stage:input.stage,runs});
}

/** 🧮️ The need a host admits: the learned need, never more than `stageNeedShareBasisPoints` of the machine together with the unraised floor, so a small worker is not asked for the peak that a bigger machine measured, and a stage that peaked high does not keep a worker out that backing off under pressure protects better than a reservation up front. */
export function readyStageNeedClampV1(learnedMegabytes:number,totalMegabytes:number,floorMegabytes:number=readyMemoryFloorMegabytesV1(totalMegabytes)):number{
 return Math.min(learnedMegabytes,Math.max(0,Math.floor(totalMegabytes*P.stageNeedShareBasisPoints/10000)-floorMegabytes));
}

/** 🚦️ Whether a stage may start: the available memory covers the floor (raised by the pressure signals) plus the clamped need, which together never ask for more than `stageNeedShareBasisPoints` of the machine unless the raised floor alone does, so one pressure reading is not charged three times (the raised floor, the learned peak on top of it, and the warden hold); the warden hold is asked with the unraised floor because the warden already weighs the pressure itself. Pure and language-agnostic.
 * @see ./🧪️tests/🧮️stage-need/pressure-gate.json */
export function readyMemoryGateV1(input:Readonly<{totalMegabytes:number;availableMegabytes:number|null;learnedMegabytes:number;signals:ReadyMemorySignalsV1}>):Readonly<{ok:boolean;floorMegabytes:number;needMegabytes:number}>{
 const floor=readyMemoryFloorMegabytesV1(input.totalMegabytes,input.signals),need=readyStageNeedClampV1(input.learnedMegabytes,input.totalMegabytes,floor);
 return Object.freeze({ok:input.availableMegabytes===null||input.availableMegabytes>=floor+need,floorMegabytes:floor,needMegabytes:need});
}

/** 🧮️ The measured need of a stage on this host: `readyStageNeedLearnedMegabytesV1` clamped to what the host admits.
 * @see ./🧪️tests/🧮️stage-need/🟦️.ts */
export function readyStageNeedMegabytesV1(input:Readonly<{totalMegabytes:number;stage:string;runs:readonly Readonly<{stage:string;outcome:string;peakMegabytes:number|null}>[];hintMegabytes?:number}>):number{
 return readyStageNeedClampV1(readyStageNeedLearnedMegabytesV1(input),input.totalMegabytes);
}

/** 🔌️ The real ports of a machine: the files below the worktree, the free memory by the memory gate of the graph (`fleetHostReadingV1` against `memoryFloorMegabytes`), the stage runner and `ready.json` in the store of the fleet. */
export async function createReadyPortsV1(input:Readonly<{signal?:AbortSignal;facts?(path:string):ReadyFilesystemFactsV1|null;root:string;environment:Readonly<Record<string,string|undefined>>;origin:string;group:string|undefined;home?:string;stages?:readonly ReadyStageV1[];storeGate?:Pick<StoreGateV1,"open">;work?:{busy:boolean;running?:number;drainGate?:boolean;reload?:boolean;wake?:()=>void};drain?:AbortSignal;writer?:ReadyStoreWriterV1;verify?:(origin:string,text:string,signature:string)=>Promise<boolean>;say(line:string):void}>):Promise<ReadyPortsV1>{
 const directory=machinePathV1(input.root,...P.directory),stateFile=join(directory,P.stateName),marker=machinePathV1(input.root,".cache","f",P.markerName),windows=process.platform==="win32";
 const store=input.environment.SEMIO_FLEET_STORE_ROOT,gate=input.storeGate??storeGateV1;
 const openStore=():string|undefined=>store!==undefined&&store!==""&&gate.open(store)?store:undefined;
 let replicaWatch:Readonly<{token:string;sinceMs:number}>|undefined;
 const generation=():string|undefined=>readyInstalledGenerationV1(input.home??homedir(),input.environment);
 const proof:NonNullable<ReadyPortsV1["proof"]>={
  read:()=>{try{return readyProofReadV1((JSON.parse(readFileSync(stateFile,"utf8")) as {proof?:unknown}).proof);}catch{return null;}},
  write:value=>writeReadyLocalRecordV1(stateFile,{...state.read(),proof:value}),
 };
 const status=createReadyStatusV1({carried:()=>readyCarriedStatusV1({proof:proof.read(),now:Date.now(),generation:generation()}),store:input.environment.SEMIO_FLEET_STORE_ROOT,origin:input.origin,report:line=>{input.say(line);},generation,...input.writer===undefined?{}:{writer:input.writer}}),put=(file:string,text:string):void=>{if(input.writer!==undefined){input.writer.write(file,text);return;}if(!storeGateV1.open(input.environment.SEMIO_FLEET_STORE_ROOT))return;mkdirSync(dirname(file),{recursive:true});readyWriteStoreFileV1(file,text);};
 let greenVerified:ReadonlySet<string>=new Set<string>(),greenVerifying=false,greenLatest:ReturnType<typeof greenReceiptsV1>=[],greenCovered="";
 const greenKey=(rows:ReturnType<typeof greenReceiptsV1>)=>rows.map(row=>row.signature.value).join("|");
 const greenRefresh=():void=>{
  if(greenVerifying)return;
  const batch=greenLatest;greenVerifying=true;
  void greenVerifiedV1(input.verify??greenRegistryVerifyV1({root:input.root}),batch).then(set=>{greenVerified=set;greenCovered=greenKey(batch);},()=>{}).finally(()=>{greenVerifying=false;if(greenKey(greenLatest)!==greenCovered&&greenKey(greenLatest)!==greenKey(batch))greenRefresh();});
 };
 const superseded=new Set<string>(),greenInstalled=greenInstalledV1,inputHashes=new Map<string,{stamp:string;hash:string}>(),dependencyHashes=new Map<string,{stamp:string;hash:string}>(),nativeHashes=new Map<string,{stamp:string;hash:string}>(),scan=createReadyNativeScanV1({root:input.root,say:input.say,...input.signal===undefined?{}:{signal:input.signal}});
 const lockLook:{probedMs:number;coherent:boolean;hold:ReadyLockHoldV1}={probedMs:0,coherent:true,hold:{since:null,hold:false}};
 const stamp=(row:BigIntStats)=>[row.dev,row.ino,row.mode,row.size,row.mtimeNs,row.ctimeNs].join(":");
 const hashOf=(path:string,stage:ReadyStageV1):string|undefined=>{
   if(stage.nativeSourceInputs===true)return scan.latest()?.hashes.get(path);
   const absolute=join(input.root,...path.split("/")),dependencies=stage.dependencyInputs===true,native=stage.nativeSourceInputs===true||stage.sourceRoots!==undefined,hashes=dependencies?dependencyHashes:native?nativeHashes:inputHashes;
   let fd:number|undefined;
  try{
    const row=statSync(absolute,{bigint:true}),before=stamp(row),cached=hashes.get(path);
    if(!row.isFile())throw refuseBuildV1("invalid","remote-execution.regular-readiness-input-required");
    if(cached?.stamp===before)return cached.hash;
    if(dependencies){
     const inside=relative(realpathSync(input.root),realpathSync(absolute));
     if(inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw refuseBuildV1("failed","remote-execution.readiness-dependency-input-escapes-the-workspace");
    }
   fd=openSync(absolute,constants.O_RDONLY|(constants.O_NONBLOCK??0));
    if(before!==stamp(fstatSync(fd,{bigint:true})))throw refuseBuildV1("failed","remote-execution.readiness-input-changed-before-hashing");
    const hash=dependencies?path.endsWith("package.json")?readyManifestDigestV1(readFileSync(fd)):sha(readFileSync(fd)):native?sha(readFileSync(fd)):readyInputHashV1(path,readFileSync(fd,"utf8"));
   if(before!==stamp(fstatSync(fd,{bigint:true}))||before!==stamp(statSync(absolute,{bigint:true})))throw refuseBuildV1("failed","remote-execution.readiness-input-changed-during-hashing");
    hashes.set(path,{stamp:before,hash});return hash;
   }catch{hashes.delete(path);return undefined;}
  finally{if(fd!==undefined)closeSync(fd);}
 };
 const recentRuns=():readonly ReadyTimingV1[]=>{try{return(JSON.parse(readFileSync(join(directory,P.timingsName),"utf8")) as {runs:ReadyTimingV1[]}).runs;}catch{return[];}};
 const owner=`${process.pid}:${Math.random().toString(16).slice(2)}`,jitter=parseInt(sha(input.origin).slice(0,8),16)/0x100000000;
  let lastSliceOwner:string|undefined,lastSliceReport:string|undefined;
 const plan=input.stages??await readyStagesForRootV1(READY_STAGES_V1,input.root,readyToolsRoleV1(input.origin,input.group),input.signal),platform=readyPlatformV1(),home=input.home??homedir(),lease=createReadyLeaseV1({directory,owner});
 let nativeTold:string|undefined;
 const rooted=new Map<string,Readonly<{atMs:number;paths:readonly string[]}>>();
 const refresh=async(stages:readonly ReadyStageV1[]):Promise<void>=>{
  const native=stages.filter(stage=>stage.nativeSourceInputs===true);
  if(native.length)await scan.refresh(native.flatMap(stage=>stage.inputs));
 };
 const measure=(stages:readonly ReadyStageV1[])=>{
  const measured=stages.map(stage=>{
   if(stage.nativeSourceInputs===true){
    const inputs=scan.latest()?.inputs;
    if(inputs===undefined)return stage;
    const told=inputs.state==="known"?inputs.state:inputs.reason;
    if(told!==nativeTold&&(nativeTold!==undefined||inputs.state==="unknown"))input.say(readyNativeInputTextV1(inputs,stage.name));
    nativeTold=told;
    return {...stage,native:inputs};
   }
   if(stage.sourceRoots!==undefined){
    const now=Date.now(),seen=rooted.get(stage.name);
    if(seen===undefined||now-seen.atMs>=READY_SOURCE_ROOT_POLICY_V1.listingMilliseconds)rooted.set(stage.name,{atMs:now,paths:readySourceRootPathsV1(input.root,stage.sourceRoots)});
    return {...stage,inputs:[...new Set([...stage.inputs,...rooted.get(stage.name)!.paths])].sort()};
   }
   if(!stage.dependencyInputs)return stage;
   const {manifest,lock}=schema.definitions.DependencyInputs.const;
   const paths=new Set([...stage.inputs,...javascriptPublishedLockInputsV1(input.root,manifest,lock)]);
   for(const key of dependencyHashes.keys())if(!paths.has(key))dependencyHashes.delete(key);
   return {...stage,inputs:[...paths].sort()};
  });
  const live=readyDigestsV1({platform,hash:hashOf,stages:measured});
  if(!measured.some(stage=>stage.dependencyInputs===true))return live;
  const at=Date.now();
  if(at-lockLook.probedMs>=READY_LOCK_HOLD_POLICY_V1.probeIntervalMilliseconds){lockLook.probedMs=at;lockLook.coherent=readyLockCoherentV1(input.root);}
  const before=lockLook.hold,after=readyLockHoldV1({coherent:lockLook.coherent,now:at,since:before.since}),passed=state.read().stages,names=measured.filter(stage=>stage.dependencyInputs===true).map(stage=>stage.name),transition=readyLockHoldTransitionV1(before,after);
  lockLook.hold=after;
  if(transition!==null)for(const name of names)input.say(readyLockHoldTextV1(transition,name));
  if(!after.hold)return live;
  return readyCombineDigestsV1(live.stages.map(row=>names.includes(row.name)?{name:row.name,digest:readyLockHeldDigestV1({hold:true,live:row.digest,passed:passed[row.name]?.invalidated===true?null:passed[row.name]?.digest??null})}:row));
 };
 const sealedDoor=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../🏛️sealed/🚪️entry/🟦️.ts",import.meta.url)));
 const state:ReadyPortsV1["state"]={
  read:()=>{try{const value=JSON.parse(readFileSync(stateFile,"utf8")) as ReadyLocalStateV1;return value.version===1&&value.stages!==null&&typeof value.stages==="object"?value:emptyReadyStateV1();}catch{return emptyReadyStateV1();}},
  write:value=>writeReadyLocalRecordV1(stateFile,{...value,proof:proof.read()??undefined}),
 };
 const probes=createReadyProbesV1({root:input.root,environment:input.environment,repo:()=>readyRepoBinaryV1(input.home??homedir(),input.environment),generation});
 const compiler=()=>{const seen=inspectTypescriptCompilerV1({root:input.root});return seen.ok||(seen.refusal.code==="typescript-compiler-declaration"&&seen.refusal.found===null&&!existsSync(seen.refusal.resolved))?null:{en:seen.refusal.en,de:seen.refusal.de};};
 const launchProof=(stage:string,recipe:string,current:ReadyLocalStateV1):ReadyStageLaunchV1|undefined=>{
  const index=plan.findIndex(row=>row.name===stage);
  if(index<0||index>64||scan.latest()===undefined&&plan.slice(0,index+1).some(row=>row.nativeSourceInputs===true))return undefined;
  const digests=measure(plan.slice(0,index+1)).stages,prerequisites:ReadyStageLaunchV1["prerequisites"][number][]=[];
  const required=readyLaunchPredecessorsV1(digests,index,readyDoneV1(current.stages),readyStageHoldsV1(input.root,plan.map(row=>row.name)).filter(row=>row.state==="held").map(row=>row.stage));
  if(required===undefined)return undefined;
  for(const row of required){
   const completed=current.stages[row.name]!,proof=current.appliedCompletions?.[row.name];
   prerequisites.push({stage:row.name,digest:completed.digest,doneMs:completed.doneMs,...proof===undefined?{}:{completion:proof}});
  }
  const proof:ReadyStageLaunchV1={version:1,platform,digest:digests.at(-1)!.digest,recipe,prerequisites};
  return validateJsonSchemaSubset(schema.definitions.StageLaunch,proof,schema).length?undefined:proof;
 };
 const completion:ReadyStageCompletionV1={
  refresh:()=>refresh(plan),
  capture(stage,recipe){return lease.peek()==="own"?launchProof(stage.name,recipe,state.read()):undefined;},
  apply(flight,endedMs,result){
   const launch=flight.launch;
   if(launch===undefined||flight.stop!==undefined||!Number.isSafeInteger(endedMs)||endedMs>Date.now()||validateJsonSchemaSubset(schema.definitions.StageLaunch,launch,schema).length)return"unproven";
   if(lease.peek()!=="own")throw refuseBuildV1("invalid","remote-execution.the-readiness-lease-is-required-to-apply");
   const stage=plan.find(row=>row.name===flight.stage),current=state.read(),id=watchdogOwnerV1(flight);
   if(stage===undefined)return"unproven";
   if(current.appliedCompletions?.[flight.stage]===id)return"known";
   const command=readyStageCommandV1(stage,input.root,home,input.environment),expected=command===undefined?undefined:launchProof(flight.stage,readyStageRecipeV1(stage,command),current);
   if(expected===undefined||!sameReadyLaunchV1(launch,expected)||stage.name==="native"&&readyRepoBinaryV1(home,input.environment)===undefined||stage.name==="dependencies"&&compiler()!==null)return"unproven";
   const done=current.stages[flight.stage];
   if(done?.digest===launch.digest&&done.invalidated!==true&&done.doneMs>=endedMs)return"unproven";
   const ownFailure=current.failure?.stage===flight.stage,peakMegabytes=Math.max(current.peakMegabytes??0,result.peakMegabytes??0)||current.peakMegabytes;
   state.write({...current,stages:{...current.stages,[flight.stage]:{digest:launch.digest,doneMs:endedMs,...stage.installsBinary===true&&readyInstalledGenerationV1(home,input.environment)!==undefined?{generation:readyInstalledGenerationV1(home,input.environment)!}:{}}},appliedCompletions:{...current.appliedCompletions,[flight.stage]:id},
    failure:ownFailure?null:current.failure,attempts:ownFailure||current.failure===null?0:current.attempts,peakMegabytes,
    readyMs:plan.at(-1)?.name===flight.stage?endedMs:current.readyMs});
   return"applied";
  },
 };

 return{
  server:isServer(input.origin,input.group),...input.stages===undefined&&plan===READY_STAGES_V1?{}:{stages:plan},holds:()=>readyStageHoldsV1(input.root,plan.map(stage=>stage.name)),now:Date.now,jitter,cores:availableParallelism(),
  sleep:(milliseconds,signal)=>new Promise<void>(done=>{
   if(signal.aborted)return done();
   const finish=()=>{clearTimeout(timer);signal.removeEventListener("abort",finish);done();};
   const timer=setTimeout(finish,milliseconds);
   signal.addEventListener("abort",finish,{once:true});
  }),
   digests:async()=>{await refresh(plan);return measure(plan);},
   ...readyToolsRoleV1(input.origin,input.group)==="worker"?{cliFit:(attempts:number)=>observeReadyFitV1({root:input.root,environment:input.environment,home,attempts,...openStore()===undefined?{}:{storeRoot:openStore()}}).catch(error=>{input.say(`the CLI fit could not be observed (${String((error as Error)?.message??error).slice(0,200)}) / Die Passung der CLI ließ sich nicht beobachten`);return undefined;})}:{},
   root:input.root,
   consent:async()=>(await gateConsentBlockedV1(input.root,{door:"worker-stage",environment:input.environment})).fault,
   tree:()=>{const store=openStore();if(store===undefined)return null;try{return readdirSync(join(store,"v1",P.treeStampDirectory)).filter(name=>!name.startsWith(".")).sort().join("|");}catch{return null;}},
   state,
   proof,
  marker:{exists:()=>existsSync(marker),write:()=>{mkdirSync(machinePathV1(input.root,".cache","f"),{recursive:true});writeFileSync(marker,new Date().toISOString()+"\n");}},
  repoPresent:()=>readyRepoBinaryV1(input.home??homedir(),input.environment)!==undefined,
  offered:()=>{const store=openStore();if(store===undefined)return[];try{return readyOfferedOfV1(JSON.parse(readFileSync(join(store,"v1","origins",input.origin,P.statusName),"utf8")));}catch{return[];}},
  probes,probeRound:probes.round,
  generation,
  implementation:()=>{let sealed="";try{sealed=readSealedPointerV1(sealedEntryOfV1(input.root,sealedDoor))?.digest??"";}catch{}return `${readyInstalledGenerationV1(input.home??homedir(),input.environment)??""}+${sealed}`;},
  human:()=>readyHumanActiveV1(directory),
  releaseBuild:stage=>releaseBuildRunningV1()||workerExecutingV1(input.root)||(stage!==undefined&&remoteDemandYieldsV1(input.root,stage)),
  planBusy:()=>readyLocalPlanBusyV1(directory),
  diskWarden:()=>{try{return readReadyDiskWardenV1(input.environment,Date.now());}catch{return null;}},
  foregroundBusy:()=>{try{return readyAgedWaiterV1(readWaiters(hostCapacityDirectoryV1(input.environment),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1,undefined,false),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1.wait.agingMilliseconds);}catch{return false;}},
  replicaBacklog:()=>{const store=openStore();if(store===undefined)return null;try{return readyReplicaBacklogV1(readFileSync(join(store,"v1","origins",input.origin,"attest.json"),"utf8"));}catch{return null;}},
  replicaStalled:()=>{const store=openStore();if(store===undefined)return null;try{const reading=readyReplicaStallV1(replicaWatch,readFileSync(join(store,"v1","origins",input.origin,"attest.json"),"utf8"));replicaWatch=reading.next;return reading.stalled;}catch{return null;}},
  herd:(stage,digest,waitedMilliseconds)=>readyHerdV1({stage,digest,origin:input.origin,peers:READY_HERD_POLICY_V1.stages.includes(stage)?readReadyHerdPeersV1(openStore()):[],nowMs:Date.now(),waitedMilliseconds}),
  lease,
  inflight:()=>{const row=readInflightV1(join(directory,P.inflightName));return row!==undefined&&(stageProcessAliveV1(directory,row)||existsSync(row.exitFile))?row.stage:undefined;},
  recorded:()=>readInflightV1(join(directory,P.inflightName))!==undefined,
   disk:stage=>readyDiskShortV1({stage,paths:[machinePathV1(input.root,".cache"),tmpdir()],facts:input.facts??readyFilesystemFactsV1,runs:recentRuns(),identity:path=>{if(scan.latest()===undefined&&plan.some(row=>row.nativeSourceInputs===true))return undefined;const digest=measure(plan).stages.find(row=>row.name===stage)?.digest,device=readyInodeDeviceV1(path);return digest===undefined||device===undefined?undefined:{origin:input.origin,digest,device};},derivedInodes:readyDerivedInodesV1(stage,input.root,readyScopesOfStageV1(plan,stage)),imageNeedMegabytes:readyStageImageNeedV1(state.read().failure,stage,()=>scan.latest()===undefined&&plan.some(row=>row.nativeSourceInputs===true)?undefined:measure(plan))}),
   diskUnknown:()=>readyDiskUnknownV1({paths:[machinePathV1(input.root,".cache"),tmpdir()],facts:input.facts??readyFilesystemFactsV1}),
   dependencyCapacity:(()=>{
    const imageDirectory=machinePathV1(input.root,...cachePolicy.partitions.dependencies.directory.split("/")),root=join(imageDirectory,directoryStorageSchema.definitions.Protocol.const.root),leaseDirectory=machinePathV1(input.root,".cache/b/l/m/data"),timeoutMs=NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds;
    return{root,read:async(signal:AbortSignal)=>{
     if(!existsSync(leaseDirectory)||signal.aborted)return;
     const probe=AbortSignal.any([signal,AbortSignal.timeout(timeoutMs*2)]);
     try{return await withNativeDirectorySharedReadV1({leaseDirectory,imageDirectory,signal:probe,timeoutMs},()=>readDependencyCapacityV1(root,probe));}catch{return;}
    }};
   })(),
   freeInodes:()=>{const inodes=(input.facts??readyFilesystemFactsV1)(machinePathV1(input.root,".cache"))?.freeInodes;return typeof inodes==="number"?inodes:null;},
   units:()=>{try{return readBuildCountersV1(input.root).unit;}catch{return null;}},
   freeMegabytes:()=>{const free=[machinePathV1(input.root,".cache"),tmpdir()].map(path=>(input.facts??readyFilesystemFactsV1)(path)?.freeBytes).filter((bytes):bytes is number=>typeof bytes==="number");return free.length===0?null:Math.floor(Math.min(...free)/1048576);},
   recover:async request=>{
    const facts=input.facts??readyFilesystemFactsV1,reading=()=>{const row=facts(request.short.path);return row===null||row.freeBytes===null?undefined:{partition:request.short.path,totalBytes:row.freeBytes,freeBytes:row.freeBytes};};
    const{recoverNeedV1}=await import("../../../🌡️host-capacity/🧹️disk-recovery/🟦️.ts"),{realDiskWritersV1}=await import("../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts");
    const writers=realDiskWritersV1({workspace:input.root,home:input.home??homedir(),tmp:tmpdir(),uid:process.getuid?.()??0,environment:input.environment,language:"both",report:request.report,free:()=>reading()?.freeBytes,...(request.short.resource==="space"?{pressure:{path:request.short.path,requiredFreeBytes:request.short.needed*1048576}}:{})});
    if(request.short.resource==="space"){const row=facts(request.short.path);try{await sweepTicketGeneratedV1(input.root,{language:"both",report:request.report,signal:request.signal,volume:()=>row===null||row.freeBytes===null?null:{freeBytes:row.freeBytes,totalBytes:row.totalBytes??null}});}catch(error){if(request.signal.aborted)throw error;request.report(`sweeping the ticket output failed (${cutCodePoints(String((error as Error)?.message??error),200)}) / Aufräumen der Ticket-Ausgaben fehlgeschlagen`);}}
    const outcome=await recoverNeedV1({facts:reading,needBytes:request.short.needed*1048576,writers,language:"both",report:request.report,signal:request.signal});
    return{fits:outcome.verdict!=="refuse",consumers:outcome.consumers};
   },
   sweep:async request=>{
    const facts=input.facts??readyFilesystemFactsV1,path=request.inodeTarget?.path??machinePathV1(input.root,".cache"),reading=()=>{const row=facts(path);return row===null||row.freeBytes===null?undefined:{partition:path,totalBytes:row.totalBytes??row.freeBytes,freeBytes:row.freeBytes};};
    const{sweepDiskV1}=await import("../../../🌡️host-capacity/🧹️disk-recovery/🟦️.ts"),{realDiskWritersV1}=await import("../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts");
    const writers=realDiskWritersV1({workspace:input.root,home:input.home??homedir(),tmp:tmpdir(),uid:process.getuid?.()??0,environment:input.environment,language:"both",report:request.report,free:()=>reading()?.freeBytes,pressure:{path,requiredFreeBytes:request.neededMegabytes*1048576}}),device=input.environment[INODE_PRESSURE_V1.developmentEnvironment]==="1"&&request.inodeTarget?.device===readyInodeDeviceV1(path)?request.inodeTarget?.device:undefined;
    const outcome=await sweepDiskV1({facts:reading,needBytes:request.neededMegabytes*1048576,...request.inodeTarget===undefined?{}:{scarce:"inodes",inodeTarget:{needed:request.inodeTarget.needed,free:()=>facts(path)?.freeInodes??null,...device===undefined?{}:{pressure:{path,device,floor:request.inodeTarget.needed}}},census:{root:path}},writers,language:"both",report:request.report,signal:request.signal});
    return{fits:outcome.verdict!=="refuse",consumers:outcome.consumers};
   },
   compiler,
   launcherRefusal:()=>readLauncherRefusalV1(input.root,Date.now()),
   discardDependencies:()=>{const directory=machinePathV1(input.root,...cachePolicy.partitions.dependencies.directory.split("/"));return withNativeDirectorySharedReadV1({leaseDirectory:machinePathV1(input.root,".cache/b/l/m/data"),imageDirectory:directory,signal:AbortSignal.timeout(NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds*2),timeoutMs:NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds},()=>discardDependencyGenerationsV1(join(directory,"m")));},
 plan:{ceilingMegabytes:planCeilingMegabytesV1(Math.floor(totalmem()/1048576)),self:input.origin,peers:()=>{const store=openStore(),now=Date.now();return store===undefined?[]:[...readPlanPeersV1({store,now}),...readServerPlanPeersV1({store,now})];},want:row=>{const store=input.environment.SEMIO_FLEET_STORE_ROOT;if(store!==undefined&&store!=="")put(join(store,"v1","origins",input.origin,PLAN_PRODUCER_POLICY_V1.wantedName),JSON.stringify(planWantV1({origin:input.origin,now:Date.now(),...row})));},offer:request=>{const repo=readyRepoBinaryV1(input.home??homedir(),input.environment);return repo===undefined?Promise.reject(refuseBuildV1("failed","remote-execution.repo-binary-missing")):realPlanProduceV1({repo,root:input.root,environment:input.environment})({arguments:request.arguments,neededMegabytes:0,pass:1,signal:request.signal});}},
 memory:stage=>{const reading=fleetHostReadingV1({environment:input.environment}),free=reading.availableMegabytes,learned=stage===undefined||reading.hostMegabytes<=0?0:Math.max(readyStageNeedLearnedMegabytesV1({totalMegabytes:reading.hostMegabytes,stage,runs:recentRuns(),hintMegabytes:cargoLargestPeakHintV1(hostCapacityDirectoryV1(input.environment))}),readyWardenPeakMegabytesV1(stage,recentRuns())),gate=readyMemoryGateV1({totalMegabytes:reading.hostMegabytes,availableMegabytes:free,learnedMegabytes:learned,signals:readyMemorySignalsNowV1()}),held=(()=>{try{const state=readHostWardenStateV1(undefined,Date.now());return state!==null&&readyStageWardenHoldsV1(state,gate.floorMegabytes,gate.needMegabytes,Date.now());}catch{return false;}})();return{availableMegabytes:free,ok:gate.ok&&!held,floorMegabytes:gate.floorMegabytes+gate.needMegabytes,needMegabytes:gate.needMegabytes,learnedNeedMegabytes:learned,heldByWarden:held};},
  run:(stage,options)=>runReadyStageV1({completion,origin:input.origin,root:input.root,environment:input.environment,stage,...input.home===undefined?{}:{home:input.home},...input.facts===undefined?{}:{facts:input.facts},orphans:{registryRoot:readyRegistryRootV1(input.environment,process.platform,input.home??homedir()),windows:()=>{try{return readyStoppedWindowsV1(recentRuns().filter(run=>run.attempts!==null));}catch{return[];}},human:()=>{try{return readyHumanRecordV1(readFileSync(join(directory,P.humanName),"utf8"));}catch{return null;}}},...options}),
  status,say:input.say,
   blocker:createRealReadyBlockerReporterV1({root:input.root,origin:input.origin,say:input.say,...input.signal===undefined?{}:{signal:input.signal},...input.environment.SEMIO_FLEET_STORE_ROOT===undefined||input.environment.SEMIO_FLEET_STORE_ROOT===""?{}:{storeRoot:input.environment.SEMIO_FLEET_STORE_ROOT}}),
   mirror:(stage,lines,owner)=>{
   if(input.environment.SEMIO_FLEET_STORE_ROOT===undefined||input.environment.SEMIO_FLEET_STORE_ROOT==="")return;
   try{
    const facts=volumeFactsTextV1(input.root);let text=`${new Date().toISOString()} ${stage}\n${lines.join("\n")}\n${facts===""?"":facts+"\n"}`;
    if(text.length>P.mirrorBytes)text=text.slice(text.length-P.mirrorBytes);
    const dir=join(input.environment.SEMIO_FLEET_STORE_ROOT,"v1","origins",input.origin),file=join(dir,`${P.mirrorPrefix}${stage}.txt`);
    put(file,text);
   }catch{}
    if(owner===undefined)return;
    const slot=ownedSliceReportV1(input.root,owner);if(slot===undefined)return;
    let report:string|undefined;
    try{
     if(statSync(slot.file).size<=P.sliceReport.fileBytes){
      const bytes=readFileSync(slot.file);
      if(bytes.length<=P.sliceReport.fileBytes){const text=bytes.toString("utf8");if(JSON.parse(text)?.readyOwner===owner)report=text;}
     }
    }catch{}
    try{
     const dir=join(input.environment.SEMIO_FLEET_STORE_ROOT,"v1","origins",input.origin),target=join(dir,P.sliceReport.name);
     if(report!==undefined){
      if(report!==lastSliceReport)put(target,report);
      lastSliceReport=report;
     }else if(lastSliceOwner!==owner&&storeGateV1.open(input.environment.SEMIO_FLEET_STORE_ROOT)){rmSync(target,{force:true});lastSliceReport=undefined;}
     lastSliceOwner=owner;
    }catch{}
  },
  timing:run=>{
   try{
    const local=join(directory,P.timingsName);
    let runs:ReadyTimingV1[]=[];
    try{runs=(JSON.parse(readFileSync(local,"utf8")) as {runs:ReadyTimingV1[]}).runs;}catch{}
    runs=[...runs,run].slice(-P.timingsKept);
    const doc={version:1,origin:input.origin,runs,updatedMs:Date.now()};
    mkdirSync(directory,{recursive:true});writeFileSync(local,JSON.stringify(doc));
    const store=input.environment.SEMIO_FLEET_STORE_ROOT;
    if(store!==undefined&&store!==""&&validateJsonSchemaSubset(schema.definitions.Timings,doc,schema).length===0){const dir=join(store,"v1","origins",input.origin),file=join(dir,P.timingsName);put(file,JSON.stringify(doc));}
   }catch{}
  },
  busy:busy=>{if(input.work===undefined)return;input.work.busy=busy;if(!busy)input.work.wake?.();},
  steps:delta=>{if(input.work===undefined)return;input.work.running=Math.max(0,(input.work.running??0)+delta);if(delta<0&&input.work.running===0)input.work.wake?.();},
  supersede:stage=>{
   if((input.stages??READY_STAGES_V1).find(row=>row.name===stage)?.installsBinary!==true||superseded.has(stage))return false;
   try{
    const triple=greenTripleV1(),installed=greenInstalled(input.home??homedir(),input.environment);
    const contracts=greenContractsV1(input.root);
    if(triple===undefined||contracts===undefined)return false;
    const receipts=greenReceiptsV1(openStore(),triple);
    greenLatest=receipts;if(greenKey(receipts)!==greenCovered)greenRefresh();
    const decision=greenSelectV1({receipts,verified:greenVerified,triple,need:{contracts,accepts:greenAcceptedDigestsV1({root:input.root,storeRoot:openStore(),triple,receipts,need:contracts})},...installed===undefined?{}:{installedBinary:installed.binary},nowMs:Date.now()});
    if(decision.action!=="adopt")return false;
    const marker=join(directory,P.supersededName),flight=readInflightV1(join(directory,P.inflightName));
    try{const past=JSON.parse(readFileSync(marker,"utf8")) as {stage?:string;atMs?:number};if(past.stage===stage&&Number.isFinite(past.atMs)&&flight!==undefined&&flight.startedMs>=past.atMs!)return false;}catch{}
    superseded.add(stage);mkdirSync(directory,{recursive:true});writeFileSync(marker,JSON.stringify({stage,atMs:Date.now()}));writeFileSync(join(directory,P.cancelName),"green\n");return true;
   }catch{return false;}
  },
  draining:()=>input.drain?.aborted===true,
  drainGate:atGate=>{if(input.work!==undefined)input.work.drainGate=atGate;},
  supervisor:{started:readyModuleCodeV1(),current:readyModuleCodeNowV1,startedMs:Date.now(),reload:()=>{if(input.work!==undefined)input.work.reload=true;}},
 };
}

/** 🚦️ Runs the readiness loop of this machine until the signal aborts, at a low priority, with the fleet variables of the replica daemon; the group server hosts the metrics collector, mirrors its memory like a worker (`memory.json`, no warden is started) and produces the graph plans no worker can fund (`🏭️plan-producer`) until the signal aborts (a ref'd long timer keeps the idle event loop asleep: Bun 1.4.2 spins at 45 % of a core when only an awaited promise and unref'd timers are left). A restart for new code waits while a stage runs (`work.busy`). */
export async function runReady(context:RemoteExecutionSidecarContextV1):Promise<void>{
 const origin=remoteExecutionOriginV1(context.root,context.environment),store=context.environment.SEMIO_FLEET_STORE_ROOT;
 if(store!==undefined&&store!==""){
  await storeGateV1.settle(store);
  const skipped=storeGateV1.skip(store);
  if(skipped!==undefined)context.write(`${skipped.en} / ${skipped.de}`);
 }
 let group=context.environment.SEMIO_FLEET_GROUP;
 if(group===undefined||group==="")try{group=(JSON.parse(readFileSync(machinePathV1(context.root,".cache","f","machine.json"),"utf8")) as {groupId?:string}).groupId;}catch{}
 const writer=createReadyStoreWriterV1();
 let ports:ReadyPortsV1;
 const announcing=setTimeout(()=>context.write(`${P.scopeDerivation.progress.en} / ${P.scopeDerivation.progress.de}`),P.statusIntervalMilliseconds);
 announcing.unref();
 try{ports=await createReadyPortsV1({root:context.root,environment:context.environment,origin,group,writer,...context.environment.HOME===undefined?{}:{home:context.environment.HOME},...context.work===undefined?{}:{work:context.work},...context.drain===undefined?{}:{drain:context.drain},say:context.write,signal:context.signal});}
 catch(error){if(context.signal.aborted)return;throw error;}
 finally{clearTimeout(announcing);}
 const stopMetrics=startFleetMetricsV1(context,origin),codes=createSidecarCodeMirrorV1({root:context.root,store:context.environment.SEMIO_FLEET_STORE_ROOT,origin,roles:P.codeRoles,writer});
 if(ports.server){
  context.write("the group server is never set up by this service / der Gruppenserver wird von diesem Dienst nie eingerichtet");
  const repo=readyRepoBinaryV1(context.environment.HOME??homedir(),context.environment),mirror=createReadyMemoryMirrorV1({store,origin,writer,ensure:()=>undefined}),producer=store===undefined||store===""||repo===undefined?undefined:createPlanProducerV1({store,origin,ceilingMegabytes:planCeilingMegabytesV1(Math.floor(totalmem()/1048576)),signal:context.signal,say:line=>context.write(line),produce:realPlanProduceV1({repo,root:context.root,environment:context.environment})});
  const hold=setInterval(()=>{codes.tick();mirror.tick();void producer?.tick();},P.codeMirrorPollMilliseconds);
  mirror.tick();
  try{await new Promise<void>(done=>{if(context.signal.aborted)done();else context.signal.addEventListener("abort",()=>done(),{once:true});});}finally{clearInterval(hold);stopMetrics();await Promise.race([writer.flush(),new Promise<void>(done=>{setTimeout(done,Math.floor(P.terminateGraceMilliseconds/3)).unref?.();})]);}
  return;
 }
 const capacityView=joinedReadV1(()=>readRemoteExecutionHostViewV1(context.environment,BUILD_HOST_CAPACITY_POLICY_V1)),mirror=createReadyMemoryMirrorV1({store:context.environment.SEMIO_FLEET_STORE_ROOT,origin,writer,grants:createPublishedGrantsSourceV1({origin,policy:BUILD_HOST_CAPACITY_POLICY_V1,view:capacityView}),waiters:createPublishedWaitersSourceV1({origin,policy:BUILD_HOST_CAPACITY_POLICY_V1,view:capacityView})}),census=createPartitionCensusMirrorV1({root:context.root,store:context.environment.SEMIO_FLEET_STORE_ROOT,origin,write:(file,text)=>{writer.write(file,text);},volume:()=>{const row=readyFilesystemFactsV1(machinePathV1(context.root,".cache")),whole=(value:number|null|undefined):number|null=>typeof value==="number"&&Number.isFinite(value)&&value>=0?Math.floor(value):null;return{freeBytes:whole(row.freeBytes),totalBytes:whole(row.totalBytes),freeInodes:whole(row.freeInodes),totalInodes:whole(row.totalInodes)};}}),sweep=createTicketGeneratedSweepV1({root:context.root,signal:context.signal,report:line=>context.write(line),volume:()=>{const row=readyFilesystemFactsV1(machinePathV1(context.root,".cache"));return{freeBytes:typeof row.freeBytes==="number"?row.freeBytes:null,totalBytes:typeof row.totalBytes==="number"?row.totalBytes:null};}}),watermark=(()=>{
  let mark:Promise<Readonly<{tick():Promise<unknown>}>>|undefined;
  const volume=machinePathV1(context.root,".cache");
  return()=>mark??=Promise.all([import("../../../🌡️host-capacity/🧹️disk-recovery/🌊️watermark/🟦️.ts"),import("../../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts")]).then(([{createDiskWatermarkV1},{realDiskWritersV1}])=>createDiskWatermarkV1({signal:context.signal,report:line=>context.write(line),facts:()=>{const row=readyFilesystemFactsV1(volume);return typeof row.freeBytes==="number"&&typeof row.totalBytes==="number"?{partition:volume,totalBytes:row.totalBytes,freeBytes:row.freeBytes}:undefined;},writers:()=>realDiskWritersV1({workspace:context.root,home:homedir(),tmp:tmpdir(),uid:process.getuid?.()??0,environment:context.environment,language:"both",background:true,report:line=>context.write(line)})}));
 })(),collect=createRealFleetCollectPickupV1({root:context.root,environment:context.environment,origin,say:context.write,signal:context.signal,draining:()=>context.drain?.aborted===true}),shed=createReadyShedV1({shedding:()=>{const at=Date.now();return hostWardenSheddingV1(HOST_WARDEN_POLICY_V1,readHostWardenStateV1(undefined,at),at);},diskShort:()=>{const row=readyFilesystemFactsV1(machinePathV1(context.root,".cache"));return typeof row.freeBytes==="number"&&typeof row.totalBytes==="number"&&row.freeBytes<repositoryHostFloorBytesV1(row.totalBytes);},say:line=>context.write(line)}),wired=((context.work!==undefined&&collect!==undefined)?(context.work.collecting=()=>collect.running()):undefined),timer=setInterval(()=>{const run=shed.tick();mirror.tick();if(run.sweep&&context.drain?.aborted!==true)void heal?.tick();if(run.codes)codes.tick();if(run.census)void census.tick();if(collect!==undefined)void collect.tick();if(context.drain?.aborted!==true){if(run.sweep){context.work!==undefined&&(context.work.running=(context.work.running??0)+1);void sweep.tick().finally(()=>{if(context.work!==undefined)context.work.running=Math.max(0,(context.work.running??1)-1);});}if(run.watermark)void watermark().then(row=>row.tick()).catch(()=>undefined);}},P.memoryMirrorPollMilliseconds);
 timer.unref?.();mirror.tick();
 const healStage=(ports.stages??READY_STAGES_V1).find(stage=>stage.name===GREEN_HEAL_POLICY_V1.command.stage),heal=healStage===undefined||context.environment.SEMIO_GREEN_HEAL==="off"?undefined:createRealGreenHealV1({root:context.root,environment:context.environment,origin,say:context.write,signal:context.signal,tree:async()=>(await ports.digests()).stages.find(row=>row.name===healStage.name)?.digest??null,ready:()=>{const state=ports.state.read(),at=Date.now();if(state.readyMs===null)return{ok:false,reason:"not ready"};if(state.failure!==null)return{ok:false,reason:"a stage failed"};if(ports.inflight?.()!=null)return{ok:false,reason:"a stage runs"};if(!ports.repoPresent())return{ok:false,reason:"no repo binary"};try{if(hostWardenSheddingV1(HOST_WARDEN_POLICY_V1,readHostWardenStateV1(undefined,at),at))return{ok:false,reason:"the host sheds load"};}catch{}return{ok:true};}});
 const liveness=startReadyLivenessV1(ports.status,P.livenessMilliseconds),profile=await createStallProfilerV1(),lag=createLoopLagWatchV1({intervalMilliseconds:1000,thresholdMilliseconds:1500,attributeMilliseconds:400,summaryMilliseconds:300000,...profile===undefined?{}:{profile},report:line=>context.write(`ready: ${line}`)}),lagTimer=setInterval(()=>{lag.tick();},1000);lagTimer.unref();
 try{await runReadyV1(heal===undefined?ports:{...ports,greenHeal:heal},context.signal);}finally{clearInterval(timer);await heal?.stop();clearInterval(lagTimer);liveness.stop();stopMetrics();await collect?.stop();await Promise.race([writer.flush(),new Promise<void>(done=>{setTimeout(done,Math.floor(P.terminateGraceMilliseconds/3)).unref?.();})]);}
}
