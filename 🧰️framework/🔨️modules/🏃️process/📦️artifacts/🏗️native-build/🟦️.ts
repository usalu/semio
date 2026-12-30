import {cargoProvenanceAncestorRootsV1} from "./🧾️receipt/🧭️ancestor/🟦️.ts";
import {cargoSelectedWorkspaceLockV1,requireAdmittedCargoSelectionV1,type AdmittedCargoSelectionV1} from "./📥️source/🎟️admission/🟦️.ts";
import {machOSignatureDefectV1} from "./🔏️signature/🟦️.ts";
import type {CargoCompilationGraphV1,CargoCompilationUnitV1} from "./🕸️units/🟦️.ts";
import {recheckCargoGraphFailureV1} from "./🕸️units/📥️capture/🔁️recheck/🟦️.ts";
import{createPhaseLedgerV1,phaseLedgerV1,phaseLedgerFileSinkV1,phaseLedgerTaskV1,phaseTableLinesV1,withPhaseLedgerV1,readCargoTimingsV1,cargoTimingsLinesV1,readUnitEventsV1,unitEventRowsV1}from"./🧮️phase-ledger/🟦️.ts";
import {cargoMaximumPathCharactersV1,requireCargoSelectedPathEnvelopeV1,requireCargoSelectedPathEnvelopeControlledV1} from "./📏️path-envelope/🟦️.ts";
import {localCargoJobserverTokensV1} from "./🎰️jobserver/🟦️.ts";
import {withArtifactCompilerAdmissionV1} from "./🎟️admission/🏗️artifact/🟦️.ts";
import {cargoAdmissionTempfailEvidenceV1,failureLineV1,type CargoAdmissionTempfailEvidenceV1} from "./🎟️admission/🔁️tempfail/🟦️.ts";
import {processPidExistsV1} from "../../🔖️identity/🟦️.ts";
import type {ResourceLeaseControl} from "../../🔒️leases/🟦️.ts";
import {captureCargoArtifactPlanFactsV1,cargoArtifactAuthoredPlanV1,cargoArtifactPlanIdentityV1,cargoArtifactPlanDifferenceV1,cargoArtifactPlanningDifferenceV1,cargoSourceDigestMismatchV1,type CargoArtifactAuthoredPlanV1,type CargoArtifactPlanFactsV1} from "./📋️plan/🟦️.ts";
import {cargoCleanupSupersedesV1,cargoWardenCancelsV1,retryCargoArtifactAttemptV1} from "./🧯️warden-retry/🟦️.ts";
import {HostWardenCancelledErrorV1,readHostWardenCancelsSinceV1} from "../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {CargoSourceAttemptV1,CargoSourceWitnessV1} from "./🧾️receipt/📎️source-witness/🟦️.ts";
import {captureAdmittedCargoSourcesV1,deferCargoSourceDriftV1} from "./📥️source/📎️retained/🟦️.ts";
import {CargoCompilationSnapshotPoolV1,type CargoCompilationRetentionContextV1,type PendingCargoCompilationSnapshotV1,type CompletedCargoCompilationViewV1} from "./🧾️receipt/📦️retention/📥️snapshot/🟦️.ts";
import { closeCargoPlanningV1, ensureCargoLockCurrentV1, requireCargoClosedPlanningV1, type CargoClosedPlanningV1 } from "../../🦀️cargo-workspace/🟦️.ts";
import {cargoLockRootsV1,cargoRecipeInputsV1} from "../../🦀️cargo-workspace/🔒️lock/📐️closure/🟦️.ts";
import {cargoResolverLockArgumentsV1,cargoResolverLockPathV1,cargoResolverLockViewV1,recheckCargoResolverLockV1,withCargoResolverLockV1,type CargoResolverLockV1} from "./🎯️recipe/🔒️resolver-lock/🟦️.ts";
import {completedCargoClosureRosterV1,completedCargoOutputClaimsV1,type CompletedCargoOriginV1} from "./🧾️receipt/📦️retention/📋️inventory/🟦️.ts";
import{withCargoArtifactPlanInputsV1,type CargoCompilerInputsPortV1}from"./📥️inputs/🟦️.ts";
import {withIssuedResourceOperationV1,requireIssuedResourceControlV1,requireIssuedResourceControlRefinementV1} from "../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {observePhysicalFileV1,readPhysicalFileV1} from "../../../📁️filesystem/🧾️observation/🟦️.ts";
import {withArtifactDescriptorSlotV1} from "../📤️publication/📥️sources/🟦️.ts";
import captureSourceSchemaDocument from "../📤️publication/📥️sources/🧬️schema/🔣️.json" with {type:"json"};
import { runToolSyncV1 } from "../../📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { progressDeadlinePolicyV1 } from "../../⏱️budget/🟦️.ts";
import artifactPolicySchemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};
import resourceReadSchemaDocument from "./📥️resources/🧬️schema/🔣️.json" with {type:"json"};
import unitEvidenceSchemaDocument from "./🧬️schema/🧾️unit-evidence/🔣️.json" with {type:"json"};
const captureSourceSchema=structuredClone(captureSourceSchemaDocument);
import {readCompletedCargoCaptureMetadataV1} from "./📥️capture/📋️contract/🟦️.ts";
import {publishedCargoArtifactDirectoryV1} from "./📤️published/🟦️.ts";
import { withCompilerCapacityScopeV1, compileUnitsForHostV1, describeCompileUnitsV1, compilerAdmissionBudgetV1, requestedCompilerAdmissionControlV1, renewableCompilerAdmissionControlV1, type CompilerAdmissionControl } from "../../🏗️build/🎟️capacity/🟦️.ts";
import {announcedSnapshotRebaseV1} from "./🔀️snapshot-rebase/🟦️.ts";
import { checkResourceLeaseControl, watchResourceLeaseControlDeadlineV1, requireMaterializedPathV1 } from "../../🔒️leases/🟦️.ts";
import {requireCargoCompilerOutputPathsV1} from "./📏️paths/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { stageVerifiedArtifactsV1 } from "../📤️publication/🟦️.ts";
import { terminateOwnedChildTree } from "../../🪓️termination/🟦️.ts";
import { captureOwnedCommandV1, nativeProgressLanguagesV1, startNativeProgress } from "../../🎛️owned-execution/🟦️.ts";
import { cargoCompilerRecordDiagnosticV1, cargoProvenanceConsoleSinkV1, createReleaseCompilerProgressV1, nativeBuildDiagnosticLinesV1, type CargoCompilerRecordOutputV1 } from "./📣️diagnostics/🟦️.ts";
import {acquireCargoTargetRecipeV1,cargoTargetRecipeEnvironmentV1,type CargoTargetRecipeV1,type CargoTargetRecipeLeaseV1} from "./🎯️recipe/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "./💾️storage/🟦️.ts";
import {captureCargoCompilationGraphV1,actualCargoCompilerPlanningPortV1,type CargoCompilerPlanningPortV1} from "./🕸️units/📥️capture/🟦️.ts";
import {rustSourceFileCeilingV1} from "./📥️source/🟦️.ts";
import {admitCargoSourceBoundariesV1,actualCargoSourceAdmissionPortV1,type CargoSourceBoundaryPolicyV1,type CargoSourceAdmissionPortV1,type CargoSourceAdmissionMemoV1,type DeferredCargoSourcesV1} from "./📥️source/🎟️admission/🟦️.ts";
import {verifyCargoGeneratedSourcesV1} from "./📥️source/🏭️generated-owner/🦀️compiler/🟦️.ts";
import {publishCargoArtifactCancellationV1} from "./📣️diagnostics/🛑️cancellation/🟦️.ts";
import {selectedLiveCargoWorkspaceLockV1,announcedLiveCargoSourceV1,failedLiveCargoSourceV1,recordFailedCargoPackageV1,liveCargoOriginDriftV1,liveCargoOriginMismatchV1,publishCargoSourceDriftV1,watchCargoSourceDriftV1,type CargoAdmittedSourceV1,type CargoSourceDriftV1} from "./📥️source/👁️drift/🟦️.ts";
import {requireNativeStoragePathV1} from "./💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { checkoutSnapshotProtocolV1,checkoutSnapshotProvesV1,requireCheckoutSnapshotRootV1 } from "../../🏗️build/📸️checkout-snapshot/🟦️.ts";
import { constants, chmodSync, closeSync, copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, readdirSync, readlinkSync, rmSync, unlinkSync, writeFileSync, writeSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep, isAbsolute, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn, spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { homedir } from "node:os";
import { createInterface } from "node:readline";
import {copyFile,lstat,mkdir,open,rename,rm,type FileHandle} from "node:fs/promises";
import type { FileObservationControlV1 } from "../../../📁️filesystem/🧾️observation/🟦️.ts";
import {CURRENT_PHYSICAL_CONCURRENCY_V1,CurrentPhysicalFilesV1,CurrentPhysicalOwnerV1,mapBoundedV1,type CurrentPhysicalEntryV1,type CurrentPhysicalPortV1} from "../../../📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {ConcurrentEditErrorV1,concurrentEditErrorOfV1,concurrentEditV1,retryOnConcurrentEditV1,type ChurnOptionsV1} from "../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {
  CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1,
  CargoProvenanceStreamV1,
  cargoCompilerDepInfoV1,
  cargoDepInfoChecksumsV1,
  authoredCargoSourceV1,
  cargoDepInfoSourcesV1,
  cargoLiveRecordSourcesV1,
  cargoProvenancePhysicalControlV1,
  continueCargoProvenancePhysicalControlV1,
  cargoProvenanceProgressSinkV1,
  decodeCargoProvenanceV1,
  type CargoArtifactObservationV1,
  type CargoBuildResourcesV1,
  type CargoCompilerResourcesV1,
  cargoCompilerIdentityV1,
  type CargoDepInfoV1,
  type CargoInputObservationV1,
  type CargoInvocationInputV1,
  type CargoProvenanceSinkV1,
  type CargoProvenanceV1,
  type CargoResourceWitnessV1,
  type CargoUnitObservationV1,
  cargoDepInfoResolvedChecksumsV1,
  type CargoDepInfoChecksumV1,
} from "./🧾️receipt/🟦️.ts";

export { cargoDepInfoChecksumsV1, cargoDepInfoSourcesV1, cargoProvenancePhysicalControlV1, cargoProvenanceProgressSinkV1 } from "./🧾️receipt/🟦️.ts";

import { sealMacExecutableV1 } from "./💾️storage/🔌️backends/🍎️mounted-image/✍️sealing/🟦️.ts";
import { buildModePolicy, type BuildMode } from "../../🏗️build/🎚️mode/🟦️.ts";
import { cargoRequestedProfileV1 } from "./🔒️lease/🟦️.ts";
import { recordDepInfoUsedV1 } from "../../🏗️build/📋️used-record/🟦️.ts";


/** ✍️ Re-signs a native executable on macOS, ad-hoc, and does nothing anywhere else.
 *
 * A Mach-O binary carries its code signature inside the file, and the kernel validates it against
 * the bytes on disk. A copied or rewritten executable whose signature no longer matches is not
 * rejected with a message — it is `SIGKILL`ed without one. Signing every distribution copy ad-hoc
 * (`--sign -`) is what keeps that from happening. This is *not* Developer ID signing or
 * notarization: a binary signed this way still trips Gatekeeper when it arrives from the internet
 * on someone else's Mac, which needs a signing identity this repository does not have. */
export function signExecutableForDistribution(binary: string): void {
  sealMacExecutableV1(binary);
}

/** 📥️ Places an executable at `destination`: remove, copy, then sign — never an overwrite in place.
 *
 * Writing over a running or previously-signed Mach-O binary is the exact shape that produces a
 * silent `SIGKILL` on the next launch, so the old inode is unlinked first and the fresh copy is
 * signed afterwards. */
export function installExecutable(source: string, destination: string): void {
  mkdirSync(dirname(destination), { recursive: true });
  rmSync(destination, { force: true });
  copyFileSync(source, destination);
  chmodSync(destination, lstatSync(source).mode & 0o777);
  signExecutableForDistribution(destination);
}

/** 🚚️ Packages one already-built native executable as a versioned, checksummed local tarball.
 *
 * This is the last mile a release build was missing: a compiled binary sitting in a project's
 * `dist/` is not something an operator can be handed. It produces
 * `<output>/<name>-<version>-<platform>-<arch>.tar.gz` plus a `.sha256` next to it, and **uploads
 * nothing anywhere** — where the artifact goes afterwards is a deployment decision this repository
 * does not take. Returns the tarball path. */
export function packageNativeRelease(options: { readonly binary: string; readonly name: string; readonly version: string; readonly output: string; readonly platform?: string; readonly arch?: string; readonly files?: readonly { readonly source: string; readonly name: string }[] }): string {
  const platform = options.platform ?? process.platform;
  const arch = options.arch ?? process.arch;
  if (!lstatSync(options.binary).isFile()) throw new Error(`no release binary at ${options.binary}`);
  mkdirSync(options.output, { recursive: true });
  const filename = `${options.name}-${options.version}-${platform}-${arch}.tar.gz`;
  const tarball = join(options.output, filename);
  const payload = mkdtempSync(join(options.output, "payload-"));
  try {
    const root = join(payload, `${options.name}-${options.version}`);
    installExecutable(options.binary, join(root, `${options.name}${platform === "win32" ? ".exe" : ""}`));
    for (const file of options.files ?? []) {
      if (basename(file.name) !== file.name || file.name.includes("\\") || file.name === "." || file.name === "..") throw new Error(`invalid release file name ${file.name}`);
      copyFileSync(file.source, join(root, file.name), constants.COPYFILE_EXCL);
    }
    rmSync(tarball, { force: true });
    const archived = runToolSyncV1("tar", ["-czf", tarball, "-C", payload, `${options.name}-${options.version}`], { stdio: ["ignore", "inherit", "inherit"] });
    if (archived.status !== 0) throw new Error(`tar refused ${tarball} (status ${archived.status ?? "unknown"})`);
  } finally {
    rmSync(payload, { recursive: true, force: true });
  }
  const digest = createHash("sha256").update(readFileSync(tarball)).digest("hex");
  writeFileSync(`${tarball}.sha256`, `${digest}  ${filename}\n`);
  console.log(`[publish] ${tarball}\n[publish] sha256 ${digest}`);
  return tarball;
}

/** 🪢️ The process a Cargo build belongs to, by pid. A launcher that builds on someone's behalf (the
 * MCP gateway staging its own binary inside a client's `initialize`) names itself here, and the build
 * stops the moment that owner is gone — killed by its client, timed out by a gate — instead of
 * outliving it as an orphan that holds the shared build-dir locks. */
export const CARGO_BUILD_OWNER_PID_ENV = "SEMIO_BUILD_OWNER_PID";

/** 🔨️ Whether the owner named by {@link CARGO_BUILD_OWNER_PID_ENV} is still alive; `true` when none is named. */
export function cargoBuildOwnerAliveV1(env: Readonly<Record<string,string|undefined>> = process.env): boolean {
  const owner = Number(env[CARGO_BUILD_OWNER_PID_ENV] ?? "");
  if (!Number.isSafeInteger(owner) || owner <= 0) return true;
  return processPidExistsV1(owner);
}

/** 🧬️ Schema id of the sources record a staged Cargo executable can carry: every source file Cargo
 * compiled it from (its own dep-info) and when the build that produced it started. */
export const CARGO_BINARY_SOURCES_SCHEMA_V1 = "semio.cargo.binary-sources/v1";

/** 📹️ One staged executable's sources record. */
export interface CargoBinarySourcesV1 {
  readonly schema: typeof CARGO_BINARY_SOURCES_SCHEMA_V1;
  readonly builtAtMs: number;
  readonly sources: readonly string[];
}

/** 📖️ Reads a sources record, answering `null` for anything that is not exactly one. */
export function parseCargoBinarySourcesV1(text: string): CargoBinarySourcesV1 | null {
  try {
    const value = JSON.parse(text) as { schema?: unknown; builtAtMs?: unknown; sources?: unknown };
    if (value.schema !== CARGO_BINARY_SOURCES_SCHEMA_V1 || typeof value.builtAtMs !== "number" || !Number.isFinite(value.builtAtMs) || !Array.isArray(value.sources) || value.sources.length === 0 || !value.sources.every((source) => typeof source === "string" && source.length > 0)) return null;
    return { schema: CARGO_BINARY_SOURCES_SCHEMA_V1, builtAtMs: value.builtAtMs, sources: value.sources as string[] };
  } catch {
    return null;
  }
}

/** 🕰️ Whether a staged executable is still what its sources build: every source it was compiled from
 * still exists and none was modified after its build started — Cargo's own freshness rule, over the
 * whole dependency closure rather than one crate. `modifiedAtMs` answers `null` for a missing file. A
 * touched but unchanged file reads as `changed`, which costs a no-op Cargo build and never serves a
 * stale binary. */
export function cargoBinarySourcesFreshnessV1(record: CargoBinarySourcesV1, modifiedAtMs: (path: string) => number | null): { readonly fresh: boolean; readonly changed: string | null } {
  for (const source of record.sources) {
    const modified = modifiedAtMs(source);
    if (modified === null || modified > record.builtAtMs) return { fresh: false, changed: source };
  }
  return { fresh: true, changed: null };
}

/** 🏗️ Supplies exact caller-owned compiler storage and execution limits. */
export type CargoArtifactBuildPolicyV1 = Readonly<{ version: 1; mode: BuildMode; compilerConfiguration?: string; cwd: string; buildDirectory: string; leaseDirectory: string; captureDirectory: string; budgetMs: number }>;
const artifactPolicySchema = structuredClone(artifactPolicySchemaDocument);
function admitArtifactPolicy(value: unknown): CargoArtifactBuildPolicyV1 {
  const errors = validateJsonSchemaSubset(artifactPolicySchema, value);
  if (errors.length) throw Error(`Invalid Cargo artifact policy: ${errors.join("; ")}`);
  return value as CargoArtifactBuildPolicyV1;
}
/** 📜️ Admits only an explicit compiler policy for the selected source owner. */
export function readCargoArtifactBuildPolicyV1(environment: Readonly<Record<string,string|undefined>>, cwd: string): CargoArtifactBuildPolicyV1 {
  if (!environment.SEMIO_CARGO_ARTIFACT_POLICY) throw Error("Explicit Cargo artifact policy required");
  const policy = admitArtifactPolicy(JSON.parse(environment.SEMIO_CARGO_ARTIFACT_POLICY));
  if (resolve(policy.cwd) !== resolve(cwd)) throw Error("Cargo artifact policy belongs to a different owner");
  return policy;
}

/** ⚙️ Includes an owned Cargo configuration before compiler argument forwarding. */
export function cargoConfigurationArgumentsV1(args:readonly string[],configuration:string|undefined,buildDirectory:string):string[]{
 if(!isAbsolute(buildDirectory)||buildDirectory.includes("\0"))throw Error("Compiler build storage must be an absolute path");
 if(configuration!==undefined&&(!isAbsolute(configuration)||configuration.includes("\0")))throw Error("Compiler configuration must be an absolute path");
 const delimiter=args.indexOf("--"),head=delimiter<0?args:args.slice(0,delimiter),tail=delimiter<0?[]:args.slice(delimiter),selected:string[]=[],writer=`build.build-dir=${JSON.stringify(buildDirectory)}`;
 for(let index=0;index<head.length;index++){const arg=head[index]!;if(arg==="--config"||arg.startsWith("--config=")){const value=arg==="--config"?head[index+1]:arg.slice(9);if(!value)throw Error("Actual compiler configuration selector required");if(value===configuration||value?.startsWith("build.build-dir=")){if(value!==configuration&&value!==writer)throw Error("Exact compiler writer configuration required");if(arg==="--config")index++;continue;}}selected.push(arg);}
 return [...selected,...(configuration===undefined?[]:["--config",configuration]),"--config",writer,...tail];
}

/** 🎚️ Declares the exact selected artifact profile and owned compiler configuration. */
export function cargoArtifactArgumentsV1(args:readonly string[],policy:Pick<CargoArtifactBuildPolicyV1,"mode"|"compilerConfiguration"|"buildDirectory">):string[]{
 const selectedProfile=cargoRequestedProfileV1(args),expected=buildModePolicy(policy.mode);
 if(selectedProfile&&selectedProfile!==expected.cargoProfile)throw Error("Cargo profile conflicts with selected build mode");
 let selected=[...args];if(!selectedProfile){const delimiter=args.indexOf("--");selected=delimiter<0?[...args,"--profile",expected.cargoProfile]:[...args.slice(0,delimiter),"--profile",expected.cargoProfile,...args.slice(delimiter)];}
 return cargoConfigurationArgumentsV1(selected,policy.compilerConfiguration,policy.buildDirectory);
}

/** 📏️ Refuses the owned crate's longest known Cargo intermediate suffix before compiler writes. */
export function requireCargoCompilerPathEnvelopeV1(manifest:string,args:readonly string[],policy:Pick<CargoArtifactBuildPolicyV1,"buildDirectory"|"mode">):void{
 const authored=runtimeParseTomlV1(readFileSync(manifest,"utf8")) as {package?:{name?:string};lib?:{name?:string};bin?:{name?:string}[]},name=authored.package?.name;if(!name)throw Error("Bounded Cargo capture requires one declared package");
 const profile=cargoRequestedProfileV1(args)??buildModePolicy(policy.mode).cargoProfile,targets=[authored.lib?.name??name.replaceAll("-","_"),...(authored.bin??[]).flatMap(row=>row.name?[row.name]:[])],delimiter=args.indexOf("--"),head=delimiter<0?args:args.slice(0,delimiter);let target:string|undefined;
 for(let index=0;index<head.length;index++){const argument=head[index]!;if(argument==="--target")target=head[++index];else if(argument.startsWith("--target="))target=argument.slice(9);}
 const targetDirectory=target?(isAbsolute(target)?basename(target).replace(/\.json$/u,""):target):"";
 requireCargoCompilerOutputPathsV1(policy.buildDirectory,targets.map(crateName=>({packageName:name,crateName,profile,platform:targetDirectory||null})));
}

/** 📦️ Captures Cargo's declared deliverables, including link dependencies, without copying compiler state.
 * `sourcesRecord` names a {@link CargoBinarySourcesV1} file staged beside the selected executable, in
 * the same atomic publication, so a consumer can tell a stale executable from a fresh one without
 * running Cargo. `stagedRecords` maps plain file names to caller-authored texts staged the same way (for example a host-guest contract identity). Cargo's stderr is piped and forwarded, never inherited: Bun marks its own stderr
 * `O_NONBLOCK` once written, an inherited pipe shares that flag, and a Cargo burst (replayed warnings
 * of fresh units) then fails with `EAGAIN` as soon as a slow reader lets the 64 KiB pipe fill — the
 * build dies with its diagnostics cut mid-line (ticket 26/09/23 W4, `wp-w4/w4-nonblock-probe.ts`). */
import observationOutputSchema from "./📦️observation/🧬️schema/🔣️.json" with {type:"json"};
import { runtimeParseTomlV1 } from "../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {cargoJobserverInheritedV1,openCargoJobPoolV1} from "./🌱️growth/🟦️.ts";
import { refuseNativeBuildV1 } from "./📖️texts/🟦️.ts";
import {cargoCompilerDiskFullEvidenceV1,type CargoCompilerDiskFullEvidenceV1} from "./🎟️admission/💽️disk-full/🟦️.ts";
import {isDiskFullV1} from "../../🆓️free-space/💽️disk-full/🟦️.ts";
export type CargoObservationOutputV1=Readonly<{version:1;directory:string}>;

/** 🔁️ Keeps the first issued observation and asks its owner for a fresh destination on every later capture. */
export function cargoObservationAttemptsV1(initial:CargoObservationOutputV1,renew?:()=>CargoObservationOutputV1):()=>CargoObservationOutputV1{let first=true;return()=>{if(first){first=false;return initial;}return renew?renew():initial;};}
/** 🖨️ Admits a fresh immutable compiler observation under its explicit storage owner. */
export function cargoObservationOutputV1(value:unknown,buildDirectory:string):string{
 if(validateJsonSchemaSubset(observationOutputSchema,value).length)throw Error("Complete compiler observation output required");
 const directory=resolve((value as CargoObservationOutputV1).directory),owner=join(resolve(buildDirectory),"semio-cargo-observations");
 requireMaterializedPathV1(directory);
 if(!directory.startsWith(owner+sep)||existsSync(directory))throw Error("Compiler observation output must be fresh and belong to its compiler store");
 return directory;
}

export type CargoArtifactBuildOptionsV1 = { readonly onAuthoredPlan?:(plan:CargoArtifactAuthoredPlanV1)=>void; readonly registerRecipeTarget?:(target:string)=>boolean; readonly scheduler?:string; readonly ledgerWorkspace?:string; readonly withCargoInputs?:CargoCompilerInputsPortV1; readonly consume:(capture:CapturedCargoArtifactsV1)=>Promise<void>;readonly maximumObservationBytes:number;readonly retainCompilationBytes?:number;readonly retainConsumedSources?:boolean;readonly pinWorkspaceLock?:true;readonly purpose?:"authored-inspect";readonly liveSourceOrigin?:Readonly<{workspace:string;control:ResourceLeaseControl}>;readonly control: CompilerAdmissionControl; readonly storage:NativeStorageReservationV1; readonly sourceBoundary:CargoSourceBoundaryPolicyV1; readonly planningPort?:CargoCompilerPlanningPortV1; readonly sourcePort?:CargoSourceAdmissionPortV1; readonly sourceMemo?:CargoSourceAdmissionMemoV1; readonly observationOutput?: CargoObservationOutputV1; readonly renewObservationOutput?:()=>CargoObservationOutputV1; readonly command?: "build" | "rustc"; readonly deliverables?: readonly string[]; readonly output?: string; readonly diagnostic?:(line:string)=>void; readonly compilerRecordOutput?:CargoCompilerRecordOutputV1; readonly sourcesRecord?: string; readonly stagedRecords?: Readonly<Record<string,string>>; readonly validate?: (files: ReadonlyMap<string, string>) => void | Promise<void>; readonly environment?: Readonly<Record<string,string|undefined>>; readonly commandPort?: Readonly<{ command: string; args: readonly string[]; compilerIdentity:string; toolchainIdentity:string }>; readonly provenance?: (receiptPath: string) => void };


/** 📣️ Sends artifact observations through the caller-owned diagnostic lane. */
function writeCargoArtifactDiagnosticV1(options:Pick<CargoArtifactBuildOptionsV1,"diagnostic">,line:string):void{
 if(options.diagnostic)options.diagnostic(line);else process.stdout.write(line+"\n");
}

declare const capturedCargoBrand:unique symbol;
export type CapturedCargoArtifactsV1=Readonly<{readonly[capturedCargoBrand]:true}>;
declare const cargoLiveOriginBrand:unique symbol;
export type CargoLiveOriginProofV1=Readonly<{readonly[cargoLiveOriginBrand]:true}>;
type CargoLiveOriginScopeV1=Readonly<{source:string;origin:string;receiptSha256:string;control:ResourceLeaseControl;rows:ReturnType<typeof completedCargoClosureRosterV1>}>;
const cargoLiveOriginsV1=new WeakMap<CargoLiveOriginProofV1,CargoLiveOriginScopeV1>();

/** 🪞️ Rechecks an issued compiler-source proof at the live publication boundary. */
export async function recheckCargoLiveOriginV1(proof:CargoLiveOriginProofV1,control:ResourceLeaseControl,observationSha256:string):Promise<void>{
 const held=cargoLiveOriginsV1.get(proof);if(!held||held.receiptSha256!==observationSha256)throw Error("Actual compiler source-origin proof and receipt required");requireIssuedResourceControlRefinementV1(held.control,control);checkResourceLeaseControl(control);
 await requireCheckoutSnapshotRootV1(held.source,held.origin);
 const sourceRows=held.rows.flatMap(row=>{const tail=relative(held.source,row.path);return tail!==""&&!isAbsolute(tail)&&tail.split(sep)[0]!==".."?[{...row,tail}]:[];});
 const names=sourceRows.filter(row=>row.kind==="file").map(row=>[row.tail.split(sep).join("/"),row.sha256!] as const),proved=await checkoutSnapshotProvesV1(held.source,names);
 if(!names.length||proved.missing.length||proved.differing.length)throw Error("Actual compiler source closure differs from retained snapshot");
 const physical=new CurrentPhysicalOwnerV1(held.origin,cargoProvenancePhysicalControlV1({cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control),onProgress:()=>checkResourceLeaseControl(control)}));
 try{
  for(const row of sourceRows){checkResourceLeaseControl(control);const path=join(held.origin,row.tail);let stat:Awaited<ReturnType<typeof lstat>>|undefined;try{stat=await lstat(path);}catch(error){if(!["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
   const kind=stat===undefined?"absent":stat.isSymbolicLink()?"other":stat.isFile()?"file":stat.isDirectory()?"directory":"other";
   if(kind!==row.kind||(await physical.digest(path)??null)!==row.sha256)throw liveCargoOriginDriftV1(path,"Live compiler source differs from retained snapshot");
  }
  await physical.recheck();
 }catch(error){const edit=concurrentEditErrorOfV1(error);if(edit)throw liveCargoOriginDriftV1(edit.path,"Live compiler source changed during validation",edit.reason);throw error;}
}

function mintCargoLiveOriginV1(observation:CargoProvenanceV1,origin:CompletedCargoOriginV1,live:string,control:ResourceLeaseControl,receiptSha256:string):CargoLiveOriginProofV1{
 const inside=(root:string,path:string)=>{const tail=relative(root,path);return tail===""||!isAbsolute(tail)&&tail.split(sep)[0]!=="..";};
 const token=Object.freeze({}) as CargoLiveOriginProofV1,rows=completedCargoClosureRosterV1(observation,origin).filter(row=>!inside(origin.buildDirectory,row.path)&&!inside(origin.targetDirectory,row.path));cargoLiveOriginsV1.set(token,Object.freeze({source:origin.workspace,origin:live,control,rows,receiptSha256}));return token;
}
export interface CapturedCargoArtifactViewV1{readonly files:ReadonlyMap<string,string>;readonly owner:string;readonly observation:string;readonly observationSha256:string;readonly control:CompilerAdmissionControl;readonly liveOrigin?:CargoLiveOriginProofV1;recheck():Promise<void>}
type CargoCaptureScopeV1={compilation?:CompletedCargoCompilationViewV1;live:boolean;accepting:boolean;options:CargoArtifactBuildOptionsV1;view:CapturedCargoArtifactViewV1;pending:Set<Promise<unknown>>;failures:unknown[]};
const cargoCapturesV1=new WeakMap<CapturedCargoArtifactsV1,CargoCaptureScopeV1>();
/** 🦀️ Accepts only an actually issued completed capture and drains its task before producer cleanup. */
export function withCapturedCargoArtifactsTaskV1<T>(token:CapturedCargoArtifactsV1,body:(capture:CapturedCargoArtifactViewV1)=>Promise<T>):Promise<T>{
 const scope=cargoCapturesV1.get(token);if(!scope)throw Error("Actual completed Cargo capture required");const admitted=scope.live&&scope.accepting&&typeof body==="function"&&scope.pending.size<captureSourceSchema.properties.maximumPendingOperations.const;
 const task=withIssuedResourceOperationV1(scope.options.control,async()=>{await Promise.resolve();if(!admitted)throw Error("Live completed Cargo capture task required");await scope.view.recheck();const value=await body(Object.freeze({...scope.view,files:new Map(scope.view.files)}));await scope.view.recheck();return value;});if(admitted){scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);scope.failures.push(error);});}return task;
}
/** 🧵️ Borrows completed retained compiler evidence only through the genuine live Native capture. */
export function withCapturedCargoCompilationTaskV1<T>(token:CapturedCargoArtifactsV1,body:(view:CompletedCargoCompilationViewV1)=>Promise<T>):Promise<T>{
 return withCapturedCargoArtifactsTaskV1(token,async()=>{const scope=cargoCapturesV1.get(token),view=scope?.compilation;if(!scope||!view||typeof body!=="function")throw Error("Actual retained completed Native compilation required");await view.recheck();const value=await body(Object.freeze({...view,files:new Map(view.files)}));await view.recheck();return value;});
}
/** ✅️ Verifies the actual completed capture within its private retained consumer task. */
export function verifyCapturedCargoArtifactsV1(capture:CapturedCargoArtifactsV1):Promise<void>{return withCapturedCargoArtifactsTaskV1(capture,async view=>{checkResourceLeaseControl(view.control);const observation=decodeCargoProvenanceV1(view.observation);if(observation.status!==0||observation.cancelled)throw Error("Completed actual Cargo observation required");});}
async function withCompletedCargoArtifactCaptureV1(owner:string,files:ReadonlyMap<string,string>,origins:ReadonlyMap<string,string>,receipt:string,options:CargoArtifactBuildOptionsV1,compilation?:CompletedCargoCompilationViewV1,liveOrigin?:CargoLiveOriginProofV1):Promise<void>{
 const limits=captureSourceSchema.properties;requireIssuedResourceControlV1(options.control);requireNativeStorageReservationV1(options.storage,options.control);if(!files.size||files.size>limits.maximumFiles.const)throw Error("Finite completed Cargo file count required");
 const observe=(maximum:number)=>({maxBytes:maximum,maxWork:Math.ceil(maximum/limits.chunkBytes.const)+16,chunkBytes:limits.chunkBytes.const,cancelled:()=>options.control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(options.control)??Number.MAX_SAFE_INTEGER,onProgress:()=>checkResourceLeaseControl(options.control)}),facts=new Map<string,{path:string;sha256:string;byteLength:number}>(),identities=new Map<string,readonly bigint[]>(),stamp=(row:{dev:bigint;ino:bigint;size:bigint;mode:bigint;mtimeNs:bigint;ctimeNs:bigint})=>[row.dev,row.ino,row.size,row.mode,row.mtimeNs,row.ctimeNs]as const;let total=0;
 for(const[name,path]of files){requireNativeStoragePathV1(options.storage.backing.root,path);const defect=await machOSignatureDefectV1(path);if(defect)throw Error(`Cargo produced an executable macOS refuses to run (${name}): ${defect}`);const stat=await lstat(path,{bigint:true}),extent=Number(stat.size);if(!stat.isFile()||stat.isSymbolicLink()||stat.nlink!==1n||!Number.isSafeInteger(extent)||extent>limits.maximumBytes.const-total)throw Error("Finite original Cargo capture file required");total+=extent;identities.set(name,stamp(stat));facts.set(name,await withArtifactDescriptorSlotV1(()=>observePhysicalFileV1(path,observe(extent))));}
 requireNativeStoragePathV1(options.storage.backing.root,receipt);const observed=await withArtifactDescriptorSlotV1(()=>readPhysicalFileV1(receipt,observe(options.maximumObservationBytes)));let observation:string;try{observation=new TextDecoder("utf-8",{fatal:true}).decode(observed.bytes);const parsed=decodeCargoProvenanceV1(observation);if(parsed.status!==0||parsed.cancelled)throw Error("Actual completed Cargo observation required");for(const[name,fact]of facts){if(name===options.sourcesRecord)continue;const originals=[...origins].filter(([,key])=>key===name).map(([path])=>path),matches=parsed.units.flatMap(unit=>unit.artifacts.filter(artifact=>originals.includes(artifact.path)));if(matches.length!==1||matches[0]!.sha256!==fact.sha256)throw refuseNativeBuildV1("failed","native-build.captured-bytes-lack-one-exact-actual-compiler");}}finally{observed.bytes.fill(0);}
 const metadata={version:1,owner,files:[...facts].map(([name,fact])=>({name,bytes:fact.byteLength,sha256:fact.sha256})),observation:{bytes:observed.claim.byteLength,sha256:observed.claim.sha256}};readCompletedCargoCaptureMetadataV1(metadata,options.maximumObservationBytes);
 if(liveOrigin&&cargoLiveOriginsV1.get(liveOrigin)?.receiptSha256!==observed.claim.sha256)throw Error("Completed Cargo receipt differs from live source proof");
 const recheck=async()=>{checkResourceLeaseControl(options.control);await options.storage.recheck();for(const[name,fact]of facts){const stat=await lstat(fact.path,{bigint:true});if(!stat.isFile()||stat.isSymbolicLink()||stat.nlink!==1n||stamp(stat).some((value,index)=>value!==identities.get(name)![index]))throw Error("Completed Cargo capture identity changed");const current=await withArtifactDescriptorSlotV1(()=>observePhysicalFileV1(fact.path,observe(fact.byteLength)));if(current.sha256!==fact.sha256||current.byteLength!==fact.byteLength)throw Error("Completed Cargo capture changed");}},token=Object.freeze({})as CapturedCargoArtifactsV1,scope:CargoCaptureScopeV1={compilation,live:true,accepting:true,options,view:Object.freeze({owner,files:new Map(files),observation,observationSha256:observed.claim.sha256,control:options.control,...liveOrigin?{liveOrigin}:{},recheck}),pending:new Set(),failures:[]};cargoCapturesV1.set(token,scope);let primaryFailed=false,primaryFailure:unknown;
 try{try{await withIssuedResourceOperationV1(options.control,()=>options.consume(token));}catch(error){primaryFailed=true;primaryFailure=error;}scope.accepting=false;while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(primaryFailed)throw primaryFailure;if(scope.failures.length)throw scope.failures[0];await recheck();}finally{scope.accepting=false;scope.live=false;}
}

