import {nativeImageContainerFreeBytesSyncV1} from "../💾️storage/🍎️image/⚖️availability/🟦️.ts";
import {createStorageAvailabilityV1} from "./💾️storage-gate/⚖️availability/🟦️.ts";
import { retireStaleRunsV1 } from "./💾️storage-gate/🧹️stale-runs/🟦️.ts";
import {endRunV1,writeRunOwnerV1} from "./🏃️run-owner/🟦️.ts";
import { createCompilerErrorsV1, nativeBuildPassEvidenceV1 } from "./📣️diagnostic.ts";
import {cargoAdmissionTempfailEvidenceV1} from "../🎟️admission/🔁️tempfail/🟦️.ts";
import {schedulerAvailableDirectoriesV1,schedulerIdentityV1,schedulerSelectedManifestV1,schedulerSourceDigestV1} from "../🎟️admission/🔖️scheduler/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../🎛️owned-execution/📥️capture/🟦️.ts";
import { closeCargoPlanningV1, ensureCargoLockCurrentV1 } from "../../../🦀️cargo-workspace/🟦️.ts";
import{withCompilerCapacityConsumptionV1}from"../../../🏗️build/🎟️capacity/🪆️scope/🤲️consumption/🟦️.ts";
import{withNativeBuildStageCapacityV1,readNativeBuildStageCapacityV1,type NativeBuildStageCapacityV1}from"./🎟️stage/🟦️.ts";
import{admitNativeBuildPipelineV1,admitNativeBuildPlanV1,type NativeBuildPackageV1,type NativeBuildPassV1,type NativeBuildJobV1,type NativeBuildPipelineJobV1,type NativeBuildPipelineV1,type NativeBuildPlanV1,type NativeBuildGenerationKindV1,type NativeBuildGenerationV1}from"./📋️contract/🟦️.ts";
import {CargoGraphOperationsV1} from "./📥️planning/🟦️.ts";
import {recordFinishedUnitsV1} from "../🎟️admission/🔁️tempfail/🟦️.ts";
import {componentPassReplayStagesV1,componentPassTempfailOnlyV1,componentPassWardenCancelV1,componentStageReplayV1,componentStageWardenCancelV1} from "../🧯️warden-retry/🟦️.ts";
import {HostWardenCancelledErrorV1,readHostWardenCancelV1,readHostWardenCancelsBelowV1,readHostWardenStateV1,wardenProcessStartV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {hostAvailableBytesV1} from "../../../🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {createStageMemoryV1,stageMemoryPeaksV1,type StageMemoryV1} from "./🧮️stage-memory/🟦️.ts";
import {createUnitReuseTallyV1} from "../🧮️phase-ledger/🟦️.ts";
import {admitWarmCargoRetryGraphV1,classifyCargoGraphObservationFailureV1,failedCompilerMessageFilesV1,failedDependencyDriftV1,failedPassConcurrentEditV1,observeCargoGraphSettlingLockV1,recompileSettlingCargoLockV1,retryableWarmComponentPassV1,retryableWarmGroupedPassV1,warmGroupedSerialV1,runCargoPassAttemptsV1,watchWarmCargoAttemptV1} from "./🔁️failure-churn/🟦️.ts";
import failureChurn from "./🔁️failure-churn/🔣️.json" with {type:"json"};
import {readPhysicalFileV1} from "../../../../📁️filesystem/🧾️observation/🟦️.ts";
import {concurrentEditErrorOfV1,concurrentEditV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {UnitKilledErrorV1,cargoSilentExitV1,createErrorCaptureV1,killedUnitsV1,nativeBuildCleanupFailureV1,unitExitSignalV1,type UnitKillV1} from "./🩺️failure-diagnosis/🟦️.ts";
import {cargoUnitPackageNameV1,cargoUnitPackageVersionV1,requireCargoCompilerOutputPathsV1} from "../📏️paths/🟦️.ts";
import {createUnitWaitPublisherV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⏳️unit-waits/🟦️.ts";
import {holdLaneOfBuildDirectoryV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {formatStampProtocolV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs";
import { closeReleaseProvenanceV1, RELEASE_PROVENANCE_COMPLETION_V1 } from "./📦️partial-provenance/🟦️.ts";
import {nativeBuildPassPrerequisitesV1,nativeBuildPrerequisiteOrderV1} from "./📋️prerequisites/🟦️.ts";
import { nativeBuildJobAttemptLogPathV1, nativeBuildJobLogNamesV1, runNativeBuildJobAttemptsV1 } from "./🔁️job-attempts/🟦️.ts";
import {isSettledAdmissionWaitV1,readSettledAdmissionWaitV1,settledAdmissionContinuationV1,type SettledAdmissionWaitV1} from "./🔁️settled-wait/🟦️.ts";
import {CargoInputContinuationTransactionV1,withNestedInputOwnersRetiredV1} from "../📥️inputs/🤲️continuations/🟦️.ts";
import type {CompletedCargoCompilationViewV1} from "../🧾️receipt/📦️retention/📥️snapshot/🟦️.ts";
import compilationSourceSchema from "../../📤️publication/📥️sources/🧬️schema/🔣️.json" with { type: "json" };
import{withCargoArtifactPlanInputsV1,withCargoCompilerInputsV1,type CargoCompilerInputsActualV1,type CargoCompilerInputsPortV1,type CargoCompilerInputsRequestV1,type CargoCompilerInputsViewV1}from"../📥️inputs/🟦️.ts";
import {withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1,requireIssuedResourceControlV1,requireIssuedResourceControlRefinementV1,scriptResourceProcessEnvironmentV1,ResourceLoanDeadlineExhaustedV1} from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {admitCargoSelectionV1,type AdmittedCargoSelectionV1,type CargoSourceAdmissionMemoV1,type CargoSourceBoundaryPolicyV1,type DeferredCargoSourcesV1} from "../📥️source/🎟️admission/🟦️.ts";
import {verifyCargoGeneratedSourcesV1} from "../📥️source/🏭️generated-owner/🦀️compiler/🟦️.ts";
import {publishCargoSourceDriftV1,type CargoSourceDriftV1} from "../📥️source/👁️drift/🟦️.ts";
import { checkResourceLeaseControl, requireMaterializedPathV1, withLeaseTaskV1 } from "../../../🔒️leases/🟦️.ts";
import { nativeBuildDiagnosticLinesV1 } from "../📣️diagnostics/🟦️.ts";
import { nativeProgressLanguagesV1 } from "../../../🎛️owned-execution/🟦️.ts";
import { announcedSnapshotRebaseV1 } from "../🔀️snapshot-rebase/🟦️.ts";
import { ProgressDeadlineExpiredV1 } from "../../../⏱️budget/🟦️.ts";
import { nativeBuildCompilerIdleStallV1, nativeBuildJobStallV1, watchNativeBuildJobV1, type NativeBuildJobWatchV1 } from "./⏳️job-wait/🟦️.ts";
import { noteScriptProcessActivityV1, scriptProcessActivityIdleMillisecondsV1 } from "../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import type { BuildMode } from "../../../🏗️build/🎚️mode/🟦️.ts";
import { compileUnitMegabytesV1, compileUnitsForHostV1, readCompileUnitsHostV1, compileUnitsRequestV1, compilerAdmissionBudgetV1, requireGrantedCompileUnitsV1, type CompileUnitsDecisionV1, type FleetJobsDecisionV1, type CompilerAdmissionControl, type CompilerCapacityFactsV1 } from "../../../🏗️build/🎟️capacity/🟦️.ts";
import { diskAdmissionDecisionV1, diskAdmissionShortfallBytesV1, formatDiskBytesV1, refuseDiskAdmissionV1, type DiskAdmissionV1 } from "../../../🏗️build/💽️disk/🟦️.ts";
import { AsyncLocalStorage } from "node:async_hooks";
import { execFile, spawn, type ChildProcess } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readSync, realpathSync, rmSync, statSync, writeFileSync, writeSync } from "node:fs";
import {copyLinkedComponentV1} from "./📋️linked-copy/🟦️.ts";
import type {ComponentScriptV1} from "../♻️component-product/🟦️.ts";
import {nativeImageBackingFilenameV1,nativeStatfsSyncV1} from "../💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {volumeMountOfV1} from "../../../🆓️free-space/💽️disk-full/🟦️.ts";
import {nativeImageVolumeUsedBytesV1} from "../💾️storage/🍎️image/⚖️availability/📏️usage/🟦️.ts";
import { availableParallelism, constants as osConstants, homedir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { validateJsonSchemaSubset } from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { terminateOwnedChildTree } from "../../../🪓️termination/🟦️.ts";
import { withFreshArtifactPublicationWritersV1 } from "../../📤️publication/🟦️.ts";
import { acquireCargoBuildLeaseV1 } from "../🔒️lease/🟦️.ts";
import {announcedCargoSourceChecksumsV1,CargoSourceAttemptV1,CargoSourceWitnessV1} from "../🧾️receipt/📎️source-witness/🟦️.ts";
import { BoundedDiagnosticsV1, CargoProvenanceSessionV1, cargoArtifactTempfailEvidenceV1, cargoConfigurationArgumentsV1, cargoProvenancePhysicalControlV1, cargoProvenanceProgressSinkV1, sharedProvenanceCustodyV1, type CargoProvenanceStagedV1 } from "../🟦️.ts";
import { cargoComponentInvocationInputsV1, cargoInvocationLeafV1, cargoBuildRunLeafV1, cargoProvenanceMerkleRootV1, cargoProvenanceRowsDigestV1, cargoProvenanceSourceV1, cargoUnitIdentityV1, cargoUnitLeafV1, type CargoDepInfoChecksumV1, type CargoProvenanceRootsV1, type CargoUnitObservationV1 } from "../🧾️receipt/🟦️.ts";
import { ADMISSION_POLICY_V1, NATIVE_BUILD_UNIT_CACHE_LANE_V1, decideGrantGrowthV1, admissionMemoryBytesV1, appendUnitHistoryV1, unitOutputNamesV1, admissionMemoryShareV1, admissionReserveBytesV1, buildSchedulerV1,schedulerCargoSelectionV1, compilerWrapperEnvironmentV1, capacityFloorMegabytesV1, parentCompilerGrantExactV1, parentCompilerMemoryAllowanceBytesV1, quantileR7V1, readUnitHistoryV1, recordUnitHistoryV1, startAdmissionBrokerV1, requireAdmissionProtocolAtManifestV1, unitHistoryPathV1, unitHistoryProfileV1, unitKeyV1, unitObservationV1, unitCeilingAlarmV1, unitObservationsV1, unitOutputBytesV1, type UnitObservationV1, type UnitRecordV1 } from "../🎟️admission/🟦️.ts";
import { grantGrowthPortV1 } from "../🎟️admission/🌱️growth-port/🟦️.ts";
import { cargoArtifactProfileLtoV1 } from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import { admitPassStorageV1, nativeBuildStorageFloorV1, NativeBuildReserveShortfallV1, laneStorageShortfallDeviceV1, runtimeLaneShortfallDeviceV1, observeProvisionalMountedBackingV1, type ProvisionalMountedBackingV1, scopedMountHeadroomV1, measureWriteMountsV1, batchAdditionsV1, learnedBatchBytesV1, readStorageGrowthV1, recordStorageGrowthV1, storageGrowthKeyV1, type StorageGrowPortV1, type RetainedChargeV1, type RetainedLedgerV1, retainedBatchBytesV1, reclaimDemandV1, retainedMatchV1, retainRunUnitsV1, observeRetainedFileV1, readRetainedAttemptV1, writeRetainedAttemptV1, reclaimWhileV1, stageHeadroomBytesV1, readStageGrowthV1, recordStageGrowthV1 } from "./💾️storage-gate/🟦️.ts";
import { declareHostCapacityNeedV1 } from "../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import { fittingPassPeakV1, describeParentGrowthV1, CargoAttemptScopeV1, componentFleetChargeV1, componentFleetRemoteV1, serialFinalUnitGrowthV1, componentJobsLimitV1, componentPassPeakMegabytesV1, describeFleetComponentJobsV1, describeLocalComponentJobsV1, FleetPlacementFailedErrorV1, nativeBuildPassOffloadableV1, ParentComponentMemoryV1, planComponentJobSlotsV1, planLocalComponentJobsV1, runPassesInJobSlotsV1, type ComponentJobsDecisionV1, type FleetJobEventV1, type LocalJobSampleV1, type PassJobSlotV1 } from "./🧵️job-slots/🟦️.ts";
import { cargoJobsV1, createJobserverV1, defaultJobserverStyleV1, localCargoJobserverTokensV1, withoutJobserverEnvironmentV1, type JobSlotV1 } from "../🎰️jobserver/🟦️.ts";
import { criticalPathV1, startTimelineV1, TELEMETRY_POLICY_V1, writeBuildReportV1, type BuildScriptRunV1, type StageRecordV1 } from "../📈️telemetry/🟦️.ts";
import { STAGE_CACHE_POLICY_V1, stageCacheV1, stageEntryCustodyV1, type StageCacheV1 } from "../🗃️stage-cache/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { refuseNativeBuildV1 } from "../📖️texts/🟦️.ts";

/** 🎚️ Maps only admitted compiler profiles to their exact selected build mode. */
export function profileBuildModeV1(value: unknown): BuildMode {
 if(value==="prototype")return "prototype";
 if(value==="release")return "release";
 throw Error("Invalid compiler build profile");
}

/** 🧩️ Driver policy: stall watchdog, output bounds, feature unification, generation layout and report file names. */
export const NATIVE_BUILD_DRIVER_POLICY_V1 = schema.definitions.Policy.const;





/** ♻️ Counts the units Cargo reported as `fresh` (its own fingerprints matched, so no compiler ran) apart from the compiled ones the wrapper's broker counts, so a rerun that resumes an interrupted build shows what it kept.
 * @see https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages */
export function nativeBuildReusedUnitsV1(messages: readonly Readonly<{ reason?: string; fresh?: boolean }>[]): number {
  return messages.filter((message) => message.reason === "compiler-artifact" && message.fresh === true).length;
}

/** 🏷️ The restore and remote-completion tally under the native build's unit-cache lane, or `undefined` without a unit cache. */
export function nativeBuildUnitReuseTallyV1(environment: Readonly<Record<string, string | undefined>>): ReturnType<typeof createUnitReuseTallyV1> | undefined {
  return environment.SEMIO_UNIT_CACHE_ROOT ? createUnitReuseTallyV1(environment.SEMIO_UNIT_CACHE_ROOT, NATIVE_BUILD_UNIT_CACHE_LANE_V1) : undefined;
}

/** 🎟️ Jobserver clients borrow shared tokens; other compilers consume only slots reserved for their process. */
export function nativeBuildJobWorkerBudgetV1(protocol: NativeBuildJobV1["workerProtocol"], tokens: number, reserve: (maximum: number) => number): number {
  return protocol === "jobserver" ? tokens : reserve(tokens);
}






/** 🌳️ One linked component's provenance: the Merkle root over the leaves of exactly the units its unit graph closure holds, and the repository source rows those units read with their digest (published beside the receipt so activation can re-hash them). */
export type ComponentProvenanceV1 = Readonly<{ root: string; leaves: readonly string[]; sourceTreeDigest: string; sources: readonly (readonly [string, string | null])[]; units: number }>;

/** 🔗️ A component Cargo linked, as its post-link stages see it. */
export type LinkedComponentV1 = Readonly<{ pass: NativeBuildPassV1; package: NativeBuildPackageV1; wasm: string; staged: string }>;

/** 🧰️ Carries immutable actually held workers, the memory ledger every stage of the run is admitted against and the genuine accepted stage control. */
export type NativeBuildStageContextV1 = Readonly<{ control: CompilerAdmissionControl; signal: AbortSignal; parallelism: number; memory: StageMemoryV1; generation: NativeBuildGenerationV1; cache: StageCacheV1; environment: Readonly<Record<string, string | undefined>>; log: (line: string) => void; headroomBytes: number; provenance: () => Promise<ComponentProvenanceV1>; compiled: () => Promise<Readonly<{ units: readonly string[]; scripts: readonly ComponentScriptV1[] }> | undefined> }>;
/** 🪜️ Declares one closed scheduling intent; cleanup is only the existing cheap finalizer. */
export type NativeBuildStageV1 = Readonly<{ name: string; after: readonly string[]; capacity: NativeBuildStageCapacityV1; run: (context: NativeBuildStageContextV1) => Promise<void> }>;

/** 🌡️ The generation a caller's environment selects (`SEMIO_NATIVE_BUILD_GENERATION`), warm by default. */
export function nativeBuildGenerationKindV1(environment: Readonly<Record<string, string | undefined>>): NativeBuildGenerationKindV1 {
  const value = environment[NATIVE_BUILD_DRIVER_POLICY_V1.generationEnvironment] ?? "warm";
  if (!(NATIVE_BUILD_DRIVER_POLICY_V1.generations as readonly string[]).includes(value)) throw Error(`Invalid ${NATIVE_BUILD_DRIVER_POLICY_V1.generationEnvironment}: ${value}`);
  return value as NativeBuildGenerationKindV1;
}

/** 🗂️ Lays out one generation: fresh is a new `<cache>/f…` directory with one-letter stores (keeping rustc output paths inside the 256-unit path budget) and its own
 * stage cache; warm compiles into the shared stores and caches stages under `<cache>/stages`, while its report, logs, jobserver and stage work live in a new
 * `<cache>/runs/w…` run directory, so concurrent warm drivers (two dev launches) never share one. Retirement requires original reader and writer custody. */
export function nativeBuildGenerationV1(kind: NativeBuildGenerationKindV1, cacheRoot: string, shared: Readonly<{ target: string; build: string }>): NativeBuildGenerationV1 {
  cacheRoot = requireMaterializedPathV1(cacheRoot);
  shared = { target: requireMaterializedPathV1(shared.target), build: requireMaterializedPathV1(shared.build) };
  const policy = NATIVE_BUILD_DRIVER_POLICY_V1, runs = join(cacheRoot, policy.warmRoot);
  const planned = nativeGenerationLayoutV1(kind, join(kind === "fresh" ? cacheRoot : runs, (kind === "fresh" ? policy.generationPrefix : policy.warmRunPrefix) + "x".repeat(policy.randomSuffixUnits)), cacheRoot, shared);
  admitGenerationPathsV1(planned);
  mkdirSync(kind === "fresh" ? cacheRoot : runs, { recursive: true });
  const root = kind === "fresh" ? mkdtempSync(join(cacheRoot, NATIVE_BUILD_DRIVER_POLICY_V1.generationPrefix)) : mkdtempSync(join(runs, NATIVE_BUILD_DRIVER_POLICY_V1.warmRunPrefix));
  if (kind === "warm") writeRunOwnerV1(root);
  const generation = nativeGenerationLayoutV1(kind, root, cacheRoot, shared);
  for (const directory of [generation.report, generation.logs, generation.jobserver]) { rmSync(directory, { recursive: true, force: true }); mkdirSync(directory, { recursive: true }); }
  return generation;
}

/** 🗺️ Resolves the complete generation layout without touching the filesystem. */
function nativeGenerationLayoutV1(kind: NativeBuildGenerationKindV1, root: string, cacheRoot: string, shared: Readonly<{ target: string; build: string }>): NativeBuildGenerationV1 {
  const stores = NATIVE_BUILD_DRIVER_POLICY_V1.stores;
  return { kind, root: resolve(root), target: resolve(kind === "fresh" ? join(root, stores.target) : shared.target), build: resolve(kind === "fresh" ? join(root, stores.build) : shared.build), report: resolve(root, stores.report), logs: resolve(root, stores.logs), jobserver: resolve(root, stores.jobserver), stages: kind === "fresh" ? resolve(root, STAGE_CACHE_POLICY_V1.freshStore) : resolve(cacheRoot, STAGE_CACHE_POLICY_V1.warmRoot) };
}

/** 🧵️ The lane root the unit cache neutralizes: the directory that holds the target and build directories the compilers write to. A fresh generation holds them in its own root; a warm generation writes into the shared lane of the build directory and keeps only its report, logs and stage work in its run directory, so naming the run directory made the cache record the lane paths of build script output as they were and replay them in other lanes, where a removed lane left a link search path to nowhere. */
export function nativeBuildLaneRootV1(generation: Pick<NativeBuildGenerationV1, "kind" | "root" | "build">): string { return generation.kind === "fresh" ? generation.root : generation.build; }

/** 📏️ Admits every fixed generation root and report leaf before materialization. */
function admitGenerationPathsV1(generation: NativeBuildGenerationV1): void {
  const policy = NATIVE_BUILD_DRIVER_POLICY_V1;
  const receipt = `cargo-unit-provenance-release-${"0".repeat(32)}.json`, temporary = `.${"x".repeat(36)}.tmp`;
  for (const path of [generation.root, generation.target, generation.build, generation.report, generation.logs, generation.jobserver, generation.stages, join(generation.jobserver, "jobserver.fifo"), join(generation.build, "semio-compiler-resources"), ...["", receipt, temporary].map(file => join(generation.build, policy.provenanceLedger, file)), ...[policy.provenanceLeavesFile, policy.provenanceReadsFile, receipt, temporary].map(file => join(generation.report, policy.provenanceDirectory, file)), ...[TELEMETRY_POLICY_V1.timelineFile, TELEMETRY_POLICY_V1.unitsFile, TELEMETRY_POLICY_V1.reportFile].map(file => join(generation.report, file))]) requireMaterializedPathV1(path);
}

/** 🏁️ The planned component whose linked `.wasm` a Cargo JSON message announces, with that file. */
export function componentArtifactV1(message: { reason?: string; package_id?: string; manifest_path?: string; target?: { kind?: string[] }; filenames?: string[] }, pass: NativeBuildPassV1, targetDirectory: string): Readonly<{ package: NativeBuildPackageV1; wasm: string }> | null {
  if (message.reason !== "compiler-artifact" || !message.target?.kind?.includes("cdylib")) return null;
  const wasm = message.filenames?.filter((file) => file.endsWith(".wasm")).sort((left, right) => Number(right.startsWith(targetDirectory)) - Number(left.startsWith(targetDirectory)))[0];
  const manifest = message.manifest_path ? resolve(message.manifest_path) : undefined, row = pass.packages.find((candidate) => resolve(candidate.manifest) === manifest);
  return wasm && row ? { package: row, wasm } : null;
}

/** 🧾️ The arguments of one pass: every planned package's library, one target, one profile, all failures reported. */
export function nativeBuildPassArgsV1(pass: NativeBuildPassV1): string[] {
  return ["build", "--locked", "--manifest-path", pass.manifest, ...pass.packages.flatMap((row) => ["-p", row.name]), "--lib", "--target", pass.target, "--profile", pass.profile, "--keep-going", "--message-format=json"];
}

/** 🔨️ The declared Cargo input of every pass of a plan, exactly as the registry reader that spans the whole driver admits it: the caller opens that reader BEFORE any compiler writer custody so the lock order stays ascending.
 * @see ../../../🔒️leases/🧭️order/🔣️policy.json */
export function nativeBuildPassInputRequestsV1(plan: Pick<NativeBuildPlanV1, "passes">, options: Readonly<{ cwd: string; build: string; target: string; environment: Readonly<Record<string, string | undefined>>; control: CompilerAdmissionControl }>): readonly CargoCompilerInputsRequestV1[] {
  return plan.passes.map(pass => Object.freeze({ manifest: pass.manifest, cwd: options.cwd, arguments: cargoConfigurationArgumentsV1(nativeBuildPassArgsV1(pass), undefined, options.build), environment: Object.freeze({ ...options.environment, CARGO_TARGET_DIR: options.target, CARGO_BUILD_BUILD_DIR: options.build }), control: options.control }));
}

type NativeBuildSchedulerSourceV1 = Readonly<{ cwd: string; originCwd?: string; schedulerFromPreparedCut?: true }>;

/** 🧭️ Selects the scheduler manifest and Cargo configuration from the same source generation. */
export function nativeBuildSchedulerSelectionV1(selected: Readonly<{ manifest: string; args: readonly string[] }>, options: NativeBuildSchedulerSourceV1): Readonly<{ manifest: string; args: readonly string[]; cwd: string }> {
  const origin = options.originCwd ?? options.cwd;
  const source = fileURLToPath(new URL("../../../../../../", import.meta.url));
  const target=options.schedulerFromPreparedCut?options.cwd:origin;
  if (!options.schedulerFromPreparedCut && (resolve(source)===resolve(target)||resolve(selected.manifest)!==resolve(schedulerCargoSelectionV1().manifest))) return Object.freeze({ ...selected, cwd: origin });
  const distance = relative(source, selected.manifest);
  if (resolve(selected.manifest)!==resolve(schedulerCargoSelectionV1().manifest) || !distance || isAbsolute(distance) || distance === ".." || distance.startsWith(".." + sep) || resolve(source) === resolve(target)) throw Error("Prepared scheduler source must project from its own workspace");
  const manifest = join(target, distance);
  const position = selected.args.indexOf("--manifest-path") + 1;
  if (position === 0 || selected.args[position] !== selected.manifest || selected.args.indexOf("--manifest-path",position)!==-1) throw Error("Exact scheduler manifest argument required");
  const args = [...selected.args];
  args[position] = manifest;
  return Object.freeze({ manifest, args: Object.freeze(args), cwd: target });
}

/** 🛡️ Requires the running broker schema for the same selected scheduler used by the build. */
export function requireNativeBuildSchedulerCompatibilityV1(options:NativeBuildSchedulerSourceV1 & Readonly<{environment:Readonly<Record<string,string|undefined>>}>,read?:(path:string)=>string):Readonly<{manifest:string;args:readonly string[];cwd:string}>{
  const selected=nativeBuildSchedulerSelectionV1(schedulerCargoSelectionV1(false,options.environment.SEMIO_BUILD_MODE==="prototype"?"prototype":"release"),options);
  requireAdmissionProtocolAtManifestV1(selected.manifest,read);
  return selected;
}

/** 🎟️ Declares the host scheduler beside the component inputs so one registry reader covers the whole driver. */
export function nativeBuildSchedulerInputRequestV1(options: NativeBuildSchedulerSourceV1 & Readonly<{ build: string; target: string; environment: Readonly<Record<string, string | undefined>>; control: CompilerAdmissionControl }>): CargoCompilerInputsRequestV1 {
  const selected = nativeBuildSchedulerSelectionV1(schedulerCargoSelectionV1(false, options.environment.SEMIO_BUILD_MODE === "prototype" ? "prototype" : "release"), options);
  return Object.freeze({ manifest: selected.manifest, cwd: selected.cwd, arguments: cargoConfigurationArgumentsV1(selected.args, undefined, options.build), environment: Object.freeze({ ...options.environment, CARGO_TARGET_DIR: options.target, CARGO_BUILD_BUILD_DIR: options.build }), control: options.control });
}

/** 📁️ Names finite generation-owned component bytes without granting filesystem custody. */
export function nativeBuildComponentStagePathV1(generation:Pick<NativeBuildGenerationV1,"root">,pass:Pick<NativeBuildPassV1,"id"|"manifest"|"profile">,row:NativeBuildPackageV1):string{const key=createHash("sha256").update(JSON.stringify([pass.id,pass.manifest,pass.profile,row.name,row.manifest])).digest("hex").slice(0,24);return requireMaterializedPathV1(join(generation.root,"w",key,"component.wasm"));}

/** 🧲️ Names the observation of an actual admitted pass from its exact configured command arguments and the run that observes it. The receipt records when and what that run built, and pooled lanes (hence their build directories) are reused by later runs, so a name that ignored the run would meet the bytes of an earlier run in the shared ledger; the report directory is private to one run and makes the name one run's own. */
export function nativeBuildPassObservationPathV1(generation:Pick<NativeBuildGenerationV1,"report"|"build">,pass:Pick<NativeBuildPassV1,"manifest">,arguments_:readonly string[]):string{
 const key=createHash("sha256").update(JSON.stringify([pass.manifest,arguments_,generation.build,generation.report])).digest("hex").slice(0,32);return requireMaterializedPathV1(join(generation.report,NATIVE_BUILD_DRIVER_POLICY_V1.provenanceDirectory,`cargo-unit-provenance-release-${key}.json`));
}

/** 🕸️ The arguments that print one pass's unit graph without compiling anything. */
export function nativeBuildUnitGraphArgsV1(pass: NativeBuildPassV1): string[] {
  return ["build", "--locked", "--manifest-path", pass.manifest, ...pass.packages.flatMap((row) => ["-p", row.name]), "--lib", "--target", pass.target, "--profile", pass.profile, "-Z", "unstable-options", "--unit-graph"];
}

/** 🦀️ Cargo's unit graph (`--unit-graph`, version 1) as the driver reads it. */
export type CargoUnitGraphV1 = Readonly<{ version: 1; units: readonly Readonly<{ pkg_id: string; target: Readonly<{ name: string; kind: readonly string[]; crate_types: readonly string[]; src_path: string }>; platform: string | null; mode: string; features: readonly string[]; profile: Readonly<{ codegen_units: number | null }>; dependencies: readonly Readonly<{ index: number }>[] }>[]; roots: readonly number[] }>;

/** 🪪️ The identity of one unit-graph node, joinable with {@link announcedUnitIdentityV1}. */
export function unitGraphIdentityV1(unit: CargoUnitGraphV1["units"][number]): string {
  return unit.mode === "run-custom-build" ? JSON.stringify([unit.pkg_id, "run-custom-build", unit.platform]) : cargoUnitIdentityV1({ packageId: unit.pkg_id, target: unit.target.name, kinds: unit.target.kind, platform: unit.platform, features: unit.features });
}

/** 🎯️ The identity of a unit Cargo announced in a pass for `target`: the platform is the target when its outputs live under the target's directory. */
export function announcedUnitIdentityV1(message: Readonly<{ package_id?: unknown; target?: Readonly<{ name?: unknown; kind?: unknown }>; features?: unknown; filenames?: unknown }>, target: string): string {
  const files = Array.isArray(message.filenames) ? message.filenames.map(String) : [];
  return cargoUnitIdentityV1({ packageId: String(message.package_id), target: String(message.target?.name), kinds: Array.isArray(message.target?.kind) ? message.target.kind.map(String) : [], platform: files.some((file) => file.split(/[\\/]/u).includes(target)) ? target : null, features: Array.isArray(message.features) ? message.features.map(String) : [] });
}

/** 🔑️ The admission history key (`unitKeyV1`) of one unit-graph node compiled under `profile`, or `null` for a build-script run, which no rustc compiles. A
 * package id names its package after `#` (`…#name@version`), or by its directory when Cargo omits a name equal to it (`path+file:///…/name#version`). */
export function unitGraphHistoryKeyV1(unit: CargoUnitGraphV1["units"][number], profile: string): string | null {
  if (unit.mode === "run-custom-build") return null;
  return unitKeyV1({ package: cargoUnitPackageNameV1(unit.pkg_id), version: cargoUnitPackageVersionV1(unit.pkg_id), crate: unit.target.name.replaceAll("-", "_"), target: unit.platform ?? "host", crateTypes: unit.target.crate_types, codegenUnits: unit.profile.codegen_units ?? undefined }, profile);
}

/** 📦️ One batch of a pass: the components it links, the output footprint predicted for their joint unit closure and whether every unit of it was measured. */
export type ComponentBatchV1 = Readonly<{ pass: NativeBuildPassV1; parent: string; bytes: number; measured: boolean; charges: readonly RetainedChargeV1[] }>;

/** 🚪️ Admits a whole build before its first pass starts: the host partition that holds the image backing must have room for the planned footprint (the share of it that persists, never less than the largest batch) less the credited image slack, plus the reserve. A shortfall first asks the cache collector to free what no running compiler holds, then measures again; a build that still cannot fit is refused with the bilingual `disk.admission-insufficient` refusal, so it stops before it starts instead of dying at its end after an hour. @see ../../../🏗️build/💽️disk/🟦️.ts */
export async function admitNativeBuildUpfrontV1(input: Readonly<{ partition: string; batches: readonly Pick<ComponentBatchV1, "bytes">[]; reserveBytes: number; free: () => number; slack: () => number | Promise<number>; allowSerialFallback?: boolean; reclaim?: (request: Readonly<{ needBytes: number }>) => Promise<void>; check?: () => void; log?: (line: string) => void; policy?: Pick<typeof NATIVE_BUILD_DRIVER_POLICY_V1, "upfrontPlanShareBasisPoints" | "upfrontSlackCreditBasisPoints"> }>): Promise<"whole-build" | "serial-passes"> {
  const rules = input.policy ?? NATIVE_BUILD_DRIVER_POLICY_V1;
  const facts = async (): Promise<DiskAdmissionV1> => {
    const slackBytes = await input.slack();
    input.check?.();
    return { partition: input.partition, hostFreeBytes: input.free(), plannedBytes: input.batches.reduce((sum, row) => sum + row.bytes, 0), minimumBytes: Math.max(0, ...input.batches.map((row) => row.bytes)), reserveBytes: input.reserveBytes, slackBytes, planShareBasisPoints: rules.upfrontPlanShareBasisPoints, slackCreditBasisPoints: rules.upfrontSlackCreditBasisPoints };
  };
  let measured = await facts();
  const missing = diskAdmissionShortfallBytesV1(measured);
  if (missing > 0 && input.reclaim) {
    input.log?.(`[native-build] the host partition ${input.partition} is ${formatDiskBytesV1(missing)} short for the planned build; asking the cache collector to free what no running compiler holds / die Host-Partition ${input.partition} ist ${formatDiskBytesV1(missing)} zu knapp für den geplanten Build; der Cache-Sammler gibt frei, was kein laufender Compiler hält`);
    await input.reclaim({ needBytes: missing });
    input.check?.();
    measured = await facts();
  }
  const decision = diskAdmissionDecisionV1(measured, input.allowSerialFallback === true);
  if (decision === "refused") throw refuseDiskAdmissionV1(measured);
  return decision;
}

/** 🧬️ The footprint kind of a unit, read from its crate name and crate types: a component final (`cdylib`), a proc-macro, a build script or a library. */
export type UnitFootprintKindV1 = "library" | "component" | "procMacro" | "buildScript";

/** ⌨️ Classifies one unit by its crate name and crate types (`unitKeyV1`'s `<package>@<crate>|<target>|<profile>|<types>`). */
export function unitFootprintKindV1(crate: string, crateTypes: readonly string[]): UnitFootprintKindV1 {
  return crateTypes.includes("cdylib") ? "component" : crateTypes.includes("proc-macro") ? "procMacro" : crate.startsWith("build_script_") ? "buildScript" : "library";
}

/** 👣️ How a batch's unmeasured units are estimated: the `poolQuantile` (the median: a sum of many independent units tracks their typical size, a high quantile of the kind's pool multiplies the few huge crates over every small one and inflated one stdio build to 28 GiB where its 923 measured units wrote 9.8 GiB) of every recorded unit of the same kind, or the kind's documented upper bound when none
 * was ever recorded (`Policy.unitFootprintBoundsBytes`). The bounds come from this ticket's measurements: a component closure re-hashed 3 to 4 GB (4.05 GB
 * for process) over roughly 350 units, about 11 MiB per unit, so a library is bounded at 16 MiB (1.5 times that mean, summed over a closure); a component
 * final produced multiple GiB of outputs before codegen-units 16 and 50 to 110 MB of wasm after it, so it is bounded at 2 GiB; proc-macros (host dylibs) at
 * 64 MiB and build scripts (binary plus `OUT_DIR`) at 32 MiB.
 * @see ../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/BUILD-SEMIO-TECH-PLAY-FOR-CDN-DEPLOYMENT/📓️2026-10-13-scalable-build-architecture.md */
export type UnitFootprintPolicyV1 = Readonly<{ quantile: number; poolQuantile: number; bounds: Readonly<Record<UnitFootprintKindV1, number>> }>;

/** 🏷️ The profile segment of the admission history keys of a pass (`unitHistoryProfileV1`): its Cargo profile with the link-time optimization its packages compile with, resolved by the profile policy for the pass's target and package composition (the lean prototype compositions link without LTO). One pass, one answer: the broker, the learned forecast and the planner of the pass read the same key, so a lean final never inherits the peak a thin-LTO link of the same crate recorded.
 * @see ../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts */
export function passHistoryProfileV1(_root: string, pass: Pick<NativeBuildPassV1, "manifest" | "packages" | "target" | "profile">): string {
  const lto = cargoArtifactProfileLtoV1({ mode: profileBuildModeV1(pass.profile), target: pass.target, compositions: pass.packages.map((row) => row.name) });
  return unitHistoryProfileV1(pass.profile, String(lto));
}

/** 🎞️ Splits one pass's components into batches whose joint unit closure is predicted to fit `budgetBytes`, in planned order: a unit's footprint is the
 * `quantile` of its own recorded `outputBytes`, else that of every recorded unit of its kind, else its kind's upper bound; shared units count once per batch.
 * A component whose own closure exceeds the budget is a batch of its own; a pass that fits whole keeps its identity, batches are `<pass>-b<n>`.
 * @see ../🎟️admission/🟦️.ts (`unitOutputBytesV1`, the store `units.jsonl`) */
export function componentBatchesV1(pass: NativeBuildPassV1, graph: CargoUnitGraphV1, history: ReadonlyMap<string, readonly UnitObservationV1[]>, budgetBytes: number, footprints: UnitFootprintPolicyV1, present?: Set<string>, historyProfile: string = pass.profile): readonly ComponentBatchV1[] {
  const closures = unitGraphClosuresV1(graph, pass), units = new Map(graph.units.map((unit) => [unitGraphIdentityV1(unit), unit])), pools = new Map<UnitFootprintKindV1, number[]>();
  for (const [key, rows] of history) { const [head = "", , , types = ""] = key.split("|"), kind = unitFootprintKindV1(head.slice(head.indexOf("@") + 1), types.split(",")); pools.set(kind, [...pools.get(kind) ?? [], ...rows.map((row) => row.outputBytes)]); }
  const estimate = new Map([...pools].map(([kind, values]) => [kind, Math.ceil(quantileR7V1(values, footprints.poolQuantile))]));
  const footprint = (identity: string): Readonly<{ bytes: number; measured: boolean }> => {
    const unit = units.get(identity)!, key = unitGraphHistoryKeyV1(unit, historyProfile), rows = key === null ? [] : history.get(key) ?? [];
    if (rows.length) return { bytes: Math.ceil(quantileR7V1(rows.map((row) => row.outputBytes), footprints.quantile)), measured: true };
    const kind = unit.mode === "run-custom-build" || unit.target.kind.includes("custom-build") ? "buildScript" : unitFootprintKindV1(unit.target.name.replaceAll("-", "_"), unit.target.crate_types);
    return { bytes: estimate.get(kind) ?? footprints.bounds[kind], measured: false };
  };
  const predict = (identities: ReadonlySet<string>): Readonly<{ bytes: number; measured: boolean; charges: readonly RetainedChargeV1[] }> => [...identities].reduce<Readonly<{ bytes: number; measured: boolean; charges: readonly RetainedChargeV1[] }>>((sum, identity) => { const row = footprint(identity), key = unitGraphHistoryKeyV1(units.get(identity)!, historyProfile); return { bytes: sum.bytes + row.bytes, measured: sum.measured && row.measured, charges: key === null ? sum.charges : [...sum.charges, { key, bytes: row.bytes }] }; }, { bytes: 0, measured: true, charges: [] });
  const groups: { packages: NativeBuildPackageV1[]; identities: Set<string> }[] = [];
  for (const row of pass.packages) {
    const closure = closures.get(row.name) ?? new Set<string>(), current = groups.at(-1);
    if (current && predict(new Set([...current.identities, ...closure])).bytes <= budgetBytes) { current.packages.push(row); for (const identity of closure) current.identities.add(identity); }
    else groups.push({ packages: [row], identities: new Set(closure) });
  }
  return groups.map((group, index) => ({ pass: groups.length === 1 ? pass : { ...pass, id: `${pass.id}-b${index}`, packages: group.packages }, parent: pass.id, ...predict(present === undefined ? group.identities : batchAdditionsV1(group.identities, present)) }));
}

/** ♻️ The files of one finished pass's `compiler-artifact` announcements for `target` that no remaining pass needs: every announced unit whose identity is
 * absent from `live` gives up its outputs and their dep-info. Dependants come before their dependencies (by height in the unit graph), so whatever is kept when
 * the reclaim stops early still has everything it was built from.
 * @see ./🧬️schema/🔣️.json (`Policy.storageReserveBytes`) */
export function reclaimablePassFilesV1(messages: readonly Readonly<{ package_id?: unknown; target?: Readonly<{ name?: unknown; kind?: unknown }>; features?: unknown; filenames?: unknown }>[], target: string, live: ReadonlySet<string>, graph: CargoUnitGraphV1): string[] {
  const measured = new Map<number, number>(), height = (index: number): number => {
    let found = measured.get(index);
    if (found === undefined) measured.set(index, found = graph.units[index]!.dependencies.reduce((most, dependency) => Math.max(most, height(dependency.index) + 1), 0));
    return found;
  };
  const heights = new Map<string, number>();
  graph.units.forEach((unit, index) => { const identity = unitGraphIdentityV1(unit); heights.set(identity, Math.max(heights.get(identity) ?? 0, height(index))); });
  const rows = messages.flatMap((message) => {
    const identity = announcedUnitIdentityV1(message, target), files = (Array.isArray(message.filenames) ? message.filenames.map(String) : []).flatMap((file) => [file, file.replace(/\.[^./\\]+$/u, ".d")]).sort();
    return live.has(identity) || !files.length ? [] : [{ height: heights.get(identity) ?? -1, files }];
  });
  return [...new Set(rows.sort((left, right) => right.height - left.height || (left.files[0]! < right.files[0]! ? -1 : left.files[0]! > right.files[0]! ? 1 : 0)).flatMap((row) => row.files))];
}

/** ▶️ The identity of a build-script run Cargo announced in a pass for `target`. */
export function announcedRunIdentityV1(packageId: string, outDir: string, target: string): string {
  return JSON.stringify([packageId, "run-custom-build", outDir.split(/[\\/]/u).includes(target) ? target : null]);
}

/** 📂️ The package directory a local Cargo package id (`path+file://<dir>#…`) names, or `null` for a registry or git package. */
export function cargoPackageDirectoryV1(packageId: string): string | null {
  return packageId.startsWith("path+file://") ? resolve(fileURLToPath(packageId.slice("path+".length).split("#")[0]!)) : null;
}

/** 🌲️ Every planned package's unit closure: the identities reachable from its root unit, the root being the unit whose package directory is the planned
 * manifest's directory (a taxonomy crate's sources live outside it, so the source path never decides ownership). */
export function unitGraphClosuresV1(graph: CargoUnitGraphV1, pass: NativeBuildPassV1): ReadonlyMap<string, ReadonlySet<string>> {
  const closures = new Map<string, Set<string>>(), owners = new Map(pass.packages.map((row) => [dirname(resolve(row.manifest)), row]));
  for (const index of graph.roots) {
    const directory = cargoPackageDirectoryV1(graph.units[index]!.pkg_id), owner = directory === null ? undefined : owners.get(directory);
    if (!owner) continue;
    const seen = new Set<number>(), identities = closures.get(owner.name) ?? new Set<string>(), stack = [index];
    while (stack.length) {
      const next = stack.pop()!;
      if (seen.has(next)) continue;
      seen.add(next);
      const unit = graph.units[next]!;
      identities.add(unitGraphIdentityV1(unit));
      for (const dependency of unit.dependencies) stack.push(dependency.index);
    }
    closures.set(owner.name, identities);
  }
  return closures;
}

/** 🪞 Projects only an issued Cargo workspace alias whose physical file is the held checkout file. */
export function projectClosedCargoSourceV1(path: string, roots: CargoProvenanceRootsV1, closing?: Readonly<{text(value: string): string}> | null): string {
  const projected = closing?.text(path) ?? path;
  if (projected === path) return path;
  const within = (root: string, value: string) => { const part = relative(root, value); return part !== "" && part !== ".." && !part.startsWith(".." + sep) && !isAbsolute(part); };
  if (!isAbsolute(path) || !isAbsolute(projected) || !within(roots.repository, path) || !within(roots.repository, projected)) throw Error("Cargo workspace projection escapes checkout");
  const original = realpathSync(path), canonical = realpathSync(projected), root = realpathSync(roots.repository);
  if (original !== canonical || !within(root, canonical)) throw Error("Cargo workspace projection does not identify the checkout source");
  return projected;
}

/** 🍃️ Every observed unit's and build-script run's leaf in one invocation for `target`, keyed by identity, with the repository sources each unit read. */
export function invocationProvenanceLeavesV1(observed: Readonly<{ units: readonly CargoUnitObservationV1[]; buildResources: readonly Readonly<{ package_id: string; out_dir: string; path: string; sha256: string; resources: readonly any[] }>[] }>, target: string, roots: CargoProvenanceRootsV1, closing?: Readonly<{text(value: string): string}> | null): Readonly<{ leaves: ReadonlyMap<string, string>; sources: ReadonlyMap<string, readonly (readonly [string, string])[]> }> {
  const leaves = new Map<string, string>(), sources = new Map<string, (readonly [string, string])[]>();
  for (const unit of observed.units) {
    const identity = announcedUnitIdentityV1(unit.message as never, target);
    leaves.set(identity, cargoUnitLeafV1(unit, roots));
    const directory = cargoPackageDirectoryV1((unit.message as { package_id: string }).package_id), rows = unit.inputs.flatMap((input) => { const path = input.kind === "file" && input.sha256 ? cargoProvenanceSourceV1(projectClosedCargoSourceV1(input.path, roots, closing), roots) : null; return path ? [[path, input.sha256!] as const] : []; });
    if (rows.length || directory !== null && cargoProvenanceSourceV1(join(projectClosedCargoSourceV1(directory, roots, closing), "Cargo.toml"), roots) !== null) sources.set(identity, rows);
  }
  for (const row of observed.buildResources) leaves.set(announcedRunIdentityV1(row.package_id, row.out_dir, target), cargoBuildRunLeafV1(row, roots));
  return Object.freeze({ leaves, sources });
}

/** ⏸️ One component's provenance from the leaves of the observed units its closure holds. A unit of a package in the checkout has at least one source, so one without any refuses the whole provenance instead of leaving its inputs unwatched. */
export function componentProvenanceFromClosureV1(closure: ReadonlySet<string>, leaves: ReadonlyMap<string, string>, sources: ReadonlyMap<string, readonly (readonly [string, string])[]>, invocation?: Readonly<{ staged: CargoProvenanceStagedV1; target: string; roots: CargoProvenanceRootsV1 }>): ComponentProvenanceV1 {
  const selected = [...closure].filter((identity) => leaves.has(identity));
  const rows = new Map<string, string | null>();
  const put = (path: string, sha256: string | null) => { if (rows.has(path) && rows.get(path) !== sha256) throw Error("Conflicting component provenance source"); rows.set(path, sha256); };
  const unsourced = selected.filter((identity) => sources.get(identity)?.length === 0);
  if (unsourced.length) throw refuseNativeBuildV1("failed","component-pass.closure-units-of-the-checkout-name-no-source",{size:String(unsourced.length),value:unsourced[0]!});
  for (const identity of selected) for (const [path, sha256] of sources.get(identity) ?? []) put(path, sha256);
  const inputs = invocation ? cargoComponentInvocationInputsV1({ ...invocation.staged, units: invocation.staged.units.filter((unit) => closure.has(announcedUnitIdentityV1(unit.message as never, invocation.target))) }, invocation.roots) : [];
  for (const input of inputs) { const path = cargoProvenanceSourceV1(input.path, invocation!.roots); if (path) put(path, input.sha256); }
  if (!rows.size) throw Error("Component closure names no in-repository source");
  const selectedLeaves = [...selected.map((identity) => leaves.get(identity)!), ...(inputs.length ? [cargoInvocationLeafV1(inputs, invocation!.roots)] : [])].sort();
  return Object.freeze({ root: cargoProvenanceMerkleRootV1(selectedLeaves), leaves: Object.freeze(selectedLeaves), sourceTreeDigest: cargoProvenanceRowsDigestV1([...rows]), sources: Object.freeze([...rows].map((row) => Object.freeze(row))), units: selected.length });
}

/** 🚦️ Driver outcome. */
export type NativeBuildOutcomeV1 = Readonly<{ generation: NativeBuildGenerationV1; report: string; staged: readonly string[]; failed: readonly Readonly<{ pass: string; package: string }>[]; units: number; observations:readonly Readonly<{pass:string;path:string}>[];compilations:readonly Readonly<{pass:string;capture:NativeBuildCompilationV1}>[] }>;

declare const nativeCompilationBrand:unique symbol;
export type NativeBuildCompilationV1=Readonly<{readonly[nativeCompilationBrand]:true}>;
type CompilationScopeV1={live:boolean;accepting:boolean;view:CompletedCargoCompilationViewV1;pending:Set<Promise<unknown>>;failures:unknown[]};
const nativeCompilationsV1=new WeakMap<NativeBuildCompilationV1,CompilationScopeV1>();
const compilationPendingMaximumV1=compilationSourceSchema.properties.maximumPendingOperations.const,compilationBytesMaximumV1=compilationSourceSchema.properties.maximumRetainedCompilationBytes.const;
/** 🏗️ Borrows an actual completed pass while its writer, retained allocation and whole-outcome consumer remain held. */
export function withNativeBuildCompilationTaskV1<T>(token:NativeBuildCompilationV1,body:(view:CompletedCargoCompilationViewV1)=>Promise<T>):Promise<T>{
 const scope=nativeCompilationsV1.get(token);if(!scope)throw Error("Actual completed Native pass capture required");const admitted=scope.live&&scope.accepting&&typeof body==="function"&&scope.pending.size<compilationPendingMaximumV1,task=withIssuedResourceOperationV1(scope.view.control,async()=>{await Promise.resolve();if(!admitted)throw Error("Live finite completed Native pass task required");await scope.view.recheck();const value=await body(Object.freeze({...scope.view,files:new Map(scope.view.files)}));await scope.view.recheck();return value;});if(admitted){scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);scope.failures.push(error);});}return task;
}

/** 🎛️ What one driver run needs from its caller. */
export type NativeBuildDriverOptionsV1 = Readonly<{
  storage:NativeStorageReservationV1;
  sourceBoundary:CargoSourceBoundaryPolicyV1;
  sourceMemo?:CargoSourceAdmissionMemoV1;
  plan: NativeBuildPlanV1;
  withCargoInputs?:CargoCompilerInputsPortV1;
  withPassInputs?:<T>(requests:readonly CargoCompilerInputsRequestV1[],body:(control:CompilerAdmissionControl)=>Promise<T>)=>Promise<T>;
  cwd: string;
  originCwd?: string;
  compilerWorkspace?: () => string;
  schedulerFromPreparedCut?: true;
  cacheRoot: string;
  shared: Readonly<{ target: string; build: string }>;
  generation: NativeBuildGenerationKindV1;
  leaseDirectory: string;
  environment: Readonly<Record<string, string | undefined>>;
  control: CompilerAdmissionControl;
  maximumObservationBytes?:number;
  retainCompilationBytes?:number;
  partialProvenance?:true;
  consume?: (outcome:NativeBuildOutcomeV1,control:CompilerAdmissionControl)=>Promise<void>;
  stages?: (component: LinkedComponentV1, driverScope: unknown) => readonly NativeBuildStageV1[];
  decorateStageCache?: (cache: StageCacheV1) => StageCacheV1;
  withCapacity?: <T>(compile: (facts: CompilerCapacityFactsV1, control: CompilerAdmissionControl, driverScope: unknown) => Promise<() => Promise<T>>) => Promise<T>;
  withStageWriter?: (control:CompilerAdmissionControl,write:()=>Promise<void>)=>Promise<void>;
  jobEnvironment?: (job: NativeBuildJobV1, generation: NativeBuildGenerationV1) => Readonly<Record<string, string>>;
  jobAttempt?: (job:NativeBuildJobV1,control:CompilerAdmissionControl) => Readonly<{environment:Readonly<Record<string,string>>;settle(exit:number):Promise<number>}>|undefined|Promise<Readonly<{environment:Readonly<Record<string,string>>;settle(exit:number):Promise<number>}>|undefined>;
  /** ♻️ Phase receipts per release job: a valid receipt skips the job, a successful job is sealed so a retry after a late failure rebuilds only the affected jobs.
   * @see ../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🕸️node-gate/🟦️.ts */
  jobPhases?: Readonly<{ begin(job: NativeBuildJobV1): Promise<Readonly<{ reused: true; receiptId: string }> | Readonly<{ reused: false; settle(): Promise<string> }>> }>;
  tokens?: number;
  fleetRunning?: () => number;
  fleetJobs?: (facts: Readonly<{ local: number; unitMegabytes: number; signal: AbortSignal }>) => Promise<FleetJobsDecisionV1 | undefined>;
  componentJobs?: (facts: Readonly<{ local: number; unitMegabytes: number; crates: readonly string[]; signal: AbortSignal }>) => Promise<ComponentJobsDecisionV1 | undefined>;
  fleetSlots?: (facts: Readonly<{ crates: readonly string[]; signal: AbortSignal }>) => Promise<number | null | undefined>;
  localJobs?: Readonly<{ maximum?: number; floorMegabytes?: number; sample?: (signal: AbortSignal) => Promise<LocalJobSampleV1>; peakMegabytes?: (pass: NativeBuildPassV1) => number }>;
  parentGrowth?: (extraMegabytes: number, signal?: AbortSignal, recalculate?: () => number, waitMilliseconds?: number, retry?: Readonly<{waitMilliseconds:number;queuedMegabytes:number;queuedSinceMs?:number;valid:()=>boolean}>) => Promise<import("./🧵️job-slots/🟦️.ts").ParentComponentGrowthAnswerV1>;
  serialCompilerGrowth?: import("../🎟️admission/🟦️.ts").GrantGrowthPortV1;
  unitGrowth?: import("../🎟️admission/🟦️.ts").GrantGrowthPortV1;
  physicalBytes?: number;
  storageReserveBytes?: number;
  serialPassFallback?: true;
  reclaimStorage?: (request: Readonly<{ needBytes: number }>) => Promise<void>;
  growStorage?: StorageGrowPortV1;
  retained?: Readonly<{ ledger: RetainedLedgerV1; source: string; toolchain: string }>;
  reuse?: (pass: NativeBuildPassV1, row: NativeBuildPackageV1, units: readonly string[]) => Promise<Readonly<{ wasm: string; provenance: ComponentProvenanceV1 }> | undefined>;
  scheduler?: string;
  cargo?: Readonly<{ command: string; args: readonly string[] }>;
  stallMs?: number;
  progressMs?: number;
  log?: (line: string) => void;
}>;

/** 📥️ Admits each actual Cargo request while its exact configuration view remains live, inside the writer custody the input port offers (the pass leases are taken before this scope). */
async function withNativeBuildCargoInputsV1<T>(options:NativeBuildDriverOptionsV1,request:CargoCompilerInputsRequestV1,body:(inputs:CargoCompilerInputsActualV1,roster:Awaited<ReturnType<typeof admitCargoSelectionV1>>)=>Promise<T>,sourceWitness?:CargoSourceWitnessV1,deferred?:DeferredCargoSourcesV1):Promise<T>{
 return withCargoCompilerInputsV1(request,options.withCargoInputs,inputs=>inputs.withWriter(async()=>{checkResourceLeaseControl(inputs.control);const roster=await admitCargoSelectionV1({workspaceRoot:options.cwd,cwd:request.cwd,args:inputs.arguments,environment:inputs.environment,sourceBoundary:options.sourceBoundary,storage:options.storage,...(options.sourceMemo?{sourceMemo:options.sourceMemo}:{}),sourceWitness,deferred},inputs.control);checkResourceLeaseControl(inputs.control);await options.storage.recheck();checkResourceLeaseControl(inputs.control);const result=await body(inputs,roster);checkResourceLeaseControl(inputs.control);return result;}));
}

/** 📜️ The manifest the Cargo command of a native job compiles, or none for any other program. */
function nativeBuildJobManifestV1(job:NativeBuildJobV1):string|undefined{
 if(job.command[0]!=="cargo")return undefined;
 const args=job.command.slice(1),position=args.indexOf("--manifest-path"),manifest=position<0?args.find(arg=>arg.startsWith("--manifest-path="))?.slice(16)??join(job.cwd,"Cargo.toml"):args[position+1];
 if(!manifest)throw Error("Actual native job manifest required");
 return manifest;
}

/** 🪜️ Publishes every distinct Cargo configuration view a driver will open BEFORE it takes compiler capacity: a view that is already published is adopted without the rank-2 publication lease, so the cores (rank 3) are never held while that lease queues behind the concurrent tasks of this very process. Returns how many distinct views were opened.
 * @see ../../../🔒️leases/🧭️order/🔣️policy.json */
export async function publishNativeBuildCargoConfigurationsV1(options:Readonly<{withCargoInputs?:CargoCompilerInputsPortV1}>,requests:readonly CargoCompilerInputsRequestV1[],concurrency=4):Promise<number>{
 const distinct=new Map<string,CargoCompilerInputsRequestV1>();
 for(const request of requests)distinct.set(JSON.stringify([request.manifest,request.cwd,request.arguments,Object.entries(request.environment).sort(([left],[right])=>left<right?-1:1)]),request);
 const queue=[...distinct.values()],failures:unknown[]=[];
 await Promise.all(Array.from({length:Math.min(concurrency,queue.length)},async()=>{for(let request=queue.shift();request&&!failures.length;request=queue.shift())try{await withCargoArtifactPlanInputsV1(request,options.withCargoInputs,async()=>undefined);}catch(error){failures.push(error);}}));
 if(failures.length)throw failures[0];
 return distinct.size;
}

/** 🪵️ Keeps observation streams live if only their optional diagnostic files run out of space. */
function boundedLog(path: string, limit: number, onFull: (path: string) => void): { write: (line: string) => void; close: () => void } {
  let descriptor: number;
  try { descriptor = openSync(path, "w"); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOSPC") throw error;
    onFull(path);
    return { write: () => undefined, close: () => undefined };
  }
  let written = 0;
  let disabled = false;
  return {
    write(line) {
      if (disabled || written >= limit) return;
      const entry = `${line}\n`;
      if (Buffer.byteLength(entry) > limit - written) return;
      try { written += writeSync(descriptor, entry); }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOSPC") throw error;
        disabled = true;
        onFull(path);
      }
    },
    close: () => closeSync(descriptor),
  };
}

const exec = promisify(execFile);

/** 🧮️ Resident bytes of the driver and its non-rustc children, the `nonRustc` term of the admission budget. */
async function nonRustcBytes(children: readonly ChildProcess[],control:CompilerAdmissionControl): Promise<number> {
  const pids = children.map((child) => child.pid).filter((pid): pid is number => pid !== undefined);
  if (!pids.length || process.platform === "win32") return process.memoryUsage().rss;
  const listed = await captureOwnedCommandResultV1("ps",["-o","rss=","-p",pids.join(",")],process.cwd(),{control,output:{maximumBytes:TELEMETRY_POLICY_V1.maximumOutputBytes,maximumLines:TELEMETRY_POLICY_V1.maximumOutputLines}});if(listed.signal!==null)throw Error("Telemetry process terminated by signal");if(listed.status!==0)return process.memoryUsage().rss;
  return process.memoryUsage().rss + listed.stdout.split(/\s+/u).filter(Boolean).reduce((sum, value) => sum + Number(value) * 1024, 0);
}

/** 🔬️ One pass's observed provenance: its staged receipt, every component's unit closure, every unit's leaf and the repository sources each unit read. */
type ObservedPassV1 = Readonly<{ staged: CargoProvenanceStagedV1; closures: ReadonlyMap<string, ReadonlySet<string>>; leaves: ReadonlyMap<string, string>; sources: ReadonlyMap<string, readonly (readonly [string, string])[]>; target: string; roots: CargoProvenanceRootsV1; scripts: readonly unknown[] }>;

/** ⏳️ A named completion any job or stage may wait for. */
type Completion = { promise: Promise<void>; resolve: () => void; reject: (error: unknown) => void; settled: boolean };

/** 💻️ Installs terminal observation immediately after the actual child is born. */
function nativeBuildChildTerminalV1(child:ChildProcess):Promise<number>{const terminal=new Promise<number>((accept,refuse)=>{let failure:{error:unknown}|undefined;child.once("error",error=>{failure={error};});child.once("close",(code,signal)=>failure?refuse(failure.error):accept(code??(signal?128+(osConstants.signals[signal]??0):1)));});void terminal.catch(()=>{});return terminal;}
/** 🪢️ Joins the real close and every stream before the enclosing CPU phase can retire. */
async function finishNativeBuildChildV1(child:ChildProcess,terminal:Promise<number>,streams:readonly Promise<unknown>[],primary:{error:unknown}|undefined,cleanups:readonly(()=>void)[]):Promise<void>{const failures:unknown[]=[];if(child.exitCode===null&&child.signalCode===null)try{terminateOwnedChildTree(child);}catch(error){failures.push(error);}for(const row of await Promise.allSettled([terminal,...streams]))if(row.status==="rejected"&&(!primary||!Object.is(primary.error,row.reason))&&!failures.some(error=>Object.is(error,row.reason)))failures.push(row.reason);for(const cleanup of cleanups)try{cleanup();}catch(error){if(!primary||!Object.is(primary.error,error))failures.push(error);}if(failures.length)throw new AggregateError(primary?[primary.error,...failures]:failures,"Native compiler child and cleanup failed");}

/** 🧮 The component jobserver can start with one token while retaining the host's preferred count and memory budget. */
export function componentCompileUnitsV1(hostDecision: CompileUnitsDecisionV1) {
  const decision = Object.freeze({ ...hostDecision, minimum: 1 });
  return { decision, request: compileUnitsRequestV1(decision) };
}

/** 🚀️ Runs one native component build: a GNU make jobserver of every core shared by all Cargo passes, jobs and post-link stages, a rustc wrapper admitting units by predicted
 * peak memory, one Cargo pass per planned workspace, profile and target (profiles in parallel lanes, workspaces of one profile in sequence so no two Cargo processes
 * contend for one unit), jobs start as soon as their dependencies settle and jobs declared solely for stages can overlap Cargo, each component
 * staged the moment Cargo links it and streamed through its post-link stages (each cached by content under the generation's stage cache), one provenance session
 * that hashes every file once and rechecks it once (a Merkle root per component closure), a CPU and memory timeline, a per-unit table, the critical path and a
 * report. The caller's remaining deadline bounds admission and every child. A stall watchdog additionally stops a run with no unit activity for `stallMs`
 * while no rustc runs, after sampling every Cargo. Original cancellation stops every Cargo tree, job, wrapper and stage.
 * @see ../../📓️2026-10-13-scalable-build-architecture.md §6.1–6.5, §7.1, §7.3 (ticket BUILD-SEMIO-TECH-PLAY-FOR-CDN-DEPLOYMENT) */
export async function runNativeBuildDriverV1(options: NativeBuildDriverOptionsV1): Promise<NativeBuildOutcomeV1> {
 requireIssuedResourceControlV1(options.control);const completion=await withIssuedResourceOperationV1(options.control,async()=>{
  if(options.withCargoInputs&&!options.withPassInputs)throw Error("Actual Cargo configuration inputs require a retained pass transaction");
  const jobOrder=nativeBuildPrerequisiteOrderV1(options.plan.jobs??[]);
  if(options.consume){requireIssuedResourceControlV1(options.control);if(typeof options.consume!=="function"||validateJsonSchemaSubset(schema.definitions.ObservationDeliveryV1,{version:1,maximumBytes:options.maximumObservationBytes},schema).length)throw Error("Finite actual Native observation delivery required");}
  if(options.retainCompilationBytes!==undefined&&(!options.consume||!Number.isSafeInteger(options.retainCompilationBytes)||options.retainCompilationBytes<1||options.retainCompilationBytes>compilationBytesMaximumV1||options.retainCompilationBytes>options.storage.allocation.bytes))throw Error("Finite cumulative completed pass retention required");
  options=Object.freeze({...options,environment:Object.freeze({...options.environment})});
  checkResourceLeaseControl(options.control);requireNativeStorageReservationV1(options.storage,options.control);if(options.storage.allocation.kind!=="compiler-workspace")throw Error("Original native driver compiler storage required");await options.storage.recheck();for(const path of[options.cacheRoot,options.shared.target,options.shared.build])requireNativeStoragePathV1(options.storage.backing.root,path);
  const plan = admitNativeBuildPlanV1(options.plan), policy = NATIVE_BUILD_DRIVER_POLICY_V1, log = options.log ?? ((line: string) => console.log(line)), jobs = plan.jobs ?? [], budget = compilerAdmissionBudgetV1(options.control);
  const retryWarmSingle = retryableWarmComponentPassV1(options.generation, plan.passes);
  const groupedWarmBase = {generation:options.generation,passes:plan.passes.length,packages:plan.passes[0]?.packages.length??0,jobs:jobs.length,live:resolve(options.originCwd??options.cwd)===resolve(options.cwd)&&options.retainCompilationBytes===undefined};
  const retryWarmPlan = retryWarmSingle || retryableWarmGroupedPassV1({...groupedWarmBase,serial:true,first:true,effects:false});
  const planned = nativeGenerationLayoutV1(options.generation, join(resolve(options.cacheRoot), ...(options.generation === "warm" ? [policy.warmRoot] : []), (options.generation === "fresh" ? policy.generationPrefix : policy.warmRunPrefix) + "x".repeat(policy.randomSuffixUnits)), options.cacheRoot, options.shared);
  admitGenerationPathsV1(planned);
  if(options.retainCompilationBytes!==undefined){if(!options.environment.CARGO_HOME||!plan.passes.length||plan.passes.some(pass=>pass.profile!==plan.passes[0]!.profile))throw Error("One actual mode and bounded Cargo home required for completed retention");for(const path of[join(planned.root,"q","0".repeat(64)),join(planned.root,"q","r"+"0".repeat(64),"receipt.json")]){requireMaterializedPathV1(path);requireNativeStoragePathV1(options.storage.backing.root,path);}requireNativeStoragePathV1(options.storage.backing.root,options.environment.CARGO_HOME);}
  for (const pass of plan.passes) {
    for (const id of [pass.id, `${pass.id}-b${pass.packages.length}`]) for (const suffix of retryWarmPlan ? ["", ...failureChurn.retrySuffixes] : [""]) for (const file of [`${policy.unitGraphFile}-${id}${suffix}.json`, `cargo-${id}${suffix}.jsonl`, `cargo-${id}${suffix}.log`]) requireMaterializedPathV1(join(planned.logs, file));
    if (retryWarmPlan) for (const suffix of failureChurn.retrySuffixes) requireMaterializedPathV1(join(planned.logs, `${policy.unitGraphFile}-${pass.id}${suffix}-plan.json`));
    for (const row of pass.packages) requireMaterializedPathV1(join(planned.root, "w", row.name));
  }
  const jobLogNames = nativeBuildJobLogNamesV1(jobs.map(job => job.id)), lastJobAttempt = 1 + formatStampProtocolV1().maximumReexecutions;
  for (const name of jobLogNames.values()) requireMaterializedPathV1(nativeBuildJobAttemptLogPathV1(join(planned.logs, name), lastJobAttempt) + ".tail");
  requireMaterializedPathV1(unitHistoryPathV1(options.cacheRoot));
  const generation = nativeBuildGenerationV1(options.generation, options.cacheRoot, options.shared), startedMs = Date.now(), cache = (options.decorateStageCache ?? ((local: StageCacheV1) => local))(stageCacheV1(generation.stages, stageEntryCustodyV1(options.leaseDirectory, options.control)));
  const signal = options.control.signal, children = new Set<ChildProcess>(), stages: StageRecordV1[] = [], runs: BuildScriptRunV1[] = [], staged: string[] = [], failures: { pass: string; package: string }[] = [];
  const planningChildren = new Set<ChildProcess>();
  let guestIssued = false, describeDrain: { error: unknown } | undefined;
  let stopped=false,stopReason:unknown,failureEdit:Error|undefined,unitKills:readonly UnitKillV1[]=[];const failedFiles=new Set<string>();
  let passWardenCancel:NonNullable<ReturnType<typeof readHostWardenCancelV1>>|undefined;
  const driftRetirements:{pass:string;started:number;stopped:number;ended:number}[]=[];
  const unexpectedKill=(unit:Readonly<{pass:string;startMs:number;endMs:number}>)=>!driftRetirements.some(window=>
    unit.pass===window.pass&&unit.startMs>=window.started&&unit.endMs>=window.stopped&&unit.endMs<=window.ended);
  const stop = (reason:unknown):void => {if(!stopped){stopped=true;stopReason=reason;}for(const child of children)terminateOwnedChildTree(child);};
  let finishCompilerScope!:()=>void;
  const compilerScopeSettled=new Promise<void>(resolve=>{finishCompilerScope=resolve;});
  const onGrowthRevoked=(reason:unknown):Promise<void>=>{stop(reason);return compilerScopeSettled;};
  const check = ():void => {if(stopped)throw stopReason;checkResourceLeaseControl(options.control);};
  const checkPassStart = (): void => {
    check();
    if (describeDrain) throw describeDrain.error;
  };
  const admission=options.control,inputContinuations=new CargoInputContinuationTransactionV1(options.control),planContinuations=new CargoInputContinuationTransactionV1(options.control);
  let deadline: ReturnType<typeof setTimeout> | undefined;
  const ended = (reason: unknown): unknown => reason instanceof ProgressDeadlineExpiredV1 ? reason : reason instanceof ResourceLoanDeadlineExhaustedV1 || !signal.aborted ? new ResourceLoanDeadlineExhaustedV1("Original native build deadline exhausted") : reason;
  const watchDeadline = (): void => {
    try { const remaining = checkResourceLeaseControl(options.control); if (remaining !== null) deadline = setTimeout(watchDeadline, Math.min(remaining, 1000)); }
    catch (error) { stop(ended(signal.aborted ? signal.reason : error)); }
  };
  const abortStop = (): void => stop(ended(signal.reason));
  signal.addEventListener("abort", abortStop, { once: true });
  if (budget !== 0) watchDeadline();
  const observations:Readonly<{pass:string;path:string}>[]=[],compilations:Readonly<{pass:string;capture:NativeBuildCompilationV1}>[]=[],compilationScopes:CompilationScopeV1[]=[];let observationRosterBytes=2;
  const passRecords: { id: string; manifest: string; profile: string; target: string; startMs: number; endMs: number; exit: number; failed: string[] }[] = [];
  const failureLines: string[] = [], echoed = new Set<string>(), errorCaptures: { pass: string; lines: readonly string[] }[] = [], stderrTails: { pass: string; lines: string[] }[] = [], components = plan.passes.flatMap((pass) => pass.packages.map((row) => `${pass.id}/${row.name}`));
  const compilerDiagnostics = createCompilerErrorsV1({ limits: { unitLines: policy.failureLinesPerUnit, totalLines: policy.failureLinesTotal, lineChars: policy.stderrLineChars }, write: (line) => log(line), environment: options.environment });
  const jobWatches = new Map<string, NativeBuildJobWatchV1>();
  const unitReuse = nativeBuildUnitReuseTallyV1(options.environment);
  let reusedUnits = 0, stagesRunning = 0, stagesWaiting = 0, lastMessageMs = Date.now(), stallReason: string | null = null;
  log(`[native-build] ${generation.kind} generation ${generation.root}: ${plan.passes.length} pass(es), ${components.length} component build(s), ${jobs.length} job(s)`);
  let primaryFailed=false,primaryError:unknown,dispose:undefined|(()=>Promise<void>);
  const buildLeases: Awaited<ReturnType<typeof acquireCargoBuildLeaseV1>>[] = [];
  let unitHistoryRead: ReturnType<typeof readUnitHistoryV1> | undefined;
  const unitHistory = () => unitHistoryRead ??= readUnitHistoryV1(unitHistoryPathV1(options.cacheRoot));
  const withCapacity: NonNullable<NativeBuildDriverOptionsV1["withCapacity"]> = options.withCapacity ?? (async compile => {
    const host = await compileUnitsForHostV1({ environment: options.environment, signal: admission.signal, history: await unitHistory(), reservation: false });
    const { decision, request } = componentCompileUnitsV1(host.decision);
    return withCompilerCapacityConsumptionV1({ request, directory: options.leaseDirectory, control: admission, environment: options.environment }, (facts, held) => {
      requireGrantedCompileUnitsV1(decision, facts.parallelism);
      return compile(facts, held, undefined);
    });
  });
  try {
  await announcedSnapshotRebaseV1({buildDirectory:generation.build,root:options.cwd,check:()=>checkResourceLeaseControl(options.control),languages:nativeProgressLanguagesV1(options.environment??process.env),say:line=>{process.stderr.write(line+"\n");}});
  if(!options.scheduler){
   const selected=requireNativeBuildSchedulerCompatibilityV1(options),environment={...options.environment,CARGO_TARGET_DIR:generation.target,CARGO_BUILD_BUILD_DIR:generation.build};
   const scheduler=await withCargoCompilerInputsV1({manifest:selected.manifest,cwd:selected.cwd,arguments:selected.args,environment,control:options.control},options.withCargoInputs,input=>input.withWriter(writer=>withCompilerCapacityConsumptionV1({directory:options.leaseDirectory,control:writer,environment:input.environment,request:{kind:"exact",parallelism:1}},async(_capacity,control)=>{
    const manifest=schedulerSelectedManifestV1(input.arguments,selected.cwd),source=schedulerSourceDigestV1(manifest),directories=schedulerAvailableDirectoriesV1(generation.target,generation.build,source,schedulerIdentityV1("",input.environment),options.environment.SEMIO_BUILD_MODE==="prototype"?"prototype":"release");
    const scheduler=(await buildSchedulerV1({cwd:selected.cwd,targetDirectory:directories.target,buildDirectory:directories.build,environment:input.environment,arguments:input.arguments,control,storage:options.storage,sourceBoundary:options.sourceBoundary})).get("semio-build-scheduler");if(!scheduler)throw Error("Actual compiled scheduler required");return async()=>scheduler;
   })));options={...options,scheduler};
  }
  for (const profile of [...new Set(plan.passes.map(pass => pass.profile))].sort()) { const pass = plan.passes.find(row => row.profile === profile)!; buildLeases.push(await acquireCargoBuildLeaseV1({ directory: options.leaseDirectory, buildDirectory: generation.build, targetDirectory: generation.target, args: nativeBuildPassArgsV1(pass), signal, control: options.control })); }
  const jobEnvironmentOf=(job:NativeBuildJobV1,runtime?:Readonly<{early:Record<string,string|undefined>;late:Record<string,string|undefined>}>):Record<string,string|undefined>=>({ ...options.environment, ...job.environment, ...options.jobEnvironment?.(job, generation), SEMIO_BUILD_MODE: profileBuildModeV1(job.profile), ...runtime?.early, RUSTC_WRAPPER: options.scheduler!, ...compilerWrapperEnvironmentV1(options.scheduler!, nativeBuildLaneRootV1(generation), options.environment, options.compilerWorkspace?.()), ...runtime?.late, CARGO_BUILD_BUILD_DIR: generation.build, SEMIO_NATIVE_BUILD_GENERATION_ROOT: generation.root, CARGO_TERM_COLOR: "never" });
  await publishNativeBuildCargoConfigurationsV1(options,[...nativeBuildPassInputRequestsV1(plan,{cwd:options.cwd,build:generation.build,target:generation.target,environment:options.environment,control:options.control}),...jobs.flatMap(job=>{const manifest=nativeBuildJobManifestV1(job);return manifest?[Object.freeze({manifest,cwd:job.cwd,arguments:job.command.slice(1),environment:Object.freeze(jobEnvironmentOf(job)),control:options.control})]:[];})]);
  const fromDriverLeaseTask = AsyncLocalStorage.snapshot();
  return await withLeaseTaskV1(()=>withCapacity(async(capacity,cpuControl,driverScope)=>{
  const inputEnvironment:Readonly<Record<string,string|undefined>>=Object.freeze({...options.environment,CARGO_TARGET_DIR:generation.target,CARGO_BUILD_BUILD_DIR:generation.build});
  const parentMemoryAllowanceBytes=parentCompilerMemoryAllowanceBytesV1(inputEnvironment);
  const grantedSlots = Math.min(options.tokens ?? capacity.parallelism, capacity.parallelism);
  const tokens = localCargoJobserverTokensV1(grantedSlots, inputEnvironment);
  if (tokens < grantedSlots) log(`[native-build] CARGO_BUILD_JOBS limits the local jobserver to ${tokens} of ${grantedSlots} compiler slots / CARGO_BUILD_JOBS begrenzt den lokalen Jobserver auf ${tokens} von ${grantedSlots} Compilerplätzen`);
  const explicitCompilerGrowth=options.serialCompilerGrowth;
  if(explicitCompilerGrowth&&(tokens!==1||plan.passes.length!==1||jobs.length!==0||!parentMemoryAllowanceBytes))throw Error("Compiler-unit growth requires one Cargo pass and one local slot under a verified parent grant");
  options = { ...options, environment: { ...options.environment, SEMIO_COMPILER_PARALLELISM: String(tokens) } };
  const mode=inputEnvironment.SEMIO_OFFLOAD;
  const fleet = mode==="finals"?undefined:await options.fleetJobs?.({ local: tokens, unitMegabytes: compileUnitMegabytesV1(await unitHistory()), signal }).catch(() => undefined), fleetRemote = componentFleetRemoteV1(mode,fleet?.remote ?? 0);
  const autoUnitGrowth=serialFinalUnitGrowthV1({mode,tokens,passes:plan.passes.length,jobs:jobs.length,dependencies:Object.values(plan.stageAfter??{}).flat().length,remote:fleetRemote,parent:parentMemoryAllowanceBytes!==undefined&&parentMemoryAllowanceBytes>0});
  const serialCompilerGrowth=explicitCompilerGrowth??(autoUnitGrowth?options.unitGrowth??await grantGrowthPortV1(inputEnvironment):undefined);
  const componentJobs = !serialCompilerGrowth&&fleetRemote > 0 ? await options.componentJobs?.({ local: tokens, unitMegabytes: compileUnitMegabytesV1(await unitHistory()), crates: [...new Set(plan.passes.filter(pass => nativeBuildPassOffloadableV1(pass)).flatMap(pass => pass.packages.map(row => row.name.replaceAll("-", "_"))))], signal }).catch(() => undefined) : undefined, jobSlots = Math.max(1, Math.min(componentJobs?.jobs ?? 1, tokens + fleetRemote));
  const fleetLive = !serialCompilerGrowth&&fleetRemote > 0 && options.fleetSlots !== undefined, offloadableCrates = [...new Set(plan.passes.filter(pass => nativeBuildPassOffloadableV1(pass)).flatMap(pass => pass.packages.map(row => row.name.replaceAll("-", "_"))))];
  const { jobs: plannedJobs, local: localJobsAllowed } = planComponentJobSlotsV1({ fleetJobs: fleetLive ? 1 : jobSlots, tokens, wanted: options.localJobs?.maximum ?? 1024 }), componentJobsTotal = fleetLive ? componentJobsLimitV1 : plannedJobs;
  if (fleetRemote > 0) options = { ...options, environment: { ...options.environment, SEMIO_UNIT_CACHE_SLOTS: options.environment.SEMIO_UNIT_CACHE_SLOTS ?? String(tokens), SEMIO_UNIT_CACHE_LIGHT_SLOTS: String(fleetRemote) } };
  const cargoJobs: Readonly<Record<string, string>> = { CARGO_BUILD_JOBS: String(fleetRemote > 0 ? cargoJobsV1(tokens, options.environment) : tokens) };
  const cargoHome = resolve(options.environment.CARGO_HOME ?? join(homedir(), ".cargo")), roots: CargoProvenanceRootsV1 = { repository: options.cwd, build: generation.build, cargoHome };
  const physicalControl = () => cargoProvenancePhysicalControlV1({ cancelled: () => signal.aborted, remainingMs: () => {inputContinuations.check();planContinuations.check();return checkResourceLeaseControl(admission);}, scale: Math.max(1, components.length), onProgress: cargoProvenanceProgressSinkV1(() => inputContinuations.check()) });
  const custody = sharedProvenanceCustodyV1(options.cwd, physicalControl);let sessionOwner:CargoProvenanceSessionV1|undefined,sourceWitness:CargoSourceWitnessV1|undefined;
  const scheduler = options.scheduler!;
  const historyPath = unitHistoryPathV1(options.cacheRoot), history = await unitHistory(), historyOptions = { leaseDirectory: options.leaseDirectory, control: admission };
  let historyWrites: Promise<void> = recordUnitHistoryV1(historyPath, [], historyOptions).catch((error) => log(`[native-build] unit history compaction failed: ${error instanceof Error ? error.message : String(error)}`));
  const ceilingAlarms = new Set<string>(), ceilingBreaches: string[] = [];
  const recordCompletedUnit = (unit: UnitRecordV1): void => {
    const directory = dirname(unit.artifact);
    if (unit.cache || !existsSync(directory)) return;
    const row = unitObservationV1(unit, Math.max(0, unit.endMs - unit.startMs), unitOutputBytesV1(unit.artifact, readdirSync(directory), (name) => statSync(join(directory, name)).size));
    const alarm = row && !ceilingAlarms.has(row.key) ? unitCeilingAlarmV1(ADMISSION_POLICY_V1.unitCeiling, row) : null;
    if (row && alarm) { ceilingAlarms.add(row.key); if (ADMISSION_POLICY_V1.unitCeiling.enforcement === "fail") ceilingBreaches.push(alarm); log(`[native-build] ${alarm}`); }
    if (row) historyWrites = historyWrites.then(() => appendUnitHistoryV1(historyPath, [row], historyOptions)).catch((error) => log(`[native-build] unit history append failed: ${error instanceof Error ? error.message : String(error)}`));
  };
  const jobserver = await createJobserverV1({ version: 1, tokens, style: defaultJobserverStyleV1() }, generation.jobserver);
  let fleetServer: Awaited<ReturnType<typeof createJobserverV1>> | undefined;
  if (fleetRemote > 0) try { fleetServer = await createJobserverV1({ version: 1, tokens: tokens + fleetRemote, style: defaultJobserverStyleV1() }, join(generation.jobserver, "fleet")); } catch (primary) { try { jobserver.close(); } catch (secondary) { throw new AggregateError([primary, secondary], "Native fleet jobserver initialization and jobserver retirement failed"); } throw primary; }
  const brokerGrowth=serialCompilerGrowth??(parentMemoryAllowanceBytes?options.unitGrowth??await grantGrowthPortV1(inputEnvironment):undefined);
  let componentMemory:ParentComponentMemoryV1|undefined;
  const holdLaneForRestart = (): void => { if (options.environment.SEMIO_UNIT_CACHE_ROOT) holdLaneOfBuildDirectoryV1(options.environment.SEMIO_UNIT_CACHE_ROOT, generation.build, Date.now()); };
  let broker:Awaited<ReturnType<typeof startAdmissionBrokerV1>>;
  try{broker=await startAdmissionBrokerV1({hintDirectory:inputEnvironment.SEMIO_HOST_CAPACITY_DIRECTORY,physicalBytes:options.physicalBytes??admissionMemoryShareV1(admissionMemoryBytesV1(),tokens,availableParallelism()),...options.physicalBytes===undefined?{reserveBytes:admissionReserveBytesV1(admissionMemoryBytesV1())}:{},history,onCompleted:recordCompletedUnit,onWaits:createUnitWaitPublisherV1(inputEnvironment),log,...parentMemoryAllowanceBytes===undefined?{}:{parentMemoryAllowanceBytes,liveParentMemoryAllowanceBytes:()=>{const parent=parentCompilerMemoryAllowanceBytesV1(inputEnvironment);return componentMemory?.brokerAllowanceBytes(parent)??parent;}},growth:brokerGrowth,onGrowthRevoked});}catch(primary){try{jobserver.close();fleetServer?.close();}catch(secondary){throw new AggregateError([primary,secondary],"Native broker initialization and jobserver retirement failed");}throw primary;}
  if(parentMemoryAllowanceBytes!==undefined)broker.observe({nonRustcBytes:process.memoryUsage().rss,swapOutBytesPerSecond:null});
  let swapOutBytesPerSecond:number|null=null;
  const stageMemory=createStageMemoryV1({budgetBytes:Math.max(0,(options.physicalBytes??admissionMemoryShareV1(admissionMemoryBytesV1(),tokens,availableParallelism()))-(options.physicalBytes===undefined?admissionReserveBytesV1(admissionMemoryBytesV1()):0)),...parentMemoryAllowanceBytes===undefined?{}:{allowanceBytes:parentMemoryAllowanceBytes},peaks:(stage,inputBytes)=>stageMemoryPeaksV1(history,stage,inputBytes),log:line=>log(`[native-build] ${line}`),host:()=>{const warden=readHostWardenStateV1();return{totalBytes:admissionMemoryBytesV1(),availableBytes:hostAvailableBytesV1()??null,level:warden?.level??null,trigger:warden?.trigger??null,shedding:(warden?.suspended?.length??0)>0,swapOutBytesPerSecond};}});
  let timeline:ReturnType<typeof startTimelineV1>;
  try{timeline=startTimelineV1({
    control:cpuControl,
    path: join(generation.report, TELEMETRY_POLICY_V1.timelineFile),
    onStorageFull: path => log(`[native-build] ${path} stopped recording because its volume is full`),
    counters: () => { const stats = broker.stats(); return { rustcRunning: stats.running, admissionWaiting: stats.waiting, rustcRssBytes: stats.actualRunningBytes, frozen: stats.frozen, tokensHeld: jobserver.held(), stagesRunning, stagesWaiting }; },
    onRow: async (row,actualControl) => { const bytes=await nonRustcBytes([...children],actualControl);swapOutBytesPerSecond=row.swapOutBytesPerSecond;broker.observe({ nonRustcBytes: bytes, swapOutBytesPerSecond: row.swapOutBytesPerSecond }); },
  });}catch(primary){const secondary:unknown[]=[];try{await broker.close();}catch(error){secondary.push(error);}try{jobserver.close();}catch(error){secondary.push(error);}try{fleetServer?.close();}catch(error){secondary.push(error);}if(secondary.length)throw new AggregateError([primary,...secondary],"Native timeline initialization and resource retirement failed");throw primary;}
  const completions = new Map<string, Completion>();
  const producers = new Set<Completion>();
  const completion = (name: string): Completion => {
    let row = completions.get(name);
    if (!row) {
      let accept!: () => void, refuse!: (error: unknown) => void;
      const promise = new Promise<void>((resolveCompletion, rejectCompletion) => { accept = resolveCompletion; refuse = rejectCompletion; });
      promise.catch(() => undefined);
      row = { promise, resolve: () => { if (!row!.settled) { row!.settled = true; accept(); } }, reject: (error) => { if (!row!.settled) { row!.settled = true; refuse(error); } }, settled: false };
      completions.set(name, row);
      const own = row;
      const group = /^components:(.+)$/u.exec(name), named = /^(?!(?:job|pass|provenance|components):)([A-Za-z0-9_-]{1,128}):([a-z][a-z0-9-]{0,47})$/u.exec(name), instances = group ? components : named ? components.filter((key) => key.endsWith(`/${named[1]}`)) : [], owner = unlinked.get(name.slice(0, name.lastIndexOf(":")));
      if (instances.length) {
        producers.add(row);
        void Promise.allSettled(instances.map((key) => completion(`${key}:${(group ?? named)![group ? 1 : 2]}`).promise)).then(results => {
          const failed = results.find(result => result.status === "rejected");
          if (failed) own.reject(failed.reason);
          else own.resolve();
        });
      }
      else if (owner) row.reject(owner);
    }
    return row;
  };
  const unlinked = new Map<string, Error>();
  const failComponent = (component: string, error: Error): void => {
    unlinked.set(component, error);
    for (const [name, row] of completions) if (name.startsWith(`${component}:`)) row.reject(error);
  };
  const pending = new Set<Promise<void>>();
  const rejectUnissuedCompletions = (error: unknown): void => {
    for (const completion of completions.values()) if (!producers.has(completion)) completion.reject(error);
  };
  const track = (task: Promise<void>): void => { pending.add(task); void task.then(() => pending.delete(task), () => pending.delete(task)); };
  const passTempfail: boolean[] = [];
  let firstStageFailure: { error: unknown } | undefined, enterStageStorage: (() => () => void) | undefined, replayEffectsStarted = jobs.length > 0;
  const work = (component:string,name:string,after:readonly string[],run:(parallelism:number,control:CompilerAdmissionControl)=>Promise<void>,done?:Completion,intent:NativeBuildStageCapacityV1|"jobserver"="single"):void=>{
    const cleanup = intent === "cleanup";
    const dependencies = after.map(dependency => completion(dependency).promise);
    let dependencyFailure: { error: unknown } | undefined;
    const dependenciesDrained = Promise.allSettled(dependencies.map(dependency => dependency.catch(error => {
      dependencyFailure ??= { error };
      throw error;
    })));
    let waiting = false, startMs: number | undefined, readyMs = Date.now(), ok = false;
    let refusal: { error: unknown; blocked: boolean } | undefined;
    const ready = async (): Promise<boolean> => {
      await dependenciesDrained;
      if (!cleanup && (dependencyFailure || stopped || (name === "job" && describeDrain))) {
        refusal = { error: dependencyFailure ? dependencyFailure.error : stopped ? stopReason : describeDrain?.error, blocked: true };
        return false;
      }
      readyMs = Date.now();
      stagesWaiting++;
      waiting = true;
      return true;
    };
    const invoke = async (parallelism: number, control: CompilerAdmissionControl): Promise<void> => {
      if (waiting) { stagesWaiting--; waiting = false; }
      if (name === "job" && describeDrain) {
        refusal = { error: describeDrain.error, blocked: true };
        return;
      }
      const stageWriter = ["stage","describe","model","transpile","optimize","browser"].includes(name);
      if (name !== "provenance" && name !== "reclaim") replayEffectsStarted = true;
      const leaveStorage = stageWriter ? enterStageStorage?.() : undefined;
      if (stageWriter && !leaveStorage) throw Error("Component stage storage scope is unavailable");
      stagesRunning++;
      startMs = Date.now();
      try {
        try {
          if (!cleanup) check();
          await run(parallelism, control);
          ok = true;
        } catch (error) {
          if (control.signal.aborted) throw error;
          const wardenCancelled = cleanup || stopped || !["transpile","optimize","browser"].includes(name) ? undefined : componentStageWardenCancelV1(error, process.pid, startMs ?? Date.now(), control.signal.aborted, readHostWardenCancelsBelowV1(process.pid, startMs ?? Date.now()));
          refusal = { error: wardenCancelled ?? error, blocked: !cleanup && stopped && Object.is(error, stopReason) };
        }
      } finally {
        stagesRunning--;
        leaveStorage?.();
      }
    };
    const reject = (error: unknown, blocked = false): void => {
      done?.reject(error);
      if (blocked) return;
      ok = false;
      firstStageFailure ??= { error };
      const line = `[native-build] ${component} ${name}: ${error instanceof Error ? error.message : String(error)}`;
      failureLines.push(line);
      if (name !== "job" || !failures.some(row => row.pass === "job")) { echoed.add(line); log(line); }
      failures.push({pass:name,package:component});
    };
    let operation: Promise<void>;
    if (intent === "jobserver") {
      let slot: JobSlotV1 | undefined;
      const accepted = withRequestedIssuedResourceControlV1(cpuControl,0,async control=>{
        if (!await ready()) return;
        checkResourceLeaseControl(control);
        slot = await jobserver.acquire(control.signal);
        await invoke(jobserver.config.tokens,control);
      });
      operation = withIssuedResourceOperationV1(cpuControl,async()=>{
        let primary: { error: unknown } | undefined;
        try { await accepted; }
        catch (error) { primary={error}; throw error; }
        finally {
          try { slot?.release(); }
          catch (error) {
            if (primary && !Object.is(primary.error,error)) throw new AggregateError([primary.error,error],"Native job and slot release failed");
            throw error;
          }
        }
      });
    } else {
      operation = withNativeBuildStageCapacityV1({capacity:intent,directory:options.leaseDirectory,control:cpuControl,environment:options.environment,jobserver,ready},facts=>invoke(facts.parallelism,facts.control));
    }
    track(operation.then(
      () => refusal ? reject(refusal.error, refusal.blocked) : done?.resolve(),
      error => reject(refusal && !refusal.blocked && !Object.is(refusal.error,error) ? new AggregateError([refusal.error,error],"Native stage and capacity release failed") : error),
    ).finally(() => {
      if (waiting) stagesWaiting--;
      if (startMs !== undefined) stages.push({component,stage:name,readyMs,startMs,endMs:Date.now(),ok});
    }));
    if (done) producers.add(done);
  };
  const provenanceOf = new Map<string, Promise<ObservedPassV1>>();
  const partialProvenance = options.partialProvenance === true && !options.consume && options.retainCompilationBytes === undefined;
  let linkedComponents = 0;
  const leavesReport: Record<string, unknown> = {};
  const runJob = (job: NativeBuildJobV1): void => work(`job:${job.id}`, "job", job.after, async (parallelism,jobControl) => {
    const phase = await options.jobPhases?.begin(job);
    if (phase?.reused) { log(`[native-build] job:${job.id} reused (phase receipt ${phase.receiptId.slice(0, 12)})`); return; }
    broker.registerPass({ id: job.id, profile: job.profile, target: job.target });
    parallelism=nativeBuildJobWorkerBudgetV1(job.workerProtocol,jobserver.config.tokens,()=>parallelism);
    const environment=withoutJobserverEnvironmentV1(jobEnvironmentOf(job,{early:{SEMIO_COMPILER_PARALLELISM:String(parallelism)},late:{[ADMISSION_POLICY_V1.brokerEnvironment]:broker.endpoint,[ADMISSION_POLICY_V1.passEnvironment]:job.id}}));
    delete environment.SEMIO_COMPILER_CAPACITY_HELD;
    const execute=async(inputs:CargoCompilerInputsViewV1):Promise<{error:unknown}|undefined>=>withRequestedIssuedResourceControlV1(jobControl,0,async control=>{
      const signal = control.signal;
      const checkAttempt = (): void => { check(); checkResourceLeaseControl(control); checkResourceLeaseControl(inputs.control); };
      checkAttempt();
      for (const name of ["CARGO_HOME", "CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR", "TMPDIR", "TMP", "TEMP"]) {
        const path = inputs.environment[name];
        if (!path) throw Error("Bounded native job environment required: " + name);
        requireNativeStoragePathV1(options.storage.backing.root, path);
      }
      const attempt = async (capture: (line: string) => void, inherited?: Readonly<Record<string, string>>, carried?:Readonly<Record<string,string>>): Promise<number> => {
        const environment = { ...withoutJobserverEnvironmentV1(inputs.environment), ...(job.workerProtocol === "jobserver" ? cargoJobs : {}), ...inherited, ...carried };
        const child = spawn(job.command[0]!, [...inputs.arguments], {windowsHide:true, cwd: job.cwd, detached: process.platform !== "win32", stdio: ["ignore", "pipe", "pipe"], env: scriptResourceProcessEnvironmentV1(control,environment) });
        const terminal = nativeBuildChildTerminalV1(child), watch = watchNativeBuildJobV1(Date.now());
        children.add(child);
        lastMessageMs = Date.now();
        jobWatches.set(job.id, watch);
        const stop = (): void => terminateOwnedChildTree(child);
        const collect = async (stream: NodeJS.ReadableStream): Promise<void> => {
          for await (const line of createInterface({ input: stream, crlfDelay: Infinity })) {
            capture(line);
            if (watch.observe(line, Date.now()) === "progress") { lastMessageMs = Date.now(); noteScriptProcessActivityV1(); }
          }
        };
        const streams: Promise<void>[] = [];
        let primary: { error: unknown } | undefined;
        try {
          signal.addEventListener("abort", stop, { once: true });
          streams.push(collect(child.stdout!), collect(child.stderr!));
          const [exit] = await Promise.all([terminal, ...streams]);
          checkAttempt();
          return exit;
        } catch (error) {
          primary = { error };
          throw error;
        } finally {
          try { await finishNativeBuildChildV1(child, terminal, streams, primary, []); }
          finally { signal.removeEventListener("abort", stop); children.delete(child); jobWatches.delete(job.id); }
        }
      };
      try {
        await runNativeBuildJobAttemptsV1({
          id: job.id, logPath: join(generation.logs, jobLogNames.get(job.id)!), signal, check: checkAttempt, log,
          logLimitBytes: policy.logLimitBytes, tailLines: policy.stderrTailLines, tailLineChars: policy.stderrLineChars,
        }, async capture => {
          await options.storage.recheck();
          checkAttempt();
          const carried=await options.jobAttempt?.(job,control);
          const exit=await (job.workerProtocol === "jobserver" ? (fleetServer ?? jobserver).withClient(inherited => attempt(capture,inherited,carried?.environment)) : attempt(capture,undefined,carried?.environment));
          return carried===undefined?exit:await carried.settle(exit);
        });
      } catch (error) {
        if (signal.aborted) throw error;
        return { error };
      }
    },inputs.control.signal);
    const manifest=nativeBuildJobManifestV1(job);
    const request={arguments:job.command.slice(1),environment,control:admission};
    const failed=manifest ? await withNativeBuildCargoInputsV1(options,{...request,manifest,cwd:job.cwd},execute) : await execute(request);
    if(failed)throw failed.error;
    await phase?.settle();
  }, completion(`job:${job.id}`), job.workerProtocol==="jobserver"?"jobserver":job.workerProtocol==="exclusive"?"whole-host":"available");

  const progress = setInterval(() => {
    const stats = broker.stats(), row = timeline.rows().at(-1), cached = cache.stats(), reuse = unitReuse?.read();
    log(`[native-build] ${broker.units().length + (reuse?.offloaded ?? 0)} unit(s) processed, ${reusedUnits + (reuse ? reuse.local + reuse.fleet : 0)} reused${reuse && reuse.fleet > 0 ? ` (${reuse.local} local, ${reuse.fleet} fleet)` : ""}, ${stats.running} running${fleetRemote > 0 ? ` locally · ${options.fleetRunning?.() ?? 0} on the fleet` : ""} · ${new Set(staged).size}/${components.length} component(s) staged · ${stagesRunning} stage(s) running · stage cache ${cached.hits} local / ${cached.fleetHits} fleet hit(s) / ${cached.misses} miss(es) · cpu ${row?.cpuPercent ?? 0} % · rustc RSS ${(stats.actualRunningBytes / 1024 ** 3).toFixed(1)} GiB · charged ${(stats.chargedRunningBytes / 1024 ** 3).toFixed(1)}/${(stats.budgetBytes / 1024 ** 3).toFixed(1)} GiB · admitted-wait ${stats.waiting}${stats.frozen ? " · frozen" : ""}${stats.physicalHolds.available+stats.physicalHolds.warden+stats.physicalHolds.swap?` · selected-gates physical=${stats.physicalHolds.available} warden=${stats.physicalHolds.warden} swap=${stats.physicalHolds.swap}${stats.physicalHolds.available?` spendable=${stats.physicalHolds.spendableBytes===null?"?":Math.floor(stats.physicalHolds.spendableBytes/1048576)}MiB`:""}`:""} · ${((Date.now() - startedMs) / 60000).toFixed(1)} min`);
  }, options.progressMs ?? policy.progressMs);
  let stallWork:Promise<void>|undefined;
  const watchdog = setInterval(() => {
    const stats = broker.stats(), idleMs = Math.min(Date.now() - Math.max(stats.lastActivityMs, lastMessageMs), scriptProcessActivityIdleMillisecondsV1());
    const stallMilliseconds = options.stallMs ?? policy.stallMs;
    const stalledJob = [...jobWatches].map(([id, watch]) => nativeBuildJobStallV1(id, watch, Date.now(), stallMilliseconds)).find(Boolean);
    const stalledCompiler = nativeBuildCompilerIdleStallV1({ children: children.size, planning: planningChildren.size,
      runningUnits: stats.running, runningStages: stagesRunning, idleMilliseconds: idleMs, stallMilliseconds });
    if (stallReason || (!stalledJob && !stalledCompiler)) return;
    const active = children.size - planningChildren.size;
    stallReason = stalledJob ? `${stalledJob}; samples in ${generation.logs}` : `Native build stalled: no unit started or finished for ${Math.round(idleMs / 1000)} s with ${active} execution child process(es) and no rustc running; samples in ${generation.logs}`;
    const failure=Error(stallReason),pids=Object.freeze([...children].flatMap(child=>child.pid===undefined?[]:[child.pid]));
    try{stallWork=withRequestedIssuedResourceControlV1(cpuControl,0,async actual=>{
     try{if(pids.length>TELEMETRY_POLICY_V1.maximumStallSamples)throw Error("Bounded owned stall sample roster required");if(process.platform==="darwin")for(const pid of pids)await withRequestedIssuedResourceControlV1(actual,TELEMETRY_POLICY_V1.maximumStallSampleMilliseconds,async sampleControl=>{const file=join(generation.logs,`stall-${pid}.txt`);try{const result=await captureOwnedCommandResultV1("sample",[String(pid),"3"],options.cwd,{control:sampleControl,output:{maximumBytes:TELEMETRY_POLICY_V1.maximumOutputBytes,maximumLines:TELEMETRY_POLICY_V1.maximumOutputLines}});if(result.signal!==null)throw Error("Owned stall sample terminated by signal");checkResourceLeaseControl(sampleControl);writeFileSync(file,result.stdout+result.stderr);}catch(error){checkResourceLeaseControl(actual);writeFileSync(file,`stall sample of ${pid} unavailable: ${String((error as Error)?.message??error)}\n`);}});}
     catch(error){stop(error);throw error;}finally{stop(failure);}
    });}catch(error){stallWork=Promise.reject(error);stop(error);}void stallWork.catch(()=>{});
  }, Math.min(policy.watchdogMs, options.stallMs ?? policy.stallMs));
  let graphOperations:CargoGraphOperationsV1|undefined;
  let outcome: NativeBuildOutcomeV1 | undefined, custodyClosed = false, resourcesClosing:Promise<Awaited<ReturnType<typeof timeline.stop>>>|undefined;
  const closeResources=()=>resourcesClosing??=(async()=>{let failed=false,failure:unknown,rows:Awaited<ReturnType<typeof timeline.stop>>=[];try{rows=await timeline.stop();}catch(error){failed=true;failure=error;}try{await broker.close();}catch(error){if(!failed){failed=true;failure=error;}}try{componentMemory?.releaseGrowth();}catch(error){if(!failed){failed=true;failure=error;}}try{jobserver.close();}catch(error){if(!failed){failed=true;failure=error;}}try{fleetServer?.close();}catch(error){if(!failed){failed=true;failure=error;}}if(failed)throw failure;return rows;})();
  const disposeDriver=async()=>{clearInterval(progress);clearInterval(watchdog);graphOperations?.stop();for(const child of children)terminateOwnedChildTree(child);let failed=false,failure:unknown;try{await stallWork;}catch(error){failed=true;failure=error;}try{await graphOperations?.close();}catch(error){failed=true;failure=error;}while(pending.size)await Promise.allSettled([...pending]);finishCompilerScope();try{if(!custodyClosed)await sessionOwner?.discard();}catch(error){if(!failed){failed=true;failure=error;}}try{await sourceWitness?.close();}catch(error){if(!failed){failed=true;failure=error;}}try{await closeResources();}catch(error){if(!failed){failed=true;failure=error;}}if(failed)throw failure;};dispose=disposeDriver;
  const executePasses=async(actualControl:CompilerAdmissionControl):Promise<()=>Promise<NativeBuildOutcomeV1|SettledAdmissionWaitV1>>=>{
  requireIssuedResourceControlRefinementV1(options.control,actualControl);options={...options,control:actualControl};
  if(options.retainCompilationBytes===undefined)sourceWitness=new CargoSourceWitnessV1(options.cwd,join(generation.root,"cs"),options.storage,actualControl);
  const session=new CargoProvenanceSessionV1(custody,options.retainCompilationBytes===undefined?undefined:{workspace:options.cwd,mode:profileBuildModeV1(plan.passes[0]?.profile),buildDirectory:generation.build,targetDirectory:generation.target,cargoHome,directory:join(generation.root,"q"),maximumBytes:options.retainCompilationBytes,storage:options.storage,control:actualControl},sourceWitness);sessionOwner=session;
  const graphOperationsOwner=new CargoGraphOperationsV1(actualControl);graphOperations=graphOperationsOwner;
  const readUnitGraphOnce = async (pass: NativeBuildPassV1, arguments_: readonly string[], environment: Readonly<Record<string,string|undefined>>, effectControl: CompilerAdmissionControl, suffix = ""): Promise<CargoUnitGraphV1> => {
    const port = options.cargo ?? { command: "cargo", args: [] };
    check();graphOperationsOwner.check();checkResourceLeaseControl(effectControl);
    const closing = closeCargoPlanningV1({root:options.cwd,cwd:options.cwd,args:arguments_,environment,signal:effectControl.signal});
    const request = exec(port.command, [...port.args, ...closing?.arguments(arguments_) ?? arguments_], { cwd: options.cwd, signal:effectControl.signal, maxBuffer: 512 * 1024 * 1024, env: scriptResourceProcessEnvironmentV1(effectControl,environment) });
    const terminal=nativeBuildChildTerminalV1(request.child);children.add(request.child);planningChildren.add(request.child);
    let output: Awaited<typeof request>,primary:{error:unknown}|undefined;
    try {
      output = await request;
      check();graphOperationsOwner.check();checkResourceLeaseControl(effectControl);
    } catch (error) {
      primary={error};
      checkResourceLeaseControl(effectControl);
      primary.error=stopped ? stopReason : classifyCargoGraphObservationFailureV1(error,pass.manifest);
      throw primary.error;
    } finally {
      try{await finishNativeBuildChildV1(request.child,terminal,[request],primary,[]);}finally{planningChildren.delete(request.child);children.delete(request.child);}
    }
    const stdout = closing ? closing.text(output.stdout) : output.stdout;
    writeFileSync(join(generation.logs, `${policy.unitGraphFile}-${pass.id}${suffix}.json`), stdout);
    const graph=JSON.parse(stdout) as CargoUnitGraphV1;
    requireCargoCompilerOutputPathsV1(generation.build,graph.units.map(unit=>({packageName:cargoUnitPackageNameV1(unit.pkg_id),crateName:unit.target.name.replaceAll("-","_"),profile:pass.profile,platform:unit.platform})));
    return graph;
  };
  const lockImmutable=resolve(options.originCwd??options.cwd)!==resolve(options.cwd);
  const settleHubLock=(arguments_:readonly string[],environment:Readonly<Record<string,string|undefined>>,effectControl:CompilerAdmissionControl)=>{const port=options.cargo??{command:"cargo",args:[]};return ensureCargoLockCurrentV1({workspaceRoot:options.cwd,cwd:options.cwd,program:port.command,prefix:port.args,args:arguments_,environment,control:effectControl,force:true,lockCustody:{leaseDirectory:options.leaseDirectory,receiptWorkspace:options.originCwd??options.cwd,immutable:lockImmutable}});};
  const readUnitGraph = (pass: NativeBuildPassV1, arguments_: readonly string[], environment: Readonly<Record<string,string|undefined>>, effectControl: CompilerAdmissionControl, suffix = ""): Promise<CargoUnitGraphV1> =>
    observeCargoGraphSettlingLockV1(()=>readUnitGraphOnce(pass,arguments_,environment,effectControl,suffix),()=>settleHubLock(arguments_,environment,effectControl),lockImmutable?0:undefined);
  const unitGraphs = new Map(plan.passes.map((pass) => [pass.id, graphOperationsOwner.start(()=>withNativeBuildCargoInputsV1(options,{manifest:pass.manifest,cwd:options.cwd,arguments:cargoConfigurationArgumentsV1(nativeBuildPassArgsV1(pass),undefined,generation.build),environment:inputEnvironment,control:options.control},async inputs=>withRequestedIssuedResourceControlV1(cpuControl,0,async effectControl=>{
    checkResourceLeaseControl(inputs.control);
    const args=await inputs.admitArguments(cargoConfigurationArgumentsV1(nativeBuildUnitGraphArgsV1(pass),undefined,generation.build));
    const environment={...inputs.environment,SEMIO_COMPILER_PARALLELISM:options.environment.SEMIO_COMPILER_PARALLELISM,CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:policy.featureUnification,CARGO_TERM_COLOR:"never"};
    return readUnitGraph(pass,args,environment,effectControl);
  },inputs.control.signal),undefined,new Map()))]));
  for (const graph of unitGraphs.values()) graph.catch(() => undefined);
  const reused = new Map<string, ReadonlyMap<string, Readonly<{ wasm: string; provenance: ComponentProvenanceV1 }>>>();
  const componentCompiled = async (pass: NativeBuildPassV1, row: NativeBuildPackageV1) => {
    if (reused.has(pass.id)) return undefined;
    const observed = await provenanceOf.get(pass.id), closure = observed?.closures.get(row.name);
    if (!observed || !closure) return undefined;
    const scripts = observed.scripts.flatMap((message): ComponentScriptV1[] => {
      const run = message as { package_id: string; out_dir: string }, directory = cargoPackageDirectoryV1(run.package_id);
      return directory !== null && closure.has(announcedRunIdentityV1(run.package_id, run.out_dir, observed.target)) ? [{ package: relative(options.cwd, directory).split(sep).join("/"), directory, outDirectory: run.out_dir }] : [];
    });
    return Object.freeze({ units: Object.freeze([...closure]), scripts: Object.freeze(scripts) });
  };
  const componentProvenance = (pass: NativeBuildPassV1, row: NativeBuildPackageV1): Promise<ComponentProvenanceV1> => reused.has(pass.id) ? Promise.resolve(reused.get(pass.id)!.get(row.name)!.provenance) : (provenanceOf.get(pass.id) ?? Promise.reject(Error(`Pass ${pass.id} has no provenance`))).then((observed) => {
    const closure = observed.closures.get(row.name);
    if (!closure) throw Error(`${row.name}: the unit graph of ${pass.id} has no root for it`);
    return componentProvenanceFromClosureV1(closure, observed.leaves, observed.sources, observed);
  });
  let serialPasses = false;
  const serialRawTail = new Map<string, string>();
  const deferredStages: (() => readonly Promise<void>[])[] = [];
  const streamComponent = (pass: NativeBuildPassV1, row: NativeBuildPackageV1, wasm: string): void => {
    const target = nativeBuildComponentStagePathV1(generation,pass,row);requireNativeStoragePathV1(options.storage.backing.root,target);
    const source = join(`${dirname(target)}.linked`, basename(target)), linked: LinkedComponentV1 = { pass, package: row, wasm: source, staged: target };
    const key = componentKey(pass, row.name), raw = `${key}:stage`;
    const previous = serialRawTail.get(pass.id);
    const rawDependencies = serialPasses ? [`pass:${pass.id}`, ...(previous ? [previous] : [])] : [];
    if (serialPasses) serialRawTail.set(pass.id, raw);
    work(row.name, "stage", rawDependencies, async (_parallelism,control) => {
      requireWriteHeadroom(2 * statSync(wasm).size);
      const descriptor = openSync(wasm, "r"), header = Buffer.alloc(8);
      try { readSync(descriptor, header, 0, 8, 0); } finally { closeSync(descriptor); }
      if (JSON.stringify([...header]) !== JSON.stringify(policy.componentHeader)) throw Error(`Invalid WASI component header in ${wasm}`);
      mkdirSync(dirname(source), { recursive: true }); rmSync(source, { force: true }); copyLinkedComponentV1(wasm, source);
      const destination=dirname(target),owner=relative(options.cwd,resolve(row.manifest)).split(sep).join("/");
      await fromDriverLeaseTask(()=>withLeaseTaskV1(()=>withFreshArtifactPublicationWritersV1(destination,options.leaseDirectory,control,stage=>{
        const write=()=>stage(owner,new Map([[basename(target),source]]),{control,signal:control.signal,leaseDirectory:options.leaseDirectory});
        return options.withStageWriter?options.withStageWriter(control,write):write();
      })));
      staged.push(`${row.name}:${pass.profile}`);
    }, completion(raw), "io");
    const declared = options.stages?.(linked, driverScope) ?? [];
    const inputBytes = (): number => { try { return statSync(wasm).size; } catch { return 0; } }, measuredInput = inputBytes();
    for (const { name, capacity } of declared) if (capacity !== "cleanup" && name !== "describe") stageNeeds.set(`${key}:${name}`, stageNeed(name, measuredInput));
    const launchStages = () => declared.map(({ name, after, run, capacity }) => {
      const intent = readNativeBuildStageCapacityV1(capacity), done = completion(`${key}:${name}`);
      if (typeof run !== "function") throw Error("Actual declared stage body required");
      const dependencies = [...after, ...plan.stageAfter?.[name] ?? []];
      work(row.name, name, [raw, ...dependencies.map(name => name.includes(":") ? name : `${key}:${name}`)], async (parallelism, control) => {
        const environment: Record<string, string | undefined> = { ...withoutJobserverEnvironmentV1(options.environment), SEMIO_BUILD_MODE: profileBuildModeV1(pass.profile), SEMIO_COMPILER_PARALLELISM: String(parallelism), GOMAXPROCS: String(parallelism) };
        delete environment.SEMIO_COMPILER_CAPACITY_HELD;
        const measured = capacity !== "cleanup" && name !== "describe", start = measured ? statfsBytes() : 0;
        let least = start;
        const sample = measured ? setInterval(() => { try { least = Math.min(least, statfsBytes()); } catch { void 0; } }, Math.min(policy.watchdogMs, 1000)) : undefined;
        try {
          await run(Object.freeze({ control, signal: control.signal, parallelism, memory: stageMemory, generation, cache, environment: Object.freeze(environment), log, headroomBytes: stageNeed(name, measuredInput), provenance: () => componentProvenance(pass, row), compiled: () => componentCompiled(pass, row) }));
          if (measured) recordStageGrowthV1(options.cacheRoot, name, { growthBytes: start - Math.min(least, statfsBytes()), inputBytes: measuredInput }, Date.now());
        } finally { if (sample) clearInterval(sample); stageNeeds.delete(`${key}:${name}`); }
      }, done, intent);
      return done.promise;
    });
    if (serialPasses) {
      const names = new Set(declared.map(step => step.name));
      names.add("stage");
      for (const step of declared) for (const dependency of step.after) {
        if (!names.has(dependency) && !dependency.startsWith("job:") && dependency !== `provenance:${pass.id}` && dependency !== RELEASE_PROVENANCE_COMPLETION_V1)
          throw Error(`Serial storage requires local component stage dependencies: ${dependency}`);
      }
      deferredStages.push(launchStages);
    } else launchStages();

  };
  const prefetchQueue: { filenames?: string[] }[] = [];
  let prefetching: Promise<void> | undefined;
  const prefetch = (message: { filenames?: string[] }): void => {
    prefetchQueue.push(message);
    if (prefetching) return;
    prefetching = (async () => {
      let slot: JobSlotV1 | undefined;
      try {
        slot = await jobserver.acquire(signal);
        while (prefetchQueue.length && !signal.aborted) await session.prefetch(prefetchQueue.shift()!).catch((error) => { if (!signal.aborted) log(`[native-build] provenance prefetch: ${error instanceof Error ? error.message : String(error)}`); });
      } finally {
        prefetching = undefined;
        slot?.release();
      }
    })();
    track(prefetching);
  };
  const reserveBytes = options.storageReserveBytes ?? NATIVE_BUILD_DRIVER_POLICY_V1.storageReserveBytes, finishedPasses = new Set<string>(), reclaims = new Map<string, Promise<void>>(), pendingReclaims = new Set<Promise<void>>(), inflight = new Map<string, Readonly<{ bytes: number; settled: Promise<void> }>>(), outputBytes = new Map<string, number>(), passWritten = new Map<string, number>(), passCompiled = new Map<string, number>();
  let batches: readonly ComponentBatchV1[] = [], plannedBatches: readonly ComponentBatchV1[] = [];
  let retainedWitness: Readonly<{ lane: string; source: string; toolchain: string }> | undefined;
  const netBatch = (row: ComponentBatchV1): ComponentBatchV1 => {
    const retained = options.retained, retainedContext = retainedWitness;
    return retained === undefined || retainedContext === undefined ? row : { ...row, bytes: retainedBatchBytesV1(row, retainedContext, retained.ledger.attempt, observeRetainedFileV1).bytes };
  };
  const supersededUnits = new Set<object>();
  const retainRunUnits = (): void => { if (options.retained !== undefined && retainedWitness !== undefined) retainRunUnitsV1(options.retained.ledger, retainedWitness, broker.units(), supersededUnits); if (options.retained?.ledger.attempt !== undefined) writeRetainedAttemptV1(options.retained.ledger.attempt); };
  const componentKey = (pass: Pick<NativeBuildPassV1, "id">, name: string): string => `${batches.find((row) => row.pass.id === pass.id)?.parent ?? pass.id}/${name}`;
  const measureOutputs = (pass?: string): void => {
    const listed = new Map<string, readonly string[]>();
    for (const unit of broker.units()) {
      if (unit.exit !== 0 || outputBytes.has(unit.artifact) || pass !== undefined && unit.pass !== pass) continue;
      const directory = dirname(unit.artifact);
      if (!listed.has(directory)) listed.set(directory, existsSync(directory) ? readdirSync(directory) : []);
      const size = unitOutputBytesV1(unit.artifact, listed.get(directory)!, (name) => statSync(join(directory, name)).size);
      outputBytes.set(unit.artifact, size);
      passWritten.set(unit.pass, (passWritten.get(unit.pass) ?? 0) + size);
      if (!unit.cache) passCompiled.set(unit.pass, (passCompiled.get(unit.pass) ?? 0) + size);
    }
  };
  const graphOf = (id: string): Promise<CargoUnitGraphV1> => unitGraphs.get(batches.find((row) => row.pass.id === id)?.parent ?? id)!;
  const remainingBytes = (): number => Math.max(0, ...batches.filter((row) => !finishedPasses.has(row.pass.id)).map((row) => row.bytes));
  const availableOn = (path: string): number => { const facts = nativeStatfsSyncV1(path); return facts.bavail * facts.bsize; };
  const storageRoot = options.storage.backing.root;
  const statfsBytes = (): number => availableOn(storageRoot);
  const mountHeadroom = (targets: readonly string[], rootBytes: number, host: number): number => {
    const rootDevice = String(statSync(storageRoot).dev);
    const mounts = measureWriteMountsV1("",targets,path=>{const info=statSync(path,{throwIfNoEntry:false});return info===undefined?undefined:{dev:String(info.dev)};},availableOn);
    return scopedMountHeadroomV1(rootDevice,rootBytes,host,mounts);
  };
  const compilerMounts = [generation.build,generation.target], stageMounts = [generation.root,generation.stages];
  const upfrontSlackBytes = async (): Promise<number> => {
    try {
      const backing = statSync(join(dirname(storageRoot), nativeImageBackingFilenameV1()), { throwIfNoEntry: false });
      if (backing === undefined) return 0;
      const used = await nativeImageVolumeUsedBytesV1(storageRoot, nativeStatfsSyncV1(storageRoot), process.platform, undefined, signal);
      return used === undefined ? 0 : Math.max(0, backing.blocks * 512 - used);
    } catch { return 0; }
  };
  const hostBytes = (): number => process.platform === "darwin" ? availableOn(dirname(storageRoot)) : Infinity;
  const observedStorageBytes = (): number => mountHeadroom(compilerMounts,statfsBytes(),hostBytes());
  const stageStorageBytes = (): number => mountHeadroom(stageMounts,statfsBytes(),hostBytes());
  const requireWriteHeadroom = (bytes: number): void => {
    const floor: DiskAdmissionV1 = { partition: generation.root, hostFreeBytes: stageStorageBytes(), plannedBytes: 0, minimumBytes: 0, reserveBytes, slackBytes: 0, planShareBasisPoints: 10000, slackCreditBasisPoints: 0 };
    if (diskAdmissionShortfallBytesV1(floor) > 0) throw refuseDiskAdmissionV1(floor);
    const facts: DiskAdmissionV1 = { ...floor, hostFreeBytes: mountHeadroom([generation.root],statfsBytes(),hostBytes()), plannedBytes: bytes, minimumBytes: bytes };
    if (diskAdmissionShortfallBytesV1(facts) > 0) throw refuseDiskAdmissionV1(facts);
  };
  const passAvailability = createStorageAvailabilityV1({platform:process.platform,now:Date.now,observe:()=>{const device=String(statSync(storageRoot).dev),parent=String(statSync(dirname(storageRoot)).dev);return{rootBytes:statfsBytes(),hostBytes:hostBytes(),device,mounted:device!==parent&&existsSync(join(dirname(storageRoot),nativeImageBackingFilenameV1()))};},probe:()=>nativeImageContainerFreeBytesSyncV1(storageRoot)});
  const headroomBytes = (): number => mountHeadroom(compilerMounts,passAvailability.read(),hostBytes());
  let stageWriters = 0, stageStorageWatch: ReturnType<typeof setInterval> | undefined;
  enterStageStorage = () => {
    requireWriteHeadroom(0);
    stageWriters++;
    if (!stageStorageWatch) stageStorageWatch = setInterval(() => { try { const host = hostBytes(), failure = nativeBuildStorageFloorV1(stageStorageBytes(),reserveBytes,()=>mountHeadroom(stageMounts,statfsBytes(),host)); if (failure) stop(failure); } catch (error) { stop(error); } },Math.min(policy.watchdogMs,1000));
    return () => { if (--stageWriters === 0) { clearInterval(stageStorageWatch); stageStorageWatch = undefined; } };
  };
  const stageNeeds = new Map<string, number>();
  const stageNeed = (name: string, inputBytes: number): number => stageHeadroomBytesV1({ inputBytes, allocationBytes: options.storage.allocation.bytes, samples: (() => { try { return readStageGrowthV1(options.cacheRoot).get(name) ?? []; } catch { return []; } })() });
  const pendingStageBytes = (): number => batches.some((row) => !finishedPasses.has(row.pass.id)) ? options.storage.allocation.bytes : Math.max(0, ...stageNeeds.values());
  const reclaimPass = (pass: NativeBuildPassV1, messages: readonly unknown[]): void => {
    const done = completion(`reclaim:${pass.id}`), settled = done.promise.catch(() => undefined);
    reclaims.set(pass.id, settled);
    pendingReclaims.add(settled);
    void settled.finally(() => pendingReclaims.delete(settled));
    work(pass.id, "reclaim", [`provenance:${pass.id}`], async () => {
      const fresh = generation.kind === "fresh", demanded = (): boolean => fresh || reclaimDemandV1({ headroomBytes: headroomBytes(), remainingBytes: remainingBytes(), stageBytes: pendingStageBytes(), reserveBytes });
      if (!demanded()) return;
      const live = new Set((await Promise.all(batches.filter((row) => !finishedPasses.has(row.pass.id)).map((row) => graphOf(row.pass.id)))).flatMap((graph) => graph.units.map(unitGraphIdentityV1)));
      const candidates = reclaimablePassFilesV1(messages as Parameters<typeof reclaimablePassFilesV1>[0], pass.target, live, await graphOf(pass.id)).filter((file) => !failedFiles.has(file));
      const { files, bytes } = reclaimWhileV1(candidates, demanded, (file) => session.reclaimOutput(file, path => requireNativeStoragePathV1(options.storage.backing.root, path)));
      log(`[native-build] ${pass.id}: reclaimed ${files} file(s), ${(bytes / 1024 ** 2).toFixed(0)} MiB no remaining pass needs; ${(headroomBytes() / 1024 ** 3).toFixed(1)} GiB free`);
    }, done);
  };
  const runningRows = (except?: string): readonly Readonly<{ id: string; predictedBytes: number; writtenBytes: number }>[] => { try { measureOutputs(); } catch { void 0; } return [...inflight].filter(([id]) => id !== except).map(([id, row]) => ({ id, predictedBytes: row.bytes, writtenBytes: passWritten.get(id) ?? 0 })); };
  const availableBytes = (except?: string): number => headroomBytes() - runningRows(except).reduce((sum, row) => sum + Math.max(0, row.predictedBytes - row.writtenBytes), 0);
  let startedPasses = 0;
  const writeLimit = (): Readonly<{ mount: string; freeBytes: number }> | undefined => {
    try {
      const rootDevice = String(statSync(storageRoot).dev), rootBytes = statfsBytes();
      const rows = [{ mount: storageRoot, freeBytes: rootBytes }, ...measureWriteMountsV1("", compilerMounts, path => { const info = statSync(path, { throwIfNoEntry: false }); return info === undefined ? undefined : { dev: String(info.dev) }; }, availableOn).filter(row => row.device !== rootDevice).map(row => ({ mount: row.path, freeBytes: row.available }))];
      return rows.reduce((least, row) => row.freeBytes < least.freeBytes ? row : least);
    } catch { return undefined; }
  };
  const laneShortfall = (neededBytes:number):string|undefined => {
    try {
      const homeDevice=String(statSync(storageRoot).dev),laneDevice=String(statSync(options.shared.build).dev),rootBytes=statfsBytes();
      const mounts=measureWriteMountsV1("",compilerMounts,path=>{const info=statSync(path,{throwIfNoEntry:false});return info===undefined?undefined:{dev:String(info.dev)};},availableOn).map(row=>row.device===homeDevice?{...row,available:rootBytes}:row);
      return laneStorageShortfallDeviceV1({laneDevice,homeDevice,hostBytes:hostBytes(),neededBytes,started:startedPasses,serial:serialPasses||(componentJobsTotal===1&&new Set(batches.map(row=>row.pass.profile)).size===1),mounts});
    } catch { return undefined; }
  };
  const runPass = async (pass: NativeBuildPassV1, held: PassJobSlotV1 = "local", releaseScope:()=>void = ()=>undefined): Promise<void> => {
    await options.storage.recheck();
    const planned = plannedBatches.find((row) => row.pass.id === pass.id)!;
    let release = (): void => undefined;
    const settled = new Promise<void>((accept) => { release = accept; });
    try {
      checkPassStart();
      retainRunUnits();
      try { measureOutputs(); } catch { void 0; }
      passWritten.delete(pass.id);
      const predicted = netBatch(planned), carried = batches.find((row) => row.pass.id === pass.id)!.bytes - predicted.bytes;
      if (carried > 0) log(`[native-build] ${pass.id}: ${(carried / 1024 ** 2).toFixed(0)} MiB more are outputs this run has finished or restored, so they are not charged again / ${(carried / 1024 ** 2).toFixed(0)} MiB weitere sind Ausgaben, die dieser Lauf fertiggestellt oder wiederhergestellt hat, und werden nicht erneut berechnet`);
      await admitPassStorageV1({ pass: pass.id, predictedBytes: predicted.bytes, measured: predicted.measured, reserveBytes, headroom: headroomBytes, running: () => runningRows(), settled: () => [...[...inflight.values()].map((row) => row.settled), ...pendingReclaims], laneShortfall, limit: writeLimit, reconcile: () => { checkPassStart(); passAvailability.reconcile(); checkPassStart(); }, retire: () => retireStaleRunsV1(join(options.cacheRoot, policy.warmRoot), [basename(generation.root)], Date.now(), signal), hold: () => { inflight.set(pass.id, { bytes: predicted.bytes, settled }); }, ...(options.reclaimStorage ? { reclaim: options.reclaimStorage } : {}), ...(options.growStorage ? { grow: options.growStorage } : {}), check: checkPassStart, log, now: Date.now, sleep: (milliseconds) => new Promise<void>((accept) => setTimeout(accept, milliseconds)) });
      checkPassStart();
      startedPasses++;
      await runAdmittedPass(pass, held, releaseScope);
    } catch (error) {
      if (stopped) check();
      if (!describeDrain || !Object.is(error, describeDrain.error)) throw error;
    }
    finally { inflight.delete(pass.id); release(); }
  };
  const runAdmittedPass = (pass: NativeBuildPassV1, held: PassJobSlotV1, releaseScope:()=>void): Promise<void> => {
    const strictFleet = held === "fleet" && parentMemoryAllowanceBytes !== undefined;
    let placementFailed=false;
    const firstPass=pass.id===plan.passes[0]?.id;
    const groupedSerial=warmGroupedSerialV1({serialMode:serialPasses,fleet:fleetLive,slots:componentJobsTotal,profiles:plan.passes.map(row=>row.profile)});
    const groupedWarm=retryableWarmGroupedPassV1({...groupedWarmBase,serial:groupedSerial,first:firstPass,effects:replayEffectsStarted});
    const retryWarm = firstPass && (retryWarmSingle || groupedWarm);
    const withholdLink = retryWarm && pass.packages.length === 1;
    const sourceCapture = sourceWitness;
    let cargoWorkspace: string;
    let admittedSelection:AdmittedCargoSelectionV1;
    let admittedGraph:Awaited<ReturnType<typeof admitCargoSelectionV1>>["graph"];
    let generatedSources:DeferredCargoSourcesV1=new Map();
    let admissionStartedMs = 0;
    const admittedDigests = new Map<string,string>();
    const compilerScope = compilerDiagnostics.pass(pass.id);
    const rememberAdmission = (roster:Awaited<ReturnType<typeof admitCargoSelectionV1>>,deferred:DeferredCargoSourcesV1) => {
      cargoWorkspace = roster.cargoWorkspace;admittedSelection=roster;admittedGraph=roster.graph;generatedSources=deferred;
      if (!retryWarm) return;
      admissionStartedMs = roster.startedMs;
      admittedDigests.clear();
      for (const {path,digest} of roster.inputs) admittedDigests.set(path,digest);
    };
    return inputContinuations.start(consume=>withNativeBuildCargoInputsV1(options,{manifest:pass.manifest,cwd:options.cwd,arguments:cargoConfigurationArgumentsV1(nativeBuildPassArgsV1(pass),undefined,generation.build),environment:inputEnvironment,control:options.control},(inputs,roster)=>{rememberAdmission(roster,generatedSources);return consume(inputs);},sourceWitness,generatedSources),async inputs=>withRequestedIssuedResourceControlV1(cpuControl,0,async effectControl=>{
    const args = [...inputs.arguments], signal=effectControl.signal;
    const checkPass = () => { check(); checkResourceLeaseControl(inputs.control); checkResourceLeaseControl(effectControl); };
    const failureEvidenceReader = (stillEligible = () => true) => {
      const probeDeadline = performance.now() + failureChurn.maximumProbeMilliseconds;
      let checks = 0;
      return async (path:string) => {
        checkPass();
        const remainingMs = () => Math.min(probeDeadline-performance.now(),checkResourceLeaseControl(effectControl)??Infinity);
        if (!stillEligible() || remainingMs() <= 0 || checks++ >= failureChurn.maximumChecks) return;
        try {
          return (await readPhysicalFileV1(path,{
            maxBytes:failureChurn.maximumReadBytes,chunkBytes:failureChurn.readChunkBytes,
            maxWork:Math.ceil(failureChurn.maximumReadBytes/failureChurn.readChunkBytes)+5,
            cancelled:()=>signal.aborted||!stillEligible(),remainingMs,onProgress:()=>{},
          })).bytes;
        } catch {
          checkPass();
          return;
        }
      };
    };
    const slot = held === "local" ? await jobserver.acquire(signal) : undefined;
    try {
      checkPass();
      broker.registerPass({id:pass.id,profile:passHistoryProfileV1(options.cwd,pass),target:pass.target,...strictFleet?{placement:"fleet-only"}:{}});
      const port = options.cargo ?? {command:"cargo",args:[]};
      const closable = closeCargoPlanningV1({root:options.cwd,cwd:options.cwd,args,environment:inputs.environment,signal:effectControl.signal}) !== undefined;
      if (!closable) await ensureCargoLockCurrentV1({workspaceRoot:options.cwd,cwd:options.cwd,program:port.command,prefix:port.args,args,environment:inputs.environment,control:effectControl,force:false,lockCustody:{leaseDirectory:options.leaseDirectory,receiptWorkspace:options.originCwd??options.cwd,immutable:resolve(options.originCwd??options.cwd)!==resolve(options.cwd)}});
      const compile = (suffix:string,mayRetry?: (drift:CargoSourceDriftV1)=>boolean) => (fleetServer ?? jobserver).withClient(async inherited => {
        checkPassStart();
        checkPass();
        const startMs = Date.now(), attemptId=randomBytes(32).toString("hex"), units: {message:any;evidence:unknown}[] = [], buildScripts:unknown[] = [], linked=new Map<string,string>();
        unitReuse?.register(attemptId);
        log(`[native-build] ${pass.id}${suffix}: unit-cache attempt ${attemptId}`);
        const closing = closeCargoPlanningV1({root:options.cwd,cwd:options.cwd,args,environment:inputs.environment,signal:effectControl.signal});
        if (closing) log(`[native-build] ${pass.id}${suffix}: ${closing.notice}`);
        const sourceAttempt = withholdLink ? new CargoSourceAttemptV1(admittedDigests) : undefined;
        const missingWitnesses = new Map<string, { claim: CargoDepInfoChecksumV1; drift: CargoSourceDriftV1 }>();
        let stream = !retryWarm && !strictFleet && generatedSources.size===0;
        const compilerErrors = new Map<string,Set<string>>(), passFiles = new Set<string>();
        const reportCompilerError = compilerScope.attempt();
        const child = spawn(port.command, [...port.args, ...closing?.arguments(args) ?? args], {windowsHide:true, cwd: options.cwd, detached: process.platform !== "win32", stdio: ["ignore", "pipe", "pipe"], env: scriptResourceProcessEnvironmentV1(effectControl,{ ...withoutJobserverEnvironmentV1(inputs.environment), SEMIO_COMPILER_PARALLELISM:String(tokens), SEMIO_BUILD_MODE: profileBuildModeV1(pass.profile), ...cargoJobs, ...inherited, RUSTC_WRAPPER: scheduler, ...compilerWrapperEnvironmentV1(scheduler, nativeBuildLaneRootV1(generation), options.environment, options.compilerWorkspace?.()), SEMIO_UNIT_CACHE_ATTEMPT:attemptId, [ADMISSION_POLICY_V1.brokerEnvironment]: broker.endpoint, [ADMISSION_POLICY_V1.passEnvironment]: pass.id, [ADMISSION_POLICY_V1.placementEnvironment]: strictFleet ? "fleet-only" : undefined, CARGO_TARGET_DIR: generation.target, CARGO_BUILD_BUILD_DIR: generation.build, SEMIO_COMPILER_RESOURCE_ROOT: join(generation.build, "semio-compiler-resources"), CARGO_UNSTABLE_FEATURE_UNIFICATION: "true", CARGO_RESOLVER_FEATURE_UNIFICATION: policy.featureUnification, CARGO_TERM_COLOR: "never" }) });
        const identity=child.pid===undefined?undefined:{pid:child.pid,start:wardenProcessStartV1(child.pid)};
        const terminal=nativeBuildChildTerminalV1(child);children.add(child);
        guestIssued = true;
        const storageCheck = setInterval(() => {
          if (stopped || child.exitCode !== null || child.signalCode !== null) return;
          try {
            const failure = nativeBuildStorageFloorV1(observedStorageBytes(), reserveBytes, () => { const host = hostBytes(); return mountHeadroom(compilerMounts,statfsBytes(),host); });
            if (failure) {
              let laneDevice: string | undefined, provisional: ProvisionalMountedBackingV1 | undefined;
              try {
                const homeDevice = String(statSync(storageRoot).dev), lane = String(statSync(generation.build).dev);
                const host = hostBytes(), free = statfsBytes();
                const mounts = measureWriteMountsV1("", compilerMounts, path => {
                  const info = statSync(path, {throwIfNoEntry:false});
                  return info && {dev:String(info.dev)};
                }, availableOn).map(row => row.device === homeDevice ? {...row, available:free} : row);
                const effectsStarted = replayEffectsStarted || generation.kind !== "warm";
                const stageActive = stageWriters > 0;
                laneDevice = runtimeLaneShortfallDeviceV1({laneDevice:lane, homeDevice, hostBytes:host, neededBytes:reserveBytes, stageActive, effectsStarted, mounts});
                if (process.platform === "darwin" && laneDevice === undefined && lane === homeDevice && !effectsStarted && !stageActive
                    && host >= reserveBytes && free < reserveBytes && mounts.every(row => row.device === homeDevice || row.available >= reserveBytes)) {
                  provisional = observeProvisionalMountedBackingV1(storageRoot, generation.build, nativeImageBackingFilenameV1(), options.storage.backing.identity, reserveBytes, compilerMounts);
                }
              } catch { void 0; }
              stop(new NativeBuildReserveShortfallV1(failure.availableBytes, failure.reserveBytes, laneDevice, provisional));
            }
          } catch (error) { stop(error); }
        }, Math.min(policy.watchdogMs, 1000));
        lastMessageMs = Date.now();
        const endChild = (): void => terminateOwnedChildTree(child),logs:ReturnType<typeof boundedLog>[]=[],streams:Promise<void>[]=[];let primary:{error:unknown}|undefined;
        let driftStopMs:number|undefined,sourceWatch:ReturnType<typeof watchWarmCargoAttemptV1>|undefined;
        let linkAnnounced=false,failedSpanDrift:CargoSourceDriftV1|undefined;
        let readFailedSpan:ReturnType<typeof failureEvidenceReader>|undefined;
        const activeUnlinkedChild=()=>!stopped&&!signal.aborted&&!inputs.control.signal.aborted&&
          driftStopMs===undefined&&!linkAnnounced&&child.pid!==undefined&&child.exitCode===null&&child.signalCode===null;
        const stopForDrift=()=>{driftStopMs=Date.now();endChild();};
        const closeSourceWatch=()=>{void sourceWatch?.close();};
        try {
          signal.addEventListener("abort",endChild,{once:true});
          signal.addEventListener("abort",closeSourceWatch,{once:true});
          child.once("exit",closeSourceWatch);
          if(withholdLink&&mayRetry)sourceWatch=watchWarmCargoAttemptV1({
            sources:admittedDigests,startedMs:admissionStartedMs,signal,
            mayRetry:drift=>!sourceCapture?.has(drift.path,drift.expected)&&mayRetry(drift),
            active:activeUnlinkedChild,stopChild:stopForDrift,
          });
          const logFull = (path: string): void => log(`[native-build] ${path} stopped recording because its volume is full`);
          const messages = boundedLog(join(generation.logs, `cargo-${pass.id}${suffix}.jsonl`), policy.logLimitBytes, logFull);
          logs.push(messages);
          const diagnostics = boundedLog(join(generation.logs, `cargo-${pass.id}${suffix}.log`), policy.logLimitBytes, logFull);
          logs.push(diagnostics);
          const scan = new BoundedDiagnosticsV1(null, () => {}, 0, 0), note = (text: string): void => { diagnostics.write(text); for (const row of text.split("\n")) scan.line(row); };
          const stderrTail: string[] = [],errors=createErrorCaptureV1({blockLines:policy.failureLinesPerUnit,totalLines:policy.failureLinesTotal,lineChars:policy.stderrLineChars});
          streams.push(
            (async () => {
              for await (const line of createInterface({ input: closing ? closing.stream(child.stdout!) : child.stdout!, crlfDelay: Infinity })) {
                messages.write(line);
                lastMessageMs = Date.now();noteScriptProcessActivityV1();
                let message: any;
                try { message = JSON.parse(line); } catch { continue; }
                if (message.reason === "compiler-message" && typeof message.message?.rendered === "string") note(message.message.rendered.trimEnd());
                reportCompilerError(message);
                if (message.reason === "compiler-artifact") {
                  const component = componentArtifactV1(message, pass, generation.target);
                  if(component)linkAnnounced=true;
                  reusedUnits += nativeBuildReusedUnitsV1([message]);if(message.fresh===false)recordFinishedUnitsV1(1);
                  units.push({ message, evidence: { version: 1, kind: "discovery", paths: [], producer: null } });
                  const filenames: unknown = message.filenames;
                  const capture = message.fresh === false || (message.fresh === true && sourceAttempt) ? sourceCapture : undefined;
                  if ((capture || sourceAttempt && !sourceAttempt.conflict) && typeof message.package_id === "string" && message.package_id.startsWith("path+file:") && Array.isArray(filenames) && filenames.every(file => typeof file === "string")) {
                    const roots=[generation.build,generation.target];
                    await withIssuedResourceOperationV1(inputs.control,async ()=>{
                      const physical=physicalControl();
                      if(!sourceAttempt){await capture!.captureAnnouncedSources(filenames,roots,physical,inputs.control);return;}
                      const unit=announcedUnitIdentityV1(message,pass.target);
                      for await(const claim of announcedCargoSourceChecksumsV1(filenames,roots,physical,inputs.control)){
                        sourceAttempt.record(unit,claim);
                         if(capture){
                           const drift=await capture.captureClaim(claim,physical,inputs.control);
                           if(drift&&missingWitnesses.size<failureChurn.maximumChecks)missingWitnesses.set(JSON.stringify([claim.path,claim.blake3,claim.length]),{claim,drift});
                         }else if(sourceAttempt.conflict)break;
                      }
                    });
                  }
                  if (stream) prefetch(message);
                  if (component && !linked.has(component.package.name)) {
                    linked.set(component.package.name, component.wasm);
                    if (!stream && !strictFleet && generatedSources.size===0 && pass.packages.length > 1) {
                      stream = true;
                      for (const unit of units) prefetch(unit.message);
                    }
                    if (stream) streamComponent(pass, component.package, component.wasm);
                  }
                } else if (message.reason === "build-script-executed") {
                  buildScripts.push(message);
                  runs.push({ pass: pass.id, package: String(message.package_id).split("#")[1]?.split("@")[0] ?? String(message.package_id), outDir: message.out_dir, endMs: Date.now() });
                } else if (message.reason === "compiler-message" && message.message?.level === "error") {
                  for (const file of failedCompilerMessageFilesV1(message, options.cwd, cargoWorkspace)) passFiles.add(file);
                  if (typeof message.package_id === "string" && typeof message.message.code?.code === "string") {
                    const codes = compilerErrors.get(message.package_id) ?? new Set<string>();
                    codes.add(message.message.code.code);
                    compilerErrors.set(message.package_id, codes);
                  }
                  if(retryWarm&&mayRetry&&sourceCapture&&activeUnlinkedChild()){
                    for(const path of failedCompilerMessageFilesV1(message,options.cwd,cargoWorkspace,true)){
                      const expected=admittedDigests.get(path);
                      if(!expected||!sourceCapture.has(path,expected))continue;
                      const bytes=await (readFailedSpan??=failureEvidenceReader(activeUnlinkedChild))(path);
                      if(!bytes||!activeUnlinkedChild())continue;
                      const observed=createHash("sha256").update(bytes).digest("hex"),drift={path,expected,observed};
                      if(observed===expected||!mayRetry(drift))continue;
                      failedSpanDrift=drift;
                      stopForDrift();
                      break;
                    }
                  }
                }
              }
            })(),
            (async () => { for await (const line of createInterface({ input: closing ? closing.stream(child.stderr!) : child.stderr!, crlfDelay: Infinity })) { note(line); errors.push(line); if (line.trim() && !/^\s*(Compiling|Fresh|Checking|Downloaded)\b/u.test(line)) { stderrTail.push(line.length > policy.stderrLineChars ? `${line.slice(0, policy.stderrLineChars)}…` : line); if (stderrTail.length > policy.stderrTailLines) stderrTail.shift(); } } })());
          const [exit]=await Promise.all([terminal,...streams]);
          const endedMs=Date.now(),record=identity&&child.signalCode?readHostWardenCancelV1(identity.pid,undefined,endedMs):null;
          const wardenCancel=componentPassWardenCancelV1(identity,startMs,endedMs,child.signalCode,signal.aborted||stopped,retryWarm&&plan.passes.length===1&&jobs.length===0&&linked.size===0,record)?record:undefined;
          placementFailed=strictFleet&&broker.placementFailed(pass.id);
          const earlyDrift=exit===0||linkAnnounced?undefined:failedSpanDrift??sourceWatch?.drift();
          if(earlyDrift&&driftStopMs!==undefined){
            driftRetirements.push({pass:pass.id,started:startMs,stopped:driftStopMs,ended:Date.now()});
            await publishCargoSourceDriftV1(effectControl,earlyDrift);
          }
          const mixedSources=exit===0&&linked.size?sourceAttempt?.conflict:undefined;
           const missingWitnessDrift=exit===0&&linked.size&&sourceCapture
             ? [...missingWitnesses.values()].find(({claim})=>!sourceCapture.canTransfer(claim.path,claim))?.drift
             : undefined;
           return {exit,startMs,units,buildScripts,linked,compilerErrors,passFiles,stderrTail,errors,mixedSources,missingWitnessDrift,earlyDrift,placementFailed,wardenCancel,closing,tempfail:cargoArtifactTempfailEvidenceV1(scan,exit,signal.aborted||stopped,false)!==undefined};
        }catch(error){primary={error};throw error;}finally {
          clearInterval(storageCheck);
          try{await finishNativeBuildChildV1(child,terminal,streams,primary,logs.map(log=>()=>log.close()));}
          finally{
            signal.removeEventListener("abort",endChild);
            signal.removeEventListener("abort",closeSourceWatch);
            child.removeListener("exit",closeSourceWatch);
            children.delete(child);
            await sourceWatch?.close();
          }
        }
      });
      let receiptGraph:CargoUnitGraphV1 | undefined;
      const outcome = await runCargoPassAttemptsV1((suffix,mayRetry)=>recompileSettlingCargoLockV1(()=>compile(suffix,mayRetry),()=>settleHubLock(args,inputs.environment,effectControl),lockImmutable?0:undefined),async failed => {
        if(failed.placementFailed||groupedWarm&&replayEffectsStarted)return undefined;
         if(failed.mixedSources||failed.missingWitnessDrift)return failed.mixedSources??failed.missingWitnessDrift;
        if(failed.earlyDrift)return failed.earlyDrift;
        if (!retryWarm || failed.exit === 0 || failed.linked.size || killedUnitsV1(broker.units().filter(unit=>unit.pass===pass.id&&unexpectedKill(unit))).length) return undefined;
        const read = failureEvidenceReader();
        for (const path of failed.passFiles) {
          const expected = admittedDigests.get(path);
          if (!expected) continue;
          const bytes = await read(path);
          if (!bytes) continue;
          const observed = createHash("sha256").update(bytes).digest("hex");
          if (observed !== expected) return {path,expected,observed};
        }
        if (!failed.compilerErrors.size) return undefined;
        const initialGraph = await graphOf(pass.id);
        return failedDependencyDriftV1({
          workspace: options.cwd, build: generation.build, target: generation.target,
          graph: {units:initialGraph.units.map(unit=>({pkg_id:unit.pkg_id,identity:unitGraphIdentityV1(unit),dependencies:unit.dependencies}))},
          failed: failed.compilerErrors, artifacts: failed.units.map(({message})=>({...message,identity:announcedUnitIdentityV1(message,pass.target)})),
          read,
        });
      },async (drift,suffix) => {
        checkPass();
        const graphArguments = args.filter(arg=>arg!=="--keep-going"&&!arg.startsWith("--message-format="));
        const graphEnvironment = {...inputs.environment,CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:policy.featureUnification,CARGO_TERM_COLOR:"never"};
        receiptGraph = await admitWarmCargoRetryGraphV1({
          manifest:pass.manifest,
          previous:await graphOf(pass.id),
          ...(groupedWarm?{requireSameGraph:true}:{}),
          suffix,
          observe:suffix=>readUnitGraph(pass,[...graphArguments,"-Z","unstable-options","--unit-graph"],graphEnvironment,effectControl,suffix),
          admit:async()=>{
             const deferred:DeferredCargoSourcesV1=new Map();
             const roster=await admitCargoSelectionV1({workspaceRoot:options.cwd,cwd:options.cwd,args,environment:inputs.environment,sourceBoundary:options.sourceBoundary,storage:options.storage,...(options.sourceMemo?{sourceMemo:options.sourceMemo}:{}),sourceWitness,deferred},inputs.control);
             rememberAdmission(roster,deferred);
             await options.storage.recheck();
             checkPass();
           },
          replacementFits:async graph=>{
            await options.storage.recheck();
            checkPass();
            const held=inflight.get(pass.id);
            const closures=unitGraphClosuresV1(graph,pass);
            if (!held||pass.packages.some(row=>!closures.get(row.name)?.size)) return false;
            const available=availableBytes(pass.id);
            const admissible=Math.min(held.bytes,available-reserveBytes);
            const [recompiled]=componentBatchesV1(pass,graph,history,Infinity,{quantile:ADMISSION_POLICY_V1.quantile,poolQuantile:policy.unitFootprintPoolQuantile,bounds:policy.unitFootprintBoundsBytes},undefined,passHistoryProfileV1(options.cwd,pass));
            const replacement=netBatch(recompiled!);
            if (replacement.bytes<=admissible) return true;
            return {refusal:"held "+held.bytes+" bytes, replacement "+replacement.bytes+" bytes, admissible "+admissible+" bytes, available "+available+" bytes, floor "+reserveBytes+" bytes"};
          },
        });
        unitGraphs.set(pass.id,Promise.resolve(receiptGraph));
        log(`[native-build] ${pass.id}: recompiling in the held lane because compiler evidence disagrees on ${drift.path}`);
      }).finally(releaseScope);
      if(outcome.earlyDrift??outcome.mixedSources??outcome.missingWitnessDrift)for(const unit of broker.units())if(unit.pass===pass.id)supersededUnits.add(unit);
      if(outcome.placementFailed)return;
      passWardenCancel=outcome.wardenCancel??undefined;
      const {exit,startMs,units,buildScripts,linked,passFiles,stderrTail,errors,tempfail}=outcome;
      if(exit!==0)passTempfail.push(tempfail);
      for (const file of passFiles) failedFiles.add(file);
      const evidence=nativeBuildPassEvidenceV1({tempfail,status:exit,errorLines:errors.lines(),stderrTail,environment:options.environment});
      errorCaptures.push({pass:pass.id,lines:evidence.errorLines});
      checkPass();
      if(generatedSources.size>0 && exit===0){
        const evidence=new CargoProvenanceSessionV1(custody);
        try{
          const receipt=join(generation.report,"generated-"+createHash("sha256").update(pass.id).digest("hex").slice(0,16)+".json");
          const observed=await evidence.write(receipt,{manifest:pass.manifest,cwd:options.cwd,command:port.command,args:[...port.args,...args],buildDirectory:generation.build,builtAtMs:startMs,status:exit,cancelled:false,units,buildScripts},new Map(),cargoHome,inputs.control,admittedSelection);
          await verifyCargoGeneratedSourcesV1(admittedGraph,generatedSources,observed.units,buildScripts as Readonly<Record<string,unknown>>[],options.storage.backing.root,inputs.control);
          await evidence.seal();
        }finally{await evidence.discard();}
      }
      const withheld = new Set<string>();
      if (withholdLink || generatedSources.size>0) {
        const drift=outcome.mixedSources??outcome.missingWitnessDrift;
        if(drift){
          const {path,expected,observed}=drift;
          const reason=outcome.mixedSources?"Compiler consumed inconsistent source versions":"Compiler consumed bytes have no matching retained source witness";
          throw concurrentEditV1("bytes",path,`${reason} (BLAKE3 and byte lengths ${expected} versus ${observed})`,"build");
        }
        if (exit !== 0) { for (const name of linked.keys()) withheld.add(name); linked.clear(); }
        for (const row of pass.packages) {
          const wasm = linked.get(row.name);
          if (wasm) streamComponent(pass,row,wasm);
        }
      } else if (strictFleet) {
        for (const unit of units) prefetch(unit.message);
        for (const row of pass.packages) {
          const wasm = linked.get(row.name);
          if (wasm) streamComponent(pass,row,wasm);
        }
      }
      linkedComponents += linked.size;
      const missing = pass.packages.filter((row) => !linked.has(row.name));
      for (const row of missing) {
        if (!withheld.has(row.name)) failures.push({ pass: pass.id, package: row.name });failureLines.push(`[${pass.id}] ${row.name} ${withheld.has(row.name) ? `was withheld because cargo exited with ${exit}` : "was not linked"}`);
        rmSync(dirname(nativeBuildComponentStagePathV1(generation,pass,row)),{recursive:true,force:true});
        failComponent(componentKey(pass,row.name), Error(`${row.name} was not linked by ${pass.id}`));
      }
      if (exit !== 0) { if (missing.every((row) => withheld.has(row.name))) failures.push({ pass: pass.id, package: `cargo exit ${exit}` });failureLines.push(`[${pass.id}] cargo exited with ${exit}`);const silent=cargoSilentExitV1(exit,{diagnosed:compilerScope.count()>0||errors.lines().length>0||stderrTail.length>0,unitsStarted:units.length});if(silent)failureLines.push(`[${pass.id}] ${silent}`); stderrTails.push({ pass: pass.id, lines: [...evidence.stderrTail] }); }
      passRecords.push({ id: pass.id, manifest: pass.manifest, profile: pass.profile, target: pass.target, startMs, endMs: Date.now(), exit, failed: missing.map((row) => row.name) });
      log(`[native-build] ${pass.id} ${pass.profile} ${basename(dirname(pass.manifest))}: exit ${exit}, ${linked.size}/${pass.packages.length} component(s) linked, ${units.length} unit(s) in ${((Date.now() - startMs) / 1000).toFixed(0)} s`);
      completion(`pass:${pass.id}`).resolve();
      if (signal.aborted) return;
      if (!partialProvenance || linked.size || exit === 0) {
        const observationPath=nativeBuildPassObservationPathV1(generation,pass,args),name=basename(observationPath);
        let observed: ObservedPassV1 | undefined;
        const done = completion(`provenance:${pass.id}`);
        const provenance = done.promise.then(() => observed!);
        provenance.catch(() => undefined);
        provenanceOf.set(pass.id, provenance);
        work(pass.id, "provenance", [...linked.keys()].map((packageName) => `${componentKey(pass,packageName)}:stage`), async () => {
          const stagedPaths = new Map([...linked].map(([packageName, wasm]) => [wasm, nativeBuildComponentStagePathV1(generation,pass,pass.packages.find(row=>row.name===packageName)!)]));
          const graph = receiptGraph ?? await graphOf(pass.id);
          let closures = unitGraphClosuresV1(graph, pass);
          let observedUnits = units, observedScripts = buildScripts;
          const partial = exit !== 0 && linked.size > 0;
          if (partial) {
            const linkedClosures = new Map<string, ReadonlySet<string>>();
            const selected = new Set<string>();
            for (const name of linked.keys()) {
              const closure = closures.get(name);
              if (!closure?.size) throw Error(`${name}: the unit graph of ${pass.id} has no linked root`);
              linkedClosures.set(name, closure);
              for (const identity of closure) selected.add(identity);
            }
            closures = linkedClosures;
            const missing = new Set(selected);
            const includes = (identity: string): boolean => {
              missing.delete(identity);
              return selected.has(identity);
            };
            observedUnits = units.filter(({message}) => includes(announcedUnitIdentityV1(message, pass.target)));
            observedScripts = buildScripts.filter((message) => {
              const run = message as { package_id?: unknown; out_dir?: unknown } | null;
              if (typeof run?.package_id !== "string" || typeof run.out_dir !== "string") throw Error("Unidentified Cargo build-script run in a partial pass");
              return includes(announcedRunIdentityV1(run.package_id, run.out_dir, pass.target));
            });
            if (missing.size) throw refuseNativeBuildV1("failed","component-pass.linked-cargo-provenance-missing-unit-s-including",{id:String(pass.id),size:String(missing.size),value:String(missing.values().next().value)});
          }
          const written = await session.write(observationPath, { manifest: pass.manifest, cwd: options.cwd, command: port.command, args: [...port.args, ...args], buildDirectory: generation.build, builtAtMs: startMs, status: exit, cancelled: false, units: observedUnits, buildScripts: observedScripts }, stagedPaths, cargoHome,inputs.control,admittedSelection);
          if (partial) {
            const verified = new Set(written.units.flatMap(unit => unit.artifacts.filter(artifact => artifact.sha256 && artifact.stagedSha256 === artifact.sha256 && stagedPaths.get(artifact.path) === artifact.stagedPath).map(artifact => artifact.path)));
            for (const [name, wasm] of linked) if (!verified.has(wasm)) throw refuseNativeBuildV1("failed","component-pass.linked-component-bytes-lack-an-observed-matching",{name:String(name)});
          }
          const { leaves, sources } = invocationProvenanceLeavesV1(written, pass.target, roots, outcome.closing);
          leavesReport[pass.id] = { receipt: name, units: Object.fromEntries([...leaves].sort()), components: Object.fromEntries([...closures].map(([packageName, closure]) => { try { const provenance = componentProvenanceFromClosureV1(closure, leaves, sources, { staged: written, target: pass.target, roots }); return [packageName, { root: provenance.root, units: provenance.units, sourceTreeDigest: provenance.sourceTreeDigest }]; } catch (error) { return [packageName, { error: error instanceof Error ? error.message : String(error) }]; } })) };
          if(options.consume){const row=Object.freeze({pass:pass.id,path:observationPath}),bytes=Buffer.byteLength(JSON.stringify(row))+1;if(bytes>options.maximumObservationBytes!-observationRosterBytes)throw refuseNativeBuildV1("invalid","component-pass.actual-observation-delivery-roster-extent-exceeded");observationRosterBytes+=bytes;observations.push(row);}
          observed = { staged: written, closures, leaves, sources, target: pass.target, roots, scripts: observedScripts };
        }, done);
      } else {
        completion(`provenance:${pass.id}`).reject(refuseNativeBuildV1("failed","component-pass.no-component-linked-before-cargo-exited-with",{id:String(pass.id),exit:String(exit)}));
      }
      measureOutputs(pass.id);
      recordStorageGrowthV1(options.cacheRoot, storageGrowthKeyV1(pass), passCompiled.get(pass.id) ?? 0, Date.now());
      retainRunUnits();
      finishedPasses.add(pass.id);
      reclaimPass(pass, units.map((row) => row.message));
    } finally { slot?.release(); }
  },inputs.control.signal)).then(()=>{if(placementFailed)throw new FleetPlacementFailedErrorV1(pass.id);});
  };
  let executionFailure: { message: string } | undefined;
  try {
    const budget = headroomBytes();
    const growth = (() => { try { return readStorageGrowthV1(options.cacheRoot); } catch { return new Map<string, readonly number[]>(); } })(), present = new Map<string, Set<string>>(), planned: ComponentBatchV1[] = [];
    if (options.reuse && !options.consume && options.retainCompilationBytes === undefined) for (const pass of plan.passes) {
      const closures = unitGraphClosuresV1(await unitGraphs.get(pass.id)!, pass), found = new Map<string, Readonly<{ wasm: string; provenance: ComponentProvenanceV1 }>>();
      for (const row of pass.packages) {
        check();
        const closure = closures.get(row.name), one = closure && await options.reuse(pass, row, [...closure]);
        if (!one) break;
        found.set(row.name, one);
      }
      if (found.size === pass.packages.length) reused.set(pass.id, found);
    }
    for (const pass of plan.passes.filter(pass => !reused.has(pass.id))) {
      const historyProfile = passHistoryProfileV1(options.cwd, pass);
      const lane = `${historyProfile}|${pass.target}`;
      if (!present.has(lane)) present.set(lane, new Set());
      for (const row of componentBatchesV1(pass, await unitGraphs.get(pass.id)!, history, budget - reserveBytes, { quantile: ADMISSION_POLICY_V1.quantile, poolQuantile: policy.unitFootprintPoolQuantile, bounds: policy.unitFootprintBoundsBytes }, present.get(lane), historyProfile)) planned.push({ ...row, ...learnedBatchBytesV1(row, growth.get(storageGrowthKeyV1(row.pass))) });
    }
    retainedWitness = options.retained === undefined ? undefined : { lane: options.shared.build, source: options.retained.source, toolchain: options.retained.toolchain };
    if (options.retained !== undefined) options.retained.ledger.attempt ??= readRetainedAttemptV1(options.shared.build);
    plannedBatches = planned;
    batches = planned.map((row) => {
      const net = netBatch(row), credit = row.bytes - net.bytes;
      if (credit > 0) log(`[native-build] ${row.pass.id}: ${(credit / 1024 ** 2).toFixed(0)} MiB of the prediction are outputs of earlier attempts that are still present in the lane, so they are not charged again / ${(credit / 1024 ** 2).toFixed(0)} MiB der Vorhersage sind Ausgaben früherer Versuche, die noch in der Lane liegen, und werden nicht erneut berechnet`);
      const earlier = options.retained?.ledger.attempt;
      if (credit === 0 && earlier !== undefined && retainedWitness !== undefined) { const match = retainedMatchV1(retainedWitness, earlier, row.charges, observeRetainedFileV1), context = match.differs.join(", ") || "-"; log(`[native-build] ${row.pass.id}: no storage credit for ${match.recorded} finished unit(s): ${match.matched} of ${match.planned} planned key(s) match, ${match.present} unchanged on disk, context differs in: ${context} / keine Speichergutschrift für ${match.recorded} fertige Einheit(en): ${match.matched} von ${match.planned} geplanten Schlüsseln passen, ${match.present} unverändert auf der Platte, Kontext weicht ab in: ${context}`); }
      return net;
    });
    const allowSerialFallback = options.serialPassFallback === true && !options.consume && options.retainCompilationBytes === undefined
      && Object.values(plan.stageAfter ?? {}).flat().every(name => name.startsWith("job:"));
    const storageMode = await admitNativeBuildUpfrontV1({ partition: volumeMountOfV1(dirname(storageRoot)), batches, reserveBytes, free: () => availableOn(dirname(storageRoot)), slack: upfrontSlackBytes, check, log, allowSerialFallback, ...(options.reclaimStorage ? { reclaim: options.reclaimStorage } : {}) });
    const serialCompilerUnits = allowSerialFallback && tokens === 1 && fleetRemote === 0
      && parentMemoryAllowanceBytes !== undefined && parentMemoryAllowanceBytes > 0 && brokerGrowth !== undefined;
    serialPasses = storageMode === "serial-passes" || serialCompilerUnits;
    if (serialPasses) {
      log(serialCompilerUnits
        ? "[native-build] serial component mode: one local Cargo pass with per-unit memory admission / serieller Komponentenmodus: ein lokaler Cargo-Durchlauf mit Speicherzulassung pro Einheit"
        : "[native-build] serial storage mode: admitting one local Cargo pass at a time / serieller Speichermodus: jeweils ein lokaler Cargo-Durchlauf");
      await Promise.all(jobs.map(job => completion(`job:${job.id}`).promise));
      check();
    }
    const passes = batches.map((row) => row.pass);
    for (const pass of plan.passes) {
      const held = reused.get(pass.id);
      if (!held) continue;
      log(`[native-build] ${pass.id}: ${held.size} component(s) reused, no Cargo pass / ${held.size} Komponente(n) wiederverwendet, kein Cargo-Durchlauf`);
      for (const row of pass.packages) streamComponent(pass, row, held.get(row.name)!.wasm);
      completion(`pass:${pass.id}`).resolve();
      completion(`provenance:${pass.id}`).resolve();
    }
    for (const row of batches) if (row.pass.id !== row.parent) log(`[native-build] ${row.pass.id}: ${row.pass.packages.length} component(s), predicted ${(row.bytes / 1024 ** 2).toFixed(0)} MiB of ${((budget - reserveBytes) / 1024 ** 2).toFixed(0)} MiB free above the reserve${row.measured ? "" : " (unmeasured units estimated by kind)"}`);
    const lanes = [...new Set(passes.map(pass => pass.profile))].map(profile => passes.filter(pass => pass.profile === profile));
    const sampleLocalMemory = options.localJobs?.sample ?? (async (memorySignal: AbortSignal): Promise<LocalJobSampleV1> => { const host = await readCompileUnitsHostV1({ environment: options.environment, signal: memorySignal }); return { availableMegabytes: host.availableMegabytes, ownedMegabytes: Math.floor(broker.stats().actualRunningBytes / 1048576), pressure: host.pressure }; });
    const capacityFloorMegabytes = capacityFloorMegabytesV1(Math.floor(admissionMemoryBytesV1() / 1048576)), localFloorMegabytes = options.localJobs?.floorMegabytes ?? (parentMemoryAllowanceBytes === undefined ? Math.ceil(admissionReserveBytesV1(admissionMemoryBytesV1()) / 1048576) : capacityFloorMegabytes);
    let cappedSaid = false;
    const localPeakMegabytes = async (pass: NativeBuildPassV1): Promise<number> => {
      const authored = options.localJobs?.peakMegabytes?.(pass); if (authored !== undefined) return authored;
      const recorded = await historyWrites.then(() => readUnitHistoryV1(historyPath)), shaped = { ...pass, profile: passHistoryProfileV1(options.cwd, pass) };
      const room = Math.floor(admissionMemoryBytesV1() / 1048576) - capacityFloorMegabytes - Math.ceil(process.memoryUsage().rss / 1048576) - componentFleetChargeV1.footprintMegabytes;
      const fit = fittingPassPeakV1(units => componentPassPeakMegabytesV1(recorded, shaped, units), tokens, parentMemoryAllowanceBytes ? room : Infinity);
      if (fit.megabytes < fit.wantedMegabytes && !cappedSaid) { cappedSaid = true; log(describeParentGrowthV1("capped", { units: tokens, wanted: fit.wantedMegabytes, room, fitted: fit.units })); }
      return fit.megabytes;
    };
    const local = { maximum: localJobsAllowed, floorMegabytes: localFloorMegabytes, peak: localPeakMegabytes, sample: () => sampleLocalMemory(signal), report: (pass: NativeBuildPassV1, event: Readonly<{ kind: "waiting" | "started" | "alone"; running: number; peakMegabytes: number; freeMegabytes: number; floorMegabytes: number; reason: string; requiredMegabytes?: number }>) => log(describeLocalComponentJobsV1(event.kind, { pass: pass.id, running: event.running, peak: event.peakMegabytes, free: event.freeMegabytes, floor: event.floorMegabytes, reason: event.reason, required: event.requiredMegabytes ?? event.peakMegabytes })) };
    if (localJobsAllowed > 1) {
      const offloadable = passes.filter(row => nativeBuildPassOffloadableV1(row)).slice(0, 8), sample = await sampleLocalMemory(signal).catch(() => ({ availableMegabytes: null, ownedMegabytes: 0, pressure: null }) as LocalJobSampleV1);
      if (offloadable.length > 1) { const peaks = await Promise.all(offloadable.map(localPeakMegabytes)), planned = planLocalComponentJobsV1({ tokens: localJobsAllowed, availableMegabytes: sample.availableMegabytes === null ? null : Math.floor(sample.availableMegabytes), floorMegabytes: localFloorMegabytes, pressure: sample.pressure, peaksMegabytes: peaks }); log(describeLocalComponentJobsV1("plan", { operation: "component build", jobs: planned.jobs, reason: planned.reason, available: sample.availableMegabytes ?? 0, floor: localFloorMegabytes, peak: Math.max(...peaks) })); }
    }
    const fleetOptions = !serialPasses && fleetLive ? { maximum: componentJobsLimitV1 - 1, slots: () => options.fleetSlots!({ crates: offloadableCrates, signal }), waitForCompatibleSlot: true, ...componentFleetChargeV1, sample: () => sampleLocalMemory(signal), report: (pass: NativeBuildPassV1, event: FleetJobEventV1) => log(describeFleetComponentJobsV1(event.kind, { pass: pass.id, running: event.running, slots: event.slots ?? 0, footprint: event.footprintMegabytes, peak: event.peakMegabytes, free: event.freeMegabytes, floor: event.floorMegabytes, waitsFor: event.waitsFor ?? "fleet", reason: event.fleetReason ?? "fleet-none", localReason: event.localReason ?? "local-memory" })) } : undefined;
    if (fleetOptions) log(describeFleetComponentJobsV1("plan", { operation: "component build", local: localJobsAllowed, fleet: fleetOptions.maximum, footprint: fleetOptions.footprintMegabytes, seconds: Math.round(fleetOptions.pollMilliseconds / 1000), slots: await options.fleetSlots!({ crates: offloadableCrates, signal }).catch(() => undefined) ?? 0 }));
    const memorySlots = serialCompilerGrowth || serialCompilerUnits ? {} : parentMemoryAllowanceBytes !== undefined
      ? { parentMemory: new ParentComponentMemoryV1(Math.floor(parentMemoryAllowanceBytes / 1048576), Math.ceil(process.memoryUsage().rss / 1048576), { ceilingMegabytes: Math.floor(admissionMemoryBytesV1() / 1048576) - capacityFloorMegabytes, stepMegabytes: componentFleetChargeV1.footprintMegabytes, verdict: (need, grant, step) => { const local = brokerGrowth?.local(); return local === undefined ? undefined : decideGrantGrowthV1({ needMegabytes: need, grantMegabytes: grant, local, fleet: undefined, stepMegabytes: step }); }, say: log, exact: parentCompilerGrantExactV1(inputEnvironment), authenticated: () => parentCompilerGrantExactV1(inputEnvironment), retryWaitMilliseconds: ADMISSION_POLICY_V1.growth.retryWaitMilliseconds, onGrowthRevoked, acquire: options.parentGrowth ?? (async (extra, grow, recalculate, wait, retry) => { const { createGrantGrowthPortV1 } = await import("../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts"); const answer = await createGrantGrowthPortV1({ environment: inputEnvironment }).acquire({ unit: "component-build", extraMegabytes: extra, signal: grow ?? signal, waitMilliseconds: wait ?? ADMISSION_POLICY_V1.growth.waitMilliseconds, write: log, ...(recalculate?{recalculate}:{}), ...(retry?{retry}:{}) }); return answer.granted ? { release: answer.release, ...(answer.megabytes===undefined?{}:{megabytes:answer.megabytes}), ...(answer.revoked===undefined?{}:{revoked:answer.revoked}) } : {reason:answer.reason,...answer.queuedMegabytes===undefined?{}:{queuedMegabytes:answer.queuedMegabytes},...answer.queuedSinceMs===undefined?{}:{queuedSinceMs:answer.queuedSinceMs}}; }), waitMilliseconds: ADMISSION_POLICY_V1.growth.waitMilliseconds, startWaitMilliseconds: ADMISSION_POLICY_V1.growth.overheadWaitMilliseconds, refresh: () => { const bytes = parentCompilerMemoryAllowanceBytesV1(inputEnvironment); return bytes === undefined ? undefined : Math.floor(bytes / 1048576); }, declare: megabytes => { declareHostCapacityNeedV1(inputEnvironment, megabytes); } }), local: { ...local, footprintMegabytes: componentFleetChargeV1.footprintMegabytes } }
      : localJobsAllowed > 1 ? { local } : {};
    if ("parentMemory" in memorySlots) componentMemory=memorySlots.parentMemory;
    const serialPass = async (pass: NativeBuildPassV1): Promise<void> => {
      await runPass(pass);
      await completion(`reclaim:${pass.id}`).promise;
      await prefetching;
      check();
    };
    const attemptScope = new CargoAttemptScopeV1();
     const settledLanes = await Promise.allSettled((serialPasses ? [passes] : lanes).map(lane =>
      runPassesInJobSlotsV1(lane, { jobs: serialPasses ? 1 : componentJobsTotal, check, mayStart: () => !describeDrain, run: serialPasses ? serialPass : runPass, ...serialPasses ? {} : { scope: attemptScope }, signal, ...memorySlots, ...fleetOptions ? { fleet: fleetOptions } : {}, ...componentJobsTotal > 1 || lanes.length > 1 ? { fail: stop } : {} }),
    ));
    const failedLane = settledLanes.find(row => row.status === "rejected");
    if (failedLane) { check(); throw failedLane.reason; }
    if (describeDrain) for (const pass of passes) {
      const completed = completion(`pass:${pass.id}`);
      if (completed.settled) continue;
      const reason = refuseNativeBuildV1("invalid","component-pass.guest-cargo-was-not-issued-before-the",{id:String(pass.id)},{ cause: describeDrain.error });
      completed.reject(reason);
      completion(`provenance:${pass.id}`).reject(reason);
      for (const row of pass.packages) failComponent(componentKey(pass,row.name), reason);
    }
    const seal = completion(RELEASE_PROVENANCE_COMPLETION_V1);
    let sealFailure: { error: unknown } | undefined, checkedFailedPasses = false;
    const failedPasses = passRecords.filter((row) => row.exit !== 0 || row.failed.length);
    const checkFailedPasses = async (): Promise<void> => {
      if (checkedFailedPasses || !failures.length || !failedPasses.length) return;
      checkedFailedPasses = true;
      failureEdit = await failedPassConcurrentEditV1({
        startedMs: Math.min(...failedPasses.map((row) => row.startMs)),
        files: [...failedFiles], recheck: () => session.recheckFailedPass(),
      });
      if (failureEdit) { if (options.environment.SEMIO_UNIT_CACHE_ROOT) holdLaneOfBuildDirectoryV1(options.environment.SEMIO_UNIT_CACHE_ROOT, generation.build, Date.now()); throw failureEdit; }
    };
    const sealStarted = Date.now();
    try {
      custodyClosed = await closeReleaseProvenanceV1(session, [...provenanceOf.values(), ...pendingReclaims, prefetching], async () => {
        check();
        inputContinuations.check();
        await checkFailedPasses();
      }, { failed: failures.length > 0, linked: linkedComponents, browserRelease: partialProvenance });
      if (custodyClosed) {
        stages.push({ component: "release", stage: "provenance-recheck", readyMs: sealStarted, startMs: sealStarted, endMs: Date.now(), ok: true });
        if (describeDrain) log("[native-build] linked component provenance sealed after the describe prerequisite failed");
        else log(failures.length ? "[native-build] linked component provenance sealed after partial Cargo failure" : "[native-build] compiler provenance sealed");
        seal.resolve();
      } else seal.reject(refuseNativeBuildV1("failed","component-pass.no-releasable-compiler-provenance-from-failed-build"));
    } catch (error) {
      sealFailure = { error };
      seal.reject(error);
    }
    for (const launch of deferredStages) {
      check();
      if (custodyClosed) requireWriteHeadroom(0);
      await Promise.allSettled(launch());
    }
    while (pending.size) await Promise.all([...pending]);
    check();
    await checkFailedPasses();
    if (!failures.length) {
      if (sealFailure) throw sealFailure.error;
      inputContinuations.check();
      if(options.retainCompilationBytes!==undefined)for(const[pass,observed]of provenanceOf){const view=await session.completedSnapshot((await observed).staged),token=Object.freeze({})as NativeBuildCompilationV1,scope:CompilationScopeV1={live:true,accepting:true,view,pending:new Set(),failures:[]};nativeCompilationsV1.set(token,scope);compilationScopes.push(scope);compilations.push(Object.freeze({pass,capture:token}));}
    }
  } catch (error) {
    stop(error);
    rejectUnissuedCompletions(stopReason);
    executionFailure = { message: error instanceof Error ? error.message : String(error) };
    failureLines.push(`[driver] ${executionFailure.message}`);
    throw error;
  } finally {
    try{let cleanupFailed=false,cleanupFailure:unknown;try{retainRunUnits();}catch{void 0;}try{await disposeDriver();}catch(error){cleanupFailed=true;cleanupFailure=error;}
    const rows = resourcesClosing?await resourcesClosing.catch(error=>{if(!executionFailure)throw error;return [];}):[], units = broker.units(), endedMs = Date.now(), critical = criticalPathV1(units, runs), cached = cache.stats(), reads = custody.files.observedReads();
    if(cleanupFailed)throw cleanupFailure;
    const readCounts = [...reads.files.values()].map((row) => row.reads), distinct = [...reads.files.values()].reduce((sum, row) => sum + row.bytes / Math.max(1, row.reads), 0);
    mkdirSync(join(generation.report, policy.provenanceDirectory), { recursive: true });
    writeFileSync(join(generation.report, policy.provenanceDirectory, policy.provenanceLeavesFile), `${JSON.stringify(leavesReport, null, 1)}\n`);
    writeFileSync(join(generation.report, policy.provenanceDirectory, policy.provenanceReadsFile), `${JSON.stringify({ files: reads.files.size, bytes: reads.bytes, distinctBytes: distinct, maximumReads: Math.max(0, ...readCounts), closed: custodyClosed, excess: [...reads.files].filter(([, row]) => row.reads > 2).slice(0, 50).map(([path, row]) => ({ path, reads: row.reads })), histogram: Object.fromEntries([...new Set(readCounts)].sort().map((count) => [count, readCounts.filter((value) => value === count).length])) }, null, 1)}\n`);
    const report = writeBuildReportV1(generation.report, { title: `Native build ${basename(generation.root)}`, startedMs, endedMs, timeline: rows, units, runs, stages, passes: passRecords, critical, sections: [
      ...(executionFailure ? [{ title: "Execution failure", rows: [["Reason", executionFailure.message] as [string, string]] }] : []),
      ...(unitKills.length ? [{ title: "Killed units", rows: unitKills.map((kill) => [kill.pass, kill.text] as [string, string]) }] : []),
      ...(compilerDiagnostics.report().length ? [{ title: nativeBuildDiagnosticLinesV1("compilerErrorsTitle", {}, options.environment).join(" / "), text: compilerDiagnostics.report() }] : []),
      ...(errorCaptures.some((row) => row.lines.length) ? [{ title: "Cargo errors", rows: errorCaptures.flatMap((row) => row.lines.map((line) => [row.pass, line] as [string, string])) }] : []),
      ...(stderrTails.length ? [{ title: "Cargo diagnostics", rows: stderrTails.flatMap((row) => row.lines.map((line) => [row.pass, line] as [string, string])) }] : []),
      { title: "Stage cache", rows: [["Root", generation.stages], ["Local hits", cached.hits], ["Fleet hits", cached.fleetHits], ["Misses", cached.misses], ["Restored MiB", (cached.restoredBytes / 1024 ** 2).toFixed(1)], ["Stored MiB", (cached.storedBytes / 1024 ** 2).toFixed(1)]] },
      { title: "Provenance custody", rows: [["Files hashed", reads.files.size], ["Body bytes read", reads.bytes], ["Distinct file bytes", Math.round(distinct)], ["Reads per file (max)", Math.max(0, ...readCounts)], ["Final recheck", custodyClosed ? "passed" : "not reached"]] },
    ] });
    await historyWrites;
    if (units.length && !signal.aborted && (options.control.remainingMilliseconds() ?? Infinity) > 0) { measureOutputs(); await recordUnitHistoryV1(historyPath, unitObservationsV1(units, critical.remainingMs, outputBytes), historyOptions); }
    retainRunUnits();
    unitKills=killedUnitsV1(units.filter(unexpectedKill));
    for (const kill of unitKills) failureLines.push(kill.text);
    for (const unit of units) if (unit.exit !== 0 && !unitExitSignalV1(unit.exit)) failureLines.push(`[${unit.pass}] unit ${unit.package}@${unit.crate} (${unit.crateTypes.join(",")}) exited with ${unit.exit}`);
    for (const { pass, lines } of errorCaptures) for (const line of lines) failureLines.push(`[${pass}] ${line}`);
    for (const line of failureLines.filter((row) => !echoed.has(row)).slice(0, policy.failureLinesTotal)) log(line);
    log(`[native-build] ${units.length} unit(s), ${new Set(staged).size} component(s) staged, ${stages.length} stage run(s), stage cache ${cached.hits} local / ${cached.fleetHits} fleet hit(s) / ${cached.misses} miss(es), provenance ${reads.files.size} file(s) ${(reads.bytes / 1024 ** 2).toFixed(0)} MiB, ${Math.max(failures.length, executionFailure ? 1 : 0)} failure(s) in ${((endedMs - startedMs) / 1000).toFixed(0)} s; report ${report}`);
    outcome = Object.freeze({ generation:Object.freeze(generation), report, staged:Object.freeze([...new Set(staged)]), failed:Object.freeze(failures), units:units.length, observations: Object.freeze([...observations].sort((a,b)=>a.pass.localeCompare(b.pass,"en"))),compilations:Object.freeze(compilations) });
    }catch(error){if(!executionFailure)throw error;}
  }
  if(!outcome)throw refuseNativeBuildV1("invalid","component-pass.actual-completed-native-driver-report-required");
  if (stallReason) throw Error(stallReason);
  if (ceilingBreaches.length) throw refuseNativeBuildV1("invalid","component-pass.native-build-refused-unit-s-above-the",{count:ceilingBreaches.length,ceilingBreaches:ceilingBreaches.join("\n")});
  if (failureEdit) { holdLaneForRestart(); throw failureEdit; }
  if (unitKills.some((kill) => kill.transient) && !signal.aborted) {
    holdLaneForRestart();
    throw new UnitKilledErrorV1(unitKills.filter((kill) => kill.transient));
  }
  const stageEdit = concurrentEditErrorOfV1(firstStageFailure?.error);
  if (stageEdit) { holdLaneForRestart(); throw stageEdit; }
  if (failures.length) {const original=Error([`Native build failed: ${failures.map((row) => `${row.package} (${row.pass})`).join(", ")}; report ${outcome.report}`, ...compilerDiagnostics.failure(policy.stderrTailLines), ...stderrTails.map((row) => `[${row.pass}] cargo stderr tail:\n${row.lines.join("\n")}`)].join("\n"),{cause:firstStageFailure?.error});if(passWardenCancel&&!signal.aborted&&!stopped&&!executionFailure&&!firstStageFailure&&!linkedComponents&&!staged.length&&componentPassReplayStagesV1(plan.passes[0]!.id,stages)){holdLaneForRestart();const error=new HostWardenCancelledErrorV1([passWardenCancel]);Object.defineProperty(error,"cause",{value:original});throw error;}if(firstStageFailure?.error instanceof HostWardenCancelledErrorV1&&!signal.aborted&&!stopped&&!executionFailure&&componentStageReplayV1(stages)){holdLaneForRestart();throw firstStageFailure.error;}if(componentPassTempfailOnlyV1(passTempfail,{cancelled:signal.aborted||stopped,driverFailed:!!executionFailure,stageFailed:!!firstStageFailure,jobFailed:failures.some(row=>row.pass==="job")})){holdLaneForRestart();return settledAdmissionContinuationV1(refuseNativeBuildV1("failed","component-pass.native-build-failed-only-on-compiler-admission-tempfail",{value:failures.map((row) => `${row.package} (${row.pass})`).join(", "),value2:outcome.report,value3:stderrTails.map((row) => `\n[${row.pass}] cargo stderr tail:\n${row.lines.join("\n")}`).join("")},{cause:cargoAdmissionTempfailEvidenceV1()}));}throw original;}
  const completedOutcome=outcome;return async()=>{
  let consumerFailed=false;
  try{inputContinuations.check();planContinuations.check();if(options.consume)await withIssuedResourceOperationV1(options.control,()=>options.consume!(completedOutcome,options.control));for(const scope of compilationScopes)scope.accepting=false;for(const scope of compilationScopes){while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(scope.failures.length)throw scope.failures[0];await scope.view.recheck();}return completedOutcome;}
  catch(error){consumerFailed=true;throw error;}
  finally{for(const scope of compilationScopes)scope.accepting=false;for(const scope of compilationScopes){while(scope.pending.size)await Promise.allSettled([...scope.pending]);scope.live=false;}let cleanupFailed=false,cleanupFailure:unknown;try{await inputContinuations.close();}catch(error){cleanupFailed=true;cleanupFailure=error;}if(options.retainCompilationBytes!==undefined)try{rmSync(join(generation.root,"q"),{recursive:true,force:true});}catch(error){if(!cleanupFailed){cleanupFailed=true;cleanupFailure=error;}}if (generation.kind === "fresh") for (const directory of [generation.target, generation.build])try{rmSync(directory,{recursive:true,force:true});}catch(error){if(!cleanupFailed){cleanupFailed=true;cleanupFailure=error;}}if(!consumerFailed&&cleanupFailed)throw cleanupFailure;}
  };
  };
  const jobsById = new Map(jobs.map(job => [job.id, job]));
  const orderedJobs = jobOrder.map(id => jobsById.get(id)!);
  const stagePrerequisites = plan.stageAfter ?? {};
  const passJobs = nativeBuildPassPrerequisitesV1(orderedJobs, stagePrerequisites);
  const jobCompletion = (job: NativeBuildJobV1) => completion(`job:${job.id}`).promise;
  for (const job of orderedJobs) void jobCompletion(job).catch(error => {
    const name = `job:${job.id}`;
    if (!failures.some(row => row.pass === "job" && row.package === name)) return;
    const describeOnly = stagePrerequisites.describe?.includes(name)
      && !Object.entries(stagePrerequisites).some(([stage, prerequisites]) => stage !== "describe" && prerequisites.includes(name))
      && !orderedJobs.some(successor => successor.after.includes(name));
    if (!stopped && partialProvenance && guestIssued && describeOnly && !passJobs.includes(job)) {
      describeDrain ??= { error };
      log(`[native-build] ${name} failed; draining issued guest Cargo before retiring dependent stages`);
      return;
    }
    stop(new AggregateError([error], `Native build job failed (remaining jobs cancelled): ${name}: ${error instanceof Error ? error.message : String(error)}`));
  });
  try {
    for (const job of orderedJobs) runJob(job);
    await Promise.all(passJobs.map(jobCompletion));
    check();
    const requests = nativeBuildPassInputRequestsV1(plan, { cwd: options.cwd, build: generation.build, target: generation.target, environment: inputEnvironment, control: options.control });
    const withPassInputs = options.withPassInputs, first = requests[0];
    if (!first) throw refuseNativeBuildV1("invalid","component-pass.actual-declared-pass-input-required");
    let completed: undefined | (() => Promise<NativeBuildOutcomeV1|SettledAdmissionWaitV1>);
    await planContinuations.start(
      consume => withCargoCompilerInputsV1(first, withPassInputs ? (request, consume) => withPassInputs(requests, control => consume(Object.freeze({ ...request, control }))) : undefined, consume),
      async actual => { completed = await withNestedInputOwnersRetiredV1(inputContinuations, () => executePasses(actual.control)); },
    );
    if (!completed) throw refuseNativeBuildV1("invalid","component-pass.actual-completed-compiler-continuation-required");
    if (readSettledAdmissionWaitV1(completed)!==undefined || (!options.consume && options.retainCompilationBytes === undefined)) {
      await inputContinuations.close();
      await planContinuations.close();
    }
    return completed;
  } catch (error) {
    stop(error);
    rejectUnissuedCompletions(stopReason);
    await disposeDriver().catch(failure => {if(stopReason instanceof HostWardenCancelledErrorV1)throw new AggregateError([stopReason,failure],"Native compiler cancellation and shutdown failed");log(`[native-build] shutdown: ${failure instanceof Error ? failure.message : String(failure)}`);});
    throw stopReason;
  }
  }));
  } catch(error){primaryFailed=true;primaryError=error;if(!(error instanceof ResourceLoanDeadlineExhaustedV1||stopped&&signal.aborted&&Object.is(error,signal.reason)))throw error;stop(ended(error));throw stopReason;}finally {let cleanupFailed=false,cleanupFailure:unknown;for(const lease of buildLeases.reverse())try{lease.release();}catch(error){if(primaryError instanceof HostWardenCancelledErrorV1&&!cleanupFailed){cleanupFailed=true;cleanupFailure=error;}}for(const scope of compilationScopes)scope.accepting=false;for(const scope of compilationScopes){while(scope.pending.size)await Promise.allSettled([...scope.pending]);scope.live=false;}try{await dispose?.();}catch(error){if(!cleanupFailed&&nativeBuildCleanupFailureV1(primaryFailed,primaryError,[error]).failed){cleanupFailed=true;cleanupFailure=error;}}try{await inputContinuations.close();}catch(error){if(!cleanupFailed&&nativeBuildCleanupFailureV1(primaryFailed,primaryError,[error]).failed){cleanupFailed=true;cleanupFailure=error;}}try{if(options.retainCompilationBytes!==undefined)rmSync(join(generation.root,"q"),{recursive:true,force:true});}catch(error){if(!cleanupFailed&&nativeBuildCleanupFailureV1(primaryFailed,primaryError,[error]).failed){cleanupFailed=true;cleanupFailure=error;}}try{await planContinuations.close();}catch(error){if(!cleanupFailed&&nativeBuildCleanupFailureV1(primaryFailed,primaryError,[error]).failed){cleanupFailed=true;cleanupFailure=error;}}finally{if(deadline)clearTimeout(deadline);signal.removeEventListener("abort",abortStop);}if(generation.kind==="warm"&&!cleanupFailed)endRunV1(generation.root);if(cleanupFailed&&(primaryError instanceof HostWardenCancelledErrorV1||primaryError instanceof NativeBuildReserveShortfallV1))throw new AggregateError([primaryError,cleanupFailure],"Native compiler failure and cleanup failed");if(!primaryFailed&&cleanupFailed)throw cleanupFailure; }
 });
 if(isSettledAdmissionWaitV1(completion))throw readSettledAdmissionWaitV1(completion);
 return completion;
}

/** 🧮️ Counts completed compiler reports without counting restored broker records. */
export function nativeBuildCompletedCompilationsV1(units: readonly Readonly<{ cache?: unknown }>[]): number {
  return units.filter((unit) => unit.cache === undefined).length;
}

/** 🧮️ Caps the component CPU lease to the same explicit limit as its jobserver. */
export function componentCapacityDecisionV1(hostDecision: CompileUnitsDecisionV1, environment: Readonly<Record<string, string | undefined>>): CompileUnitsDecisionV1 {
  const preferred = localCargoJobserverTokensV1(hostDecision.preferred, environment);
  return Object.freeze({ ...hostDecision, preferred, minimum: Math.min(hostDecision.minimum, preferred) });
}