/** 🧭️ Verifies the planner's workspace against a fresh owned Cargo invocation. */
async function requireActualCargoWorkspaceV1(manifest:string,args:readonly string[],cwd:string,environment:Readonly<Record<string,string|undefined>>,control:CompilerAdmissionControl,expected:string):Promise<string>{
 const config:string[]=[];for(let index=0;index<args.length&&args[index]!=="--";index++){const value=args[index]!;if(value==="--config"||value==="-Z"){const next=args[++index];if(!next)throw Error("Complete Cargo workspace configuration required");config.push(value,next);}else if(value.startsWith("--config=")||value.startsWith("-Z"))config.push(value);}
 const output=await captureOwnedCommandV1("cargo",["locate-project","--workspace","--message-format","plain","--manifest-path",manifest,...config],cwd,{control,env:environment}),path=output.replace(/\r?\n$/u,"");
 if(!isAbsolute(path)||basename(path)!=="Cargo.toml"||resolve(dirname(path))!==resolve(expected))throw Error("Cargo planning workspace differs from actual selected workspace");
 return resolve(dirname(path));
}

/** 🧭️ Observes the original compiler recipe while leaving source freshness validation to every Cargo run. */
async function cargoArtifactTargetRecipeV1(manifest:string,args:readonly string[],policy:CargoArtifactBuildPolicyV1,options:CargoArtifactBuildOptionsV1,workspaceRoot:string|undefined,resolverLock?:CargoResolverLockV1):Promise<Readonly<{recipe:CargoTargetRecipeV1;recheck:()=>Promise<void>}>>{
 const control=options.control,environment=options.environment??process.env,port=options.commandPort,compilerIdentity=port?.compilerIdentity??await captureOwnedCommandV1("cargo",["--version","--verbose"],policy.cwd,{control,env:environment}),toolchainIdentity=port?.toolchainIdentity??await captureOwnedCommandV1("rustc",["--version","--verbose"],policy.cwd,{control,env:environment}),physical=new CurrentPhysicalOwnerV1(policy.cwd,cargoProvenancePhysicalControlV1({cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control),onProgress:cargoProvenanceProgressSinkV1(cargoProvenanceConsoleSinkV1("recipe",environment,line=>writeCargoArtifactDiagnosticV1(options,line)))})),paths=new Set<string>([manifest]);
 const ancestorInputs=["Cargo.toml",".cargo/config.toml",".cargo/config","rust-toolchain.toml","rust-toolchain"];
 if(!resolverLock){if(workspaceRoot)paths.add(join(workspaceRoot,"Cargo.lock"));else ancestorInputs.push("Cargo.lock");}
 if(policy.compilerConfiguration)paths.add(policy.compilerConfiguration);for(let root of[policy.cwd,dirname(manifest)])for(;;){for(const name of ancestorInputs)paths.add(join(root,name));const parent=dirname(root);if(parent===root||existsSync(join(root,checkoutSnapshotProtocolV1().receiptName)))break;root=parent;}const cargoHome=resolve(environment.CARGO_HOME??join(homedir(),".cargo"));for(const name of["config.toml","config"])paths.add(join(cargoHome,name));
 checkResourceLeaseControl(control);let manifestText:string|null=null;try{manifestText=readFileSync(manifest,"utf8");}catch{}
 const observed=await cargoRecipeInputsV1([...paths].sort(),cargoLockRootsV1(manifestText,args),physical,async()=>{await control.publish({resource:"cargo-target-recipe-inputs",mode:"exclusive",elapsedMs:0});await control.yieldContinuation();checkResourceLeaseControl(control);}),inputs=observed.inputs,declared=cargoTargetRecipeEnvironmentV1(environment);
 return{recipe:{version:1,cwd:policy.cwd,manifest,command:port?.command??"cargo",args:[...(port?.args??[]),options.command??"build","--locked","--manifest-path",manifest,...args],buildDirectory:policy.buildDirectory,compilerIdentity:compilerIdentity.trim(),toolchainIdentity:toolchainIdentity.trim(),inputs,environment:declared},async recheck(){await observed.recheck();if(resolverLock)await recheckCargoResolverLockV1(resolverLock,control);}};
}

/** 🔐️ Only this live compiler/input scope can execute or recheck its captured plan. */
export type CargoArtifactPlanV1=Readonly<{facts:CargoArtifactPlanFactsV1;identity:string;execution:Readonly<Pick<CargoTargetRecipeV1,"manifest"|"buildDirectory">>;recheck:()=>Promise<void>;produce:()=>Promise<void>}>;
export type {CargoArtifactAuthoredPlanV1} from "./📋️plan/🟦️.ts";

const authoredArtifactPlansV1=new WeakMap<CargoArtifactPlanV1,()=>Promise<CargoArtifactAuthoredPlanV1>>();

/** 🔎️ Observes completed authored admission only while the original artifact plan holds its inputs. */
export async function readCargoArtifactAuthoredPlanV1(plan:CargoArtifactPlanV1):Promise<CargoArtifactAuthoredPlanV1>{
 const read=authoredArtifactPlansV1.get(plan);
 if(!read)throw Error("Live owned Cargo artifact plan required");
 return read();
}

/** 🚦️ Retains exact recipe target and shared store custody through invocation capture and provenance under the original control; the input port's compiler writer is entered only around the compile itself, after the recipe lease and before publication. */
export async function buildCargoArtifacts(manifest:string,args:string[],policy:CargoArtifactBuildPolicyV1,options:CargoArtifactBuildOptionsV1):Promise<void>{return withCargoArtifactPlanV1(manifest,args,policy,options,plan=>plan.produce());}

const measureV1=<T>(phase:string,body:()=>Promise<T>):Promise<T>=>phaseLedgerV1().run(phase,body);
const cargoTimingsArgumentsV1=(command:string|undefined,environment:Readonly<Record<string,string|undefined>>):string[]=>(command===undefined||command==="build")&&environment.SEMIO_CARGO_TIMINGS!=="off"?["--timings"]:[];

/** 🧮️ Adds what the run itself says to the ledger: Cargo's own timing report of the run (start delay, front end, code generation, critical path, slow units) and the unit events of the lane (restores, lookups, compiles, publications, waits).
 * @see ./🧮️phase-ledger/🟦️.ts */
function recordCargoRunV1(targetDirectory:string,environment:Readonly<Record<string,string|undefined>>,startedMs:number):void{
 const ledger=phaseLedgerV1(),end=ledger.begin("ledger");
 try{
  const task=ledger.table().task,timings=readCargoTimingsV1(targetDirectory,startedMs-1000);
  if(timings){
   for(const line of cargoTimingsLinesV1(task,timings))process.stderr.write(line+"\n");
   for(const[phase,seconds,count]of[["cargo:start",timings.startSeconds,0],["cargo:frontend",timings.frontendSeconds,0],["cargo:codegen",timings.codegenSeconds,0],["cargo:unsplit",timings.unsplitSeconds,0],["cargo:critical",timings.criticalSeconds,timings.criticalUnits],["cargo:units",0,timings.units]]as const)ledger.add({phase,seconds,count,bytes:null,within:true});
   for(const unit of timings.slow)ledger.add({phase:"slow:"+unit.name.toLowerCase().replace(/[^a-z0-9:-]+/gu,"-").slice(0,50),seconds:unit.seconds,count:1,bytes:null,within:true});
  }
  const root=environment.SEMIO_UNIT_CACHE_ROOT;
  if(root)for(const row of unitEventRowsV1(readUnitEventsV1(root),environment.SEMIO_UNIT_CACHE_LANE??"d",startedMs,Date.now()))ledger.add(row);
 }catch{}finally{end();}
}

/** 📋️ Owns captured planning and bounded Source for exactly one received compiler operation, and prints the per-phase time ledger of the task at its end (stderr, and one file line per ledger for the front of the run).
 * @see ./🧮️phase-ledger/🟦️.ts */
export async function withCargoArtifactPlanV1<T>(manifest:string,args:string[],policy:CargoArtifactBuildPolicyV1,options:CargoArtifactBuildOptionsV1,body:(plan:CargoArtifactPlanV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const ledger=createPhaseLedgerV1({task:phaseLedgerTaskV1(options.environment??process.env,relative(policy.cwd,manifest).split(sep).join("/")),sink:phaseLedgerFileSinkV1(options.ledgerWorkspace??policy.cwd)});
 try{return await withPhaseLedgerV1(ledger,()=>withCargoArtifactPlanLedgeredV1(manifest,args,policy,options,body));}
 finally{for(const line of phaseTableLinesV1(ledger.finish()))process.stderr.write(line+"\n");}
}

async function withCargoArtifactPlanLedgeredV1<T>(manifest:string,args:string[],policy:CargoArtifactBuildPolicyV1,options:CargoArtifactBuildOptionsV1,body:(plan:CargoArtifactPlanV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
  const endSetup=phaseLedgerV1().begin("setup");const storage=requireNativeStorageReservationV1(options.storage,options.control);requireIssuedResourceControlV1(options.control);if(typeof options.consume!=="function"||!Number.isSafeInteger(options.maximumObservationBytes)||options.maximumObservationBytes<1||options.maximumObservationBytes>CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1)throw Error("Required finite completed Cargo consumer");if(storage.allocation.kind!=="compiler-workspace")throw Error("Original compiler workspace storage required");await storage.recheck();
  if(options.retainCompilationBytes!==undefined&&(!Number.isSafeInteger(options.retainCompilationBytes)||options.retainCompilationBytes<1||options.retainCompilationBytes>captureSourceSchema.properties.maximumRetainedCompilationBytes.const||options.retainCompilationBytes>storage.allocation.bytes))throw Error("Finite actual Native retained compilation extent required");
  if(options.renewObservationOutput!==undefined&&(!options.observationOutput||typeof options.renewObservationOutput!=="function"))throw Error("Original observation output and renewal required");
  if(options.pinWorkspaceLock&&(!options.retainConsumedSources||options.observationOutput))throw Error("Full retained executable provenance required for the owned Cargo resolver lock");
  if(options.retainConsumedSources&&(options.retainCompilationBytes??0)<2)throw Error("Source witnesses require bounded full compilation retention");
  if(options.purpose==="authored-inspect"&&(options.pinWorkspaceLock||options.withCargoInputs||options.sourceMemo||options.planningPort?.plans||options.environment?.CARGO_NET_OFFLINE!=="true"||!options.ledgerWorkspace||resolve(options.ledgerWorkspace)===resolve(policy.cwd)))throw Error("Immutable offline authored inspection required");
  if(options.purpose==="authored-inspect")await requireCheckoutSnapshotRootV1(policy.cwd,options.ledgerWorkspace!,options.environment??process.env);
  policy = admitArtifactPolicy(policy);
  if(options.liveSourceOrigin){if(options.commandPort)throw Error("Actual Cargo compiler required for live source origin");requireIssuedResourceControlRefinementV1(options.liveSourceOrigin.control,options.control);checkResourceLeaseControl(options.liveSourceOrigin.control);if(resolve(policy.cwd)===resolve(options.liveSourceOrigin.workspace))throw Error("Distinct managed checkout snapshot required for live source origin");await requireCheckoutSnapshotRootV1(policy.cwd,options.liveSourceOrigin.workspace,options.environment??process.env);}
  args = cargoArtifactArgumentsV1(args,policy);
  if(options.observationOutput&&options.output)throw Error("Compiler observations and source deliverables require separate output ownership");
  options = { ...options, ...(options.observationOutput?{}:{output: options.output ?? publishedCargoArtifactDirectoryV1(storage.backing.root,resolve(manifest),policy.mode)}) };
  if (!isAbsolute(manifest)) throw Error("Cargo artifact manifest must be absolute");
  const control = policy.budgetMs === 0 ? requestedCompilerAdmissionControlV1(options.control, 0) : renewableCompilerAdmissionControlV1(options.control, progressDeadlinePolicyV1("native-child", 0, options.environment ?? process.env, { maximumMilliseconds: policy.budgetMs }), 0);
  requireCargoCompilerPathEnvelopeV1(manifest,args,policy);
  const environment=options.environment??process.env;
  for(const path of[policy.buildDirectory,policy.captureDirectory,options.observationOutput?.directory??resolve(dirname(manifest),options.output!),...(environment.SEMIO_TEST_ARTIFACT_DIR?[environment.SEMIO_TEST_ARTIFACT_DIR]:[])])requireNativeStoragePathV1(storage.backing.root,path);
  if(!environment.CARGO_HOME)throw Error("Original bounded Cargo dependency storage required");requireNativeStoragePathV1(storage.backing.root,environment.CARGO_HOME);
  const temporary=requireNativeStoragePathV1(storage.backing.root,join(storage.backing.root,"tmp"));await storage.recheck();if(options.purpose!=="authored-inspect")mkdirSync(temporary,{recursive:true});options={...options,environment:{...environment,TMPDIR:temporary,TMP:temporary,TEMP:temporary}};
  if (!cargoBuildOwnerAliveV1(options.environment ?? process.env)) throw Error("Original Cargo build owner exited");
  const prefix=[options.command??"build","--locked","--manifest-path",manifest];return withCargoArtifactPlanInputsV1({manifest,cwd:policy.cwd,arguments:[...prefix,...args],environment:options.environment??process.env,control},options.withCargoInputs,async actual=>{endSetup();
  if(JSON.stringify(actual.arguments.slice(0,prefix.length))!==JSON.stringify(prefix))throw Error("Exact actual Cargo compiler command and manifest required");args=[...actual.arguments.slice(prefix.length)];options={...options,environment:actual.environment,control:actual.control};const control=actual.control;
  const lockWorkspace=options.ledgerWorkspace??options.liveSourceOrigin?.workspace??policy.cwd,lockCustody={leaseDirectory:policy.leaseDirectory,receiptWorkspace:lockWorkspace,immutable:resolve(lockWorkspace)!==resolve(policy.cwd)};
  const request={workspaceRoot:policy.cwd,cwd:policy.cwd,lockCustody,...(options.purpose==="authored-inspect"?{purpose:"authored-inspect" as const}:{}),program:"cargo",prefix:[],args:[options.command??"build","--locked","--manifest-path",manifest,...args],environment:options.environment??process.env,maximumOutputBytes:134217728};
  const nextObservation=options.observationOutput?cargoObservationAttemptsV1(options.observationOutput,options.renewObservationOutput):undefined;
  const attempt=async(resolverLock?:CargoResolverLockV1)=>{
    const selected=resolverLock?{...request,resolverLock,args:cargoResolverLockArgumentsV1(resolverLock,control,request.args)}:request;
    const planning=await measureV1("plan:graph",()=>captureCargoCompilationGraphV1(selected,control,options.planningPort??actualCargoCompilerPlanningPortV1()));
    const workspaceRoot=options.commandPort?undefined:await requireActualCargoWorkspaceV1(manifest,args,policy.cwd,options.environment??process.env,control,planning.workspaceRoot);
    await measureV1("plan:envelope",()=>requireCargoSelectedPathEnvelopeControlledV1(policy.buildDirectory,planning.units,control));
    const sourceAdmissionStartedMs=Date.now(),generatedSources:DeferredCargoSourcesV1=new Map();
    await measureV1("plan:sources",()=>admitCargoSourceBoundariesV1(planning,policy.cwd,options.sourceBoundary,control,options.sourcePort??actualCargoSourceAdmissionPortV1(options.environment??process.env,policy.cwd,storage),options.sourceMemo,generatedSources));await storage.recheck();
    const recipe=await measureV1("plan:recipe",()=>cargoArtifactTargetRecipeV1(manifest,args,policy,options,workspaceRoot,resolverLock));
    const facts=await measureV1("plan:facts",()=>captureCargoArtifactPlanFactsV1(planning,recipe.recipe,policy.mode,process.platform as CargoArtifactPlanFactsV1["platform"],control,options.maximumObservationBytes)),identity=cargoArtifactPlanIdentityV1(facts);let live=true,accepting=true,produced=false;
    if(options.onAuthoredPlan)options.onAuthoredPlan(cargoArtifactAuthoredPlanV1(identity,planning.units.length,generatedSources,control));
    const pending=new Set<Promise<unknown>>(),failures:unknown[]=[];
    const check=()=>{if(!live)throw Error("Cargo artifact plan scope already settled");checkResourceLeaseControl(control);requireNativeStorageReservationV1(storage,control);};
    const track=(operation:()=>Promise<void|ConcurrentEditErrorV1>):Promise<void>=>{
      const admitted=live&&accepting&&pending.size<captureSourceSchema.properties.maximumPendingOperations.const;
      const task=withIssuedResourceOperationV1(control,async()=>{
        await Promise.resolve();if(!admitted)throw Error("Live bounded Cargo artifact plan task required");check();
        try{return await operation();}catch(error){const edit=concurrentEditErrorOfV1(error);if(edit&&!control.signal.aborted)return edit;throw error;}
      }).then(edit=>{if(edit)throw edit;});
      if(admitted){pending.add(task);void task.then(()=>pending.delete(task),error=>{pending.delete(task);failures.push(error);});}return task;
    };
    const refuseDrift=(difference:object|null,detail:string):never=>{
      try{process.stderr.write("[cargo-plan-drift] "+JSON.stringify({manifest,...difference})+"\n");}catch{}
      throw concurrentEditV1("input",manifest,detail,"build");
    };
    const recheck=async(witness?:CargoSourceWitnessV1)=>{
      check();
      if(workspaceRoot)await requireActualCargoWorkspaceV1(manifest,args,policy.cwd,options.environment??process.env,control,workspaceRoot);
      await measureV1("recheck:recipe",()=>recipe.recheck());
      const current=await measureV1("recheck:graph",()=>recheckCargoGraphFailureV1(()=>captureCargoCompilationGraphV1(selected,control,options.planningPort??actualCargoCompilerPlanningPortV1()),()=>recipe.recheck(),check));
      const planningDifference=cargoArtifactPlanningDifferenceV1(planning,current,check);
      if(planningDifference)refuseDrift(planningDifference,"Admitted Cargo artifact planning graph changed");
      await measureV1("recheck:envelope",()=>requireCargoSelectedPathEnvelopeControlledV1(policy.buildDirectory,current.units,control));
      const currentGenerated:DeferredCargoSourcesV1=new Map();
      await measureV1("recheck:sources",()=>admitCargoSourceBoundariesV1(current,policy.cwd,options.sourceBoundary,control,options.sourcePort??actualCargoSourceAdmissionPortV1(options.environment??process.env,policy.cwd,storage),options.sourceMemo,currentGenerated));
      const generatedFacts=(rows:DeferredCargoSourcesV1)=>JSON.stringify([...rows].map(([id,facts])=>[id,[...facts.files],facts.authored,facts.limits]));
      if(generatedFacts(currentGenerated)!==generatedFacts(generatedSources))refuseDrift(null,"Compiler-generated Cargo Source selection changed");
      if(witness)for(const [index,unit] of current.units.entries()){
        const previous=planning.units[index]!.sourceInputs;
        unit.sourceInputs=unit.sourceInputs.map((input,at)=>{
          const admitted=previous[at];
          if(!admitted||admitted.path!==input.path||!witness.selectedPath(input.path,admitted.digest))return input;
          return {...input,digest:admitted.digest,bytes:admitted.bytes};
        });
      }
      const observed=await measureV1("recheck:facts",()=>captureCargoArtifactPlanFactsV1(current,recipe.recipe,policy.mode,facts.platform,control,options.maximumObservationBytes));
      if(cargoArtifactPlanIdentityV1(observed)!==identity)refuseDrift(cargoArtifactPlanDifferenceV1(facts,observed,planning,current,check),"Admitted Cargo artifact plan Source changed");
      check();
    };
    const plan:CargoArtifactPlanV1=Object.freeze({facts,identity,execution:Object.freeze({manifest:recipe.recipe.manifest,buildDirectory:recipe.recipe.buildDirectory}),recheck:()=>track(recheck),produce:()=>{
      if(options.purpose==="authored-inspect")throw Error("Authored inspection cannot produce artifacts");
      if(produced)return track(async()=>{throw Error("Cargo artifact plan producer already consumed");});produced=true;
      return track(async()=>{actual.requireProduction();let lease:CargoTargetRecipeLeaseV1|undefined;try{
        await recheck();lease=await measureV1("lease:target",()=>acquireCargoTargetRecipeV1({directory:policy.leaseDirectory,recipe:recipe.recipe,control}));
        requireNativeStoragePathV1(storage.backing.root,lease.targetDirectory);await storage.recheck();if(options.registerRecipeTarget?.(lease.targetDirectory)===false){lease.release();lease=undefined;lease=await measureV1("lease:target-custody",()=>acquireCargoTargetRecipeV1({directory:policy.leaseDirectory,recipe:recipe.recipe,control,custodySlot:true}));requireNativeStoragePathV1(storage.backing.root,lease.targetDirectory);await storage.recheck();if(options.registerRecipeTarget(lease.targetDirectory)===false)throw Error("Cargo recipe target custody remains unresolved");}
        const verifySources=async(units:readonly CargoUnitObservationV1[],scripts:readonly Readonly<Record<string,unknown>>[],witness?:CargoSourceWitnessV1):Promise<void|ConcurrentEditErrorV1>=>{
          await verifyCargoGeneratedSourcesV1(planning,generatedSources,units,scripts,storage.backing.root,control);
          const observed=new Map<string,string|null>();
          for(const unit of units)for(const input of unit.inputs){check();if(input.kind==="file"){const previous=observed.get(input.path);if(previous!==undefined&&previous!==input.sha256)throw Error("Conflicting completed Cargo Source observations");observed.set(input.path,input.sha256);}}
          let checked=0;
          for(const unit of planning.units.filter(unit=>unit.provenance.kind==="workspace"))for(const input of unit.sourceInputs){
            check();
            const mismatch=cargoSourceDigestMismatchV1(input.path,input.digest,observed.get(input.path));
            if(mismatch){await control.publish({resource:"cargo:source-digest-mismatch:"+JSON.stringify(mismatch),mode:"shared",elapsedMs:0});return concurrentEditV1("input",input.path,"Completed Cargo Source differs from admitted artifact plan: "+JSON.stringify(mismatch),"build");}
            if(++checked%32===0){await control.publish({resource:"cargo:artifact-plan-receipt",mode:"shared",elapsedMs:0});await control.yieldContinuation();}
          }
          await recheck(witness);
        };
        const sized=policy.mode==="release"?{...options,control:renewableCompilerAdmissionControlV1(control,progressDeadlinePolicyV1("native-release",planning.units.length,options.environment??process.env),planning.units.length)}:options;
        const edit=await retryCargoArtifactAttemptV1(recheck,()=>
          captureCargoArtifacts(manifest,args,policy,nextObservation?{...sized,observationOutput:nextObservation()}:sized,lease!.targetDirectory,actual.withWriter,sourceAdmissionStartedMs,function*(){
            for(const unit of planning.units)if(unit.provenance.kind==="workspace")yield* unit.sourceInputs;
          },planning.units,recheck,verifySources,recipe.recheck,workspaceRoot,resolverLock),{signal:control.signal,report:line=>writeCargoArtifactDiagnosticV1(options,line)});
        if(edit)return edit;
      }finally{lease?.release();}});
    }});
    authoredArtifactPlansV1.set(plan,async()=>{
      let observation:CargoArtifactAuthoredPlanV1|undefined;
      await track(async()=>{await recipe.recheck();await storage.recheck();observation=cargoArtifactAuthoredPlanV1(identity,planning.units.length,generatedSources,control);});
      return observation!;
    });
    let failed=false,failure:unknown,result:T|undefined;
    try{try{result=await body(plan,control);}catch(error){failed=true;failure=error;}accepting=false;while(pending.size)await Promise.allSettled([...pending]);if(failed)throw failure;if(failures.length)throw failures[0];return result as T;}finally{accepting=false;live=false;authoredArtifactPlansV1.delete(plan);}
  };
  return retryOnConcurrentEditV1("build",async()=>{
    if(!options.pinWorkspaceLock)return attempt();
    await ensureCargoLockCurrentV1({...request,control,force:false});
    const roots=cargoLockRootsV1(readFileSync(manifest,"utf8"),args);
    return withCargoResolverLockV1(policy.cwd,policy.captureDirectory,roots,storage,control,attempt);
  },{signal:control.signal,converge:true});
  });
}

/** 🧾️ The typed evidence of a failed Cargo run that ended only on units that waited too long for compiler admission, `undefined` for a cancelled run, a run that failed to launch, any other status than the failure status of Cargo (101) and any other failure.
 * @see ./🎟️admission/🧬️schema/🔣️.json */
export function cargoArtifactTempfailEvidenceV1(diagnostics: Pick<BoundedDiagnosticsV1, "onlyTempfail">, status: number | null, cancelled: boolean, launchFailed: boolean): CargoAdmissionTempfailEvidenceV1 | undefined {
  const evidence = cargoAdmissionTempfailEvidenceV1();
  return diagnostics.onlyTempfail && status === evidence.status && !cancelled && !launchFailed ? evidence : undefined;
}

/** 💽️ The typed evidence of a failed Cargo run whose bounded diagnostics show a full disk, `undefined` for a cancelled run, a run that failed to launch and any other failure.
 * @see ./🎟️admission/🧬️schema/🔣️.json */
export function cargoArtifactDiskFullEvidenceV1(diagnostics: Pick<BoundedDiagnosticsV1, "diskFull">, cancelled: boolean, launchFailed: boolean): CargoCompilerDiskFullEvidenceV1 | undefined {
  return diagnostics.diskFull && !cancelled && !launchFailed ? cargoCompilerDiskFullEvidenceV1() : undefined;
}

/** 🪵️ Forwards a compiler's diagnostics live up to a line budget, keeps the complete stream in a log file and, after a failure, replays bounded hidden error blocks and the newest lines.
 * A release build replays the cached warnings of every fresh unit into every component task (build #9: 945 MB), so an unbounded forward floods the task log and the outer build buffer. */
export class BoundedDiagnosticsV1 {
  lines = 0;
  suppressed = 0;
  private logged = 0;
  private logFailed = false;
  private readonly newest: string[] = [];
  private compilerError?: string;
  private genericError?: string;
  private tempfailLine?: string;
  private diskFullLine?: string;
  private foreignFailure = false;
  private wardenCancellation?: string;
  private exitFailure?: string;
  private terminalExit?: Readonly<{code:number|null;signal:string|null}>;
  /** 💽️ Whether a diagnostic line of the run names a full disk (`isDiskFullV1`). */
  get diskFull(): boolean { return this.diskFullLine !== undefined; }
  get failureReason(): string | undefined { return this.wardenCancellation ?? this.compilerError ?? (this.foreignFailure ? undefined : this.tempfailLine) ?? this.genericError ?? this.exitFailure; }
  /** ⏳️ Whether the failed run ended only on units that waited too long for compiler admission: a tagged unit and no compiler error, no other failed unit and no warden cancellation. */
  get onlyTempfail(): boolean { return this.tempfailLine !== undefined && !this.foreignFailure && this.compilerError === undefined && this.wardenCancellation === undefined; }
  processExit(code: number | null, signal: string | null): void {
    this.terminalExit = {code,signal};
    this.exitFailure = signal ? `Cargo process terminated by ${signal}`
      : code === null ? "Cargo process closed without an exit status"
      : code === 0 ? undefined : `Cargo process exited with status ${code}`;
  }
  /** 🧾️ Persists the observed child termination after its diagnostic stream drains. */
  persistExit(): void {
    if (this.log === null || this.logFailed || !this.terminalExit) return;
    try { writeSync(this.log, JSON.stringify({cargoExit:this.terminalExit}) + "\n"); } catch { this.logFailed = true; }
  }
  private readonly errors: Array<{line: number; text: string}> = [];
  private errorBlocks = 0;
  private errorBlockLines = 0;
  private capturingError = false;
  private readonly log: number | null;
  private readonly forward: (line: string) => void;
  private readonly liveLines: number;
  private readonly newestLines: number;
  private readonly logLimitBytes: number;
  constructor(log: number | null, forward: (line: string) => void, liveLines = 200, newestLines = 200, logLimitBytes = 128 * 1024 * 1024) { this.log = log; this.forward = forward; this.liveLines = liveLines; this.newestLines = newestLines; this.logLimitBytes = logLimitBytes; }
  compilerMessage(value: unknown): void {
    if (!value || typeof value !== "object" || !("reason" in value) || value.reason !== "compiler-message" || !("message" in value) || !value.message || typeof value.message !== "object" || !("level" in value.message) || value.message.level !== "error") return;
    const message = value.message as {rendered?: unknown; message?: unknown};
    const rendered = typeof message.rendered === "string" && message.rendered ? message.rendered : typeof message.message === "string" ? `error: ${message.message}` : "error: Cargo compiler failed";
    for (const line of rendered.replace(/\n$/, "").split("\n")) this.line(line);
    this.capturingError = false;
  }
  line(text: string): void {
    const plain = text.replace(/\x1b\[[0-9;]*m/gu, "");
    const compilerError = /^error(?:\[[A-Z][A-Z0-9]*\])?:/u.test(plain);
    const fact = failureLineV1(plain);
    if (isDiskFullV1(plain)) this.diskFullLine ??= plain.slice(0, 1024);
    if (fact === true) this.tempfailLine ??= plain.slice(0, 1024);
    else if (fact === false) this.foreignFailure = true;
    if (compilerError) {
      if (fact !== false && plain.startsWith("error: could not compile")) this.genericError ??= plain.slice(0, 1024);
      else this.compilerError ??= plain.slice(0, 1024);
    }
    if (plain.startsWith("[unit-cache] [warden] cancelled ")) this.wardenCancellation ??= plain.slice(0, 1024);
    this.lines++;
    if (this.log !== null && !this.logFailed && this.logged < this.logLimitBytes) try { this.logged += writeSync(this.log, `${text}\n`); } catch { this.logFailed = true; }
    if (this.lines <= this.liveLines) { this.forward(text); return; }
    this.suppressed++;
    if (compilerError) {
      this.capturingError = this.errorBlocks < 8;
      this.errorBlockLines = 0;
      this.errorBlocks++;
    } else if (/^(?:warning(?:\[[A-Z0-9]+\])?:|\s*(?:Compiling|Checking|Finished) )/u.test(plain)) {
      this.capturingError = false;
    }
    if (this.capturingError && this.errorBlockLines < 25 && this.errors.length < this.newestLines) {
      this.errors.push({line: this.lines, text});
      this.errorBlockLines++;
    }
    this.newest.push(text);
    if (this.newest.length > this.newestLines) this.newest.shift();
  }
  finish(failed: boolean, logPath: string | null): string[] {
    const rows: string[] = [];
    if (this.suppressed > 0) rows.push(...nativeBuildDiagnosticLinesV1(logPath && !this.logFailed ? "diagnosticsHiddenLogged" : "diagnosticsHidden", { count: this.suppressed, path: logPath ?? "" }));
    if (failed) {
      const newestStart = this.lines - this.newest.length + 1;
      rows.push(...this.errors.filter(row => row.line < newestStart).map(row => row.text), ...this.newest);
    }
    return rows;
  }
}

/** 🗂️ Observes actual directory names, entry kinds and raw link targets in portable UTF-8 order. */
export function cargoDirectoryEntriesV1(path: string): Array<[string, "file" | "directory" | "symlink" | "other", string | null]> | null {
  try { return readdirSync(path).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))).map(name => { const child = join(path, name), entry = lstatSync(child); return [name, entry.isSymbolicLink() ? "symlink" : entry.isDirectory() ? "directory" : entry.isFile() ? "file" : "other", entry.isSymbolicLink() ? readlinkSync(child) : null]; }); } catch { return null; }
}

/** 🧮️ Distinguishes compiler file bytes from canonical directory input rosters without guessing absent inputs. */
export function cargoInputDigestV1(path: string): { path: string; kind: "file" | "directory" | null; sha256: string | null } {
  try {
    const entry = lstatSync(path), kind = entry.isFile() ? "file" : entry.isDirectory() ? "directory" : null, entries = kind === "directory" ? cargoDirectoryEntriesV1(path) : null;
    return { path, kind, sha256: kind === "file" ? createHash("sha256").update(readFileSync(path)).digest("hex") : entries ? createHash("sha256").update(JSON.stringify(entries)).digest("hex") : null };
  } catch { return { path, kind: null, sha256: null }; }
}

const resourceReadSchema = structuredClone(resourceReadSchemaDocument);
/** 📋️ Retains actual completed Cargo compiler, dep-info and resource observations without changing build or staging selection. */
export type CargoCompilerUnitEvidenceV1=Readonly<{version:1;kind:"discovery";paths:readonly string[];producer:null}|{version:1;kind:"received";paths:readonly string[];producer:Readonly<{path:string;sha256:string;unit:number}>}>;
const unitEvidenceSchema=structuredClone(unitEvidenceSchemaDocument);
/** 🧾️ Requires exact producer custody or explicitly funded compiler discovery. */
export function parseCargoCompilerUnitEvidenceV1(value:unknown):CargoCompilerUnitEvidenceV1{if(validateJsonSchemaSubset(unitEvidenceSchema,value).length)throw Error("Complete compiler unit evidence required");const row=value as CargoCompilerUnitEvidenceV1;if(row.paths.some(path=>!isAbsolute(path)||path.length>256)||row.kind==="discovery"&&(row.paths.length!==0||row.producer!==null)||row.kind==="received"&&(!row.paths.length||!row.producer||!isAbsolute(row.producer.path)||row.producer.path.length>256||!Number.isSafeInteger(row.producer.unit)))throw Error("Compiler unit evidence owner refused");return Object.freeze({...row,paths:Object.freeze([...row.paths]),producer:row.producer===null?null:Object.freeze({...row.producer})}) as CargoCompilerUnitEvidenceV1;}

/** 🗃️ The completed Cargo invocation a provenance receipt is written for, before any physical observation. */
export type CargoInvocationSourceV1 = Readonly<{ manifest: string; cwd: string; command: string; args: readonly string[]; buildDirectory: string | null; builtAtMs: number; status: number; cancelled: boolean; units: readonly any[]; buildScripts: readonly any[] }>;

const compilerArtifactExtension = /\.(?:rlib|rmeta|so|dylib|dll|lib|wasm|exe)$/u;

/** 🗂️ Every directory prefix of `claims` at a path separator, so asking whether some claim lies beneath a path is one set lookup instead of a scan of all claims (linear in the claims once, not per asked path).
 * @see ./🧾️receipt/🧪️tests/⏱️linear/🟦️.ts */
export function claimDirectoriesV1(claims: Iterable<string>): ReadonlySet<string> {
  const directories = new Set<string>();
  for (const claim of claims) for (let index = claim.indexOf(sep); index >= 0; index = claim.indexOf(sep, index + 1)) directories.add(claim.slice(0, index));
  return directories;
}
const receiptTemporaryName = (receipt: string): string => requireMaterializedPathV1(join(dirname(receipt), `.${randomUUID()}.tmp`));

class ReceiptFileSinkV1 implements CargoProvenanceSinkV1 {
  bytes = 0;private readonly hash=createHash("sha256");
  sha256():string{return this.hash.digest("hex");}
  private readonly handle: FileHandle;
  private readonly limit: number;
  constructor(handle: FileHandle, limit: number) { this.handle = handle; this.limit = limit; }
  async write(chunk: string): Promise<void> {
    const buffer = Buffer.from(chunk, "utf8");
    this.bytes += buffer.byteLength;
    if (this.bytes > this.limit) throw Error("Physical provenance publication budget");
    this.hash.update(buffer);await this.handle.write(buffer);
  }
}

/** 📝️ One completed invocation's observation as a session stages it: the receipt waiting for the session's recheck and the records its leaves are derived from. */
export type CargoProvenanceStagedV1 = Readonly<{ receiptPath: string; manifest: string; cwd: string; args: readonly string[]; sourcePaths?: ReadonlyMap<string,string>; invocationInputs: readonly CargoInvocationInputV1[]; units: readonly CargoUnitObservationV1[]; buildResources: readonly CargoBuildResourcesV1[] }>;

/** 🪞️ Refuses a projected compiler input unless its observed authored counterpart holds the same bytes. */
export function validateCargoProjectedSourceV1(projected:Readonly<{path:string;kind:string|null;sha256:string|null}>,authored:Readonly<{path:string;kind:string|null;sha256:string|null}>):void {
  if(projected.kind!=="file"||!projected.sha256||authored.kind!=="file"||authored.sha256!==projected.sha256)throw concurrentEditV1("bytes",authored.path,"Projected compiler source differs from its authored counterpart","snapshot");
}

/** 🔐️ Where a provenance session takes its physical authority from: one port per observed invocation, settled (its structural observations rechecked) when that
 * invocation's receipt is staged, and one final recheck of every file the session read. */
export type CargoProvenanceCustodyV1 = Readonly<{ invocation: () => Readonly<{ port: CurrentPhysicalPortV1; settle: () => Promise<void> }>; discovery?: () => Readonly<{ port: CurrentPhysicalPortV1; settle: () => Promise<void> }>; recheck: () => Promise<void> }>;

/** 🚪️ The custody of exactly one port: every invocation observes through it and the port's own complete recheck closes the session. */
export function portProvenanceCustodyV1(port: CurrentPhysicalPortV1, continuation?:()=>FileObservationControlV1): CargoProvenanceCustodyV1 {
  if(continuation&&!(port instanceof CurrentPhysicalOwnerV1))throw Error("Original current physical owner required");
  return Object.freeze({ invocation: () => Object.freeze({ port, settle: async () => undefined }), recheck: () => continuation?(port as CurrentPhysicalOwnerV1).recheckContinuedV1(continuation()):port.recheck() });
}

/** 🤝️ The custody of one build session: every invocation observes through its own owner, all owners share one file custody, so a file is hashed once however
 * many invocations name it and rechecked once at the end; every actual invocation owner retains and rechecks its original directory rosters and absent paths through final consumption. */
const sharedProvenanceFilesV1=new WeakMap<CargoProvenanceCustodyV1,Readonly<{files:CurrentPhysicalFilesV1;control:()=>FileObservationControlV1;structures:(keep?:(path:string)=>boolean)=>Promise<void>}>>();

export function sharedProvenanceCustodyV1(root: string, control: () => FileObservationControlV1): CargoProvenanceCustodyV1 & Readonly<{ files: CurrentPhysicalFilesV1 }> {
  const files = new CurrentPhysicalFilesV1(),owners=new Set<CurrentPhysicalOwnerV1>(),structures=(keep?:(path:string)=>boolean)=>mapBoundedV1([...owners],CURRENT_PHYSICAL_CONCURRENCY_V1,owner=>owner.recheckStructureContinuedV1(control(),keep)).then(()=>undefined);
  const custody=Object.freeze({ files, invocation: () => { if(owners.size>=captureSourceSchema.properties.maximumEntries.const)throw Error("Finite retained provenance invocation owners required");const owner = new CurrentPhysicalOwnerV1(root, control(), files);owners.add(owner);return Object.freeze({ port: owner, settle: () => owner.recheckStructureContinuedV1(control()) }); }, discovery: () => {const owner=new CurrentPhysicalOwnerV1(root,control(),files);return Object.freeze({port:owner,settle:()=>owner.recheckStructureContinuedV1(control())});}, recheck: async() => {await files.recheck(control);await structures();} });sharedProvenanceFilesV1.set(custody,Object.freeze({files,control,structures}));return custody;
}

/** 🔭️ One invocation's view of the physical world: structural facts (kinds, rosters, directory digests, input rows) are its own, file facts are the session's. */
const cargoStagedCaptureV1=Symbol("cargo staged capture");
type CargoStagedArtifactPathV1=string|Readonly<{[cargoStagedCaptureV1]:true;publication:string;capture:string}>;

type ProvenanceObserverV1 = Readonly<{ port: CurrentPhysicalPortV1; path: (value: string) => string; kind: (value: string) => Promise<"file" | "directory" | null>; text: (value: string) => Promise<string | null>; length: (value: string) => Promise<number | null>; entries: (value: string) => Promise<readonly CurrentPhysicalEntryV1[] | null>; digest: (value: string) => Promise<string | null>; sha256: (value: string) => Promise<string | null>; artifact: (value: string) => Promise<string | null>; input: (value: string) => Promise<CargoInputObservationV1>; resource: (observation: any) => Promise<CargoResourceWitnessV1>; fileDigest: (value: string) => string | undefined }>;

const COMPILER_RESOURCE_DIRECTORY_V1 = "semio-compiler-resources", COMPILER_RESOURCE_OBSERVATION_V1 = "observation.json", BUILD_RESOURCE_INPUTS_V1 = "semio-runtime-resource-inputs.jsonl";
const issuedLiveCargoSourcesV1=new WeakSet<object>();
const issuedCargoWorkspaceSelectionsV1=new WeakSet<object>();

/** 📄️ Whether provenance parses `file` as well as hashing it (a compiler resource observation or a build script's resource inputs), so its one read serves both. */
function parsedProvenanceFileV1(file: string): boolean {
  const name = basename(file);
  return name === BUILD_RESOURCE_INPUTS_V1 || (name === COMPILER_RESOURCE_OBSERVATION_V1 && basename(dirname(dirname(file))) === COMPILER_RESOURCE_DIRECTORY_V1);
}

/** 🔍️ One build session's physical provenance: every file is hashed once however many invocations name it, dep-info and resource texts are parsed once, and every
 * file is rechecked once when the session closes; each invocation's directory rosters and absent paths are rechecked when its receipt is staged. Each completed
 * invocation is observed into a private temporary receipt, and the receipts become visible only by atomic renames after the final recheck, so a refused or failed
 * session publishes none. Ordinary observations keep only dep-info and resource facts. Component Source admission can retain bounded original input bodies,
 * selected by rustc's checksums and verified at seal. Paths and input digests in the receipt remain interned once.
 * @see ./🧾️receipt/🟦️.ts
 * @see ./🧩️component-pass/🟦️.ts */
export class CargoProvenanceSessionV1 {
  private readonly writing=new Set<Promise<CargoProvenanceStagedV1>>();private writeFailed=false;private writeFailure:unknown;
  private readonly fileDigests = new Map<string, string>();
  private readonly lengths = new Map<string, number>();
  private readonly texts = new Map<string, string>();
  private readonly reading = new Map<string, Promise<unknown>>();
  private readonly producers = new Map<string, CargoProvenanceV1>();
  private readonly staged: { readonly temporary: string; readonly destinations: readonly string[]; readonly physical: CurrentPhysicalPortV1 }[] = [];
  private readonly stagedArtifacts = new Map<string, Readonly<{ sha256: string | null; physical: CurrentPhysicalPortV1 }>>();
  private state: "open" | "sealing" | "sealed" | "closing" | "closed" | "failed" = "open";
  private readonly openedMs = Date.now();
  private readonly retention:CargoCompilationSnapshotPoolV1|undefined;
  private readonly pendingSnapshots=new WeakMap<CargoProvenanceStagedV1,Readonly<{snapshot:PendingCargoCompilationSnapshotV1;sha256:string;byteLength:number}>>();
  private readonly originProofs=new WeakMap<CargoProvenanceStagedV1,CargoLiveOriginProofV1>();
  private readonly originalClaims=new Set<string>();
  private readonly outputRelocations=new Map<string,Readonly<{snapshot:PendingCargoCompilationSnapshotV1;claim:Readonly<{path:string;sha256:string;byteLength:number}>;identity:readonly bigint[]}>>();
  private readonly inputPaths = new Set<string>();
  private readonly inputDirectories = new Set<string>();
  private readonly observedOutputs = new Set<string>();
  private readonly reclaimedOutputs = new Set<string>();

  private readonly custody: CargoProvenanceCustodyV1;
  private readonly sourceWitness: CargoSourceWitnessV1 | undefined;
  private readonly resolverLock: CargoResolverLockV1 | undefined;
    private readonly liveSource?: Readonly<{origin:CompletedCargoOriginV1;workspace:string;control:ResourceLeaseControl}>;
  private readonly selectedWorkspace?: Readonly<{root:string}>;
  constructor(custody: CargoProvenanceCustodyV1,retention?:CargoCompilationRetentionContextV1,sourceWitness?:CargoSourceWitnessV1,resolverLock?:CargoResolverLockV1,liveSource?:Readonly<{origin:CompletedCargoOriginV1;workspace:string;control:ResourceLeaseControl}>,selectedWorkspace?:Readonly<{root:string}>) { this.liveSource=liveSource;this.selectedWorkspace=selectedWorkspace;
    if(liveSource&&!issuedLiveCargoSourcesV1.has(liveSource))throw Error("Actual Cargo live source authority required");
    if(selectedWorkspace&&!issuedCargoWorkspaceSelectionsV1.has(selectedWorkspace))throw Error("Actual Cargo workspace selection required");
    this.custody = custody;
    this.resolverLock = resolverLock;
    this.sourceWitness = sourceWitness;
    if (!custody || typeof custody.invocation !== "function" || typeof custody.recheck !== "function") throw Error("Complete current physical provenance authority required");
    if(retention){if(!sharedProvenanceFilesV1.has(custody))throw Error("Actual shared provenance file custody required for retained outputs");this.retention=new CargoCompilationSnapshotPoolV1(retention);}
  }

  /** 🪪️ Returns only the source-origin proof minted from this exact staged observation. */
  liveOrigin(staged:CargoProvenanceStagedV1):CargoLiveOriginProofV1|undefined{return this.originProofs.get(staged);}

  private async sourceInput(observe:ProvenanceObserverV1,path:string,expected:CargoDepInfoChecksumV1|undefined):Promise<CargoInputObservationV1>{
    this.inputPaths.add(path);
    if(!this.sourceWitness?.covers(path))return observe.input(path);
    if(!expected){
      const current=await observe.input(path);
      this.sourceWitness.noteUncheckedInput(path,current.sha256);
      return current;
    }
    const {row,retained}=await this.sourceWitness.input(path,expected,observe.port.control);
    if(retained)return row;
    const current=await observe.input(path);
    if(current.sha256!==row.sha256)throw concurrentEditV1("bytes",path,"Compiler source changed after its consumed bytes were checked","snapshot");
    return current;
  }

  private async retainCompletedOutputs(observation:CargoProvenanceV1,physical:CurrentPhysicalPortV1,control:CompilerAdmissionControl|undefined):Promise<PendingCargoCompilationSnapshotV1|undefined>{
    if(!this.retention||observation.status!==0||observation.cancelled)return;const shared=sharedProvenanceFilesV1.get(this.custody);if(!shared)throw Error("Actual shared compilation claims required");if(!control)throw Error("Actual retained compiler input phase required");const snapshot=await this.retention.snapshot(observation,physical.control,control,this.sourceWitness);for(const row of snapshot.rows)if(row.custody==="current"){this.originalClaims.add(row.path);this.outputRelocations.delete(row.path);}
    for(const output of completedCargoOutputClaimsV1(observation,snapshot.origin)){if(this.originalClaims.has(output.path))continue;const claim=shared.files.claims.get(output.path),identity=shared.files.identities.get(output.path),copy=snapshot.copies.get(output.path);if(!claim||!identity||!copy||claim.sha256!==output.sha256||copy.sha256!==claim.sha256||copy.byteLength!==claim.byteLength)throw Error("Actual completed output claim and retained copy differ");const before=await lstat(output.path,{bigint:true});await physical.checkpoint();const observed:readonly bigint[]=[before.dev,before.ino,before.size,before.mtimeNs,before.ctimeNs];const current=await observePhysicalFileV1(output.path,physical.control);if(current.sha256!==claim.sha256||current.byteLength!==claim.byteLength)throw concurrentEditV1("output",output.path,"Original compiler output bytes changed before retained claim transfer","snapshot");if(observed.some((value,index)=>value!==identity[index]))shared.files.identities.set(output.path,observed);await this.retention.verify(copy,physical.control,control);const previous=this.outputRelocations.get(output.path);if(previous&&(previous.claim.sha256!==claim.sha256||previous.claim.byteLength!==claim.byteLength))throw concurrentEditV1("output",output.path,"Contradictory compiler output transfer","snapshot");this.outputRelocations.set(output.path,Object.freeze({snapshot,claim,identity:Object.freeze([...observed])}));}
    return snapshot;
  }

  /** 🪓️ Settles an announced compiler output deletion while retaining any overlapping input or directory roster. */
  reclaimOutput(path: string, authorize: (path: string) => void): number | undefined {
    const file = resolve(path);
    const shared = sharedProvenanceFilesV1.get(this.custody);
    if (this.state !== "open" || this.inputPaths.has(file) || this.inputDirectories.has(dirname(file)) || this.sourceWitness?.covers(file)) return;
    const witnessed = this.observedOutputs.has(file);
    if ((this.retention || witnessed) && (!this.outputRelocations.has(file) || this.originalClaims.has(file))) return;
    if (shared?.files.claims.has(file) && !witnessed) return;
    const info = lstatSync(file, { throwIfNoEntry: false });
    if (!info?.isFile()) return;
    authorize(file);
    try {
      unlinkSync(file);
    } catch (error) {
      if ((error as { code?: string }).code === "ENOENT") return;
      throw error;
    }
    this.reclaimedOutputs.add(file);
    return info.size;
  }

  /** 🩺️ Rechecks error attribution after pass reclamation without relaxing the successful receipt seal. */
  async recheckFailedPass(): Promise<void> {
    const shared = sharedProvenanceFilesV1.get(this.custody);
    if (!shared || !this.reclaimedOutputs.size) {
      await this.custody.recheck();
    } else {
      const paths = new Set([...shared.files.claims.keys()].filter(path => !this.reclaimedOutputs.has(path) || this.inputPaths.has(path) || this.sourceWitness?.covers(path)));
      const current = shared.files.subset(paths);
      try {
        await current.recheck(shared.control);
      } finally {
        for (const [path, row] of current.observedReads().files)
          for (let read = 0; read < row.reads; read++) shared.files.counted(current.claims.get(path)!);
      }
      await shared.structures();
    }
    if (shared && this.sourceWitness) await this.sourceWitness.recheck(shared.control);
  }

  /** 🧊️ The first recheck (when the session closes) verifies every input exactly once; afterwards the compilation has finished with its inputs, which a concurrent build of a shared lane may legitimately replace, so only the retained copies the original output claims and the output directories a consumer still reads are verified, never the sealed inputs or their directories again. */
  private async recheckCompletedFiles():Promise<void>{
    const sealed=this.state==="closed";
    if(!sealed&&!this.outputRelocations.size){await this.custody.recheck();return;}const shared=sharedProvenanceFilesV1.get(this.custody);if(!shared||!this.retention)throw Error("Actual retained compilation custody required");
    for(const[path,claim]of shared.files.claims){const transfer=this.outputRelocations.get(path);if(!transfer)continue;if(transfer.claim!==claim)throw concurrentEditV1("output",path,"Compiler output claim changed after transfer","snapshot");const copy=transfer.snapshot.copies.get(path);if(!copy)throw Error("Actual retained compiler output missing");await this.retention.verify(copy,shared.control(),transfer.snapshot.control);}
    const live=shared.files.subset(new Set([...shared.files.claims.keys()].filter(path=>!this.outputRelocations.has(path)&&(!sealed||this.originalClaims.has(path)))));await live.recheck(shared.control);for(const[path,row]of live.observedReads().files){const claim=live.claims.get(path);if(claim)for(let read=0;read<row.reads;read++)shared.files.counted(claim);}
    if (sealed) { const directories = claimDirectoriesV1(this.originalClaims); await shared.structures(path => directories.has(path)); }
    else await shared.structures();
  }

  /** 📸️ Returns pending DATA only for this session's exact staged handle after actual final receipt settlement. */
  completedSnapshot(staged:CargoProvenanceStagedV1):Promise<CompletedCargoCompilationViewV1>{
    if(this.state!=="closed")throw Error("Actual closed compiler provenance session required");const snapshot=this.pendingSnapshots.get(staged),shared=sharedProvenanceFilesV1.get(this.custody);if(!snapshot||!shared||!this.retention)throw Error("Actual retained staged compiler receipt required");return this.retention.finalize(snapshot.snapshot,staged.receiptPath,snapshot,shared.control(),()=>this.recheckCompletedFiles());
  }

  private once<T>(key: string, read: () => Promise<T>): Promise<T> {
    const known = this.reading.get(key);
    if (known) return known as Promise<T>;
    const pending = read();
    this.reading.set(key, pending);
    void pending.catch(() => this.reading.delete(key));
    return pending;
  }

  private observer(port: CurrentPhysicalPortV1): ProvenanceObserverV1 {
    if (!port || !port.control || !["read", "digest", "measure", "directoryEntries", "checkpoint", "recheck"].every((key) => typeof (port as any)[key] === "function")) throw Error("Complete current physical provenance authority required");
    const policy = port.control;
    if (![policy.maxBytes, policy.maxWork, policy.chunkBytes].every(Number.isSafeInteger) || policy.maxBytes < 0 || policy.maxWork < 1 || policy.chunkBytes < 1 || !["cancelled", "remainingMs", "onProgress"].every((key) => typeof (policy as any)[key] === "function")) throw Error("Finite current physical provenance control required");
    const kinds = new Map<string, "file" | "directory" | null>(), rosters = new Map<string, readonly CurrentPhysicalEntryV1[] | null>(), directoryDigests = new Map<string, string | null>(), inputs = new Map<string, CargoInputObservationV1>();
    const path = (value: string): string => {
      if (typeof value !== "string" || !isAbsolute(value) || value.includes("\0")) throw Error("Physical provenance path refused");
      const file = resolve(value);
      if (file.length > cargoMaximumPathCharactersV1) throw Error(`Physical provenance path exceeds ${cargoMaximumPathCharactersV1} UTF-16 units (${file.length}): ${file}`);
      return file;
    };
    const kind = async (value: string, artifact = false): Promise<"file" | "directory" | null> => {
      const file = path(value);
      if (!artifact) this.inputPaths.add(file);
      if (kinds.has(file)) return kinds.get(file)!;
      await port.checkpoint();
      let result: "file" | "directory" | null = null;
      try {
        const stat = await lstat(file);
        if (stat.isSymbolicLink()) throw Error(`Physical provenance input cannot be a symbolic link: ${file}`);
        result = stat.isFile() ? "file" : stat.isDirectory() ? "directory" : null;
      } catch (error) {
        if (!["ENOENT", "ENOTDIR"].includes((error as { code?: string }).code ?? "")) throw error;
        await port.digest(file);
      }
      await port.checkpoint();
      kinds.set(file, result);
      return result;
    };
    const text = async (value: string): Promise<string | null> => {
      const file = path(value);
      if ((await kind(file)) !== "file") return null;
      const known = this.texts.get(file);
      if (known !== undefined) return known;
      return await this.once(`text:${file}`, async () => {
        const actual = await port.read(file);
        if (actual === undefined) throw refuseNativeBuildV1("failed","native-build.physical-provenance-input-disappeared");
        const body = typeof actual === "string" ? Buffer.from(actual) : actual;
        this.fileDigests.set(file, createHash("sha256").update(body).digest("hex"));
        this.lengths.set(file, body.byteLength);
        const decoded = Buffer.from(body).toString("utf8");
        this.texts.set(file, decoded);
        return decoded;
      });
    };
    const length = async (value: string): Promise<number | null> => {
      const file = path(value);
      if (!this.lengths.has(file)) await digest(file);
      return this.lengths.get(file) ?? null;
    };
    const entries = async (value: string): Promise<readonly CurrentPhysicalEntryV1[] | null> => {
      const file = path(value);
      this.inputDirectories.add(file);
      if (rosters.has(file)) return rosters.get(file)!;
      if ((await kind(file)) !== "directory") {
        rosters.set(file, null);
        return null;
      }
      const rows = await port.directoryEntries(file);
      if (!rows) throw Error("Physical provenance directory disappeared");
      rosters.set(file, rows);
      directoryDigests.set(file, createHash("sha256").update(JSON.stringify(rows.map((row) => [basename(row.path), row.kind, row.symlinkTarget]))).digest("hex"));
      return rows;
    };
    const digest = async (value: string, artifact = false): Promise<string | null> => {
      const file = path(value);
      const type = await kind(file, artifact);
      if (type === "file") {
        const known = this.fileDigests.get(file);
        if (known !== undefined) return known;
        if (parsedProvenanceFileV1(file)) { await text(file); return this.fileDigests.get(file)!; }
        const pendingText = this.reading.get(`text:${file}`);
        if (pendingText) { await pendingText; return this.fileDigests.get(file)!; }
        return await this.once(`digest:${file}`, async () => {
          const actual = await port.measure(file);
          if (actual === undefined) throw refuseNativeBuildV1("failed","native-build.physical-provenance-input-disappeared");
          this.fileDigests.set(file, actual.sha256);
          this.lengths.set(file, actual.byteLength);
          return actual.sha256;
        });
      }
      if (type === "directory") {
        if (!directoryDigests.has(file)) await entries(file);
        return directoryDigests.get(file) ?? null;
      }
      return null;
    };
    const sha256 = async (value: string): Promise<string | null> => ((await kind(value)) === "file" ? await digest(value) : null);
    const artifact = async (value: string): Promise<string | null> => {
      const file = path(value);
      const reclaimed = this.reclaimedOutputs.has(file);
      if ((await kind(file, true)) !== "file") return null;
      const sha256 = await digest(file, true);
      this.observedOutputs.add(file);
      if (reclaimed && lstatSync(file, { throwIfNoEntry: false })?.isFile()) this.reclaimedOutputs.delete(file);
      return sha256;
    };
    const input = async (value: string): Promise<CargoInputObservationV1> => {
      const file = path(value);
      const known = inputs.get(file);
      if (known) return known;
      const observed = { path: value, kind: await kind(value), sha256: await digest(value) };
      inputs.set(file, observed);
      return observed;
    };
    const resource = async (observation: any): Promise<CargoResourceWitnessV1> => {
      if (observation.kind === "read") {
        const errors = validateJsonSchemaSubset(resourceReadSchema, observation);
        const consumed = await length(observation.path);
        const actual = await input(observation.path);
        return { input: observation, bytes: consumed, sha256: actual.sha256, schemaErrors: errors, sourceExact: errors.length === 0 && actual.kind === "file" && consumed === observation.bytes && actual.sha256 === observation.sha256 };
      }
      const actual = await input(observation.path);
      const rows = observation.kind === "directory" ? await entries(observation.path) : null;
      return { input: observation, sha256: actual.sha256, ...(observation.kind === "copy" ? { outputSha256: typeof observation.output === "string" ? await sha256(observation.output) : null } : {}), ...(rows ? { observedEntries: rows } : {}) };
    };
    return Object.freeze({ port, path, kind, text, length, entries, digest, sha256, artifact, input, resource, fileDigest: (value: string) => this.fileDigests.get(path(value)) });
  }

  private writtenThisSession(file: string): boolean { const row = lstatSync(file, { throwIfNoEntry: false }); return row !== undefined && row.mtimeMs >= this.openedMs; }

  /** ⚡️ Hashes one unit's outputs, dep-info and dep-info sources the moment Cargo announces it, so the receipt written after the invocation finds every file
   * digest already known; directory rosters and every authoritative row are still observed when the invocation's receipt is written. A file Cargo has not
   * written yet (it uplifts dep-info and outputs after announcing the unit) is skipped, never retained as an absent path the final recheck would refuse as appeared.
   * A file last written before this session opened is a previous build's leftover that Cargo is about to replace in place (the uplifted `<artifact>.d` of a rebuilt
   * component): pinning its bytes here made the final recheck refuse the replacement as another process's edit, so it is skipped too and observed with the receipt. */
  async prefetch(message: Readonly<{ filenames?: readonly string[] }>): Promise<void> {
    if (this.state !== "open") throw refuseNativeBuildV1("failed","native-build.cargo-provenance-session-is-closed");
    const observe = this.observer(this.custody.invocation().port), files = [...new Set<string>(message.filenames ?? [])].filter((file) => this.writtenThisSession(file));
    await mapBoundedV1(files, CURRENT_PHYSICAL_CONCURRENCY_V1, observe.artifact);
    for (const file of files) {
      const dep = file.replace(compilerArtifactExtension, "") + ".d";
      if (!this.writtenThisSession(dep)) continue;
      const text = await observe.text(dep);
      if (text === null) continue;
      const base = dirname(dep);
      const checksums = new Map(cargoDepInfoChecksumsV1(text).filter(row=>isAbsolute(row.path)).map(row=>[resolve(authoredCargoSourceV1(row.path)),row]));
      await mapBoundedV1(cargoDepInfoSourcesV1(text).filter(isAbsolute).map(source=>resolve(base,authoredCargoSourceV1(source))), CURRENT_PHYSICAL_CONCURRENCY_V1, async source => {
        const expected=checksums.get(source);
        if(!expected||!this.sourceWitness?.canTransfer(source,expected))await observe.digest(source);
      });
    }
  }

  /** 🔏️ Observes one completed invocation under the session's physical authority and stages its receipt (and its build-directory ledger copy) for publication
   * when the session closes. Resolves with the unit and build-resource records the receipt holds, the rows a caller derives provenance leaves from. */
  write(receiptPath: string, invocation: CargoInvocationSourceV1, stagedPaths: ReadonlyMap<string, CargoStagedArtifactPathV1>, cargoHome: string,control?:CompilerAdmissionControl,selection?:AdmittedCargoSelectionV1,closing?:CargoClosedPlanningV1): Promise<CargoProvenanceStagedV1> {
    if(this.state!=="open"||this.writing.size>=captureSourceSchema.properties.maximumPendingOperations.const)return Promise.reject(refuseNativeBuildV1("invalid","native-build.live-finite-cargo-provenance-writes-required"));const pending=this.writeInvocation(receiptPath,invocation,stagedPaths,cargoHome,control,selection,closing);this.writing.add(pending);void pending.then(()=>this.writing.delete(pending),error=>{this.writing.delete(pending);if(!this.writeFailed){this.writeFailed=true;this.writeFailure=error;}});return pending;
  }

  private async writeInvocation(receiptPath: string, invocation: CargoInvocationSourceV1, stagedPaths: ReadonlyMap<string, CargoStagedArtifactPathV1>, cargoHome: string,control?:CompilerAdmissionControl,selection?:AdmittedCargoSelectionV1,closing?:CargoClosedPlanningV1): Promise<CargoProvenanceStagedV1> {
    if (this.state !== "open") throw refuseNativeBuildV1("failed","native-build.cargo-provenance-session-is-closed");
    const lease = this.custody.invocation(), discovery = this.custody.discovery?.() ?? lease, observe = this.observer(lease.port), discover = discovery===lease ? observe : this.observer(discovery.port), physical = lease.port, policy = physical.control, path = observe.path;
    path(receiptPath);
    path(cargoHome);
    path(invocation.cwd);
    path(invocation.manifest);
    if (invocation.buildDirectory) path(invocation.buildDirectory);
    if(closing){if(!selection||!control)throw refuseNativeBuildV1("invalid","native-build.actual-cargo-selection-control-required");requireAdmittedCargoSelectionV1(selection,invocation.cwd,invocation.manifest,control);requireCargoClosedPlanningV1(closing,invocation.cwd);}
    const sourcePaths = new Map<string,string>(), counterparts = new Map<string,Promise<CargoInputObservationV1>>();
    const witnessed: { readonly message: any; readonly files: ReadonlySet<string>; readonly rows: readonly CargoInputObservationV1[] }[] = [];
    const observedUnits: CargoUnitObservationV1[] = [], observedResources: CargoBuildResourcesV1[] = [], observedCompilerResources:CargoCompilerResourcesV1[]=[];
    const limit = Math.min(policy.maxBytes, CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1);
    const destinations = [...new Set([receiptPath, ...(invocation.buildDirectory ? [join(invocation.buildDirectory, "semio-cargo-provenance", basename(receiptPath))] : [])])];
    for (const file of destinations) { path(file); requireMaterializedPathV1(join(dirname(file), `.${"x".repeat(36)}.tmp`)); }
    const temporary = receiptTemporaryName(receiptPath);
    await physical.checkpoint();
    await mkdir(dirname(receiptPath), { recursive: true });
    await physical.checkpoint();
    const handle = await open(temporary, "wx");
    let staged = false;
    try {
      const sink = new ReceiptFileSinkV1(handle, limit);
      const stream = new CargoProvenanceStreamV1(sink);
      await stream.begin(invocation);
      await mapBoundedV1([...new Set<string>(invocation.units.flatMap((unit) => unit.message.filenames ?? []))], CURRENT_PHYSICAL_CONCURRENCY_V1, observe.artifact);
      for (const original of invocation.units) {
        await physical.checkpoint();
        const evidence = parseCargoCompilerUnitEvidenceV1(original.evidence);
        const message = original.message;
        const candidates: string[] = [...new Set<string>((message.filenames ?? []).flatMap((file: string) => [file.replace(compilerArtifactExtension, "") + ".d", join(dirname(file), basename(file).replace(/^lib/u, "").replace(compilerArtifactExtension, "") + ".d")]))];
        let producerUnit: CargoUnitObservationV1 | null = null;
        if (evidence.kind === "received") {
          const source = await observe.text(evidence.producer.path);
          if (source === null || (await observe.sha256(evidence.producer.path)) !== evidence.producer.sha256) throw refuseNativeBuildV1("failed","native-build.compiler-producer-receipt-changed");
          let producer = this.producers.get(evidence.producer.path);
          if (!producer) {
            producer = decodeCargoProvenanceV1(source);
            this.producers.set(evidence.producer.path, producer);
          }
          for (const field of ["manifest", "cwd", "command", "args", "buildDirectory", "builtAtMs", "status", "cancelled"] as const) if (JSON.stringify(producer[field]) !== JSON.stringify(invocation[field])) throw refuseNativeBuildV1("invalid","native-build.compiler-producer-invocation-differs");
          producerUnit = producer.units[evidence.producer.unit] ?? null;
          if (!producerUnit || JSON.stringify(producerUnit.message) !== JSON.stringify(message) || JSON.stringify(producerUnit.depInfo.map((row) => row.path)) !== JSON.stringify(evidence.paths)) throw refuseNativeBuildV1("invalid","native-build.compiler-producer-unit-custody-differs");
          candidates.splice(0, candidates.length, ...evidence.paths);
        }
        const sourceOwners = new Set<string>();
        const targetSource = resolve(message.target.src_path);
        for (const manifest of [invocation.manifest, message.manifest_path].filter((value): value is string => typeof value === "string"))
          for (let owner = dirname(resolve(manifest)); ; ) {
            if ((await observe.kind(join(owner, "Cargo.toml"))) === "file") sourceOwners.add(owner);
            const parent = dirname(owner);
            if (parent === owner) break;
            owner = parent;
          }
        const inside = (parent: string, path: string): boolean => {
          const distance = relative(parent, path);
          return !isAbsolute(distance) && distance.split(sep)[0] !== "..";
        };
        const reentersBase = (base: string, source: string): boolean => [...sourceOwners].some((owner) => owner !== base && inside(owner, base) && inside(base, resolve(owner, source)));
        const matchesTarget = async (paths: readonly string[]): Promise<boolean> => {
          for (const value of paths) {
            await physical.checkpoint();
            if (isAbsolute(value)) {
              if (resolve(value) === targetSource) return true;
              continue;
            }
            for (const owner of sourceOwners) {
              await physical.checkpoint();
              if (authoredCargoSourceV1(resolve(owner, value)) === targetSource) return true;
            }
          }
          return false;
        };
        if (evidence.kind === "discovery" && invocation.buildDirectory) {
          const option = (name: string) => invocation.args.flatMap((value, index) => (value === name ? [invocation.args[index + 1]!] : value.startsWith(name + "=") ? [value.slice(name.length + 1)] : []))[0];
          const packageName = /#([^@]+)@/u.exec(message.package_id ?? "")?.[1];
          if (packageName) {
            const target = option("--target");
            const owner = join(invocation.buildDirectory, ...(target ? [target] : []), option("--profile") ?? (invocation.args.includes("--release") ? "release" : "debug"), "build", packageName);
            const rows = await discover.entries(owner);
            if (rows)
              for (const row of rows) {
                const output = join(row.path, "out");
                if ((await discover.kind(output)) !== "directory") continue;
                for (const file of message.filenames ?? []) {
                  const name = basename(file), rustcName = name.replace(/-/gu, "_");
                  const binary = file === message.executable && Array.isArray(message.target.kind) && message.target.kind.includes("bin") && name.replace(/\.exe$/u, "") === message.target.name;
                  for (const candidate of binary && rustcName !== name ? [name, rustcName] : [name]) {
                    const internal = join(output, candidate);
                    const dep = internal.replace(compilerArtifactExtension, "") + ".d";
                    const depText = await observe.text(dep);
                    if (!depText?.includes("# checksum:") || !(await matchesTarget(cargoDepInfoSourcesV1(depText).map(authoredCargoSourceV1)))) continue;
                    if (candidate !== name && !(await matchesTarget(cargoDepInfoChecksumsV1(depText).map(checksum => authoredCargoSourceV1(checksum.path))))) continue;
                    const selected = await observe.artifact(file);
                    if (selected === null || (await observe.artifact(internal)) !== selected) continue;
                    candidates.push(dep);
                    break;
                  }
                }
              }
          }
        }
        const observedDepInfo: CargoDepInfoV1[] = [];
        for (const file of new Set(candidates)) {
          const depText = await observe.text(file);
          if (depText === null) {
            if (evidence.kind === "received") throw refuseNativeBuildV1("failed","native-build.compiler-received-candidate-disappeared");
            continue;
          }
          const depSha256 = observe.fileDigest(file)!;
          if (evidence.kind === "received" && producerUnit!.depInfo.find((row) => row.path === file)?.sha256 !== depSha256) throw refuseNativeBuildV1("invalid","native-build.compiler-received-candidate-bytes-differ");
          const sources = cargoDepInfoSourcesV1(depText).map(authoredCargoSourceV1), checksums = cargoDepInfoChecksumsV1(depText).map((row) => ({ ...row, path: authoredCargoSourceV1(row.path) }));
          const relativeSources = sources.filter((source) => !isAbsolute(source)).map((source) => normalize(source));
          const bases: string[] = [];
          for (const base of sourceOwners) {
            if (!relativeSources.some((source) => authoredCargoSourceV1(resolve(base, source)) === targetSource)) continue;
            let valid = true;
            const expected = new Map(checksums.map(row=>[authoredCargoSourceV1(resolve(base,row.path)),row]));
            for (const source of sources) {
              if (isAbsolute(source)) continue;
              const absolute=authoredCargoSourceV1(resolve(base,source)), checksum=expected.get(absolute);
              if (absolute.length > cargoMaximumPathCharactersV1) {
                valid = false;
                break;
              }
              if(!reentersBase(base,source)&&checksum&&this.sourceWitness?.canTransfer(absolute,checksum))continue;
              if ((await observe.kind(absolute)) === null) {
                valid = false;
                break;
              }
            }
            if (valid) bases.push(base);
          }
          observedDepInfo.push({ path: file, sha256: depSha256, baseDirectory: relativeSources.length === 0 ? invocation.cwd : bases.length === 1 ? bases[0]! : null, sources, checksums });
        }
        const depInfo = evidence.kind === "discovery" ? cargoCompilerDepInfoV1(observedDepInfo, targetSource) : observedDepInfo;
        const rows: CargoInputObservationV1[] = [];
        const sourceFiles = [...new Set<string>(depInfo.flatMap((row) => row.sources.filter((source) => isAbsolute(source) || row.baseDirectory !== null).map((source) => authoredCargoSourceV1(resolve(row.baseDirectory ?? invocation.cwd, source)))))];
        const expected = new Map<string,CargoDepInfoChecksumV1>();
        if(this.sourceWitness)for(const dep of depInfo){
          const resolved=dep.baseDirectory===null?dep.checksums.filter(row=>isAbsolute(row.path)):cargoDepInfoResolvedChecksumsV1(dep);
          for(const row of resolved){
            const path=resolve(row.path),previous=expected.get(path);
            if(!this.sourceWitness.covers(path))continue;
            if(previous&&(previous.blake3!==row.blake3||previous.length!==row.length))throw concurrentEditV1("bytes",path,"Compiler dep-info describes inconsistent source bytes","snapshot");
            expected.set(path,row);
          }
        }
        rows.push(...await mapBoundedV1(sourceFiles,CURRENT_PHYSICAL_CONCURRENCY_V1,file=>this.sourceInput(observe,file,expected.get(file))));
        if(closing)await mapBoundedV1(rows,CURRENT_PHYSICAL_CONCURRENCY_V1,async row=>{
          const original=closing.source(row.path);
          if(original===undefined)return;
          let pending=counterparts.get(original);
          if(!pending){pending=this.sourceInput(observe,original,undefined);counterparts.set(original,pending);}
          validateCargoProjectedSourceV1(row,await pending);
          sourcePaths.set(row.path,original);
        });

        const observedAtMs = Date.now();
        const artifacts: CargoArtifactObservationV1[] = [];
        for (const file of message.filenames ?? []) {
          const staging = stagedPaths.get(file);
          if(staging&&typeof staging!=="string"&&staging[cargoStagedCaptureV1]!==true)throw refuseNativeBuildV1("invalid","native-build.original-private-cargo-artifact-capture-required");
          const stagedPath = typeof staging==="string"?staging:staging?.publication;
          const capturedPath = typeof staging==="string"?staging:staging?.capture;
          const sha256 = await observe.artifact(file);
          const stagedSha256 = capturedPath ? await observe.sha256(capturedPath) : null;
          if (capturedPath) this.stagedArtifacts.set(resolve(capturedPath), { sha256: stagedSha256, physical });
          artifacts.push({ path: file, sha256, ...(stagedPath ? { stagedPath, stagedSha256 } : {}) });
        }
        const unit: CargoUnitObservationV1 = { message, depInfo, inputs: rows, observedAtMs, artifacts };
        if (producerUnit && (JSON.stringify(unit.depInfo) !== JSON.stringify(producerUnit.depInfo) || JSON.stringify(unit.inputs) !== JSON.stringify(producerUnit.inputs) || JSON.stringify(unit.artifacts.map((row) => [row.path, row.sha256])) !== JSON.stringify(producerUnit.artifacts.map((row) => [row.path, row.sha256])))) throw refuseNativeBuildV1("invalid","native-build.compiler-received-physical-witnesses-differ");
        await stream.unit(unit);
        observedUnits.push(unit);
        witnessed.push({ message, rows, files: new Set(rows.filter((row) => row.kind === "file").map((row) => resolve(row.path))) });
      }
      await stream.buildScripts(invocation.buildScripts);
      for (const build of invocation.buildScripts) {
        const file = join(build.out_dir, BUILD_RESOURCE_INPUTS_V1);
        const source = await observe.text(file);
        if (source === null) continue;
        const resources: CargoResourceWitnessV1[] = [];
        for (const line of source.split(/\r?\n/u).filter(Boolean)) resources.push(await observe.resource(JSON.parse(line)));
        const row: CargoBuildResourcesV1 = { package_id: build.package_id, out_dir: build.out_dir, path: file, sha256: (await observe.sha256(file))!, observedAtMs: Date.now(), resources };
        await stream.buildResource(row);
        observedResources.push(row);
      }
      const compilerResourceRoot = invocation.buildDirectory ? join(invocation.buildDirectory, COMPILER_RESOURCE_DIRECTORY_V1) : null;
      await stream.compilerResources(compilerResourceRoot);
      const compilerPaths = compilerResourceRoot
        ? [...new Set<string>(witnessed.filter((unit) => !unit.message.target.kind?.includes("proc-macro") && !unit.message.target.kind?.includes("custom-build")).flatMap((unit) => unit.rows.map((row) => row.path)))].filter((file) => basename(file) === COMPILER_RESOURCE_OBSERVATION_V1 && relative(compilerResourceRoot, file).split(sep)[0] !== ".." && !isAbsolute(relative(compilerResourceRoot, file)))
        : [];
      const bind = (identity: any, producer: boolean): Record<string, unknown> | null => {
        if (!identity || ![identity.manifest, identity.source].every((value) => typeof value === "string" && isAbsolute(value))) return null;
        const source = resolve(identity.source);
        const matches = witnessed.filter((unit) => typeof unit.message.manifest_path === "string" && resolve(unit.message.manifest_path) === resolve(identity.manifest) && unit.files.has(source) && (producer ? unit.message.target.kind.includes("proc-macro") : typeof identity.crate === "string" && unit.message.target.name.replaceAll("-", "_") === identity.crate && !unit.message.target.kind.includes("custom-build") && !unit.message.target.kind.includes("proc-macro")));
        return matches.length === 1 ? matches[0]!.message : null;
      };
      for (const file of compilerPaths) {
        const source = await observe.text(file);
        let observation: any;
        try {
          observation = source === null ? null : JSON.parse(source);
        } catch {
          observation = null;
        }
        const resources: CargoResourceWitnessV1[] = [];
        for (const row of Array.isArray(observation?.resources) ? observation.resources : []) resources.push(await observe.resource(row));
        const producer = cargoCompilerIdentityV1(observation?.producer, false), caller = cargoCompilerIdentityV1(observation?.caller, true);
        const row:CargoCompilerResourcesV1={ path: file, sha256: await observe.sha256(file), observedAtMs: Date.now(), producer, caller, producerUnit: bind(producer, true), callerUnit: bind(caller, false), resources };await stream.compilerResource(row);observedCompilerResources.push(row);
      }
      const manifests = new Set<string>([invocation.manifest, ...witnessed.map((unit) => unit.message.manifest_path).filter((value): value is string => typeof value === "string")]);
      const inputPaths = new Set<string>(manifests);
      const ancestorInputs = ["Cargo.toml", ".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain"];
      if (!this.resolverLock) {
        if(selection){if(!control)throw refuseNativeBuildV1("invalid","native-build.actual-cargo-selection-control-required");inputPaths.add(cargoSelectedWorkspaceLockV1(requireAdmittedCargoSelectionV1(selection,invocation.cwd,invocation.manifest,control)));}
        else if(this.selectedWorkspace)inputPaths.add(join(this.selectedWorkspace.root,"Cargo.lock"));
        else ancestorInputs.push("Cargo.lock");
      }
      const visited = new Set<string>();
      for (let file of cargoProvenanceAncestorRootsV1(invocation.cwd,manifests,cargoHome))
        for (;;) {
          if (visited.has(file)) break;
          visited.add(file);
          for (const name of ancestorInputs) inputPaths.add(join(file, name));
          const parent = dirname(file);
          if (parent === file) break;
          file = parent;
        }
      for (const name of ["config.toml", "config"]) inputPaths.add(join(cargoHome, name));
      const lockPath=cargoResolverLockPathV1(invocation.args);
      if(this.resolverLock){
        if(!control)throw refuseNativeBuildV1("failed","native-build.owned-cargo-resolver-lock-provenance-requires-its");
        const selected=cargoResolverLockViewV1(this.resolverLock,control);
        if(lockPath!==selected.path||await observe.sha256(selected.path)!==selected.digest)throw refuseNativeBuildV1("invalid","native-build.actual-consumed-cargo-resolver-lock-differs-from");
        inputPaths.add(selected.path);
      }else if(lockPath)throw refuseNativeBuildV1("failed","native-build.cargo-resolver-lock-provenance-requires-an-original");
      const invocationInputs: CargoInvocationInputV1[] = [];
      for (const file of [...inputPaths].sort()) invocationInputs.push({ path: file, sha256: await observe.sha256(file) });
      await stream.invocationInputs(invocationInputs);
      const observedAtMs=Date.now();await stream.finish(observedAtMs);
      const completed={...invocation,version:1 as const,units:observedUnits,buildResources:observedResources,compilerResources:observedCompilerResources,compilerResourceRoot,invocationInputs,observedAtMs};
      const pendingSnapshot=await this.retainCompletedOutputs(completed,physical,control);
      await physical.checkpoint();
      await handle.close();
      if(discovery!==lease)await discovery.settle();
      await lease.settle();
      await physical.checkpoint();
      this.staged.push({ temporary, destinations, physical });
      staged = true;
      const stagedHandle=Object.freeze({ receiptPath, manifest: invocation.manifest, cwd: invocation.cwd, args: invocation.args, sourcePaths, invocationInputs, units: observedUnits, buildResources: observedResources });const receiptSha256=pendingSnapshot||this.liveSource?sink.sha256():undefined;if(pendingSnapshot)this.pendingSnapshots.set(stagedHandle,Object.freeze({snapshot:pendingSnapshot,sha256:receiptSha256!,byteLength:sink.bytes}));if(this.liveSource)this.originProofs.set(stagedHandle,mintCargoLiveOriginV1(completed,this.liveSource.origin,this.liveSource.workspace,this.liveSource.control,receiptSha256!));return stagedHandle;
    } finally {
      await handle.close().catch(() => undefined);
      if (!staged) await rm(temporary, { force: true });
    }
  }

  /** 🧊️ Seals all physical compiler claims while their pass inputs remain in custody. */
  async seal(): Promise<void> {
    if (this.state !== "open") throw refuseNativeBuildV1("failed","native-build.cargo-provenance-session-is-closed");
    this.state = "sealing";
    try {
      while (this.writing.size) await Promise.allSettled([...this.writing]);
      if (this.writeFailed) throw this.writeFailure;
      await this.recheckCompletedFiles();
      if(this.sourceWitness){
        const shared=sharedProvenanceFilesV1.get(this.custody);
        if(!shared)throw refuseNativeBuildV1("invalid","native-build.actual-component-provenance-source-witness-custody-requi");
        await this.sourceWitness.recheck(shared.control);
      }
      this.state = "sealed";
    } catch (error) {
      this.state = "failed";
      throw error;
    }
  }

  private async recheckStagedArtifacts(): Promise<void> {
    const shared = sharedProvenanceFilesV1.get(this.custody);
    const dirty = new Set<string>();
    await mapBoundedV1([...this.stagedArtifacts], CURRENT_PHYSICAL_CONCURRENCY_V1, async ([path, { sha256, physical }]) => {
      await physical.checkpoint();
      const actual = await lstat(path, { bigint: true }).catch(error => {
        if (["ENOENT", "ENOTDIR"].includes((error as { code?: string }).code ?? "")) return undefined;
        throw error;
      });
      if (!actual && sha256 === null) return;
      if (!actual) throw concurrentEditV1("vanished", path, "Current physical file vanished before transfer", "snapshot");
      if (sha256 === null) throw concurrentEditV1("appeared", path, "Current physical file appeared before transfer", "snapshot");
      const identity = shared?.files.identities.get(path);
      const observed = [actual.dev, actual.ino, actual.size, actual.mtimeNs, actual.ctimeNs];
      if (identity?.every((value, index) => value === observed[index])) return;
      if (shared) {
        if (!identity) throw refuseNativeBuildV1("invalid","native-build.actual-sealed-stage-output-claim-required");
        dirty.add(path);
      } else if ((await observePhysicalFileV1(path, physical.control)).sha256 !== sha256) {
        throw concurrentEditV1("bytes", path, "Current physical bytes changed before transfer", "snapshot");
      }
      await physical.checkpoint();
    });
    if (shared && dirty.size) {
      const outputs = shared.files.subset(dirty);
      await outputs.recheck(shared.control);
      for (const [path, row] of outputs.observedReads().files) {
        const claim = outputs.claims.get(path)!;
        for (let read = 0; read < row.reads; read++) shared.files.counted(claim);
      }
    }
  }

  /** 📪️ Publishes every sealed receipt and its ledger copies by atomic renames. */
  async close(): Promise<void> {
    if (this.state !== "open" && this.state !== "sealed") throw refuseNativeBuildV1("failed","native-build.cargo-provenance-session-is-closed");
    const copies: string[] = [];
    try {
      const sealed = this.state === "sealed";
      if (!sealed) await this.seal();
      this.state = "closing";
      if (sealed) await this.recheckStagedArtifacts();
      for (const row of this.staged) {
        await row.physical.checkpoint();
        for (const file of row.destinations.slice(1)) {
          await mkdir(dirname(file), { recursive: true });
          await row.physical.checkpoint();
          const copy = receiptTemporaryName(file);
          copies.push(copy);
          await copyFile(row.temporary, copy);
          await row.physical.checkpoint();
        }
      }
      let next = 0;
      for (const row of this.staged) {
        await row.physical.checkpoint();
        await rename(row.temporary, row.destinations[0]!);
        await row.physical.checkpoint();
        for (const file of row.destinations.slice(1)) { await rename(copies[next++]!, file); await row.physical.checkpoint(); }
      }
      this.state = "closed";
    } catch (error) {
      this.state = "failed";
      throw error;
    } finally {
      for (const copy of copies) await rm(copy, { force: true });
      if (this.state !== "closed") for (const row of this.staged) await rm(row.temporary, { force: true });
    }
  }

  /** 🗑️ Removes every staged temporary receipt of a session that will not close. */
  async discard(): Promise<void> {
    if (this.state === "closed") return;
    this.state = "failed";
    while(this.writing.size)await Promise.allSettled([...this.writing]);
    for (const row of this.staged) await rm(row.temporary, { force: true });
  }
}

/** 💾️ Observes one completed Cargo invocation under complete current physical authority and publishes its receipt: a one-invocation {@link CargoProvenanceSessionV1}, observed again from a fresh `physical` owner (the `snapshot` layer of the churn policy) when another process edits an input while it is observed.
 * @see ../../../📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json
 * @see ./🧾️receipt/🟦️.ts
 */
export async function writeCompletedCargoInvocationProvenanceV1(receiptPath: string, invocation: CargoInvocationSourceV1, stagedPaths: ReadonlyMap<string, string>, cargoHome: string, physical: () => CurrentPhysicalPortV1, churn?: ChurnOptionsV1, ownedLock?:Readonly<{lock:CargoResolverLockV1;control:CompilerAdmissionControl}>,beforePublish?:(staged:CargoProvenanceStagedV1)=>Promise<void>,selectedWorkspace?:Readonly<{root:string}>): Promise<CargoProvenanceStagedV1> {
  return retryOnConcurrentEditV1("snapshot", async () => {
    const session = new CargoProvenanceSessionV1(portProvenanceCustodyV1(physical()),undefined,undefined,ownedLock?.lock,undefined,selectedWorkspace);
    try {
      const staged = await session.write(receiptPath, invocation, stagedPaths, cargoHome,ownedLock?.control);
      await beforePublish?.(staged);
      await session.close();
      return staged;
    } finally {
      await session.discard();
    }
  }, churn);
}

/** 🔍️ Settles generated-source debt from checked metadata under the original compiler writer. */
export async function verifyCompletedCargoCheckSourcesV1(receipt: string, invocation: CargoInvocationSourceV1, cargoHome: string, physical: () => CurrentPhysicalPortV1, graph: CargoCompilationGraphV1, deferred: DeferredCargoSourcesV1, root: string, control: CompilerAdmissionControl): Promise<void> {
  if (invocation.args[0] !== "check" || invocation.status !== 0 || invocation.cancelled) throw Error("Successful original Cargo check required");
  if (!deferred.size) return;
  for (const {message} of invocation.units) {
    if (!Array.isArray(message.filenames) || !message.filenames.length || message.filenames.some((file: unknown) => typeof file !== "string" || !isAbsolute(file))) throw Error("Exact Cargo check artifact paths required");
    for (const file of message.filenames) requireNativeStoragePathV1(root,file);
  }
  for (const script of invocation.buildScripts) {
    if (typeof script.out_dir !== "string" || !isAbsolute(script.out_dir)) throw Error("Exact Cargo check build script output directory required");
    requireNativeStoragePathV1(root,script.out_dir);
  }
  await retryOnConcurrentEditV1("snapshot",async()=>{
    const session=new CargoProvenanceSessionV1(portProvenanceCustodyV1(physical()));
    try {
      const completed=await session.write(receipt,invocation,new Map(),cargoHome,control);
      await verifyCargoGeneratedSourcesV1(graph,deferred,completed.units,invocation.buildScripts,root,control);
      await session.seal();
    } finally {await session.discard();}
  },{signal:control.signal});
}

async function captureCargoArtifacts(manifest: string, args: string[], policy: CargoArtifactBuildPolicyV1, options: CargoArtifactBuildOptionsV1,targetDirectory:string,withWriter:<T>(body:()=>Promise<T>)=>Promise<T>,sourceAdmissionStartedMs:number,admittedSources:()=>Iterable<CargoAdmittedSourceV1>,admittedUnits:readonly CargoCompilationUnitV1[],recheck:(witness?:CargoSourceWitnessV1)=>Promise<void>,verifySources:(units:readonly CargoUnitObservationV1[],scripts:readonly Readonly<Record<string,unknown>>[],witness?:CargoSourceWitnessV1)=>Promise<void|ConcurrentEditErrorV1>,recheckRecipe:()=>Promise<void>,workspaceRoot:string|undefined,resolverLock?:CargoResolverLockV1): Promise<void|ConcurrentEditErrorV1|HostWardenCancelledErrorV1> {
  options.control.signal?.throwIfAborted();
  const selectedWorkspace=workspaceRoot?Object.freeze({root:workspaceRoot}):undefined;if(selectedWorkspace)issuedCargoWorkspaceSelectionsV1.add(selectedWorkspace);
  const path = resolve(manifest);
  const sourceRoot = dirname(path);
  const staging = options.observationOutput?cargoObservationOutputV1(options.observationOutput,policy.buildDirectory):resolve(sourceRoot, options.output!);
  requireNativeStoragePathV1(options.storage.backing.root,staging);
  const captureParent = policy.captureDirectory;
  mkdirSync(captureParent, { recursive: true });
  const capture = mkdtempSync(join(captureParent, "cargo-artifacts-"));
  if(options.retainCompilationBytes!==undefined)for(const file of[join(capture,"q","0".repeat(64)),join(capture,"q","r"+"0".repeat(64),"receipt.json")])requireNativeStoragePathV1(options.storage.backing.root,requireMaterializedPathV1(file));
  const owner = relative(policy.cwd, path).split(sep).join("/");
  const files = new Map<string, string>();let capturedBytes=0;
  const provenanceRoot = (options.environment ?? process.env).SEMIO_TEST_ARTIFACT_DIR;
  const units: any[] = [], buildScripts: any[] = [], stagedNames = new Map<string, string>();
  let sourceWitness:CargoSourceWitnessV1|undefined;
  const failedPackages=new Set<string>(),admittedDigests=new Map<string,string>(),announcedEqualSources=new Set<string>(),deferredSourceChanges=new Set<string>();
  const sourceAttempt=new CargoSourceAttemptV1(admittedDigests);
  let snapshotRows:ReadonlyMap<string,string>|undefined;
  let primaryExecutable: string | undefined,observationAttempted=false,primaryFailed=false,primaryFailure:unknown,completedCompilation:CompletedCargoCompilationViewV1|undefined,liveOrigin:CargoLiveOriginProofV1|undefined;
  let cancelled = false;
  let sourceDrift:ConcurrentEditErrorV1|undefined,failedPlanEdit:ConcurrentEditErrorV1|undefined,completedPlanEdit:ConcurrentEditErrorV1|void=undefined;
  let driftDiagnostic:Promise<void>|undefined;
  let forceKill: ReturnType<typeof setTimeout> | undefined;
  const delimiter = args.indexOf("--"),
    compilerArgs = delimiter < 0 ? [] : args.slice(delimiter),
    unboundCargoArgs = delimiter < 0 ? args : args.slice(0, delimiter),
    cargoArgs=resolverLock?cargoResolverLockArgumentsV1(resolverLock,options.control,unboundCargoArgs):unboundCargoArgs;
  const builtAtMs = Date.now();
  const commandPort = options.commandPort ?? { command: "cargo", args: [] };
  let status:Promise<number>|undefined;const captureOptions=options;
  try{
  if(options.liveSourceOrigin){const rows=readFileSync(join(policy.cwd,checkoutSnapshotProtocolV1().rowsName)),receipt=await requireCheckoutSnapshotRootV1(policy.cwd,options.liveSourceOrigin.workspace,options.environment??process.env);if(createHash("sha256").update(rows).digest("hex")!==receipt.digest)throw refuseNativeBuildV1("invalid","native-build.authenticated-checkout-snapshot-rows-required");snapshotRows=new Map(rows.toString("utf8").split("\n").map(line=>line.split("\t")).filter(parts=>parts[0]==="f"&&parts[1]!==undefined&&parts[2]!==undefined).map(parts=>[parts[1]!,parts[2]!] as const));if(!options.retainConsumedSources)for(const {path,digest} of admittedSources()){const previous=admittedDigests.get(path);if(previous!==undefined&&previous!==digest)throw concurrentEditV1("bytes",path,"Admitted source digests disagree","build");admittedDigests.set(path,digest);}}
  if(options.retainConsumedSources)sourceWitness=new CargoSourceWitnessV1(policy.cwd,join(capture,"cs"),options.storage,options.control,Math.floor(options.retainCompilationBytes!/2));
  const endWait=phaseLedgerV1().begin("wait:capacity");
  const compilerFailure=await withWriter(async()=>{
    const inherited=options.environment??process.env,jobserver=cargoJobserverInheritedV1(inherited),limit=localCargoJobserverTokensV1(1024,inherited);
    const {request,decision,host}=await compileUnitsForHostV1({environment:options.environment,signal:options.control.signal,needed:!jobserver&&limit<1024?limit:undefined,targets:admittedUnits});
    const operation="cargo "+(options.command??"build"),languages=nativeProgressLanguagesV1(options.environment??process.env);
    const report=(message:"planned"|"leased",values:Readonly<Record<string,string|number>>):void=>{
      try{for(const language of languages)process.stderr.write(describeCompileUnitsV1(language,message,{operation,cores:host.cores,...values})+"\n");}catch{}
    };
    report("planned",{preferred:decision.preferred,minimum:decision.minimum,reason:decision.reason});
    const waitStarted=performance.now();
    return withCompilerCapacityScopeV1({request,directory:policy.leaseDirectory,control:options.control,environment:options.environment},async(facts,control)=>{
  endWait();
  report("leased",{granted:facts.parallelism,seconds:Math.round((performance.now()-waitStarted)/1000)});
  const baseEnvironment:Record<string,string|undefined>={...inherited,SEMIO_COMPILER_PARALLELISM:String(facts.parallelism)};delete baseEnvironment.SEMIO_COMPILER_CAPACITY_HELD;
  const run=async(compilerEnvironment:Readonly<Record<string,string|undefined>>)=>{const environment={...compilerEnvironment},options={...captureOptions,control,environment};compilerAdmissionBudgetV1(control);
  const closing=resolverLock?undefined:closeCargoPlanningV1({root:policy.cwd,cwd:policy.cwd,args:[options.command ?? "build","--locked","--manifest-path",path,...cargoArgs,...compilerArgs],environment,signal:control.signal});
  await measureV1<unknown>("lock-current",()=>resolverLock?recheckCargoResolverLockV1(resolverLock,control):closing?Promise.resolve():ensureCargoLockCurrentV1({ workspaceRoot: policy.cwd, cwd: policy.cwd, program: commandPort.command, prefix: commandPort.args, args: [options.command ?? "build", "--manifest-path", path], environment, control, force: false,lockCustody:{leaseDirectory:policy.leaseDirectory,receiptWorkspace:options.ledgerWorkspace??options.liveSourceOrigin?.workspace??policy.cwd,immutable:resolve(options.ledgerWorkspace??options.liveSourceOrigin?.workspace??policy.cwd)!==resolve(policy.cwd)} }));
  checkResourceLeaseControl(control);
  const physical=()=>cargoProvenancePhysicalControlV1({cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control),onProgress:()=>checkResourceLeaseControl(control)});
  const witness=sourceWitness;
  try{
    await measureV1("recheck:spawn-recipe",recheckRecipe);
    checkResourceLeaseControl(control);
    if(witness)await measureV1("capture:admitted-sources",async()=>{
      await captureAdmittedCargoSourcesV1(witness,admittedSources(),admittedDigests,{...physical(),maxBytes:rustSourceFileCeilingV1(options.sourceBoundary.maxSourceBytes)},control);
    });
  }catch(error){
    checkResourceLeaseControl(control);
    const edit=concurrentEditErrorOfV1(error);if(edit)return edit;
    throw error;
  }
  checkResourceLeaseControl(control);
  const pool=jobserver?undefined:await openCargoJobPoolV1({environment:options.environment??process.env,granted:facts.parallelism,report:line=>{try{process.stderr.write(line+"\n");}catch{}}});
  const releaseCompilerProgress=createReleaseCompilerProgressV1(options.compilerRecordOutput);
  await announcedSnapshotRebaseV1({buildDirectory:policy.buildDirectory,root:policy.cwd,check:()=>checkResourceLeaseControl(control),languages:nativeProgressLanguagesV1(environment),say:line=>{process.stderr.write(line+"\n");}});
  const endCargo=phaseLedgerV1().begin("cargo"),cargoStartedMs=Date.now();const closedArguments=closing?.arguments([options.command ?? "build","--locked","--manifest-path",path,...cargoArgs,...cargoTimingsArgumentsV1(options.command,environment),"--message-format=json-render-diagnostics",...compilerArgs]);const child = spawn(commandPort.command, closedArguments?[...commandPort.args,...closedArguments]:[...commandPort.args, options.command ?? "build", "--locked", "--manifest-path", path, ...cargoArgs, ...cargoTimingsArgumentsV1(options.command,environment), "--message-format=json-render-diagnostics", ...compilerArgs], {windowsHide:true,
    cwd: policy.cwd,
    env: { ...(pool?.environment ?? options.environment ?? process.env), SEMIO_COMPILER_RESOURCE_ROOT: join(policy.buildDirectory, COMPILER_RESOURCE_DIRECTORY_V1), CARGO_TARGET_DIR:targetDirectory, CARGO_BUILD_BUILD_DIR: policy.buildDirectory },
    detached: process.platform !== "win32",
    stdio: ["inherit", "pipe", "pipe"],
  });
  let launchFailed=false,exitCode:number|null=null,diagnostics:BoundedDiagnosticsV1=undefined as unknown as BoundedDiagnosticsV1,diagnosticsFailed=false,diagnosticsFailure:unknown;const builtUnits:string[][]=[];
  status=new Promise<number>(accept=>{child.once("error",error=>{launchFailed=true;console.error(error.message);});child.once("close",(code,signal)=>{exitCode=code;try{diagnostics?.processExit(code,signal);}catch(error){diagnosticsFailed=true;diagnosticsFailure=error;}finally{accept(code??1);}});});
  if(pool)void status.finally(()=>pool.close());
  try{
  const diagnosticsPath = join(policy.buildDirectory, "semio-cargo-logs", `${basename(capture)}.log`);
  mkdirSync(dirname(diagnosticsPath), { recursive: true });
  const diagnosticsLog = openSync(diagnosticsPath, "w");
  let diagnosticsOpen = true;
  diagnostics = new BoundedDiagnosticsV1(diagnosticsLog, (line) => process.stderr.write(`${line}\n`));
  const diagnosticsDrained = new Promise<void>((accept) => { createInterface({ input: closedArguments ? closing!.stream(child.stderr!) : child.stderr!, crlfDelay: Infinity }).on("line", (line) => diagnostics.line(line)).once("close", accept); });
  let stopLiveSourceWatch:ReturnType<typeof watchCargoSourceDriftV1>|undefined;
  const cancel = (reason: "source-drift"|"control-abort"|"deadline"|"capture-failure"): void => {
    if (!cancelled) publishCargoArtifactCancellationV1(line=>{process.stderr.write(line);},reason);
    cancelled = true;
    void stopSourceWatch();
    void stopLiveSourceWatch?.();
    terminateOwnedChildTree(child);
  };
  const stopSourceWatch=watchCargoSourceDriftV1(admittedSources(),sourceAdmissionStartedMs,mismatch=>{
    if(cancelled||options.control.signal.aborted||child.exitCode!==null||child.signalCode!==null)return false;
    if(deferCargoSourceDriftV1(sourceWitness,deferredSourceChanges,mismatch,options.control,announcedEqualSources.has(mismatch.path)?"announced":"pending"))return false;
    sourceDrift=concurrentEditV1("input",mismatch.path,"Running Cargo Source differs from admitted artifact plan: "+JSON.stringify(mismatch),"build");
    driftDiagnostic=publishCargoSourceDriftV1(options.control,mismatch);
    cancel("source-drift");
  });
  if(options.liveSourceOrigin)stopLiveSourceWatch=watchCargoSourceDriftV1([],sourceAdmissionStartedMs,mismatch=>{
    if(cancelled||options.control.signal.aborted||child.exitCode!==null||child.signalCode!==null)return false;
    sourceDrift=liveCargoOriginMismatchV1(mismatch);
    driftDiagnostic=publishCargoSourceDriftV1(options.control,mismatch);
    cancel("source-drift");
  });
  if(stopLiveSourceWatch&&snapshotRows){const selected=selectedLiveCargoWorkspaceLockV1(options.liveSourceOrigin,policy.cwd,selectedWorkspace?.root,Boolean(resolverLock),snapshotRows);if(selected)stopLiveSourceWatch.add(selected);}
  const stopSourceWatchOnExit=()=>{void stopSourceWatch();void stopLiveSourceWatch?.();};
  child.once("exit",stopSourceWatchOnExit);
  const onAbort = ():void => cancel("control-abort");
  options.control.signal?.addEventListener("abort", onAbort, { once: true });
  if (options.control.signal?.aborted) onAbort();
  const stopDeadline = watchResourceLeaseControlDeadlineV1(options.control, () => cancel(options.control.signal.aborted?"control-abort":"deadline"));
  const stopProgress = startNativeProgress(`artifact-rust:${owner}:build`);
    try {
      try {
        for await (const line of createInterface({ input: closedArguments ? closing!.stream(child.stdout!) : child.stdout!, crlfDelay: Infinity })) {
          let message;
          try {
            message = JSON.parse(line);
          } catch {
            writeCargoArtifactDiagnosticV1(options,line);
            continue;
          }
          diagnostics.compilerMessage(message);
          if(options.liveSourceOrigin&&snapshotRows)recordFailedCargoPackageV1(message,admittedUnits,failedPackages);
          if (cargoCompilerRecordDiagnosticV1(message.reason,provenanceRoot,options.compilerRecordOutput)) writeCargoArtifactDiagnosticV1(options,line);
          if (message.reason === "build-script-executed") buildScripts.push(message);
          if (message.reason === "compiler-artifact" && Array.isArray(message.filenames)) builtUnits.push(message.filenames.filter((file: unknown): file is string => typeof file === "string"));
          if (message.reason === "compiler-artifact") units.push({ message,evidence:{version:1,kind:"discovery",paths:[],producer:null} });
          const releaseActivity=releaseCompilerProgress?.observe(message);
          if(releaseActivity)await control.publish(releaseActivity);
          if (message.reason !== "compiler-artifact" || message.target?.kind?.includes("custom-build")) continue;
          if(stopLiveSourceWatch&&snapshotRows){const announced=announcedLiveCargoSourceV1(options.liveSourceOrigin,policy.cwd,policy.buildDirectory,targetDirectory,admittedDigests,snapshotRows,message);if(announced)stopLiveSourceWatch.add(announced);}
          if(sourceWitness&&typeof message.package_id==="string"&&message.package_id.startsWith("path+file:")&&Array.isArray(message.filenames)&&message.filenames.every((file:unknown)=>typeof file==="string")){
            const executable=typeof message.executable==="string"&&isAbsolute(message.executable)?resolve(message.executable):undefined;
            const unit=JSON.stringify([...message.filenames].sort()),witness=sourceWitness;
            const source=message.target?.src_path,announcement=message.fresh===false&&typeof source==="string"&&isAbsolute(source)?{cargoWorkspace:policy.cwd,targetSource:resolve(source),sinceMs:cargoStartedMs}:undefined;
            let mismatch:CargoSourceDriftV1|undefined;
            const conflict=await sourceAttempt.recordArtifact(unit,message.filenames,[policy.buildDirectory,targetDirectory],physical(),control,claim=>{
              const digest=admittedDigests.get(claim.path);
              if(digest===undefined)return;
              if(witness.matchesAdmitted(claim,digest)){
                announcedEqualSources.add(claim.path);
                if(announcement&&stopLiveSourceWatch&&options.liveSourceOrigin){
                  const inside=(root:string)=>{const tail=relative(root,claim.path);return tail!==""&&!isAbsolute(tail)&&tail.split(sep)[0]!=="..";};
                  if(inside(policy.cwd)&&!inside(policy.buildDirectory)&&!inside(targetDirectory)){
                    const tail=relative(policy.cwd,claim.path);
                    stopLiveSourceWatch.add({path:join(resolve(options.liveSourceOrigin.workspace),tail),digest});
                  }
                }
              }
              else if(announcement)mismatch??=witness.admittedDrift(claim,digest);
            },executable,announcement);
            const rejected=conflict??mismatch;
            if(rejected&&!sourceDrift&&!cancelled){
              const detail=conflict?"Cargo units consumed incompatible source checksums: ":"Completed Cargo unit consumed bytes that differ from admission: ";
              sourceDrift=concurrentEditV1("bytes",rejected.path,detail+JSON.stringify(rejected),"build");
              driftDiagnostic=publishCargoSourceDriftV1(options.control,rejected);
              cancel("source-drift");
              break;
            }
          }
          const packageUrl = message.package_id?.split("#")[0]?.replace(/^path\+/, "");
          const bin = args.indexOf("--bin"),
            example = args.indexOf("--example");
          const selected =
            bin >= 0
              ? message.target?.kind?.includes("bin") && message.target.name === args[bin + 1]
              : example >= 0
                ? message.target?.kind?.includes("example") && message.target.name === args[example + 1]
                : args.includes("--bins")
                  ? message.target?.kind?.includes("bin")
                  : true;
          const primary = selected && packageUrl !== undefined && packageUrl.startsWith("file:") && resolve(fileURLToPath(packageUrl)) === sourceRoot;
          if (primary && typeof message.executable === "string") primaryExecutable = message.executable;
          for (const file of message.filenames ?? []) {
            requireNativeStoragePathV1(options.storage.backing.root,file);
            if (file.endsWith(".d")) continue;
            if (primary && options.deliverables && !options.deliverables.some((extension) => file.endsWith(extension))) continue;
            const library = primary && file.endsWith(".rmeta") ? message.filenames.find((candidate: string) => candidate.endsWith(".rlib")) : undefined;
            const name = (library ? library.replace(/\.rlib$/, ".rmeta") : file).split(/[\\/]/).at(-1)!;
            const key = primary ? name : /\.(rlib|rmeta|so|dylib|dll|lib)$/.test(file) ? `deps/${name}` : undefined;
            if (!key) continue;
            stagedNames.set(file, key);
            if (!primary) {
              continue;
            }
            const extent=lstatSync(file);if(!extent.isFile()||extent.isSymbolicLink()||!Number.isSafeInteger(extent.size)||files.has(key)||files.size>=captureSourceSchema.properties.maximumFiles.const||extent.size>captureSourceSchema.properties.maximumBytes.const-capturedBytes)throw refuseNativeBuildV1("invalid","native-build.finite-declared-compiler-capture-extent-required");capturedBytes+=extent.size;
            const captured = join(capture, key);
            mkdirSync(dirname(captured), { recursive: true });
            copyFileSync(file, captured);
            chmodSync(captured, lstatSync(file).mode & 0o777);
            files.set(key, captured);
          }
        }
      } catch (error) {
        cancel("capture-failure");
        await status;
        throw error;
      }
      const compilerStatus = await status;endCargo();recordDepInfoUsedV1(captureOptions.environment??process.env,policy.cwd,policy.cwd,builtUnits);recordCargoRunV1(targetDirectory,environment,cargoStartedMs);
      await diagnosticsDrained;
      diagnostics.persistExit();
      diagnosticsOpen = false;
      closeSync(diagnosticsLog);
      for (const row of diagnostics.finish(compilerStatus !== 0 || cancelled, diagnosticsPath)) process.stderr.write(`${row}\n`);
      if (compilerStatus === 0 && !cancelled && diagnostics.suppressed === 0) rmSync(diagnosticsPath, { force: true });
      if (compilerStatus !== 0 || cancelled) {
        const cancels=child.pid===undefined||launchFailed?[]:cargoWardenCancelsV1(child.pid,cargoStartedMs,compilerStatus,cancelled||options.control.signal.aborted,readHostWardenCancelsSinceV1(cargoStartedMs));
        if(cancels.length){observationAttempted=true;return new HostWardenCancelledErrorV1(cancels);}
        const failure=refuseNativeBuildV1("failed","native-build.cargo-artifact-build",{value:String(cancelled ? "cancelled" : "failed"),owner:String(owner),value2:String(diagnostics.failureReason ? "\n" + diagnostics.failureReason : "")},(cause=>cause?{cause}:undefined)(cargoArtifactDiskFullEvidenceV1(diagnostics,cancelled||options.control.signal.aborted,launchFailed)??cargoArtifactTempfailEvidenceV1(diagnostics,compilerStatus,cancelled||options.control.signal.aborted,launchFailed)));
        if(!cancelled&&!launchFailed&&exitCode!==null)return failure;
        throw failure;
      }
      if (diagnosticsFailed) throw diagnosticsFailure;
      const releaseActivity=releaseCompilerProgress?.finish();
      if(releaseActivity)await control.publish(releaseActivity);
    } finally {
      child.removeListener("exit",stopSourceWatchOnExit);
      await stopSourceWatch();
      await stopLiveSourceWatch?.();
      await driftDiagnostic;
      if (diagnosticsOpen) { await diagnosticsDrained; diagnostics.persistExit(); closeSync(diagnosticsLog); }
      endCargo();stopProgress();
      if (forceKill) clearTimeout(forceKill);
      options.control.signal?.removeEventListener("abort", onAbort);
      stopDeadline();
    }
  }catch(error){terminateOwnedChildTree(child);await status;if(sourceDrift&&!options.control.signal.aborted)return sourceDrift;throw error;}finally{if(child.exitCode===null&&child.signalCode===null)terminateOwnedChildTree(child);await status;}
  };
  const targetIndex=cargoArgs.indexOf("--target"),target=cargoArgs.find(arg=>arg.startsWith("--target="))?.slice(9)??(targetIndex<0?undefined:cargoArgs[targetIndex+1])??"host";
  return captureOptions.scheduler?withArtifactCompilerAdmissionV1({scheduler:captureOptions.scheduler,environment:baseEnvironment,parallelism:facts.parallelism,profile:policy.mode,target,control,leaseDirectory:policy.leaseDirectory},run):run(baseEnvironment);
  });
  });
    if(compilerFailure instanceof HostWardenCancelledErrorV1)throw compilerFailure;
    if(compilerFailure instanceof ConcurrentEditErrorV1){failedPlanEdit=compilerFailure;throw compilerFailure;}
    if(compilerFailure){
      if(!options.control.signal.aborted&&options.liveSourceOrigin&&snapshotRows){
        const physical=cargoProvenancePhysicalControlV1({cancelled:()=>options.control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(options.control),onProgress:()=>checkResourceLeaseControl(options.control)});
        const mismatch=await failedLiveCargoSourceV1(policy.cwd,options.liveSourceOrigin.workspace,admittedDigests,snapshotRows,admittedUnits,failedPackages,()=>options.control.signal.aborted,path=>observePhysicalFileV1(path,{...physical,maxBytes:rustSourceFileCeilingV1(options.sourceBoundary.maxSourceBytes)}));
        if(mismatch&&!options.control.signal.aborted){failedPlanEdit=liveCargoOriginMismatchV1(mismatch);await publishCargoSourceDriftV1(options.control,mismatch);}
      }
      if(!failedPlanEdit&&!options.control.signal.aborted)try{await recheck();}catch(error){failedPlanEdit=concurrentEditErrorOfV1(error);}
      if(failedPlanEdit)writeCargoArtifactDiagnosticV1(options,"[cargo-build-failure] "+JSON.stringify({manifest:path,compiler:compilerFailure.message,drift:failedPlanEdit.message}));
      throw compilerFailure;
    }
    if (files.size === 0) throw refuseNativeBuildV1("failed","native-build.cargo-emitted-no-final-artifacts-for",{owner:String(owner)});
    const receipt=await measureV1("provenance",()=>observeCompleted(true));
    if(receipt instanceof ConcurrentEditErrorV1)completedPlanEdit=receipt;
    else{
      await measureV1("custody",()=>withCompletedCargoArtifactCaptureV1(owner,files,stagedNames,receipt,{...options,consume:capture=>measureV1("consume",()=>options.consume(capture))},completedCompilation,liveOrigin));
      await recheck(sourceWitness);
    }
  } catch(error){primaryFailed=true;primaryFailure=error;}
  finally {
    try{if(status&&!sourceDrift&&!failedPlanEdit&&!observationAttempted)await observeCompleted();}catch(error){if(!primaryFailed){primaryFailed=true;primaryFailure=error;}}
    try{rmSync(capture,{recursive:true,force:true});}catch(error){if(cargoCleanupSupersedesV1(primaryFailed,primaryFailure)){primaryFailed=true;primaryFailure=error;}}
  }
  if(failedPlanEdit)return failedPlanEdit;
  if(primaryFailure instanceof HostWardenCancelledErrorV1)return primaryFailure;
  if(primaryFailed)throw primaryFailure;
  return completedPlanEdit;
  async function observeCompleted(publish=false):Promise<string|ConcurrentEditErrorV1>{
    if(!status)throw refuseNativeBuildV1("invalid","native-build.actual-cargo-compiler-terminal-observation-required");
    observationAttempted=true;
    const physicalOwner=()=>new CurrentPhysicalOwnerV1(policy.cwd,cargoProvenancePhysicalControlV1({cancelled:()=>options.control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(options.control),onProgress:cargoProvenanceProgressSinkV1(cargoProvenanceConsoleSinkV1("provenance",options.environment??process.env,line=>writeCargoArtifactDiagnosticV1(options,line)))}));
    const receipt=join(provenanceRoot??join(policy.buildDirectory,"semio-cargo-provenance"),`cargo-unit-provenance-${basename(capture)}.json`);
    const invocation={manifest:path,cwd:policy.cwd,command:commandPort.command,args:[...commandPort.args,options.command??"build","--locked","--manifest-path",path,...cargoArgs,"--message-format=json-render-diagnostics",...compilerArgs],buildDirectory:policy.buildDirectory,builtAtMs,status:await status,cancelled,units,buildScripts};
    const cargoHome=resolve(options.environment!.CARGO_HOME!),churn={signal:options.control.signal};
    const targets=[...stagedNames].filter(([,key])=>files.has(key));
    if(!publish){
      const stagedPaths=new Map(targets.map(([origin,key])=>[origin,join(staging,key)]));
      await writeCompletedCargoInvocationProvenanceV1(receipt,invocation,stagedPaths,cargoHome,physicalOwner,churn,resolverLock?{lock:resolverLock,control:options.control}:undefined,undefined,selectedWorkspace);
      options.provenance?.(receipt);
      return receipt;
    }
    const stagedPaths=new Map(targets.map(([origin,key])=>[origin,{[cargoStagedCaptureV1]:true as const,publication:join(staging,key),capture:files.get(key)!}]));
    const retainedBytes=options.retainCompilationBytes;
    const prepared=await retryOnConcurrentEditV1("snapshot",async attempt=>{
      const physical=physicalOwner(),directory=join(capture,"q",String(attempt));
      const liveSource=options.liveSourceOrigin?{origin:{version:1 as const,workspace:policy.cwd,mode:policy.mode,manifest:path,cwd:policy.cwd,buildDirectory:policy.buildDirectory,targetDirectory,cargoHome},workspace:resolve(options.liveSourceOrigin.workspace),control:options.liveSourceOrigin.control}:undefined;
      if(liveSource)issuedLiveCargoSourcesV1.add(liveSource);
      const session=retainedBytes===undefined
        ?new CargoProvenanceSessionV1(portProvenanceCustodyV1(physical,()=>continueCargoProvenancePhysicalControlV1(physical.control)),undefined,undefined,resolverLock,liveSource,selectedWorkspace)
        :new CargoProvenanceSessionV1(sharedProvenanceCustodyV1(policy.cwd,()=>physical.control),{workspace:policy.cwd,mode:policy.mode,buildDirectory:policy.buildDirectory,targetDirectory,cargoHome,directory,maximumBytes:retainedBytes-(sourceWitness?.retainedBytes??0),storage:options.storage,control:options.control},sourceWitness,resolverLock,liveSource,selectedWorkspace);
      try{
        const staged=await measureV1("provenance:observe",()=>session.write(receipt,invocation,stagedPaths,cargoHome,options.control));
        await measureV1("provenance:seal",()=>session.seal());
        return {session,staged};
      }catch(error){
        try{await session.discard();if(retainedBytes!==undefined)rmSync(directory,{recursive:true,force:true});}
        catch(cleanup){throw new AggregateError([error,cleanup],"Compiler observation and cleanup failed");}
        throw error;
      }
    },churn).catch(error=>{
      const edit=concurrentEditErrorOfV1(error);if(!churn.signal.aborted&&edit)return edit;
      throw error;
    });
    if(prepared instanceof ConcurrentEditErrorV1)return prepared;
    const {session,staged}=prepared;
    try{
      const edit=await measureV1("consume:source-digests",()=>verifySources(staged.units,buildScripts,sourceWitness)).catch(error=>{
        const edit=concurrentEditErrorOfV1(error);if(!churn.signal.aborted&&edit)return edit;
        throw error;
      });
      if(edit)return edit;
      const observations=new Map<string,CargoArtifactObservationV1>();
      for(const unit of staged.units)for(const artifact of unit.artifacts)if(stagedPaths.has(artifact.path)){
        if(observations.has(artifact.path))throw refuseNativeBuildV1("failed","native-build.conflicting-cargo-publication-artifact-observations");
        observations.set(artifact.path,artifact);
      }
      const expected=new Map<string,string>();
      for(const [origin,key] of targets){
        const artifact=observations.get(origin);
        if(!artifact?.sha256||artifact.stagedSha256!==artifact.sha256)throw refuseNativeBuildV1("failed","native-build.captured-bytes-lack-one-exact-actual-compiler");
        expected.set(key,artifact.sha256);
      }
      liveOrigin=session.liveOrigin(staged);
      if(options.liveSourceOrigin&&!liveOrigin)throw refuseNativeBuildV1("invalid","native-build.completed-cargo-live-source-proof-required");
      const proof=liveOrigin,receiptSha256=proof?cargoLiveOriginsV1.get(proof)!.receiptSha256:undefined;
      if (options.sourcesRecord !== undefined) {
        if (primaryExecutable === undefined) throw refuseNativeBuildV1("failed","native-build.cargo-emitted-no-executable-to-record-the",{owner:String(owner)});
        const record: CargoBinarySourcesV1 = { schema: CARGO_BINARY_SOURCES_SCHEMA_V1, builtAtMs, sources: proof ? cargoLiveRecordSourcesV1(cargoDepInfoSourcesV1(readFileSync(`${primaryExecutable.replace(/\.exe$/u, "")}.d`, "utf8")), cargoLiveOriginsV1.get(proof)!.source, cargoLiveOriginsV1.get(proof)!.origin, cargoLiveOriginsV1.get(proof)!.rows) : cargoDepInfoSourcesV1(readFileSync(`${primaryExecutable.replace(/\.exe$/u, "")}.d`, "utf8")) };
        if (record.sources.length === 0) throw refuseNativeBuildV1("failed","native-build.cargo-dep-info-names-no-sources-for",{owner:String(owner)});
        if(files.has(options.sourcesRecord))throw refuseNativeBuildV1("failed","native-build.source-record-conflicts-with-a-compiler-deliverable");
        const captured = join(capture, options.sourcesRecord);
        const bytes = Buffer.from(JSON.stringify(record)+"\n","utf8");
        expected.set(options.sourcesRecord,createHash("sha256").update(bytes).digest("hex"));
        writeFileSync(captured,bytes,{flag:"wx"});
        files.set(options.sourcesRecord, captured);
      }
      for(const [name,text] of Object.entries(options.stagedRecords??{})){
        if(files.has(name)||!/^[A-Za-z0-9._-]+$/u.test(name))throw refuseNativeBuildV1("invalid","native-build.staged-record-conflicts-with-a-compiler-deliverable");
        const captured=join(capture,name),bytes=Buffer.from(text,"utf8");
        expected.set(name,createHash("sha256").update(bytes).digest("hex"));
        writeFileSync(captured,bytes,{flag:"wx"});
        files.set(name,captured);
      }
      await options.validate?.(files);
      checkResourceLeaseControl(options.control);
      await measureV1("stage",()=>stageVerifiedArtifactsV1(staging,owner,files,expected,{control:options.control,signal:churn.signal,leaseDirectory:policy.leaseDirectory,...proof?{beforeCommit:()=>recheckCargoLiveOriginV1(proof,options.control,receiptSha256!)}:{}}));
      checkResourceLeaseControl(options.control);
      for(const line of nativeBuildDiagnosticLinesV1("staged",{count:files.size,directory:relative(policy.cwd,staging).split(sep).join("/")}))writeCargoArtifactDiagnosticV1(options,line);
      await measureV1("provenance:close",()=>session.close());
      if(retainedBytes!==undefined)completedCompilation=await measureV1("provenance:retained",()=>session.completedSnapshot(staged));
      options.provenance?.(receipt);
      return receipt;
    }finally{await session.discard();}
  }
}
