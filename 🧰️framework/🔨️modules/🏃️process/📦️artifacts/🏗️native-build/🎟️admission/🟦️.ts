import {beginAdmissionWaitV1} from "../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {registeredToolExecutableV1} from "../../../🧰️tools/🏃️run/🟦️.ts";
import {lockedCargoArgumentsV1} from "../../../🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {unitCacheChainEnvironmentV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import {cargoPlanningOutputBytesV1,captureCargoCompilationGraphV1,actualCargoCompilerPlanningPortV1} from "../🕸️units/📥️capture/🟦️.ts";
import {admitCargoSourceBoundariesV1,actualCargoSourceAdmissionPortV1,type CargoSourceBoundaryPolicyV1} from "../📥️source/🎟️admission/🟦️.ts";
import { compilerAdmissionBudgetV1, type CompilerAdmissionControl } from "../../../🏗️build/🎟️capacity/🟦️.ts";
import { checkResourceLeaseControl, watchResourceLeaseControlDeadlineV1, requireMaterializedPathV1 } from "../../../🔒️leases/🟦️.ts";
import { spawn, spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { skipOverheadGrowthV1, type OverheadGrowthTimeoutV1 } from "./⏱️overhead-cooldown/🟦️.ts";
import {admissionDiagnosticV1} from "./🔎️diagnostic/🟦️.ts";
import { existsSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { mkdir, open, readFile, readdir, rename, stat, writeFile, rm } from "node:fs/promises";
import { createConnection, createServer, type Server, type Socket } from "node:net";
import { availableParallelism, tmpdir, totalmem } from "node:os";
import { basename, dirname, extname, isAbsolute, join, parse, posix, relative, resolve, sep } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { captureSchedulerReceiptV1, detachSchedulerExecutableV1, readSchedulerReceiptV1, schedulerIdentityV1, schedulerSourceDigestV1, schedulerReceiptSourceDigestV1, schedulerExecutableMatchesV1, requireSchedulerSourceProofV1, schedulerReceiptFileV1, schedulerReceiptHoldsV1, schedulerSelectedManifestV1, writeSchedulerReceiptV1 } from "./🔖️scheduler/🟦️.ts";
import {captureSchedulerOutputV1} from "./🔖️scheduler/📥️capture/🟦️.ts";
import { acquireQueuedResourceLease } from "../../../🔒️leases/🟦️.ts";
import { terminateOwnedChildTree } from "../../../🪓️termination/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { readProcessStartV1 } from "../../../🔖️identity/🟦️.ts";
import { hostAvailableBytesV1 } from "../../../🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import { readHostCapacityPlanV1, readLiveHostCapacityReservationV1 } from "../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import { firstAsksV1 } from "./🥇️first-asks/🟦️.ts";
import { cargoRecordedPeakMegabytesV1, writeCargoPeakHintV1 } from "../../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import { hostFloorMegabytesV1, hostInteractiveReserveMegabytesV1, readHostCapacityPolicyV1 } from "../../../🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import { rustTokens } from "../../../../📚️compiler/📖️syntax/🦀️rust/📦️packages/🟦️typescript/🟦️.ts";
import { readRustSourceClosureV1 } from "../📥️source/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { LEARNED_PEAKS_POLICY_V1, admitObservationV1, olderObservationShapeV1, forecastHistoryV1, forwardProgressBytesV1, freshUnitObservationsV1, trustedObservationV1, unitLearnedPeakMegabytesV1, unitPressuredV1, type UnitObservationV1 } from "./📒️learned-peaks/🟦️.ts";
import { formatWaitV1, waitNameV1, waitValuesV1, type UnitWaitV1 } from "./⏳️waits/🟦️.ts";
export { forecastHistoryV1, freshUnitObservationsV1, unitLearnedPeakMegabytesV1, type UnitObservationV1 } from "./📒️learned-peaks/🟦️.ts";
export { formatWaitV1, waitNameV1, waitValuesV1, type UnitWaitV1 } from "./⏳️waits/🟦️.ts";
import { postLinkColdMegabytesV1, postLinkLinesV1, postLinkToolOfUnitV1, type PostLinkToolV1 } from "./🛠️post-link/🟦️.ts";
import { UNIT_CEILING_POLICY_V1, carvingOfUnitV1, decideGrantGrowthV1, hostHoldableMegabytesV1, unitBudgetKindV1, unitBudgetMegabytesV1, unitKeyPartsV1, type CompileBudgetKindV1, type CompileBudgetPolicyV1, type GrowthHostV1 } from "./🏔️ceiling/🟦️.ts";
import { NATIVE_BUILD_TEXTS_V1, refuseNativeBuildV1 } from "../📖️texts/🟦️.ts";
import { errorTextV1, isRepoErrorOfV1 } from "../../../🏗️build/🗣️language/🚨️error/🟦️.ts";

type WardenModuleV1 = typeof import("../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");
let wardenLoading: Promise<WardenModuleV1 | null> | undefined, wardenLoaded: WardenModuleV1 | null = null;
const loadWardenV1 = (): Promise<WardenModuleV1 | null> => wardenLoading ??= import("../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts").then((module) => (wardenLoaded = module), () => null);

/** 🎟️ The admission policy constants: reserve, prediction headroom, cold-start model and feedback thresholds. */
export const ADMISSION_POLICY_V1 = { ...schema.definitions.Policy.const, ...LEARNED_PEAKS_POLICY_V1, unitCeiling: UNIT_CEILING_POLICY_V1 };

/** 🧠️ Bounds physical memory by an actual positive process constraint; zero reports no known bound. */
export function admissionMemoryBytesV1(physicalBytes=totalmem(),constrainedBytes=process.constrainedMemory()):number{
 if(!Number.isSafeInteger(physicalBytes)||physicalBytes<1||!Number.isSafeInteger(constrainedBytes)||constrainedBytes<0)throw Error("Actual finite memory capacity required");
 return constrainedBytes>0?Math.min(physicalBytes,constrainedBytes):physicalBytes;
}

/** 🛟️ The memory kept back from admission: the policy share of the effective capacity, capped by the policy maximum. */
export function admissionReserveBytesV1(effectiveBytes:number):number{
 if(!Number.isSafeInteger(effectiveBytes)||effectiveBytes<1)throw Error("Actual finite memory capacity required");
 return Math.min(ADMISSION_POLICY_V1.maximumReserveBytes,Math.floor(effectiveBytes*ADMISSION_POLICY_V1.reserveBasisPoints/10000));
}

/** ⚖️ Shares effective memory after the unchanged reserve without reconstructing capacity above its real bound. */
export function admissionMemoryShareV1(effectiveBytes:number,tokens:number,parallelism:number):number{
 if(![effectiveBytes,tokens,parallelism].every(value=>Number.isSafeInteger(value)&&value>0)||tokens>parallelism)throw Error("Actual bounded memory share required");
 const reserve=admissionReserveBytesV1(effectiveBytes);return Math.min(effectiveBytes,reserve+Math.floor((effectiveBytes-reserve)*tokens/parallelism));
}

/** 🧭️ The physical bound and the reserve a broker starts with. A broker without a parent grant keeps the admission reserve back and owns only its share of the cores above it. A broker under a verified parent grant is bounded by that grant, which the host capacity gate already carved from the memory above its floor and grows against the live free memory, so it keeps back only that floor and owns the whole machine: a share of the cores applied on top would cap the units below the grant, where no growth of the grant can lift it, while the driver and its wrappers are priced against the same grant already.
 * @see ../🧬️schema/🔣️.json (`Bounds`) */
export function admissionBoundsV1(effectiveBytes:number,tokens:number,parallelism:number,granted:boolean):Readonly<{physicalBytes:number;reserveBytes:number}>{
 if(!granted)return Object.freeze({physicalBytes:admissionMemoryShareV1(effectiveBytes,tokens,parallelism),reserveBytes:admissionReserveBytesV1(effectiveBytes)});
 return Object.freeze({physicalBytes:effectiveBytes,reserveBytes:Math.min(effectiveBytes,capacityFloorMegabytesV1(Math.floor(effectiveBytes/1048576))*1048576)});
}

/** 🧱️ The free-memory floor the machine-wide capacity gate keeps for this host (the floor of the host capacity policy, 2048 MB on a 16 GiB desktop): a grant is carved from the memory above it, so work that runs inside a grant never keeps it back a second time. The admission reserve (`admissionReserveBytesV1`) is a different, larger margin for the compile units of a host without a grant. */
export function capacityFloorMegabytesV1(totalMegabytes:number):number{
 return hostFloorMegabytesV1(readHostCapacityPolicyV1(buildPolicy.hostCapacity),{totalMegabytes});
}

/** 🔒️ Whether the parent grant reserves an exact amount (`repo capacity run --memory`, a cargo orchestration grant): its holder never grows it in place, so a larger need is carried only by a supplementary reservation beside it. */
export function parentCompilerGrantExactV1(environment:Readonly<Record<string,string|undefined>>):boolean{
 return readLiveHostCapacityReservationV1(environment,readHostCapacityPolicyV1(buildPolicy.hostCapacity))?.retainReservation===true;
}

/** 🪆️ Projects compiler memory from the active parent ledger, independently of its carried tool envelope. */
export function parentCompilerMemoryAllowanceBytesV1(environment:Readonly<Record<string,string|undefined>>):number|undefined{
 const plan=readHostCapacityPlanV1(environment),claimed=environment.SEMIO_HOST_CAPACITY_GRANT;
 if(!plan)return claimed===undefined?undefined:0;
 if(claimed!==undefined&&claimed!==plan.id)return 0;
 const reservation=readLiveHostCapacityReservationV1(environment,readHostCapacityPolicyV1(buildPolicy.hostCapacity));
 const bytes=(reservation?.reservedMegabytes??0)*1048576;
 if(!Number.isSafeInteger(bytes))throw Error("Parent compiler memory reservation exceeds the byte accounting range");
 return bytes;
}

/** 📨️ The wrapper's admission request (`AdmitRequestV1`). */
export type AdmitRequestV1 = Readonly<{ alone?: boolean; v: 1; op: "admit"; pass: string; pid: number; crate: string; package: string; version: string; target: string; crateTypes: readonly string[]; outDir: string; extraFilename: string; source: string; manifestDir: string; primary: boolean; emitsLink: boolean; buildScriptOutDir: string | null; externs: readonly string[]; localInputKey?: string; codegenUnits?: number; lto?: "off" | "thin" | "other" }>;

/** 🏁️ The wrapper's completion report (`DoneReportV1`). */
export type DoneReportV1 = Readonly<{ v: 1; op: "done"; exit: number; peakRssBytes: number; userMs: number; sysMs: number; startMs: number; endMs: number; rmetaMs: number | null }>;

/** 📦️ The measurements recorded when a cached unit was first built (`ProvenanceV1`). */
export type CachedProvenanceV1 = Readonly<{ peakRssBytes: number; userMs: number; sysMs: number; wallMs: number; rmetaOffsetMs: number | null }>;

/** 📣️ A wrapper's report that a unit was served from the unit cache instead of compiled (`CachedRequestV1`): the admission facts, the cache key and the recorded measurements. */
export type CachedRequestV1 = Readonly<Omit<AdmitRequestV1, "op"> & { op: "cached"; cacheKey: string; provenance: CachedProvenanceV1 | null }>;

/** 🔭️ A wrapper's question for the finished record of the unit its scheduler just reported (`RecallRequestV1`). */
export type RecallRequestV1 = Readonly<{ v: 1; op: "recall"; pass: string; crate: string; outDir: string; extraFilename: string; localInputKey?: string }>;

/** 🙋️ A wrapper asks whether a process of its compiler tree is a unit that still waits for admission.
 * @see ./🧬️schema/🔣️.json (`QueueRequestV1`, `QueueV1`) */
export type QueueRequestV1 = Readonly<{ v: 1; op: "queue"; pass: string; pids: readonly number[] }>;

export type {CompileBudgetClassV1,CompileBudgetKindV1,CompileBudgetPolicyV1,CompileCarvingEntryV1,CompileCarvingFamilyV1,CompileFinalLinkEntryV1,GrantGrowthVerdictV1,GrowthHostV1,RuntimeCeilingV1} from "./🏔️ceiling/🟦️.ts";
export {UNIT_CEILING_POLICY_V1,carvingOfUnitV1,compileUnitOfCommandV1,decideGrantGrowthV1,finalLinkOfUnitV1,hostHoldableMegabytesV1,runtimeCeilingOfCommandV1,unitGrantMegabytesV1,unitBudgetKindV1,unitBeyondHostV1,unitBeyondHostKindV1,unitBudgetMegabytesV1,unitForecastMegabytesV1,unitKeyPartsV1} from "./🏔️ceiling/🟦️.ts";

/** 🏔️ The compile-memory budget applied to recorded observations (`UnitCeilingVerdictV1`). */
export type UnitCeilingVerdictV1 = Readonly<{ version: 1; workerClass: string; libraryMegabytes: number; finalMegabytes: number; exceeded: readonly Readonly<{ key: string; crate: string; target: string; kind: CompileBudgetKindV1; peakMegabytes: number; budgetMegabytes: number; listed: boolean }>[]; resolved: readonly Readonly<{ crate: string; target: string; peakMegabytes: number; budgetMegabytes: number }>[]; ok: boolean }>;


/** 🔗️ One dependency of a unit by the artifact identities it may name and what it consumes: metadata only (pipelined) or the complete library. */
export type UnitEdgeV1 = Readonly<{ artifacts: readonly string[]; edge: "rmeta" | "full" }>;

/** 🧾️ One admitted rustc unit as the broker measured it. */
export type UnitRecordV1 = Readonly<{ key: string; pass: string; profile: string; target: string; crate: string; package: string; version: string; crateTypes: readonly string[]; primary: boolean; artifact: string; dependencies: readonly UnitEdgeV1[]; buildScriptOutDir: string | null; lines?: number; predictedBytes: number; requestMs: number; admittedMs: number; startMs: number; endMs: number; rmetaMs: number | null; peakRssBytes: number; peakChargedBytes?: number; pressured?: boolean; userMs: number; sysMs: number; exit: number; cache?: Readonly<{ key: string; recorded: boolean }> | null; localInputKey?: string }>;

/** 🧳️ A unit waiting for admission, as the ordering and decision laws see it. */
export type AdmissionWaiterV1 = Readonly<{ predictedBytes: number; expectedWallMs: number | null; remainingMs: number; arrival: number; firstAskedMs?: number; serial?: boolean; heavy?: boolean }>;

/** 🏃️ A running unit, as the decision law sees it. */
export type AdmissionRunningV1 = Readonly<{ predictedBytes: number; expectedEndMs: number | null; heavy?: boolean }>;

/** 🧮️ The machine state one admission decision is taken in. */
export type AdmissionStateV1 = Readonly<{ budgetBytes: number; parentMemoryAllowanceBytes?: number; frozen: boolean; nowMs: number; running: readonly AdmissionRunningV1[] }>;

/** 🛂️ Validates one value against a named admission schema definition. */
function admitDefinition<T>(name: keyof typeof schema.definitions, value: unknown): T {
  const errors = validateJsonSchemaSubset(schema.definitions[name], value, schema);
  if (errors.length) throw Error(`Invalid ${name}: ${errors.join("; ")}`);
  return value as T;
}

export {POST_LINK_POLICY_V1,postLinkColdMegabytesV1,postLinkLinesV1,postLinkShimEnvironmentV1,postLinkToolOfUnitV1,postLinkToolVariableV1} from "./🛠️post-link/🟦️.ts";
export type {PostLinkToolV1} from "./🛠️post-link/🟦️.ts";
export {ADMISSION_PROTOCOL_DIGEST_V1,admissionCanonicalJsonV1,admissionProtocolDigestV1,admissionProtocolOfManifestV1,requireAdmissionProtocolAtManifestV1} from "./🔏️protocol/🟦️.ts";

const buildScriptCrateV1 = "build_script_build";

/** 🎚️ Selects actual compiler LTO over the enclosing pass profile. */
export function unitEffectiveProfileV1(request: Partial<Pick<AdmitRequestV1, "lto">>, profile: string): string {
  return request.lto === undefined ? profile : unitHistoryProfileV1(profile.replace(/\+lto-[a-z]+$/u, ""), request.lto);
}

/** 🔑️ The scheduling identity of a unit, including the package version of Cargo's generically named build scripts. */
export function unitKeyV1(request: Pick<AdmitRequestV1, "package" | "crate" | "target" | "crateTypes"> & Partial<Pick<AdmitRequestV1, "version" | "codegenUnits" | "lto" | "emitsLink">>, profile: string): string {
  profile = unitEffectiveProfileV1(request, profile);
  const owner = request.crate === buildScriptCrateV1 && request.version ? `${request.package}#${request.version}` : request.package;
  return `${owner}@${request.crate}|${request.target}|${profile}${request.codegenUnits === undefined ? "" : `+cgu-${request.codegenUnits}`}|${request.emitsLink === false ? "metadata" : [...request.crateTypes].sort().join(",")}`;
}

/** 🏷️ The profile segment of a unit key (`unitKeyV1`) for a unit compiled under the Cargo profile `profile` with link-time optimization `lto`. Thin LTO is the reference of every profile row, so its keys stay the plain profile name and earlier ledgers stay valid; any other setting (the lean component row links without LTO) gets its own segment, because the peak of a final depends on it: a lean final must not inherit the peak a thin-LTO link of the same crate recorded, and the reverse. */
export function unitHistoryProfileV1(profile: string, lto: string | false): string {
  return lto === "thin" ? profile : `${profile}+lto-${lto}`;
}

/** 🔎️ The link-time optimization setting a history profile segment names (`unitHistoryProfileV1`), `undefined` for the reference setting. */
export function historyProfileLtoV1(profile: string): string | undefined {
  return /\+lto-([a-z]+)(?:\+cgu-\d+)?$/u.exec(profile)?.[1];
}

/** 🔎️ The link-time optimization setting a unit key names (`unitHistoryProfileV1`), `undefined` for the reference setting. */
export function unitKeyLtoV1(key: string): string | undefined {
  return historyProfileLtoV1(key.split("|")[2] ?? "");
}

/** 🏷️ The artifact identity a unit produces: its output directory and file stem (`<crate><extra-filename>`). */
export function unitArtifactV1(request: Pick<AdmitRequestV1, "outDir" | "crate" | "extraFilename">): string {
  return join(resolve(request.outDir), `${request.crate}${request.extraFilename}`);
}

/** 🏺️ The artifact identities an `--extern` path may name (`lib` prefixes are ambiguous for crates named `lib*`) and its edge kind. */
export function externArtifactsV1(path: string): { readonly candidates: readonly string[]; readonly edge: "rmeta" | "full" } {
  const directory = dirname(resolve(path)), stem = basename(path, extname(path));
  return { candidates: [...new Set([join(directory, stem.replace(/^lib/u, "")), join(directory, stem)])], edge: extname(path) === ".rmeta" ? "rmeta" : "full" };
}

/** 📐️ The `q` quantile with linear interpolation between closest ranks (R-7, the NumPy and d3 default). */
export function quantileR7V1(values: readonly number[], q: number): number {
  if (!values.length) throw Error("Quantile of no values");
  const sorted = [...values].sort((left, right) => left - right), position = (sorted.length - 1) * q, lower = Math.floor(position);
  return lower + 1 >= sorted.length ? sorted[lower]! : sorted[lower]! + (position - lower) * (sorted[lower + 1]! - sorted[lower]!);
}

/** 🧊️ Whether a history key names a component final (a non-host `cdylib`) of `profile`: the population the cold component model is derived from. */
export function componentFinalKeyV1(key: string, profile: string, target?: string): boolean {
  const [, , keyProfile = "", types = ""] = key.split("|"), parts = unitKeyPartsV1(key);
  return parts !== null && parts.target !== "host" && (target === undefined || parts.target === target) && keyProfile === profile && types.split(",").includes("cdylib");
}

/** 🗂️ Every recorded peak of the component finals of `profile`: the evidence the cold component model reads. */
export function componentFinalPeaksV1(history: ReadonlyMap<string, readonly UnitObservationV1[]>, profile: string, target?: string): number[] {
  return [...history].filter(([key]) => componentFinalKeyV1(key, profile, target)).flatMap(([, rows]) => rows.filter(trustedObservationV1).map((row) => row.peakRssBytes));
}

/** 🧾️ The largest recorded peak of every crate that has a component final (a non-host `cdylib`) in the history, in megabytes, keyed by the crate name `rustc` uses: the evidence that sizes a final for the fleet. A row counts only for the profile segment its crate is compiled with now (`profileOf`, `unitHistoryProfileV1`), so the peak of a thin-LTO link never seeds a lean final nor the reverse; a crate `profileOf` does not know has no evidence. */
export function componentFinalCratePeaksV1(history: ReadonlyMap<string, readonly UnitObservationV1[]>, profileOf: (crate: string) => string | undefined): Map<string, number> {
  const crates = new Map<string, number>();
  for (const [key, rows] of history) {
    const [identity = "", target = "host", profile = "", types = ""] = key.split("|"), crate = identity.slice(identity.indexOf("@") + 1), trusted = rows.filter(trustedObservationV1);
    if (target === "host" || !types.split(",").includes("cdylib") || !crate || !trusted.length || profileOf(crate) !== profile) continue;
    crates.set(crate, Math.max(crates.get(crate) ?? 0, Math.ceil(Math.max(...trusted.map((row) => row.peakRssBytes)) / 1048576)));
  }
  return crates;
}



/** 🕐️ The latest recorded peak of every unit: per crate, target and crate types only the row with the largest `atMs` counts, whatever its profile segment or source hash (`<package>@<crate>|<target>|<profile>|<types>[|<hash>]`), because an older profile or an earlier source measured a unit that no longer exists. The key of a row is returned without its hash so that the ceiling verdict reads it.
 * @see ./🧪️tests/🧢️unit-ceiling/🟦️.ts */
export function latestUnitObservationsV1<T extends Pick<UnitObservationV1, "key" | "atMs">>(observations: readonly T[]): T[] {
  const latest = new Map<string, T>();
  for (const row of observations) {
    const [identity = "", target = "", profile, types, ...rest] = row.key.split("|"), crate = identity.slice(identity.indexOf("@") + 1);
    if (!identity.includes("@") || !crate || !target || profile === undefined || types === undefined || rest.length > 1) continue;
    const unit = `${crate}|${target}|${types}`, before = latest.get(unit);
    if (!before || row.atMs >= before.atMs) latest.set(unit, { ...row, key: [identity, target, profile, types].join("|") });
  }
  return [...latest.values()];
}

/** 🗜️ The peak the ceiling watchdog judges a completed unit by: the larger of its peak resident bytes and its largest charged sample (`phys_footprint` on macOS). Under memory pressure the OS compresses and swaps a compiler's pages, so resident stays far below what the process is charged with and killed for: the cad component final of 2026-11-24 peaked at 2198 MB resident and 8036 MB charged. The ledger records both measures apart (`ObservationV1`) and the forecast reads the resident one only.
 * @see ./🧪️tests/🗜️charged-peak/🟦️.ts */
export function unitPeakBytesV1(peakRssBytes: number, peakChargedBytes: number): number { return Math.max(peakRssBytes, peakChargedBytes); }

/** 🗻️ The compile-memory budget of the policy applied to ledger rows: the largest peak per unit key (rounded up to megabytes), the units above the budget of their kind (`listed` when on the carving list), the carving entries whose units fit again, and `ok` when no unlisted unit exceeds its budget and no entry is stale (the list may only shrink). Rows with a malformed key are ignored; order is peak descending, then key. */
export function unitCeilingVerdictV1(policy: CompileBudgetPolicyV1, observations: readonly Pick<UnitObservationV1, "key" | "peakRssBytes">[]): UnitCeilingVerdictV1 {
  const budget = policy.classes[policy.workerClass];
  if (!budget) throw Error(`Unknown worker class ${policy.workerClass}`);
  const peaks = new Map<string, number>(), crates = new Map<string, { peak: number; budget: number; fits: boolean }>();
  for (const row of observations) {
    const parts = unitKeyPartsV1(row.key), megabytes = Math.ceil(row.peakRssBytes / 1048576);
    if (!parts || !Number.isFinite(megabytes)) continue;
    peaks.set(row.key, Math.max(peaks.get(row.key) ?? 0, megabytes));
  }
  for (const [key, peak] of peaks) {
    const { crate, target } = unitKeyPartsV1(key)!, group = `${crate}|${target}`, own = unitBudgetMegabytesV1(policy, key), before = crates.get(group);
    crates.set(group, { peak: Math.max(before?.peak ?? 0, peak), budget: Math.max(before?.budget ?? 0, own), fits: (before?.fits ?? true) && peak <= own });
  }
  const listed = (crate: string, target: string) => carvingOfUnitV1(policy, { crate, target }) !== undefined;
  const exceeded = [...peaks].filter(([key, peak]) => peak > unitBudgetMegabytesV1(policy, key)).map(([key, peak]) => { const { crate, target } = unitKeyPartsV1(key)!; return { key, crate, target, kind: unitBudgetKindV1(key), peakMegabytes: peak, budgetMegabytes: unitBudgetMegabytesV1(policy, key), listed: listed(crate, target) }; })
    .sort((left, right) => right.peakMegabytes - left.peakMegabytes || (left.key < right.key ? -1 : left.key > right.key ? 1 : 0));
  const resolved = policy.carving.flatMap((entry) => { const group = crates.get(`${entry.crate}|${entry.target}`); return group !== undefined && group.fits ? [{ crate: entry.crate, target: entry.target, peakMegabytes: group.peak, budgetMegabytes: group.budget }] : []; })
    .sort((left, right) => right.peakMegabytes - left.peakMegabytes || (left.crate < right.crate ? -1 : left.crate > right.crate ? 1 : left.target < right.target ? -1 : left.target > right.target ? 1 : 0));
  return { version: 1, workerClass: policy.workerClass, libraryMegabytes: budget.libraryMegabytes, finalMegabytes: budget.finalMegabytes, exceeded, resolved, ok: exceeded.every((unit) => unit.listed) && !resolved.length };
}

const fillMessageV1 = (line: string, values: Readonly<Record<string, string | number>>) => line.replace(/\{([a-z]+)\}/gu, (match, name: string) => name in values ? String(values[name]) : match);

/** 🔔️ The lines that name what breaks the compile-memory budget (every unlisted unit above its budget, every stale carving entry) in `language`; empty when the verdict is `ok`. */
export function formatUnitCeilingV1(language: "en" | "de", verdict: UnitCeilingVerdictV1): string[] {
  const text = schema.definitions.Messages.const[language].unitCeiling;
  return [
    ...verdict.exceeded.filter((unit) => !unit.listed).map((unit) => fillMessageV1(text.exceeded, { key: unit.key, peak: unit.peakMegabytes, kind: text.kinds[unit.kind], budget: unit.budgetMegabytes, class: verdict.workerClass })),
    ...verdict.resolved.map((entry) => fillMessageV1(text.resolved, { crate: entry.crate, peak: entry.peakMegabytes, budget: entry.budgetMegabytes })),
  ];
}

/** 🛎️ The one bilingual line (English first, German second) a completed unit raises when its own peak is above its budget and it is not on the carving list, or `null`. */
export function unitCeilingAlarmV1(policy: CompileBudgetPolicyV1, row: Pick<UnitObservationV1, "key" | "peakRssBytes">): string | null {
  const verdict = unitCeilingVerdictV1(policy, [row]), unit = verdict.exceeded.find((one) => !one.listed);
  return unit ? (["en", "de"] as const).map((language) => formatUnitCeilingV1(language, { ...verdict, exceeded: [unit], resolved: [] })[0]!).join(" / ") : null;
}

/** 🥶️ The one bilingual line (English first, German second) a unit without fresh history raises when its cold estimate (`predictedBytes` of the cold prior) is above its budget and it is not on the carving list, or `null`: a warning, never a refusal. */
export function coldBudgetWarningV1(policy: CompileBudgetPolicyV1, key: string, predictedBytes: number): string | null {
  const parts = unitKeyPartsV1(key), budget = unitBudgetMegabytesV1(policy, key), peak = Math.ceil(predictedBytes / 1048576);
  if (!parts || peak <= budget || carvingOfUnitV1(policy, parts) !== undefined) return null;
  return (["en", "de"] as const).map((language) => { const text = schema.definitions.Messages.const[language].unitCeiling; return fillMessageV1(text.cold, { key, peak, kind: text.kinds[unitBudgetKindV1(key)], budget, class: policy.workerClass }); }).join(" / ");
}

/** 🧹️ The peaks of the last window that the newest measurement still stands behind: a recorded peak more than `outlierFactor` times the newest one is an outlier of a thrashing host or of a unit since carved smaller, and a newer measurement replaces it. */
export function measuredPeaksV1(peaks: readonly number[]): number[] {
  const window = peaks.slice(-ADMISSION_POLICY_V1.window), newest = window[window.length - 1]!;
  return window.filter((peak, index) => index === window.length - 1 || peak <= newest * ADMISSION_POLICY_V1.outlierFactor);
}

/** 🔮️ Predicted peak resident bytes of a unit: `max(headroom × p95(last window peaks), floor)`; without history the cold-start model. A component final (`component` = recorded peaks of its kind) without history is predicted from that evidence, `max(headroom × quantile(peaks, componentColdQuantile), floor)`, or, while fewer than `componentColdMinimumRows` were recorded, the `componentFinalBytes` bound (`componentLeanFinalBytes` for a final linked without LTO, `lean`). */
export function predictPeakBytesV1(peaks: readonly number[], cold: Readonly<{ kloc: number; component: readonly number[] | null; external?: boolean; budgetBytes?: number; lean?: boolean }>): number {
  const policy = ADMISSION_POLICY_V1;
  if (peaks.length) return Math.max(Math.ceil(policy.headroom * quantileR7V1(measuredPeaksV1(peaks), policy.quantile)), policy.floorBytes);
  if (cold.component === null) {
    if (cold.external) return Math.max(Math.min(Math.ceil(policy.coldExternalBaseBytes + policy.coldExternalBytesPerKloc * cold.kloc), cold.budgetBytes ?? Infinity), policy.floorBytes);
    return Math.max(Math.ceil(policy.coldBaseBytes + policy.coldBytesPerKloc * cold.kloc), policy.floorBytes);
  }
  return cold.component.length < policy.componentColdMinimumRows ? cold.lean ? policy.componentLeanFinalBytes : policy.componentFinalBytes : Math.max(Math.ceil(policy.headroom * quantileR7V1(cold.component, policy.componentColdQuantile)), policy.floorBytes);
}

/** 🧢️ The cold forecast of a never measured metadata unit held to what its class has ever needed: at most `headroom` over the largest metadata peak, once `componentColdMinimumRows` are measured. Every other unit keeps `predicted`.
 * @see ./🧪️tests/🧊️cold-ceiling/🔣️.json */
export function classCeilingBytesV1(key: string, predicted: number, history: ReadonlyMap<string, readonly Readonly<{ peakRssBytes: number }>[]>): number {
  const policy = ADMISSION_POLICY_V1;
  if (!key.endsWith("|metadata")) return predicted;
  const peaks = [...history].filter(([other]) => other.endsWith("|metadata")).flatMap(([, rows]) => rows.map((row) => row.peakRssBytes));
  return peaks.length < policy.componentColdMinimumRows ? predicted : Math.min(predicted, Math.max(Math.ceil(policy.headroom * peaks.reduce((highest, peak) => Math.max(highest, peak), 0)), policy.floorBytes));
}

/** 🛠️ Predicted peak resident bytes of one post-link tool run, which is also its capacity grant: the peaks recorded for a comparable input (`max(headroom × p95, floor)` like a compile unit, never below the base of the tool), else the cold grant of the tool for its input size (`PostLinkPolicyV1`), which the post-link budget of the worker class bounds. A recorded peak is never capped: a tool that really needs more is queued and refused like a unit that needs more.
 * @see ./🛠️post-link/🟦️.ts */
export function predictPostLinkBytesV1(peaks: readonly number[], tool: PostLinkToolV1, inputBytes: number): number {
  const mebi = 1048576;
  if (!peaks.length) return postLinkColdMegabytesV1(tool, inputBytes) * mebi;
  return Math.max(predictPeakBytesV1(peaks, { kloc: 0, component: null }), tool.baseMegabytes * mebi);
}

/** 📦️ Whether a crate source lies outside the workspace (a registry, git checkout or vendor directory): its cold estimate follows the external class, since third-party crates peak far below the per-line growth the workspace's generic-heavy crates need (measured: `syn` 51 kloc 398 MB).
 * @see predictPeakBytesV1 */
export function externalSourceV1(source: string): boolean {
  const path = source.replaceAll("\\", "/");
  return ADMISSION_POLICY_V1.externalSourceMarkers.some((marker) => path.includes(marker));
}


function localObservationKey(unit: string, input: string): string {
  return `${unit}|${input}`;
}

/** 🎯️ Adds local evidence only when the managed compiler inputs match exactly. */
export function admissionForecastHistoryV1(
  key: string, lines: number,
  history: ReadonlyMap<string, readonly UnitObservationV1[]>,
  localHistory?: ReadonlyMap<string, readonly UnitObservationV1[]>,
  localInputKey?: string,
): readonly UnitObservationV1[] {
  const known = forecastHistoryV1(history.get(key) ?? [], lines);
  if (known.length || !localInputKey) return known;
  return forecastHistoryV1(localHistory?.get(localObservationKey(key, localInputKey)) ?? [], lines);
}

const siblingFamilyV1 = (parts: readonly string[]): string => `${parts[0]}|${parts[1]}|${parts[3]}|${historyProfileLtoV1(parts[2] ?? "") ?? "thin"}|${/\+cgu-(\d+)$/u.exec(parts[2] ?? "")?.[1] ?? ""}`;
const siblingIndexes = new WeakMap<ReadonlyMap<string, readonly UnitObservationV1[]>, Map<string, (readonly UnitObservationV1[])[]>>();
/** 📇️ Number of sibling indexes built since start: one per distinct history map, whatever the number of lookups.
 * @see ./🧪️tests/📇️sibling-index/🟦️.ts */
export const siblingIndexBuildsV1 = { count: 0 };
function siblingIndexV1(source: ReadonlyMap<string, readonly UnitObservationV1[]>): Map<string, (readonly UnitObservationV1[])[]> {
  let index = siblingIndexes.get(source);
  if (index) return index;
  siblingIndexBuildsV1.count++;
  index = new Map();
  for (const [other, observed] of source) {
    const parts = other.split("|");
    if (parts.length < 4) continue;
    const family = siblingFamilyV1(parts), group = index.get(family);
    if (group) group.push(observed); else index.set(family, [observed]);
  }
  siblingIndexes.set(source, index);
  return index;
}

/** 🧬️ The rows recorded for the same unit under another profile or other inputs (same owner, crate, target and crate types, a source of comparable size): the evidence a unit has when its exact key was never measured, e.g. a `check` of a crate that only built before. It replaces the cold size model and never the exact history. An `external` crate (registry, git or vendored source; its version fixes its source) also takes the rows that carry no recorded size, e.g. the fleet ledger rows of its other profile.
 * @see admissionForecastHistoryV1 */
export function admissionSiblingHistoryV1(
  key: string, lines: number,
  history: ReadonlyMap<string, readonly UnitObservationV1[]>,
  localHistory?: ReadonlyMap<string, readonly UnitObservationV1[]>,
  external = false,
): readonly UnitObservationV1[] {
  const own = key.split("|");
  if (own.length < 4) return [];
  const rows: UnitObservationV1[] = [], family = siblingFamilyV1(own);
  for (const source of localHistory ? [history, localHistory] : [history]) for (const observed of siblingIndexV1(source).get(family) ?? []) rows.push(...observed);
  return external ? [...rows.filter((row) => row.lines === undefined && trustedObservationV1(row)), ...forecastHistoryV1(rows, lines)] : forecastHistoryV1(rows, lines);
}

/** ⏳️ Expected wall time of a key: the median of its recorded walls in the window, rounded half up; `null` without history. */
export function expectedWallMsV1(history: readonly UnitObservationV1[]): number | null {
  return history.length ? Math.round(quantileR7V1(history.slice(-ADMISSION_POLICY_V1.window).map((row) => row.wallMs), 0.5)) : null;
}

/** 🥇️ Waiter priority: a unit that already waited `bounds.tempfailMilliseconds` since its first ask (it was refused once and asks again, `firstAskedMs`) goes first, oldest first ask first; every other waiter keeps the longest recorded remaining path, the largest predicted peak, then arrival order.
 * @see ./🧪️tests/🥇️keep-place/🟦️.ts */
export function admissionOrderV1<T extends AdmissionWaiterV1>(waiters: readonly T[], nowMs: number = Date.now(), agedAfterMilliseconds: number = ADMISSION_POLICY_V1.bounds.tempfailMilliseconds): T[] {
  const aged = (waiter: T): boolean => waiter.firstAskedMs !== undefined && nowMs - waiter.firstAskedMs >= agedAfterMilliseconds;
  return [...waiters].sort((left, right) => aged(left) !== aged(right) ? (aged(left) ? -1 : 1) : aged(left) ? left.firstAskedMs! - right.firstAskedMs! || left.arrival - right.arrival : right.remainingMs - left.remainingMs || right.predictedBytes - left.predictedBytes || left.arrival - right.arrival);
}

/** 🚦️ Which ordered waiters start now. A waiter starts while the predicted total fits the budget; the first waiter that does not fit holds a
 * reservation (EASY backfilling): later waiters only start if they fit and either end before the reservation's shadow time or fit in the memory
 * left beside it. With nothing running one waiter can exceed the machine's soft share within the hard parent allowance. A frozen broker starts nothing
 * while anything runs. A heavy waiter (a unit on the carving list) never starts beside another heavy unit, whatever the predicted totals say: the host also carries load the broker cannot see. Returns indices into `ordered`. */
export function admitWaitersV1(state: AdmissionStateV1, ordered: readonly AdmissionWaiterV1[]): number[] {
  const admitted: number[] = [];
  const releases = state.running.map((row) => ({ bytes: row.predictedBytes, endMs: row.expectedEndMs ?? Infinity }));
  const parentAllowance=state.parentMemoryAllowanceBytes??Infinity;
  let available = Math.min(state.budgetBytes,parentAllowance) - releases.reduce((sum, row) => sum + row.bytes, 0), running = releases.length;
  let shadow: { atMs: number; extraBytes: number } | null = null, heavy = state.running.some((row) => row.heavy === true);
  for (let index = 0; index < ordered.length; index++) {
    const waiter = ordered[index]!, endMs = waiter.expectedWallMs === null ? Infinity : state.nowMs + waiter.expectedWallMs;
    if (waiter.heavy === true && heavy) continue;
    if (waiter.heavy === true) heavy = true;
    if (waiter.serial === true && running === 0) { admitted.push(index); running++; available -= waiter.predictedBytes; releases.push({ bytes: waiter.predictedBytes, endMs }); continue; }
    if (waiter.predictedBytes > parentAllowance) continue;
    if (running === 0) { admitted.push(index); running++; available -= waiter.predictedBytes; releases.push({ bytes: waiter.predictedBytes, endMs }); continue; }
    if (state.frozen) break;
    if (shadow === null) {
      if (waiter.predictedBytes <= available) { admitted.push(index); running++; available -= waiter.predictedBytes; releases.push({ bytes: waiter.predictedBytes, endMs }); continue; }
      let free = available, atMs = state.nowMs;
      for (const release of [...releases].sort((left, right) => left.endMs - right.endMs)) { if (free >= waiter.predictedBytes) break; free += release.bytes; atMs = release.endMs; }
      shadow = { atMs, extraBytes: free - waiter.predictedBytes };
      continue;
    }
    if (waiter.predictedBytes > available || !(endMs < shadow.atMs || waiter.predictedBytes <= shadow.extraBytes)) continue;
    admitted.push(index);
    running++;
    available -= waiter.predictedBytes;
    if (endMs >= shadow.atMs) shadow.extraBytes -= waiter.predictedBytes;
  }
  return admitted;
}

/** ⏸️ Whether the process `pid` is stopped by a signal (state `T`; the host warden suspends whole process trees with SIGSTOP): Linux reads `/proc/<pid>/stat`, other POSIX systems ask `ps`, Windows has no stop signal. An unreadable process is not stopped.
 * @see ../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts (`runHostWardenLoopV1`) */
export function processStoppedV1(pid: number, platform: NodeJS.Platform = process.platform): boolean {
  try {
    if (platform === "win32") return false;
    if (platform === "linux") { const stat = readFileSync(`/proc/${pid}/stat`, "utf8"); return /^[Tt]/u.test(stat.slice(stat.lastIndexOf(")") + 2)); }
    return /^\s*T/u.test(spawnSync("ps", ["-o", "stat=", "-p", String(pid)], { encoding: "utf8", timeout: 2000 }).stdout ?? "");
  } catch { return false; }
}

/** 🪦️ The token of the holder process of a grant: its creation time, so a pid taken over by another process reads differently; `null` when the process is gone, `undefined` when it cannot be read (such a holder is never revoked).
 * @see ./🧪️tests/🪦️holder/🟦️.ts */
export function processHolderV1(pid: number, platform: NodeJS.Platform = process.platform): string | null | undefined {
  const start = readProcessStartV1(pid, platform);
  return typeof start === "number" ? String(start) : start === "gone" ? null : undefined;
}

/** 🔭️ Whether a unit that asked now would queue: the ordered decision law run once more with the candidate among the waiters, without changing any state. */
export function admissionWouldWaitV1(state: AdmissionStateV1, waiting: readonly AdmissionWaiterV1[], candidate: AdmissionWaiterV1): boolean {
  const ordered = admissionOrderV1([...waiting, candidate], state.nowMs);
  return !admitWaitersV1(state, ordered).includes(ordered.indexOf(candidate));
}

/** 🏝️ Whether a unit runs alone within the memory grant its build holds while nothing of its broker runs: it fits the grant beside the foreign work of the build, or the available memory of the host covers it although it exceeds the grant by at most `toleranceBasisPoints` of the grant (the grant is its own reservation and peak estimates are approximate; the warden protects the host), or it has waited `stallMilliseconds`.
 * @see ./🧪️tests/🏝️alone/🟦️.ts */
export function admissionAloneV1(input: Readonly<{ predictedBytes: number; foreignBytes: number; grantBytes: number; availableBytes: number | undefined; waitedMilliseconds: number; stallMilliseconds: number; toleranceBasisPoints: number }>): boolean {
  if (input.predictedBytes <= input.grantBytes) return input.predictedBytes + input.foreignBytes <= input.grantBytes || input.availableBytes !== undefined && input.predictedBytes <= input.availableBytes || input.waitedMilliseconds >= input.stallMilliseconds;
  return input.availableBytes !== undefined && input.predictedBytes <= input.availableBytes && (input.predictedBytes - input.grantBytes) * 10000 <= input.grantBytes * input.toleranceBasisPoints;
}

/** 🧊️ Admission freeze with hysteresis: freeze when measured rustc memory exceeds the budget or swap-out exceeds its rate; resume below the resume fraction. */
export function admissionFrozenV1(wasFrozen: boolean, sample: Readonly<{ actualBytes: number; budgetBytes: number; swapOutBytesPerSecond: number | null }>): boolean {
  const policy = ADMISSION_POLICY_V1;
  if (sample.actualBytes > sample.budgetBytes || admissionSwappingV1(sample.swapOutBytesPerSecond)) return true;
  return wasFrozen && sample.budgetBytes > 0 && sample.actualBytes >= policy.resumeFraction * sample.budgetBytes;
}

const admissionSwappingV1 = (rate: number | null | undefined): boolean => (rate ?? 0) > ADMISSION_POLICY_V1.swapOutBytesPerSecond;

/** 📈️ What the broker needs of the host to grow a parent grant: the memory facts of this machine now (`local`, `undefined` when unknown), those of the other machines of the fleet (`fleet`, `undefined` when unknown) and `acquire`, which books `extraMegabytes` more beside the grant in the fair queue of the host capacity gate, waits at most `waitMilliseconds`, ends at once when `signal` aborts and returns the booking to give back (`release`) or why there is none.
 * @see ./🏔️ceiling/🟦️.ts (`decideGrantGrowthV1`) */
export type GrantGrowthPortV1 = Readonly<{ local: () => GrowthHostV1 | undefined; fleet: () => readonly GrowthHostV1[] | undefined; acquire: (request: Readonly<{ unit: string; extraMegabytes: number; floorMegabytes?: number; signal: AbortSignal; waitMilliseconds: number; write: (line: string) => void; recalculate?: () => number; retry?: Readonly<{waitMilliseconds:number;queuedMegabytes:number;queuedSinceMs?:number;valid:()=>boolean}> }>) => Promise<Readonly<{ granted: true; release: () => void; megabytes?: number; revoked?: AbortSignal }> | Readonly<{ granted: false; reason: "timeout" | "cancelled" | "authentication"; queuedMegabytes?: number; queuedSinceMs?:number }>> }>;

/** 🧱️ The most memory reservations can ever hold on a machine of `totalMegabytes` under the host-capacity policy of the build (its total less the free-memory floor and the interactive reserve, times the share reservations may take): a unit whose peak is above it never runs there, whatever else is idle.
 * @see ./🏔️ceiling/🟦️.ts (`hostHoldableMegabytesV1`) */
export function localHoldableMegabytesV1(totalMegabytes: number): number {
  const policy = readHostCapacityPolicyV1(buildPolicy.hostCapacity), host = { totalMegabytes };
  return hostHoldableMegabytesV1({ totalMegabytes, floorMegabytes: hostFloorMegabytesV1(policy, host), interactiveReserveMegabytes: hostInteractiveReserveMegabytesV1(policy, host), budgetBasisPoints: policy.memory.budgetBasisPoints });
}

/** 📣️ Describes one step of a grant growth (`Messages.growth`) in the given language. */
export function formatGrowthV1(language: "en" | "de", name: keyof typeof schema.definitions.Messages.const.en.growth, values: Readonly<Record<string, string | number>>): string {
  return schema.definitions.Messages.const[language].growth[name].replace(/\{([a-z]+)\}/gu, (match, key: string) => key in values ? String(values[key]) : match);
}


/** 🔌️ Describes one step of the broker's listener upkeep (`Messages.listener`) in the given language. */
export function formatListenerV1(language: "en" | "de", name: keyof typeof schema.definitions.Messages.const.en.listener, values: Readonly<Record<string, string | number>>): string {
  return schema.definitions.Messages.const[language].listener[name].replace(/\{([a-z]+)\}/gu, (match, key: string) => key in values ? String(values[key]) : match);
}

/** 🌡️ The reason a compiler unit starts or waits under the host memory policy. */
export type AvailableAdmissionV1 = Readonly<{ admit: boolean; reason: "fits" | "available" | "warden" | "swap" | "waited-out" | "unknown" | "granted" | "alone" }>;

/** 🎯️ Requires physical headroom for a primary native executable that actually links. */
export function strictNativeLinkV1(request:Pick<AdmitRequestV1,"primary"|"crate"|"crateTypes"|"emitsLink"|"target">):boolean {
  return request.primary && request.crate !== buildScriptCrateV1 && request.crateTypes.includes("bin") && request.emitsLink && !/^wasm(?:32|64)(?:-|$)/u.test(request.target);
}

/** 🎯️ Requires full custody for a primary WebAssembly component final that links. */
export function strictWasmLinkV1(request:Pick<AdmitRequestV1,"primary"|"crate"|"crateTypes"|"emitsLink"|"target">):boolean {
  return request.primary && request.crate !== buildScriptCrateV1 && request.crateTypes.includes("cdylib") && request.emitsLink && /^wasm(?:32|64)(?:-|$)/u.test(request.target);
}

/** 🎯️ Identifies final links requiring strict physical room. */
export function strictFinalLinkV1(request:Pick<AdmitRequestV1,"primary"|"crate"|"crateTypes"|"emitsLink"|"target">):boolean {
  return strictNativeLinkV1(request) || strictWasmLinkV1(request);
}

/** 🌡️ The inputs of `availableAdmissionV1`: `runningUnits` counts the units of this broker that run, `granted` marks a unit that fits the parent grant while nothing of this broker runs (the host capacity gate already reserved that memory machine-wide), `forced` marks a unit the broker's stall rescue lets run alone because nothing of the broker ran for `bounds.stallMilliseconds`, `alone` marks a unit, strict final or not, that fits the whole parent grant while nothing of this broker runs and the foreign work of the build leaves room for it, or has held the grant for `bounds.stallMilliseconds` (the grant is its reservation, so waiting for more free host memory would wait for nothing: the livelock of a build that holds a grant and starves every other build), `cancelled` marks a unit the host warden cancelled before (its wait bound doubles). */
export type AvailableAdmissionInputV1 = Readonly<{ predictedBytes: number; availableBytes: number | undefined; totalBytes: number; runningUnrealizedBytes: number; runningUnits: number; waitedMilliseconds: number; requirePhysicalRoom?: boolean; strictPhysicalRoom?: boolean; forced?: boolean; granted?: boolean; alone?: boolean; wardenLevel: "calm" | "guard" | "danger" | undefined; wardenTrigger?: string | null; wardenShedding?: boolean; swapOutBytesPerSecond?: number | null; cancelled?: boolean; policy: Pick<typeof ADMISSION_POLICY_V1.available, "marginBasisPoints" | "waitMilliseconds"> }>;

/** 💧 Computes the physical headroom used by the admission decision. */
export function admissionSpendableBytesV1(input:Pick<AvailableAdmissionInputV1,"availableBytes"|"totalBytes"|"runningUnrealizedBytes"|"policy">):number|null{return input.availableBytes===undefined?null:input.availableBytes-Math.floor(input.totalBytes*input.policy.marginBasisPoints/10000)-input.runningUnrealizedBytes;}

/** 🌡️ Holds compilation at warden guard or danger and during swap growth. A `forced` unit holds the admission door and waits out its wait bound only once the free memory reaches its estimate. A managed non-native component final waits for measured physical room until the stall rescue forces it after the idle wait bound. A managed primary Wasm final and a strict native final require measured room even after stall rescue, and cancellation or bounded broker refusal ends the wait. Other work can start on unknown availability or after the idle wait bound with a calm warden. A unit that fits the whole parent grant while nothing of the broker runs and the warden is calm, or at guard only because a process runs above the memory its own grant reserved (`wardenTrigger` is `grant`: the host itself has spare memory, and that overrun is often the build's own idle processes, so waiting for it to end would be a circular wait), starts at once (`alone`, also a strict final); warden danger, any other guard trigger and swap growth hold it. A unit that fits the per-unit budget of the parent grant while nothing of the broker runs (`granted`) starts at once whatever the host spare is: the grant is its own reservation, which no other grant's holding reduces. It does not start while the warden is shedding (`wardenShedding`: at guard the warden holds suspended subjects, at danger always): admitting work the warden then suspends is the thrash of 2026-12-05, 242 suspensions against 221 resumes in one session; only the stall rescue (`forced`, after `stallMilliseconds` with nothing running) starts it then, and swap growth holds it as before.
 * @see ../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts (`readHostWardenStateV1`) */
export function availableAdmissionV1(input: AvailableAdmissionInputV1): AvailableAdmissionV1 {
  const shed = input.wardenLevel === "danger" || input.wardenLevel === "guard" && input.wardenShedding === true;
  const granted = input.strictPhysicalRoom !== true && input.granted === true && input.runningUnits === 0 && (!shed || input.forced === true);
  const ownOverrun = input.alone === true && input.runningUnits === 0 && input.wardenLevel === "guard" && input.wardenTrigger === "grant";
  if (!granted && !ownOverrun && (input.wardenLevel === "guard" || input.wardenLevel === "danger")) return { admit: false, reason: "warden" };
  if (admissionSwappingV1(input.swapOutBytesPerSecond)) return { admit: false, reason: "swap" };
  if (granted) return { admit: true, reason: "granted" };
  if (input.alone === true && input.runningUnits === 0 && (input.wardenLevel === "calm" || ownOverrun)) return { admit: true, reason: "alone" };
  if (input.availableBytes === undefined) return input.requirePhysicalRoom || input.strictPhysicalRoom ? { admit: false, reason: "available" } : { admit: true, reason: "unknown" };
  if (input.predictedBytes <= admissionSpendableBytesV1(input)!) return { admit: true, reason: "fits" };
  return !input.strictPhysicalRoom && (!input.requirePhysicalRoom || input.forced === true) && input.wardenLevel === "calm" && input.runningUnits === 0 && (input.forced !== true || input.availableBytes >= input.predictedBytes) && input.waitedMilliseconds >= input.policy.waitMilliseconds * (input.cancelled ? 2 : 1) ? { admit: true, reason: "waited-out" } : { admit: false, reason: "available" };
}

/** 📣️ Describes why a compiler unit is waiting. */
export function formatAdmissionHeldV1(language: "en" | "de", kind: "available" | "warden" | "swap" | "cancelled", values: Readonly<Record<"unit" | "predicted" | "available" | "margin" | "level" | "seconds", string | number>>): string {
  return schema.definitions.Messages.const[language].held[kind].replace(/\{([a-z]+)\}/gu, (match, name: string) => name in values ? String(values[name as keyof typeof values]) : match);
}

/** 🗄️ The default telemetry store: `<cache>/build-telemetry/units.jsonl`, never cleared by fresh builds. */
export function unitHistoryPathV1(cacheRoot: string): string {
  return join(cacheRoot, ADMISSION_POLICY_V1.storeDirectory, ADMISSION_POLICY_V1.storeFile);
}

/** 🖥️ Native Cargo measurements follow the compiler host even for cross-target builds. */
export function localUnitHistoryPathV1(cacheRoot: string, platform = process.platform, architecture = process.arch): string {
  return join(cacheRoot, ADMISSION_POLICY_V1.storeDirectory, `units-${platform}-${architecture}.jsonl`);
}

/** 🗜️ Keeps the newest `window` observations of every key, ordered by time. An observation is identified by its key and time: a later row of the same identity (the refinement of an incrementally recorded one) replaces the earlier. */
export function compactUnitHistoryV1(rows: readonly UnitObservationV1[]): Map<string, UnitObservationV1[]> {
  const identities = new Map<string, UnitObservationV1>(), history = new Map<string, UnitObservationV1[]>();
  for (const row of rows) identities.set(`${row.atMs}|${row.key}`, row);
  for (const row of [...identities.values()].sort((left, right) => left.atMs - right.atMs)) {
    const rows = history.get(row.key);
    if (!rows) history.set(row.key, [row]);
    else { rows.push(row); if (rows.length > ADMISSION_POLICY_V1.window) rows.shift(); }
  }
  return history;
}

/** 📖️ Reads the store. A record is complete exactly when its line is newline-terminated: the unterminated tail of an interrupted append is dropped, and a terminated line that is not JSON at all (a torn or zero-filled block left by a killed writer or a full disk) is dropped as a miss, so the next compaction evicts it; a complete line of the older shape (`olderObservationShapeV1`) is dropped the same way, and every other line that parses must satisfy `ObservationV1`. */
export async function readUnitHistoryV1(path: string): Promise<Map<string, UnitObservationV1[]>> {
  if (!existsSync(path)) return new Map();
  const text = await readFile(path, "utf8"), end = text.lastIndexOf("\n") + 1, rows: UnitObservationV1[] = [];
  for (let start = 0, stop = text.indexOf("\n"); stop >= 0 && stop < end; start = stop + 1, stop = text.indexOf("\n", start)) {
    if (stop === start) continue;
    let row: unknown;
    try { row = JSON.parse(text.slice(start, stop)); } catch (error) { if (error instanceof SyntaxError) continue; throw error; }
    if (!olderObservationShapeV1(row)) rows.push(admitObservationV1(row));
  }
  return compactUnitHistoryV1(rows);
}

/** ✍️ Merges new observations into the store under its exclusive lease and rewrites it compacted, atomically. */
export async function recordUnitHistoryV1(path: string, rows: readonly UnitObservationV1[], options: Readonly<{ leaseDirectory: string; control: CompilerAdmissionControl }>): Promise<void> {
  checkResourceLeaseControl(options.control);
  path = requireMaterializedPathV1(path);
  const temporary = requireMaterializedPathV1(`${path}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`);
  for (const row of rows) admitObservationV1(row);
  const lease = await acquireQueuedResourceLease({ directory: options.leaseDirectory, resource: JSON.stringify([ADMISSION_POLICY_V1.storeNamespace, resolve(path)]), mode: "exclusive", owner: randomBytes(16).toString("base64url"), signal: options.control.signal, control: options.control });
  try {
    const merged = compactUnitHistoryV1([...[...(await readUnitHistoryV1(path)).values()].flat(), ...rows]);
    checkResourceLeaseControl(options.control);
    await mkdir(dirname(path), { recursive: true });
    checkResourceLeaseControl(options.control);
    await writeFile(temporary, [...merged.values()].flat().sort((left, right) => left.atMs - right.atMs).map((row) => `${JSON.stringify(row)}\n`).join(""));
    checkResourceLeaseControl(options.control);
    await rename(temporary, path);
    checkResourceLeaseControl(options.control);
  } finally { try { await rm(temporary, { force: true }); } finally { lease.release(); } }
}

/** 🪵️ Appends observations durably as units complete: under the store's exclusive lease it cuts an unterminated tail left by a killed writer, writes whole newline-terminated records with one append and syncs them, so a crash loses at most the record being written and concurrent writers never interleave. Rows are refined later by recording the same key and time again; `recordUnitHistoryV1` compacts the store. */
export async function appendUnitHistoryV1(path: string, rows: readonly UnitObservationV1[], options: Readonly<{ leaseDirectory: string; control: CompilerAdmissionControl }>): Promise<void> {
  checkResourceLeaseControl(options.control);
  path = requireMaterializedPathV1(path);
  for (const row of rows) admitObservationV1(row);
  if (!rows.length) return;
  const lease = await acquireQueuedResourceLease({ directory: options.leaseDirectory, resource: JSON.stringify([ADMISSION_POLICY_V1.storeNamespace, resolve(path)]), mode: "exclusive", owner: randomBytes(16).toString("base64url"), signal: options.control.signal, control: options.control });
  try {
    checkResourceLeaseControl(options.control);
    await mkdir(dirname(path), { recursive: true });
    const handle = await open(path, "a+");
    try {
      const { size } = await handle.stat(), block = Buffer.alloc(Math.min(size, 65536));
      let end = size;
      while (end > 0) {
        const start = Math.max(0, end - block.length), { bytesRead } = await handle.read(block, 0, end - start, start), cut = block.subarray(0, bytesRead).lastIndexOf(10);
        if (cut >= 0) { end = start + cut + 1; break; }
        end = start;
      }
      if (end < size) await handle.truncate(end);
      await handle.appendFile(rows.map((row) => `${JSON.stringify(row)}\n`).join(""));
      await handle.sync();
    } finally { await handle.close(); }
  } finally { lease.release(); }
}

const klocCache = new Map<string, Promise<number>>(), closureCache = new Map<string, Promise<number | undefined>>();

const sourceLinesV1 = (bytes: Uint8Array): number => {
  let lines = 0;
  for (const byte of bytes) if (byte === 10) lines++;
  return lines;
};

async function buildScriptLinesV1(source: string, manifestDirectory: string): Promise<number | undefined> {
  const root = resolve(manifestDirectory), lengths = new Map<string, number>();
  try {
    const inputs = await readRustSourceClosureV1([resolve(source)], root, [], async path => {
      const local = relative(root, path);
      if (isAbsolute(local) || local === ".." || local.startsWith(".." + sep)) throw Error("Build script input is outside its package");
      const bytes = await readFile(path).catch(() => null);
      if (bytes) {
        const tokens = rustTokens(bytes.toString("utf8"));
        if (tokens.some((token, index) => token.text === "[" && (tokens[index + 1]?.text === "cfg" || tokens[index + 1]?.text === "cfg_attr") &&
          (tokens[index - 1]?.text === "#" || tokens[index - 1]?.text === "!" && tokens[index - 2]?.text === "#"))) {
          throw Error("Build script input depends on compiler configuration");
        }
        lengths.set(local.replaceAll("\\", "/"), sourceLinesV1(bytes));
      }
      return bytes;
    }, { manifestDirectory: root, generated: () => { throw Error("Build script input requires compiler expansion"); } }, undefined, false);
    if (inputs.some(input => input.kind !== "source")) return undefined;
    return inputs.reduce((total, input) => total + lengths.get(input.path)!, 0);
  } catch { return undefined; }
}

/** 📚️ The lines of the modules a library or binary root pulls in through `mod` declarations and `#[path]` mounts (disabled cfg branches excluded), `undefined` when the closure cannot be resolved without the compiler: the unit's own sources, never those of the packages that share its taxonomy folder.
 * @see buildScriptLinesV1 */
async function moduleClosureLinesV1(source: string): Promise<number | undefined> {
  const entry = resolve(source), root = parse(entry).root, lengths = new Map<string, number>();
  try {
    const inputs = await readRustSourceClosureV1([entry], root, [], async path => {
      const bytes = await readFile(path).catch(() => null);
      if (bytes) lengths.set(relative(root, path).replaceAll("\\", "/"), sourceLinesV1(bytes));
      return bytes;
    }, undefined, undefined, false);
    return inputs.filter(input => input.kind === "source").reduce((total, input) => total + lengths.get(input.path)!, 0);
  } catch (error) {
    const values = { source: entry, reason: error instanceof Error ? error.message : String(error) };
    console.error(`[admission] ${formatWaitV1("en", "closure", values)} / ${formatWaitV1("de", "closure", values)}`);
    return undefined;
  }
}

/** 📦️ Whether a directory belongs to another package: it holds a manifest, or its package directory holds one per language. */
async function packagedDirectoryV1(directory: string, entries: readonly Readonly<{ name: string; isFile(): boolean; isDirectory(): boolean }>[]): Promise<boolean> {
  const { packageManifestFile, packageDirectory } = ADMISSION_POLICY_V1;
  if (entries.some((entry) => entry.isFile() && entry.name === packageManifestFile)) return true;
  if (!entries.some((entry) => entry.isDirectory() && entry.name === packageDirectory)) return false;
  const root = join(directory, packageDirectory), languages = await readdir(root, { withFileTypes: true }).catch(() => []);
  return (await Promise.all(languages.map((language) => stat(join(root, language.name, packageManifestFile)).then((found) => found.isFile(), () => false)))).includes(true);
}

/** 📏️ Thousands of Rust source lines for the cold estimate. Build scripts use their source closure when it can be resolved without compiler cfg; every other unit uses its module closure, else the sources below its directory without the folders of other packages and skipped directories. */
export async function sourceKlocV1(source: string, buildScriptManifestDirectory?: string): Promise<number> {
  if (buildScriptManifestDirectory) {
    const lines = await buildScriptLinesV1(source, buildScriptManifestDirectory);
    if (lines !== undefined) return lines / 1000;
  }
  const entry = resolve(source);
  if (!buildScriptManifestDirectory) {
    if (!closureCache.has(entry)) closureCache.set(entry, moduleClosureLinesV1(entry));
    const closure = await closureCache.get(entry);
    if (closure !== undefined) return closure / 1000;
  }
  const root = dirname(resolve(source));
  let cached = klocCache.get(root);
  if (!cached) {
    const walk = async (directory: string, nested: boolean): Promise<number> => {
      let lines = 0;
      const entries = await readdir(directory, { withFileTypes: true }).catch(() => []);
      if (nested && await packagedDirectoryV1(directory, entries)) return 0;
      for (const entry of entries) {
        if (entry.isDirectory() && !ADMISSION_POLICY_V1.sourceSkipDirectories.includes(entry.name)) lines += await walk(join(directory, entry.name), true);
        else if (entry.isFile() && entry.name.endsWith(ADMISSION_POLICY_V1.sourceExtension)) lines += sourceLinesV1(await readFile(join(directory, entry.name)));
      }
      return lines;
    };
    cached = walk(root, false).then((lines) => lines / 1000);
    klocCache.set(root, cached);
  }
  return cached;
}

/** 🐧️ The bytes a Unix socket path must stay below on macOS (104) and Linux (108). */
const SOCKET_PATH_BYTES_V1 = 100;

/** 🔌️ A private broker endpoint: a short Unix socket path (sockets are limited to ~104 bytes) or a Windows named pipe. */
export function brokerEndpointV1(platform: NodeJS.Platform = process.platform, temporaryDirectory = tmpdir()): string {
  const name = `semio-broker-${process.pid}-${randomBytes(6).toString("hex")}`;
  if (platform === "win32") return `\\\\.\\pipe\\${name}`;
  const preferred = posix.join(temporaryDirectory, `${name}.sock`);
  return Buffer.byteLength(preferred) < SOCKET_PATH_BYTES_V1 ? preferred : posix.join("/tmp", `${name}.sock`);
}

/** 🧹️ The socket files of `names` that brokers of ended processes left behind (`semio-broker-<pid>-<id>.sock`); a broker that was killed never removes its own. */
export function staleBrokerEndpointsV1(names: readonly string[], alive: (pid: number) => boolean): readonly string[] {
  return names.filter((name) => { const pid = /^semio-broker-(\d+)-[0-9a-f]{12}\.sock$/u.exec(name)?.[1]; return pid !== undefined && !alive(Number(pid)); });
}

/** 🧹️ Removes the stale broker socket files of `directory` and returns their names. */
export function removeStaleBrokerEndpointsV1(directory: string, alive: (pid: number) => boolean = processAliveV1): readonly string[] {
  let names: string[];
  try { names = readdirSync(directory); } catch { return []; }
  const stale = staleBrokerEndpointsV1(names, alive);
  for (const name of stale) rmSync(join(directory, name), { force: true });
  return stale;
}

/** 🫀️ Whether a process of this machine runs (a process of another user counts as running). */
function processAliveV1(pid: number): boolean {
  try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; }
}

/** 🛣️ One registered Cargo pass, so units can be keyed by profile. */
export type BrokerPassV1 = Readonly<{ id: string; profile: string; target: string; placement?: "fleet-only" }>;

/** 📡️ Live broker counters for the timeline and the stall watchdog. */
/** 🧮 Current compiler counts, memory budget, resident bytes and pressure charge. */
export type BrokerStatsV1 = Readonly<{ running: number; waiting: number; frozen: boolean; budgetBytes: number; predictedRunningBytes: number; actualRunningBytes: number; chargedRunningBytes: number; lastActivityMs: number; physicalHolds: Readonly<{available:number;warden:number;swap:number;spendableBytes:number|null}> }>;

/** 🔏️ The driver's admission broker. */
export interface AdmissionBrokerV1 {
  readonly endpoint: string;
  registerPass(pass: BrokerPassV1): void;
  placementFailed(passId: string): boolean;
  runningSchedulerPids(): readonly number[];
  observe(sample: Readonly<{ nonRustcBytes: number; swapOutBytesPerSecond: number | null }>): void;
  stats(): BrokerStatsV1;
  units(): readonly UnitRecordV1[];
  close(): Promise<void>;
}

/** 🔁️ The most rounds a unit asks to grow its grant: a sibling unit that gives its own growth back while this one waits shrinks the shared grant below the amount this one asked for, so a granted growth is re-checked against the grant instead of trusted. */
const growthRounds = 8;

type Entry = { firstAskedMs: number; serial?: boolean; heavy?: boolean; grown?: Readonly<{ extraBytes: number; release: () => void }>; request: AdmitRequestV1; key: string; lines: number; profile: string; predictedBytes: number; expectedWallMs: number | null; remainingMs: number; arrival: number; requestMs: number; admittedMs: number; rssBytes: number; chargedBytes: number; peakChargedBytes: number; swapped: boolean; cancelled: boolean; heldLoggedMs: number; held?: Readonly<{reason:"available"|"warden"|"swap";spendableBytes:number|null;budgetBytes:number;parentBudgetBytes:number|undefined;running:number;frozen:boolean}>; socket: Socket; forced?: boolean; pingedMs?: number; seenMs?: number; holder?: string; holderCheckedMs?: number };
type AdmissionCancellationV1 = Readonly<{ command: string; megabytes: number; reason?: string; buildScriptOutput?: string }>;

/** 📏️ The recorded peak of an authored unit class (`unitPeakClasses`), in bytes: the measured size of a known library or binary, which a cold forecast must not exceed with a generic final-link budget. */
export function recordedUnitPeakBytesV1(request: Pick<AdmitRequestV1, "package" | "crate" | "crateTypes"> & Partial<Pick<AdmitRequestV1,"target">>, profile?:string): number | undefined {
  const megabytes = cargoRecordedPeakMegabytesV1(request.package, request.crate, request.crateTypes, request.target !== undefined && profile !== undefined ? {target:request.target,profile} : undefined);
  return megabytes === undefined ? undefined : megabytes * 1048576;
}

/** 🔑️ Refuses a growth policy that lacks one of its limits, by name: a missing limit would turn every ask computed from it into NaN. */
export function requireGrowthPolicyV1<T extends object>(growth: T): T {
  for (const key of ["waitMilliseconds", "retryWaitMilliseconds", "overheadWaitMilliseconds", "progressMilliseconds", "widthMaximumUnits", "widthDelayMilliseconds", "widthWaitMilliseconds", "widthRetryMilliseconds", "widthIdleMilliseconds", "widthStepBytes", "toleranceBasisPoints"]) if (!Number.isSafeInteger((growth as Record<string, unknown>)[key])) throw refuseNativeBuildV1("invalid", "admission.growth-policy-key-missing", { key });
  return growth;
}

/** ▶️ Starts the admission broker: wrappers connect, ask for admission, stream resident memory and report completion.
 * The budget accounts for the inherited reservation and the rolling resident footprint of the driver's other children. */
export async function startAdmissionBrokerV1(options: Readonly<{ physicalBytes: number; reserveBytes?: number; strictFinals?: boolean; parentMemoryAllowanceBytes?: number; liveParentMemoryAllowanceBytes?: () => number | undefined; growth?: GrantGrowthPortV1; hintDirectory?: string; onGrowthRevoked?: (reason: unknown) => void | Promise<void>; history: ReadonlyMap<string, readonly UnitObservationV1[]>; endpoint?: string; now?: () => number; onCompleted?: (unit: UnitRecordV1) => void; localHistory?: ReadonlyMap<string, readonly UnitObservationV1[]>; onVerifiedLocal?: (unit: UnitRecordV1) => void; totalBytes?: number; available?: () => number | undefined; warden?: () => "calm" | "guard" | "danger" | undefined; wardenTrigger?: () => string | null | undefined; wardenShedding?: () => boolean; cancels?: (sinceMs: number) => readonly AdmissionCancellationV1[] | Promise<readonly AdmissionCancellationV1[]>; log?: (line: string) => void; diagnosticLaunch?:()=>Readonly<{scheduler:string;wrapper:string|null}>|undefined; onWaits?: (rows: readonly UnitWaitV1[]) => void; stopped?: (pid: number) => boolean; holder?: (pid: number) => string | null | undefined; waits?: Partial<typeof ADMISSION_POLICY_V1.waits>; bounds?: Partial<typeof ADMISSION_POLICY_V1.bounds>; growthPolicy?: Partial<typeof ADMISSION_POLICY_V1.growth> }>): Promise<AdmissionBrokerV1> {
  const physicalBytes=admissionMemoryBytesV1(options.physicalBytes,0),reserve=options.reserveBytes??admissionReserveBytesV1(physicalBytes);
  let parentAllowance=options.parentMemoryAllowanceBytes;
  let seenParentAllowance=parentAllowance;
  if(!Number.isSafeInteger(reserve)||reserve<0||reserve>physicalBytes||parentAllowance!==undefined&&(!Number.isSafeInteger(parentAllowance)||parentAllowance<0))throw refuseNativeBuildV1("invalid","admission.invalid-compiler-broker-memory-allowance");
  const now = options.now ?? Date.now, endpoint = options.endpoint ?? brokerEndpointV1(), passes = new Map<string, BrokerPassV1>(), bounds = { ...ADMISSION_POLICY_V1.bounds, ...options.bounds }, growthPolicy = requireGrowthPolicyV1({ ...ADMISSION_POLICY_V1.growth, ...options.growthPolicy });
  const leaveHint = (request: AdmitRequestV1, predictedBytes: number): void => { if (options.hintDirectory !== undefined) writeCargoPeakHintV1(options.hintDirectory, request.emitsLink === false ? "metadata" : "linked", request.package, Math.ceil(predictedBytes / 1048576)); };
  const firstAsks = firstAsksV1(options.hintDirectory, now, bounds.queueMilliseconds);
  const waiting: Entry[] = [], running = new Set<Entry>(), completed: UnitRecordV1[] = [], nonRustc: { atMs: number; bytes: number }[] = [];
  const verifiedLocal = new Set<UnitRecordV1>(), placementFailures=new Set<string>(), asking = new Map<Socket, number>();
  const availablePolicy = ADMISSION_POLICY_V1.available, totalBytes = options.totalBytes ?? admissionMemoryBytesV1(), heldLogMs = Math.max(availablePolicy.pollMilliseconds, Math.floor(availablePolicy.waitMilliseconds / 6));
  const readAvailable = options.available ?? hostAvailableBytesV1, readLevel = options.warden ?? (() => wardenLoaded?.readHostWardenStateV1()?.level), readTrigger = options.wardenTrigger ?? (() => wardenLoaded?.readHostWardenStateV1()?.trigger), readShedding = options.wardenShedding ?? (() => (wardenLoaded?.readHostWardenStateV1()?.suspended?.length ?? 0) > 0);
  const readCancels = options.cancels ?? (async (sinceMs: number) => (await loadWardenV1())?.readHostWardenCancelsSinceV1(sinceMs) ?? []);
  let poll: ReturnType<typeof setTimeout> | undefined, closed = false;
  void loadWardenV1().then((module) => { try { module?.ensureHostWardenV1(); } catch { return; } });
  let frozen = false, swapOutBytesPerSecond: number | null = null, arrivals = 0, lastActivityMs = now();
  const backfilledHeads = new WeakSet<Entry>();
  const heavyUnit = (key: string): boolean => { const parts = unitKeyPartsV1(key); return parts !== null && carvingOfUnitV1(ADMISSION_POLICY_V1.unitCeiling, parts) !== undefined; };
  const nonCompiler = (): number => Math.max(0, ...nonRustc.map((row) => row.bytes));
  let drainByOrder = false;
  const exclusiveHold = (): boolean => parentAllowance !== undefined && nonCompiler() > 0 && budget() === 0;
  const parentBudget = ():number|undefined => parentAllowance===undefined?undefined:Math.max(0,parentAllowance-nonCompiler());
  const budget = (): number => Math.max(0,Math.min(physicalBytes-reserve,parentAllowance??Infinity)-nonCompiler());
  const verdict = (socket: Socket, admitted: boolean): void => { if (!socket.destroyed) socket.write(`{"v":1,"op":"verdict","admitted":${admitted}}\n`); };
  const charged = (): number => [...running].reduce((sum, entry) => sum + entry.chargedBytes, 0);
  const stateNow = (isFrozen: boolean): AdmissionStateV1 => ({ budgetBytes: budget(), parentMemoryAllowanceBytes:parentBudget(), frozen: isFrozen, nowMs: now(), running: [...running].map((entry) => ({ predictedBytes: Math.max(entry.predictedBytes, entry.chargedBytes), expectedEndMs: entry.expectedWallMs === null ? null : entry.admittedMs + entry.expectedWallMs, ...entry.heavy ? { heavy: true } : {} })) });
  /** 🔄️ Follows the parent grant while it grows in place: a run's reservation rises as memory frees up, so a unit that did not fit the allowance seen at start is judged against the live reservation, never against the stale start value. Only rises are taken; supplementary growth stays booked separately. */
  const followParentGrant = (): void => {
    if (parentAllowance === undefined || !options.liveParentMemoryAllowanceBytes) return;
    let live: number | undefined;
    try { live = options.liveParentMemoryAllowanceBytes(); } catch { return; }
    if (live === undefined || !Number.isSafeInteger(live) || seenParentAllowance === undefined || live <= seenParentAllowance) return;
    parentAllowance += live - seenParentAllowance;
    seenParentAllowance = live;
  };
  const availableFor = (entry: Pick<Entry, "request" | "predictedBytes" | "forced" | "serial" | "cancelled" | "requestMs">, availableBytes: number | undefined, wardenLevel: "calm" | "guard" | "danger" | undefined, atMs: number): AvailableAdmissionV1 & Readonly<{spendableBytes:number|null}> => {
    const unrealized = [...running].reduce((sum, row) => sum + Math.max(0, row.predictedBytes - row.chargedBytes), 0);
    const strictPhysicalRoom = (options.strictFinals === true || parentAllowance !== undefined) && strictFinalLinkV1(entry.request);
    const requirePhysicalRoom = strictPhysicalRoom || parentAllowance !== undefined && entry.request.target !== "host" && entry.request.crateTypes.includes("cdylib");
    const granted = parentAllowance !== undefined && !requirePhysicalRoom && running.size === 0 && (entry.forced === true || entry.serial === true || entry.predictedBytes <= (parentBudget() ?? 0));
    const alone = parentAllowance !== undefined && running.size === 0 && !exclusiveHold() && admissionAloneV1({ predictedBytes: entry.predictedBytes, foreignBytes: nonCompiler(), grantBytes: parentAllowance, availableBytes, waitedMilliseconds: atMs - entry.requestMs, stallMilliseconds: bounds.stallMilliseconds, toleranceBasisPoints: growthPolicy.toleranceBasisPoints });
    let wardenTrigger: string | null | undefined;
    if (alone && wardenLevel === "guard") try { wardenTrigger = readTrigger(); } catch { wardenTrigger = undefined; }
    let wardenShedding = false;
    if (granted && wardenLevel === "guard") try { wardenShedding = readShedding(); } catch { wardenShedding = false; }
    const input={ requirePhysicalRoom, strictPhysicalRoom, forced: entry.forced === true, granted, alone, wardenTrigger, wardenShedding, predictedBytes: entry.predictedBytes, availableBytes, totalBytes, runningUnrealizedBytes: unrealized, runningUnits: running.size, waitedMilliseconds: atMs - entry.requestMs, wardenLevel, swapOutBytesPerSecond, cancelled: entry.cancelled, policy: availablePolicy };return {...availableAdmissionV1(input),spendableBytes:admissionSpendableBytesV1(input)};
  };
  let guardHeld = false, endHeldWait: (() => void) | undefined;
  let overheadTimeout: OverheadGrowthTimeoutV1 | undefined;
  let width: Readonly<{ extraBytes: number; release: () => void }> | undefined, widthTimer: ReturnType<typeof setTimeout> | undefined, widthIdleSinceMs: number | undefined, widthDeclinedMs = -Infinity, widening = false;
  const calm = (): boolean => { try { return !frozen && readLevel() === "calm"; } catch { return false; } };
  const giveBackWidth = (): void => {
    const lent = width;
    if (!lent) return;
    width = undefined; widthIdleSinceMs = undefined;
    parentAllowance = Math.max(0, (parentAllowance ?? 0) - lent.extraBytes);
    try { lent.release(); } catch { return; }
  };
  /** ↔️ Holds the grant as wide as the waiting units need and the host allows: gives the lent room back when it is idle or the host is under pressure, else asks for the room of the first waiting unit beside the units that run. A refusal leaves the unit as it was. */
  const widen = (): void => {
    if (width && running.size <= 1) {
      if (waiting.length) widthIdleSinceMs = undefined; else widthIdleSinceMs ??= now();
      if (!calm() || widthIdleSinceMs !== undefined && now() - widthIdleSinceMs >= growthPolicy.widthIdleMilliseconds) giveBackWidth();
    } else widthIdleSinceMs = undefined;
    const first = admissionOrderV1(waiting)[0];
    if (closed || widening || !first || !options.growth || parentAllowance === undefined || parentAllowance <= 0 || first.serial || first.forced || rescuing.size > 0) return;
    if (running.size === 0 || running.size >= growthPolicy.widthMaximumUnits || exclusiveHold() || [...running].some((entry) => entry.serial || entry.forced) || first.heavy && [...running].some((entry) => entry.heavy)) return;
    const atMs = now(), need = first.predictedBytes + [...running].reduce((sum, entry) => sum + Math.max(entry.predictedBytes, entry.chargedBytes), 0) + nonCompiler();
    if (atMs - first.requestMs < growthPolicy.widthDelayMilliseconds || atMs - widthDeclinedMs < growthPolicy.widthRetryMilliseconds || need <= parentAllowance || need > physicalBytes - reserve || !calm()) return;
    const control = new AbortController();
    widening = true;
    void growParent(first.request.crate === buildScriptCrateV1 ? first.key : first.request.crate, Math.max(need, parentAllowance + growthPolicy.widthStepBytes), control.signal, () => undefined, growthPolicy.widthWaitMilliseconds).then((outcome) => {
      if (outcome.kind !== "grown" || outcome.extraBytes <= 0) { if (outcome.kind === "grown") outcome.release(); widthDeclinedMs = now(); return; }
      if (closed) { outcome.release(); return; }
      const before = width;
      width = { extraBytes: (before?.extraBytes ?? 0) + outcome.extraBytes, release: () => { before?.release(); outcome.release(); } };
      parentAllowance = (parentAllowance ?? 0) + outcome.extraBytes;
    }).catch(() => { widthDeclinedMs = now(); }).finally(() => { widening = false; if (!closed) schedule(); });
  };
  const watchWidth = (): void => {
    if (closed || widthTimer || options.growth === undefined || !width && !(waiting.length && running.size)) return;
    widthTimer = setTimeout(() => { widthTimer = undefined; widen(); watchWidth(); }, growthPolicy.widthDelayMilliseconds);
    widthTimer.unref?.();
  };
  const schedule = (): void => {
    guardHeld = false;
    for(const entry of waiting)entry.held=undefined;
    followParentGrant();
    frozen = admissionFrozenV1(frozen, { actualBytes: charged(), budgetBytes: budget(), swapOutBytesPerSecond });
    const ordered = admissionOrderV1(waiting, now()), state = stateNow(frozen);
    const door = ordered.findIndex((entry) => entry.forced), admitted = admitWaitersV1(state, ordered).filter((index) => door < 0 || index === door);
    if (!exclusiveHold()) drainByOrder = false;
    if (drainByOrder && running.size === 0 && !admitted.length && ordered.length) ordered[0]!.forced = true;
    const forced = running.size === 0 && !admitted.length ? ordered.findIndex((entry) => entry.forced) : -1;
    if (forced >= 0) admitted.push(forced);
    else if (running.size === 0 && !admitted.length && ordered.length && parentAllowance !== undefined && !exclusiveHold() && ordered[0]!.predictedBytes + nonCompiler() <= parentAllowance) admitted.push(0);
    let held = false;
    if (admitted.length) {
      const safely = <T>(read: () => T): T | undefined => { try { return read(); } catch { return undefined; } };
      const availableBytes = safely(readAvailable), wardenLevel = safely(readLevel), margin = Math.floor(totalBytes * availablePolicy.marginBasisPoints / 10000);
      for (const index of admitted) {
        const entry = ordered[index]!, atMs = now(), decision = availableFor(entry, availableBytes, wardenLevel, atMs);
        if (!decision.admit) {
          held = true;
          entry.held={reason:decision.reason==="warden"||decision.reason==="swap"?decision.reason:"available",spendableBytes:decision.spendableBytes,budgetBytes:budget(),parentBudgetBytes:parentBudget(),running:running.size,frozen};
          if (decision.reason === "warden" || decision.reason === "swap") guardHeld = true;
          if (options.log && atMs - entry.heldLoggedMs >= heldLogMs) {
            entry.heldLoggedMs = atMs;
            const megabytes = (bytes: number): number => Math.round(bytes / 1048576), kind = decision.reason === "warden" || decision.reason === "swap" ? decision.reason : entry.cancelled ? "cancelled" : "available";
            const values = { unit: entry.request.crate === buildScriptCrateV1 ? entry.key : entry.request.crate, predicted: megabytes(entry.predictedBytes), available: availableBytes === undefined ? "?" : megabytes(availableBytes), margin: megabytes(margin), level: wardenLevel ?? "unknown", seconds: Math.round((atMs - entry.requestMs) / 1000) };
            try { options.log(`[admission] ${formatAdmissionHeldV1("en", kind, values)} / ${formatAdmissionHeldV1("de", kind, values)}`); } catch { held = true; }
          }
          if (index === 0 && admitted.length === 1 && state.running.length === 0 && !state.frozen && decision.reason === "available" && !entry.forced && !entry.serial && !backfilledHeads.has(entry) && door < 0) {
            for (const follower of ordered.slice(1)) {
              const at = now(), deadline = entry.requestMs + bounds.stallMilliseconds;
              if (follower.forced || follower.serial) break;
              if (follower.socket.destroyed || follower.expectedWallMs === null || follower.expectedWallMs <= 0 || at + follower.expectedWallMs >= deadline || follower.predictedBytes > budget() || follower.predictedBytes > (parentBudget() ?? Infinity)) continue;
              const spare = safely(readAvailable), level = safely(readLevel);
              if (level !== "calm" || availableFor(entry, spare, level, at).admit || !availableFor(follower, spare, level, at).admit) continue;
              backfilledHeads.add(entry);
              waiting.splice(waiting.indexOf(follower), 1);
              follower.admittedMs = now();
              bookHolder(follower);
              running.add(follower);
              lastActivityMs = follower.admittedMs;
              verdict(follower.socket, true);
              break;
            }
          }
          continue;
        }
        waiting.splice(waiting.indexOf(entry), 1);
        firstAsks.release(entry.key);
        entry.admittedMs = now();
        bookHolder(entry);
        running.add(entry);
        lastActivityMs = entry.admittedMs;
        verdict(entry.socket, true);
      }
    }
    if (held && !endHeldWait) endHeldWait = beginAdmissionWaitV1();
    else if (!held && endHeldWait) { endHeldWait(); endHeldWait = undefined; }
    if (held && !poll && !closed) { poll = setTimeout(() => { poll = undefined; schedule(); }, availablePolicy.pollMilliseconds); poll.unref?.(); }
    watchWidth();
  };
  const giveBackGrowth = (entry: Entry): void => {
    const grown = entry.grown;
    if (!grown) return;
    entry.grown = undefined;
    parentAllowance = Math.max(0, (parentAllowance ?? 0) - grown.extraBytes);
    try { grown.release(); } catch { return; }
  };
  const forget = (entry: Entry | undefined): void => {
    if (!entry) return;
    const index = waiting.indexOf(entry);
    if (index >= 0) waiting.splice(index, 1);
    running.delete(entry);
    giveBackGrowth(entry);
    schedule();
  };
  const growing = new Set<Readonly<{ unit: string; predictedMegabytes: number; sinceMs: number }>>(), queuedLogged = new WeakMap<Entry, number>();
  let waitsPublished = false;
  const waitsTick = (): void => {
    const at = now(), mebi = 1048576, policy = { ...ADMISSION_POLICY_V1.waits, ...options.waits }, ordered = admissionOrderV1(waiting, at), runningCount = running.size;
    const held = Math.round([...running].reduce((sum, entry) => sum + Math.max(entry.predictedBytes, entry.chargedBytes), 0) / mebi), budgetMb = Math.round(budget() / mebi), grantMb = parentAllowance === undefined ? 0 : Math.floor(parentAllowance / mebi), foreignMb = Math.round(nonCompiler() / mebi), exclusive = exclusiveHold();
    const rows: UnitWaitV1[] = [...growing].map((grow) => ({ unit: grow.unit, reason: "growth", predictedMegabytes: grow.predictedMegabytes, seconds: Math.round((at - grow.sinceMs) / 1000), place: 0, count: 0, running: runningCount, heldMegabytes: held, budgetMegabytes: budgetMb, grantMegabytes: grantMb, foreignMegabytes: foreignMb }));
    ordered.forEach((entry, index) => {
      const unit = entry.request.crate === buildScriptCrateV1 ? entry.key : entry.request.crate, row: UnitWaitV1 = { unit, reason: exclusive ? "exclusive" : runningCount === 0 ? guardHeld ? "guard" : "idle" : "queue", predictedMegabytes: Math.ceil(entry.predictedBytes / mebi), seconds: Math.round((at - entry.requestMs) / 1000), place: index + 1, count: ordered.length, running: runningCount, heldMegabytes: held, budgetMegabytes: budgetMb, grantMegabytes: grantMb, foreignMegabytes: foreignMb };
      rows.push(row);
      if (!options.log || at - Math.max(queuedLogged.get(entry) ?? entry.requestMs, entry.heldLoggedMs) < policy.progressMilliseconds) return;
      queuedLogged.set(entry, at);
      const name = waitNameV1(row), values = waitValuesV1(row);
      try { options.log(`[admission] ${formatWaitV1("en", name, values)} / ${formatWaitV1("de", name, values)}`); } catch { return; }
    });
    if (!rows.length && !waitsPublished) return;
    waitsPublished = rows.length > 0;
    try { options.onWaits?.(rows); } catch { return; }
  };
  const readStopped = options.stopped ?? processStoppedV1, readHolder = options.holder ?? processHolderV1, rescuing = new Set<Entry>();
  const bookHolder = (entry: Entry): void => { entry.holder = readHolder(entry.request.pid) ?? undefined; entry.holderCheckedMs = now(); };
  const earlyRescues = new WeakSet<Entry>();
  const rescueStalled = (): void => {
    const first = admissionOrderV1(waiting)[0];
    if (!options.growth || parentAllowance === undefined || parentAllowance <= 0 || !first || first.serial || rescuing.has(first)) return;
    const waitedMs = now() - first.requestMs;
    if (first.forced || waitedMs >= bounds.stallMilliseconds) return;
    const early = waitedMs < (options.waits?.progressMilliseconds ?? ADMISSION_POLICY_V1.waits.progressMilliseconds);
    if (early && (running.size !== 0 || rescuing.size !== 0 || exclusiveHold() || earlyRescues.has(first))) return;
    const runningBytes = [...running].reduce((sum, entry) => sum + Math.max(entry.predictedBytes, entry.chargedBytes), 0), need = first.predictedBytes + runningBytes + nonCompiler();
    if (first.predictedBytes + runningBytes > parentAllowance || need <= parentAllowance) return;
    if (early) earlyRescues.add(first);
    const control = new AbortController(), abort = (): void => control.abort();
    first.socket.once("close", abort);
    rescuing.add(first);
    void growParent(first.request.crate === buildScriptCrateV1 ? first.key : first.request.crate, need, control.signal, () => undefined, growthPolicy.overheadWaitMilliseconds).then((outcome) => {
      if (outcome.kind !== "grown") {
        if ((outcome.kind === "alone" || outcome.kind === "refused" && outcome.reason === "parent-memory") && !strictWasmLinkV1(first.request) && waiting.includes(first) && !control.signal.aborted) { first.serial = true; first.predictedBytes = Math.min(first.predictedBytes, parentAllowance ?? first.predictedBytes); schedule(); }
        return;
      }
      if (!waiting.includes(first) || control.signal.aborted) { outcome.release(); return; }
      const before = first.grown;
      first.grown = { extraBytes: (before?.extraBytes ?? 0) + outcome.extraBytes, release: () => { before?.release(); outcome.release(); } };
      parentAllowance = (parentAllowance ?? 0) + outcome.extraBytes;
      schedule();
    }).catch(() => undefined).finally(() => { rescuing.delete(first); first.socket.off("close", abort); });
  };
  const watchdog = (): void => {
    const at = now(), say = (name: keyof typeof schema.definitions.Messages.const.en.waits, values: Readonly<Record<string, string | number>>): void => { try { options.log?.(`[admission] ${formatWaitV1("en", name, values)} / ${formatWaitV1("de", name, values)}`); } catch { return; } };
    const nameOf = (entry: Entry): string => entry.request.crate === buildScriptCrateV1 ? entry.key : entry.request.crate;
    let changed = false;
    for (const entry of [...waiting]) {
      const waitedMs = at - entry.requestMs;
      const grantShort = parentAllowance !== undefined && entry.predictedBytes > parentAllowance;
      if (waitedMs >= bounds.queueMilliseconds && grantShort) {
        waiting.splice(waiting.indexOf(entry), 1);
        giveBackGrowth(entry);
        lastActivityMs = at;
        changed = true;
        say("expired", { unit: nameOf(entry), seconds: Math.round(waitedMs / 1000), minutes: Math.ceil(bounds.queueMilliseconds / 60000) });
        const wire = admitDefinition("RefusalV1", { v: 1, op: "refused", reason: "parent-memory", predictedBytes: entry.predictedBytes, allowanceBytes: parentBudget() ?? 0 });
        if (!entry.socket.destroyed) entry.socket.end(JSON.stringify(wire) + "\n");
        continue;
      }
      if (waitedMs >= bounds.queueMilliseconds && !entry.forced) {
        entry.forced = true;
        lastActivityMs = at;
        changed = true;
        say("alone", { unit: nameOf(entry), seconds: Math.round(waitedMs / 1000), predicted: Math.ceil(entry.predictedBytes / 1048576), total: Math.floor(totalBytes / 1048576) });
      }
      if (at - (entry.pingedMs ?? entry.requestMs) >= bounds.heartbeatMilliseconds) { entry.pingedMs = at; verdict(entry.socket, false); }
    }
    for (const entry of [...running]) {
      if (entry.holder !== undefined && at - (entry.holderCheckedMs ?? entry.admittedMs) >= bounds.holderCheckMilliseconds) {
        entry.holderCheckedMs = at;
        const holder = readHolder(entry.request.pid);
        if (holder === null || holder !== undefined && holder !== entry.holder) {
          say("gone", { unit: nameOf(entry), pid: entry.request.pid });
          lastActivityMs = at;
          changed = true;
          forget(entry);
          entry.socket.destroy();
          continue;
        }
      }
      const silentMs = at - (entry.seenMs ?? entry.admittedMs);
      if (silentMs < bounds.runningSilenceMilliseconds) continue;
      if (readStopped(entry.request.pid)) { entry.seenMs = at; continue; }
      say("silent", { unit: nameOf(entry), seconds: Math.round(silentMs / 1000) });
      lastActivityMs = at;
      changed = true;
      forget(entry);
      entry.socket.destroy();
    }
    const first = admissionOrderV1(waiting)[0];
    if (!first || running.size > 0 || first.forced || rescuing.has(first) || at - first.requestMs < bounds.stallMilliseconds) { if (changed) schedule(); return; }
    first.forced = true;
    drainByOrder = exclusiveHold();
    say("stalled", { unit: nameOf(first), seconds: Math.round((at - first.requestMs) / 1000), predicted: Math.ceil(first.predictedBytes / 1048576), budget: Math.round(budget() / 1048576) });
    schedule();
  };
  const waitsTimer = setInterval(() => { waitsTick(); rescueStalled(); watchdog(); }, options.waits?.publishMilliseconds ?? ADMISSION_POLICY_V1.waits.publishMilliseconds);
  waitsTimer.unref?.();
  const componentPeaks = new Map<string, readonly number[]>();
  const coldWarned = new Set<string>();
  type EstimateV1 = Readonly<{ key: string; history: readonly UnitObservationV1[]; lines: number; predictedBytes: number; trustedBytes: number | null; cancelled: boolean; cold: boolean }>;
  let cancelsRead: Readonly<{ atMs: number; rows: Promise<readonly AdmissionCancellationV1[]> }> | undefined;
  const cancelsRecent = (): Promise<readonly AdmissionCancellationV1[]> => {
    const at = now();
    if (!cancelsRead || at - cancelsRead.atMs >= availablePolicy.cancelsShareMilliseconds) cancelsRead = { atMs: at, rows: Promise.resolve().then(() => readCancels(at - availablePolicy.cancelledMemoryMilliseconds)).catch(() => []) };
    return cancelsRead.rows;
  };
  const predict = async (request: AdmitRequestV1, pass: BrokerPassV1, progress: { stage: string }): Promise<EstimateV1> => {
    progress.stage = "source";
    const tool = postLinkToolOfUnitV1(request), inputBytes = tool ? (await stat(request.source).catch(() => undefined))?.size ?? 0 : 0;
    const key = unitKeyV1(request, pass.profile), buildScript = request.crate === buildScriptCrateV1, kloc = tool ? 0 : await sourceKlocV1(request.source, buildScript ? request.manifestDir : undefined), lines = tool ? postLinkLinesV1(inputBytes) : Math.round(kloc * 1000), componentFinal = request.emitsLink !== false && request.crateTypes.includes("cdylib") && request.target !== "host";
    const history = admissionForecastHistoryV1(key, lines, options.history, options.localHistory, request.localInputKey);
    if (tool) {
      progress.stage = "warden";
      const predictedBytes = predictPostLinkBytesV1(history.map((row) => row.peakRssBytes), tool, inputBytes), records = await cancelsRecent(), needle = `${tool.name} `;
      const named = records.filter((record) => record.reason !== "ceiling" && record.command.includes(needle));
      return { key, history, lines, cold: !history.length, trustedBytes: history.length ? predictedBytes : null, cancelled: named.length > 0, predictedBytes: named.length ? Math.max(predictedBytes, Math.ceil(Math.max(...named.map((record) => record.megabytes)) * 1048576 * availablePolicy.cancelledFactorBasisPoints / 10000)) : predictedBytes };
    }
    const historyProfile = key.split("|")[2]!;
    const componentPeakKey = JSON.stringify([historyProfile, request.target]);
    if (componentFinal && !componentPeaks.has(componentPeakKey)) componentPeaks.set(componentPeakKey, componentFinalPeaksV1(options.history, historyProfile, request.target));
    const sibling = history.length || componentFinal ? [] : admissionSiblingHistoryV1(key, lines, options.history, options.localHistory, externalSourceV1(request.source));
    const ownRows = componentFinal && !history.length ? (options.history.get(key) ?? []).filter(trustedObservationV1) : [], cold = !history.length && !sibling.length && !componentFinal;
    const forecast = predictPeakBytesV1((history.length ? history : sibling.length ? sibling : ownRows).map((row) => row.peakRssBytes), { kloc: cold ? kloc : 0, component: componentFinal ? componentPeaks.get(componentPeakKey)! : null, lean: ["off", "false"].includes(unitKeyLtoV1(key) ?? ""), external: externalSourceV1(request.source), budgetBytes: cold ? unitBudgetMegabytesV1(ADMISSION_POLICY_V1.unitCeiling, key) * 1048576 : undefined });
    const sized = cold ? classCeilingBytesV1(key, forecast, options.history) : forecast;
    const recorded = recordedUnitPeakBytesV1(request,historyProfile), predicted = !history.length && strictWasmLinkV1(request) && recorded !== undefined ? predictPeakBytesV1([recorded,...ownRows.map(row=>row.peakRssBytes)], {kloc:0,component:null}) : !history.length && strictNativeLinkV1(request) ? Math.max(sized, recorded === undefined ? unitBudgetMegabytesV1(ADMISSION_POLICY_V1.unitCeiling, key) * 1048576 : predictPeakBytesV1([recorded], { kloc: 0, component: null })) : sized;
    const coldWarning = history.length || sibling.length || componentFinal || coldWarned.has(key) ? null : coldBudgetWarningV1(ADMISSION_POLICY_V1.unitCeiling, key, predicted);
    if (coldWarning) { coldWarned.add(key); options.log?.(`[native-build] ${coldWarning}`); }
    progress.stage = "warden";
    const records = await cancelsRecent(), needle = `--crate-name ${request.crate} `;
    const named = records.filter((record) => record.reason !== "ceiling" && (buildScript
      ? record.buildScriptOutput === request.outDir
      : record.command.includes(needle)));
    return { key, history, lines, cold, trustedBytes: history.length ? forecast : null, cancelled: named.length > 0, predictedBytes: named.length ? Math.max(predicted, Math.ceil(Math.max(...named.map((record) => record.megabytes)) * 1048576 * availablePolicy.cancelledFactorBasisPoints / 10000)) : predicted };
  };
  type GrowthOutcome = Readonly<{ kind: "grown"; extraBytes: number; release: () => void } | { kind: "alone" } | { kind: "refused"; reason: "beyond-host" | "no-host-fits" | "parent-memory"; allowanceBytes: number; waited?: true; timedOut?: true } | { kind: "cancelled" }>;
  let settling: Promise<void> | undefined;
  const growParent = async (unit: string, predictedBytes: number, signal: AbortSignal, queued: () => void, waitMilliseconds: number = growthPolicy.waitMilliseconds, offered = false): Promise<GrowthOutcome> => {
    const port = options.growth!, policy = growthPolicy, mebi = 1048576, allowance = parentAllowance!, held = (): GrowthOutcome => ({ kind: "refused", reason: "parent-memory", allowanceBytes: allowance });
    const safely = <T>(read: () => T): T | undefined => { try { return read(); } catch { return undefined; } };
    const say = (name: keyof typeof schema.definitions.Messages.const.en.growth, values: Readonly<Record<string, string | number>>): void => { try { options.log?.(`[admission] ${formatGrowthV1("en", name, values)} / ${formatGrowthV1("de", name, values)}`); } catch { return; } };
    const local = safely(port.local);
    if (!local) return held();
    const need = Math.ceil(predictedBytes / mebi), grant = Math.floor(allowance / mebi), base = { unit, predicted: need, grant };
    const verdict = decideGrantGrowthV1({ needMegabytes: need, grantMegabytes: grant, local, fleet: safely(port.fleet), offered, toleranceBasisPoints: policy.toleranceBasisPoints });
    if (verdict.kind === "fits") return { kind: "grown", extraBytes: 0, release: () => undefined };
    if (verdict.kind === "tolerated") { say("tolerated", { ...base, extra: verdict.extraMegabytes, available: verdict.availableMegabytes }); return { kind: "alone" }; }
    if (verdict.kind === "alone") { say("alone", { ...base, holdable: verdict.holdableMegabytes, physical: verdict.physicalMegabytes }); return { kind: "alone" }; }
    if (verdict.kind === "beyond-host") { say("beyondHost", { ...base, holdable: verdict.holdableMegabytes, largest: verdict.largestMegabytes }); return { kind: "refused", reason: "beyond-host", allowanceBytes: verdict.holdableMegabytes * mebi }; }
    if (verdict.kind === "refused") { say("refused", { ...base, origin: verdict.largestOrigin, largest: verdict.largestMegabytes }); return { kind: "refused", reason: "no-host-fits", allowanceBytes: verdict.largestMegabytes * mebi }; }
    const extra = verdict.extraMegabytes, startedMs = now(), minutes = Math.ceil(waitMilliseconds / 60000), seconds = (): number => Math.round((now() - startedMs) / 1000);
    say("asking", { ...base, extra, minutes });
    queued();
    const ticker = setInterval(() => { const facts = safely(port.local); say("waiting", { ...base, extra, available: facts?.availableMegabytes ?? "?", reserve: facts ? facts.floorMegabytes + facts.interactiveReserveMegabytes : "?", seconds: seconds() }); queued(); }, policy.progressMilliseconds);
    ticker.unref?.();
    const growth = Object.freeze({ unit, predictedMegabytes: need, sinceMs: startedMs });
    growing.add(growth);
    const inner = new AbortController(), relay = (): void => inner.abort();
    signal.addEventListener("abort", relay, { once: true });
    let guard: ReturnType<typeof setTimeout> | undefined;
    try {
      const acquired = port.acquire({ unit, extraMegabytes: extra, signal: inner.signal, waitMilliseconds, write: (line) => { try { options.log?.(line); } catch { return; } } });
      const late = new Promise<Readonly<{ granted: false; reason: "timeout" }>>((accept) => { guard = setTimeout(() => { inner.abort(); accept({ granted: false, reason: "timeout" }); }, waitMilliseconds + bounds.growthGraceMilliseconds); guard.unref?.(); });
      void acquired.then((outcome) => { if (outcome.granted && inner.signal.aborted && !signal.aborted) outcome.release(); }, () => undefined);
      const answer = await Promise.race([acquired, late]);
      if (answer.granted) { answer.revoked?.addEventListener("abort", () => { const stopped = Promise.resolve(options.onGrowthRevoked?.(answer.revoked!.reason)).then(() => undefined, () => undefined); settling = Promise.all([settling, stopped]).then(() => undefined); }, { once: true }); const given = answer.megabytes, paid = given === undefined || !Number.isFinite(given) ? extra : Math.min(extra, Math.max(0, Math.floor(given))); say("grown", { ...base, granted: grant + paid, seconds: seconds() }); return { kind: "grown", extraBytes: paid * mebi, release: () => { const pending = settling; if (pending === undefined) answer.release(); else void pending.then(() => answer.release()); } }; }
      if (answer.reason === "cancelled" && signal.aborted) { say("cancelled", { ...base, seconds: seconds() }); return { kind: "cancelled" }; }
      if (answer.reason === "authentication") say("authentication", base);
      else say("timeout", { ...base, minutes });
      return { kind: "refused", reason: "parent-memory", allowanceBytes: allowance, waited: true, ...answer.reason === "timeout" ? { timedOut: true as const } : {} };
    } finally { clearInterval(ticker); clearTimeout(guard); signal.removeEventListener("abort", relay); growing.delete(growth); }
  };
  const conservative = (request: AdmitRequestV1, pass: BrokerPassV1): EstimateV1 => {
    const key = unitKeyV1(request, pass.profile);
    const local = request.localInputKey ? options.localHistory?.get(localObservationKey(key, request.localInputKey)) : undefined;
    const budgetBytes = unitBudgetMegabytesV1(ADMISSION_POLICY_V1.unitCeiling, key) * 1048576, recorded = recordedUnitPeakBytesV1(request);
    const ceilingBytes = recorded === undefined ? budgetBytes : Math.min(budgetBytes, predictPeakBytesV1([recorded], { kloc: 0, component: null }));
    const globalPeak = predictPeakBytesV1((options.history.get(key) ?? []).filter(trustedObservationV1).map((row) => row.peakRssBytes), { kloc: 0, component: null });
    const localPeak = predictPeakBytesV1((local ?? []).filter(trustedObservationV1).map((row) => row.peakRssBytes), { kloc: 0, component: null });
    const trusted = [...options.history.get(key) ?? [], ...local ?? []].some(trustedObservationV1);
    return { key, history: [], lines: 0, cold: true, cancelled: false, trustedBytes: trusted ? Math.max(globalPeak, localPeak) : null, predictedBytes: Math.max(ceilingBytes, globalPeak, localPeak) };
  };
  const estimate = async (request: AdmitRequestV1, pass: BrokerPassV1): Promise<EstimateV1> => {
    const progress = { stage: "start" }, seconds = Math.round(bounds.predictMilliseconds / 1000);
    let timer: ReturnType<typeof setTimeout> | undefined;
    const late = new Promise<null>((accept) => { timer = setTimeout(() => accept(null), bounds.predictMilliseconds); timer.unref?.(); });
    try {
      const exact = await Promise.race([predict(request, pass, progress).catch((error: unknown) => { console.error(`[admission] ${error instanceof Error ? error.message : String(error)}`); return null; }), late]);
      if (exact) return exact;
      const entry = resolve(request.source);
      closureCache.delete(entry);
      klocCache.delete(dirname(entry));
      cancelsRead = undefined;
      try { options.log?.(`[admission] ${formatWaitV1("en", "late", { unit: request.crate, seconds, stage: progress.stage })} / ${formatWaitV1("de", "late", { unit: request.crate, seconds, stage: progress.stage })}`); } catch { void 0; }
      return conservative(request, pass);
    } finally { clearTimeout(timer); }
  };
  const connections = new Set<Socket>();
  const accept = (socket: Socket): void => {
    if (closed) { socket.destroy(); return; }
    connections.add(socket);
    let entry: Entry | undefined, finished = false, chain = Promise.resolve();
    const gone = new AbortController();
    socket.on("error", () => undefined);
    socket.once("close", () => { connections.delete(socket); gone.abort(); asking.delete(socket); });
    socket.once("close", () => { chain = chain.then(() => { if (!finished) forget(entry); }); });
    const lines = createInterface({ input: socket, crlfDelay: Infinity });
    lines.on("error", () => socket.destroy());
    lines.on("line", (line) => {
      let kind:unknown;
      chain = chain.then(async () => {
        if (finished || closed) return;
        const message = JSON.parse(line) as { op?: string };
        kind=message?.op;
        if (message.op === "cached" && !entry) {
          const request = admitDefinition<CachedRequestV1>("CachedRequestV1", message), pass = passes.get(request.pass);
          if (!pass) throw refuseNativeBuildV1("invalid","admission.unknown-build-pass",{pass:String(request.pass)});
          const at = now(), recorded = request.provenance;
          completed.push(Object.freeze({ key: unitKeyV1(request, pass.profile), pass: request.pass, profile: unitEffectiveProfileV1(request, pass.profile), target: request.target, crate: request.crate, package: request.package, version: request.version, crateTypes: request.crateTypes, primary: request.primary, artifact: unitArtifactV1(request), dependencies: request.externs.map((path) => { const extern = externArtifactsV1(path); return { artifacts: extern.candidates, edge: extern.edge }; }), buildScriptOutDir: request.buildScriptOutDir, predictedBytes: 0, requestMs: at, admittedMs: at, startMs: at, endMs: at, rmetaMs: recorded?.rmetaOffsetMs == null ? null : at, peakRssBytes: recorded?.peakRssBytes ?? 0, userMs: recorded?.userMs ?? 0, sysMs: recorded?.sysMs ?? 0, exit: 0, cache: Object.freeze({ key: request.cacheKey, recorded: recorded !== null }) }));
          finished = true;
          lastActivityMs = at;
          verdict(socket, true);
          socket.end();
          return;
        }
        if (message.op === "recall" && !entry) {
          const request = admitDefinition<RecallRequestV1>("RecallRequestV1", message), artifact = unitArtifactV1(request);
          const record = [...completed].reverse().find((row) => row.pass === request.pass && row.exit === 0 && !row.cache && row.artifact === artifact) ?? null;
          if (record && request.localInputKey && record.localInputKey === request.localInputKey && !verifiedLocal.has(record)) {
            verifiedLocal.add(record);
            try { options.onVerifiedLocal?.(record); } catch (error) { console.error(`[admission] ${error instanceof Error ? error.message : String(error)}`); }
          }
          if (!socket.destroyed) socket.end(`${JSON.stringify({ v: 1, op: "unit", record })}\n`);
          finished = true;
          return;
        }
        if (message.op === "queue" && !entry) {
          const request = admitDefinition<QueueRequestV1>("QueueRequestV1", message), pids = new Set(request.pids);
          const waits = [...waiting].some((row) => pids.has(row.request.pid)) || [...asking.values()].some((pid) => pids.has(pid));
          if (!socket.destroyed) socket.end(`{"v":1,"op":"queued","waiting":${waits}}\n`);
          finished = true;
          return;
        }
        if (message.op === "probe" && !entry) {
          const request = admitDefinition<AdmitRequestV1>("AdmitRequestV1", { ...message, op: "admit" }), pass = passes.get(request.pass);
          if (!pass) throw refuseNativeBuildV1("invalid","admission.unknown-build-pass",{pass:String(request.pass)});
          let wait = true, growthRequired = false, previewBytes: number | undefined;
          if(pass.placement!=="fleet-only"){
            followParentGrant();
            const { history, predictedBytes: predicted } = await estimate(request, pass);
            const trustedBytes=history.length?predictPeakBytesV1(history.map(row=>row.peakRssBytes),{kloc:0,component:null}):null;
            const predictedBytes=forwardProgressBytesV1({predictedBytes:predicted,trustedBytes,capacityBytes:Math.min(totalBytes,physicalBytes-reserve,parentAllowance??Infinity)});
            growthRequired=options.growth!==undefined&&parentAllowance!==undefined&&parentAllowance>0&&predictedBytes+nonCompiler()>parentAllowance;
            if (Number.isSafeInteger(predictedBytes) && predictedBytes > 0) previewBytes = predictedBytes;
            wait = growthRequired || admissionWouldWaitV1(stateNow(admissionFrozenV1(frozen, { actualBytes: charged(), budgetBytes: budget(), swapOutBytesPerSecond })), waiting, { predictedBytes, expectedWallMs: expectedWallMsV1(history), remainingMs: history.at(-1)?.remainingMs ?? 0, arrival: arrivals, heavy: heavyUnit(unitKeyV1(request, pass.profile)) });
            if (!wait) { const safely = <T>(read: () => T): T | undefined => { try { return read(); } catch { return undefined; } }; wait = !availableFor({ request, predictedBytes, forced: false, serial: false, cancelled: false, requestMs: now() }, safely(readAvailable), safely(readLevel), now()).admit; }
          }
          if (!socket.destroyed) socket.end(JSON.stringify({v:1,op:"headroom",wait,...pass.placement==="fleet-only"?{fleetOnly:true}:{},...growthRequired?{growthRequired:true}:{},...previewBytes===undefined?{}:{predictedBytes:previewBytes}})+"\n");
          finished = true;
          return;
        }
        if (message.op === "admit" && !entry) {
          const request = admitDefinition<AdmitRequestV1>("AdmitRequestV1", message), pass = passes.get(request.pass);
          if (!pass) throw refuseNativeBuildV1("invalid","admission.unknown-build-pass",{pass:String(request.pass)});
          asking.set(socket, request.pid);
          followParentGrant();
          const { key, history, lines, predictedBytes: predicted, trustedBytes, cancelled, cold } = await estimate(request, pass);
          if (closed || gone.signal.aborted) return;
          let predictedBytes = forwardProgressBytesV1({ predictedBytes: predicted, trustedBytes, capacityBytes: Math.min(totalBytes, physicalBytes - reserve, parentAllowance ?? Infinity) });
          const overheadBytes = nonCompiler();
          let overheadGrowthTried = false, serial = false, alone = false;
          const fleetOnly=pass.placement==="fleet-only";
          let grown: Entry["grown"], refusal: Readonly<{ reason: "parent-memory" | "fleet-placement" | "beyond-host" | "no-host-fits"; allowanceBytes: number; waited?: true; timedOut?: true }> | undefined;
          const grow = async (): Promise<boolean> => {
            for (let round = 0; round < growthRounds && !alone && !fleetOnly && options.growth && refusal === undefined && parentAllowance !== undefined && parentAllowance > 0 && predictedBytes > parentAllowance; round++) {
              const outcome = await growParent(request.crate === buildScriptCrateV1 ? key : request.crate, predictedBytes, gone.signal, () => verdict(socket, false), growthPolicy.waitMilliseconds, request.alone === true);
              if (outcome.kind === "cancelled") { finished = true; socket.destroy(); return false; }
              if (outcome.kind === "alone") { alone = true; break; }
              if (outcome.kind === "refused") refusal = outcome;
              else if (gone.signal.aborted) { outcome.release(); finished = true; return false; }
              else { const before = grown; grown = { extraBytes: (before?.extraBytes ?? 0) + outcome.extraBytes, release: () => { before?.release(); outcome.release(); } }; parentAllowance = (parentAllowance ?? 0) + outcome.extraBytes; }
            }
            if (refusal === undefined && !alone && options.growth && !fleetOnly && parentAllowance !== undefined && parentAllowance > 0 && predictedBytes > parentAllowance) refusal = { reason: "parent-memory", allowanceBytes: parentAllowance, waited: true };
            return true;
          };
          if (!await grow()) return;
          if (grown !== undefined) leaveHint(request, predictedBytes);
          if (!fleetOnly && options.growth && refusal === undefined && grown === undefined && parentAllowance !== undefined && parentAllowance > 0 && predictedBytes <= parentAllowance && predictedBytes + nonCompiler() > parentAllowance) {
            overheadGrowthTried = true;
            const allowance = parentAllowance, need = predictedBytes + nonCompiler(), extra = Math.ceil(need / 1048576) - Math.floor(allowance / 1048576);
            let host: GrowthHostV1 | undefined; try { host = options.growth.local(); } catch {}
            const room = host?.availableMegabytes === undefined ? undefined : host.availableMegabytes - host.floorMegabytes - host.interactiveReserveMegabytes;
            const skip = !strictNativeLinkV1(request) && !strictWasmLinkV1(request) && (room === undefined || room < extra) && skipOverheadGrowthV1(overheadTimeout, now(), allowance, extra, growthPolicy.retryWaitMilliseconds, room);
            if (!skip) {
              const outcome = await growParent(request.crate === buildScriptCrateV1 ? key : request.crate, need, gone.signal, () => verdict(socket, false), growthPolicy.overheadWaitMilliseconds);
              if (outcome.kind === "cancelled") { finished = true; socket.destroy(); return; }
              if (outcome.kind === "refused" && outcome.timedOut === true) overheadTimeout = { at: now(), allowance, extra };
              if (outcome.kind === "grown") {
                overheadTimeout = undefined;
                if (gone.signal.aborted) { outcome.release(); finished = true; return; }
                grown = { extraBytes: outcome.extraBytes, release: outcome.release };
                parentAllowance = (parentAllowance ?? 0) + outcome.extraBytes;
              }
            }
          }
          if (!await grow()) return;
          if (alone && refusal === undefined && parentAllowance !== undefined) {
            predictedBytes = Math.min(predictedBytes, parentAllowance);
            serial = true;
          }
          if (!strictNativeLinkV1(request) && !strictWasmLinkV1(request) && !fleetOnly && parentAllowance !== undefined && predictedBytes + overheadBytes > parentAllowance && (refusal === undefined || refusal.reason === "parent-memory") && (cold && refusal?.waited !== true || refusal?.timedOut === true || overheadGrowthTried && predictedBytes <= parentAllowance)) {
            try { options.log?.(`[admission] ${formatGrowthV1("en", "serial", { unit: request.crate, predicted: Math.ceil(predictedBytes / 1048576), grant: Math.floor(parentAllowance / 1048576) })} / ${formatGrowthV1("de", "serial", { unit: request.crate, predicted: Math.ceil(predictedBytes / 1048576), grant: Math.floor(parentAllowance / 1048576) })}`); } catch { refusal = undefined; }
            predictedBytes = Math.min(predictedBytes, parentAllowance);
            serial = true;
            refusal = undefined;
          }
          if (!fleetOnly && refusal === undefined && predictedBytes > totalBytes) {
            finished = true;
            lastActivityMs = now();
            if (grown) { parentAllowance = Math.max(0, (parentAllowance ?? 0) - grown.extraBytes); try { grown.release(); } catch { void 0; } grown = undefined; }
            try { options.log?.(`[admission] ${formatWaitV1("en", "beyond", { unit: request.crate === buildScriptCrateV1 ? key : request.crate, predicted: Math.ceil(predictedBytes / 1048576), total: Math.floor(totalBytes / 1048576) })} / ${formatWaitV1("de", "beyond", { unit: request.crate === buildScriptCrateV1 ? key : request.crate, predicted: Math.ceil(predictedBytes / 1048576), total: Math.floor(totalBytes / 1048576) })}`); } catch { void 0; }
            const wire=admitDefinition("RefusalV1",{v:1,op:"refused",reason:"beyond-host",predictedBytes,allowanceBytes:totalBytes});
            if (!socket.destroyed) socket.end(JSON.stringify(wire)+"\n");
            return;
          }
          const allowanceBytes=fleetOnly?0:refusal?.allowanceBytes??parentAllowance;
          if (allowanceBytes!==undefined&&(fleetOnly||refusal!==undefined||predictedBytes>allowanceBytes)) {
            finished = true;
            lastActivityMs = now();
            if (grown) { parentAllowance = Math.max(0, (parentAllowance ?? 0) - grown.extraBytes); try { grown.release(); } catch { void 0; } grown = undefined; }
            if(fleetOnly)placementFailures.add(pass.id);
            else leaveHint(request, predictedBytes);
            const reason=fleetOnly?"fleet-placement":refusal?.reason??"parent-memory",wire=admitDefinition("RefusalV1",{v:1,op:"refused",reason,predictedBytes,allowanceBytes,...reason==="parent-memory"&&refusal===undefined?{retryable:false}:{}});
            if (!socket.destroyed) socket.end(JSON.stringify(wire)+"\n");
            return;
          }
          entry = { firstAskedMs: firstAsks.take(key), ...serial ? { serial } : {}, ...heavyUnit(key) ? { heavy: true } : {}, grown, request, key, lines, profile: unitEffectiveProfileV1(request, pass.profile), predictedBytes, expectedWallMs: expectedWallMsV1(history), remainingMs: history.at(-1)?.remainingMs ?? 0, arrival: arrivals++, requestMs: now(), admittedMs: 0, rssBytes: 0, chargedBytes: 0, peakChargedBytes: 0, swapped: false, cancelled, heldLoggedMs: -Infinity, socket };
          waiting.push(entry);
          asking.delete(socket);
          lastActivityMs = entry.requestMs;
          schedule();
          if (waiting.includes(entry)) verdict(socket, false);
        } else if (message.op === "heartbeat" && entry && running.has(entry)) {
          admitDefinition("HeartbeatV1", message);
          entry.seenMs = now();
        } else if (message.op === "rss" && entry) {
          const sample = admitDefinition<{ bytes: number; chargedBytes: number }>("RssReportV1", message);
          entry.seenMs = now();
          entry.rssBytes = sample.bytes;
          entry.chargedBytes = sample.chargedBytes;
          entry.peakChargedBytes = Math.max(entry.peakChargedBytes, sample.chargedBytes);
          schedule();
        } else if (message.op === "done" && entry && running.has(entry)) {
          const done = admitDefinition<DoneReportV1>("DoneReportV1", message), request = entry.request;
          finished = true;
          running.delete(entry);
          giveBackGrowth(entry);
          lastActivityMs = now();
          socket.end();
          completed.push(Object.freeze({ key: entry.key, pass: request.pass, profile: entry.profile, target: request.target, crate: request.crate, package: request.package, version: request.version, crateTypes: request.crateTypes, primary: request.primary, artifact: unitArtifactV1(request), dependencies: request.externs.map((path) => { const extern = externArtifactsV1(path); return { artifacts: extern.candidates, edge: extern.edge }; }), buildScriptOutDir: request.buildScriptOutDir, lines: entry.lines, ...request.localInputKey ? { localInputKey: request.localInputKey } : {}, predictedBytes: entry.predictedBytes, requestMs: entry.requestMs, admittedMs: entry.admittedMs, startMs: done.startMs, endMs: done.endMs, rmetaMs: done.rmetaMs, peakRssBytes: done.peakRssBytes, peakChargedBytes: entry.peakChargedBytes, pressured: entry.swapped || unitPressuredV1({ peakRssBytes: done.peakRssBytes, peakChargedBytes: entry.peakChargedBytes, swapped: false }), userMs: done.userMs, sysMs: done.sysMs, exit: done.exit }));
          try { options.onCompleted?.(completed[completed.length - 1]!); } catch (error) { console.error(`[admission] ${error instanceof Error ? error.message : String(error)}`); }
          schedule();
        } else throw refuseNativeBuildV1("invalid","admission.unexpected-broker-message",{line:String(line.slice(0, 200))});
      }).catch((error) => { const message=errorTextV1(error,"en");console.error(`[admission] ${message}`);if(message.startsWith("Invalid ")||isRepoErrorOfV1(error,NATIVE_BUILD_TEXTS_V1,"admission.unexpected-broker-message","admission.unknown-build-pass")){try{const launch=options.diagnosticLaunch?.();if(launch)console.error(`[admission] ${admissionDiagnosticV1(kind,launch)}`);}catch{void 0;}}socket.destroy(); });
    });
  };
  const sayListener = (name: keyof typeof schema.definitions.Messages.const.en.listener, values: Readonly<Record<string, string | number>>): void => { try { options.log?.(`[admission] ${formatListenerV1("en", name, values)} / ${formatListenerV1("de", name, values)}`); } catch { void 0; } };
  const listen = (target: Server): Promise<void> => new Promise<void>((done, fail) => { target.once("error", fail); target.listen({ path: endpoint, backlog: bounds.backlog }, () => { target.off("error", fail); done(); }); });
  let server = createServer(accept), repairing = false;
  const watch = (target: Server): void => {
    target.on("error", (error) => { if (target === server) void repair(error.message); });
    target.once("close", () => { if (target === server && !closed) void repair("closed"); });
  };
  const repair = async (reason: string): Promise<void> => {
    if (repairing || closed) return;
    repairing = true;
    try {
      const old = server;
      server = createServer(accept);
      try { old.close(); } catch { void 0; }
      if (process.platform !== "win32") rmSync(endpoint, { force: true });
      watch(server);
      await listen(server);
      sayListener("reopened", { endpoint, reason });
    } catch (error) { console.error(`[admission] ${error instanceof Error ? error.message : String(error)}`); } finally { repairing = false; }
  };
  const probe = (): Promise<string | undefined> => new Promise((done) => {
    const socket = createConnection(endpoint), finish = (reason?: string): void => { clearTimeout(timer); socket.destroy(); done(reason); }, timer = setTimeout(() => finish("timeout"), bounds.listenerProbeMilliseconds);
    socket.once("connect", () => finish());
    socket.once("error", (error: NodeJS.ErrnoException) => finish(error.code ?? error.message));
  });
  const check = async (): Promise<void> => {
    if (repairing || closed) return;
    if (!server.listening) return repair("not-listening");
    if (process.platform !== "win32" && !existsSync(endpoint)) return repair("missing");
    const reason = await probe();
    if (reason !== undefined && !closed && !repairing) await repair(reason);
  };
  if (process.platform !== "win32") {
    for (const directory of new Set([tmpdir(), "/tmp"])) {
      const removed = removeStaleBrokerEndpointsV1(directory);
      if (removed.length) sayListener("stale", { count: removed.length, directory });
    }
    rmSync(endpoint, { force: true });
  }
  watch(server);
  await listen(server);
  const listenerTimer = setInterval(() => { void check(); }, bounds.listenerCheckMilliseconds);
  listenerTimer.unref?.();
  return {
    endpoint,
    registerPass: (pass) => { passes.set(pass.id, pass); placementFailures.delete(pass.id); },
    placementFailed: (passId) => placementFailures.has(passId),
    runningSchedulerPids: () => [...running].map(entry=>entry.request.pid),
    observe: (sample) => {
      const at = now();
      nonRustc.push({ atMs: at, bytes: sample.nonRustcBytes });
      while (nonRustc.length && nonRustc[0]!.atMs < at - ADMISSION_POLICY_V1.nonRustcWindowMs) nonRustc.shift();
      swapOutBytesPerSecond = sample.swapOutBytesPerSecond;
      if (admissionSwappingV1(swapOutBytesPerSecond)) for (const entry of running) entry.swapped = true;
      schedule();
    },
    stats: () => {const currentBudget=budget(),currentParentBudget=parentBudget(),physicalHolds={available:0,warden:0,swap:0,spendableBytes:null as number|null};let unknown=false;for(const entry of waiting)if(entry.held&&entry.held.budgetBytes===currentBudget&&entry.held.parentBudgetBytes===currentParentBudget&&entry.held.running===running.size&&entry.held.frozen===frozen){physicalHolds[entry.held.reason]++;if(entry.held.reason==="available"){const value=entry.held.spendableBytes;if(value===null)unknown=true;else physicalHolds.spendableBytes=physicalHolds.spendableBytes===null?value:Math.min(physicalHolds.spendableBytes,value);}}if(unknown)physicalHolds.spendableBytes=null;return { running: running.size, waiting: waiting.length, frozen, budgetBytes: currentBudget, predictedRunningBytes: [...running].reduce((sum, entry) => sum + entry.predictedBytes, 0), actualRunningBytes: [...running].reduce((sum, entry) => sum + entry.rssBytes, 0), chargedRunningBytes: charged(), lastActivityMs,physicalHolds };},
    units: () => completed,
    close: () => new Promise<void>((accept) => { closed = true; clearTimeout(widthTimer); giveBackWidth(); endHeldWait?.(); endHeldWait = undefined; if (poll) clearTimeout(poll); clearInterval(waitsTimer); clearInterval(listenerTimer); if (waitsPublished) { waitsPublished = false; try { options.onWaits?.([]); } catch { void 0; } } server.close(() => { if (process.platform !== "win32") rmSync(endpoint, { force: true }); accept(); }); for (const socket of connections) socket.destroy(); }),
  };
}

/** 🏷️ The unit-cache lane every compiler call of a native build runs under: its restores and compilations are logged to `x/<lane>.jsonl`, which is where the reuse tally of the build progress reads them. */
export const NATIVE_BUILD_UNIT_CACHE_LANE_V1 = "g";

/** 🗃️ The compiler chain of a build whose environment names a unit cache (`SEMIO_UNIT_CACHE_ROOT` and the executable wrapper `SEMIO_UNIT_CACHE_WRAPPER`): Cargo runs the cache's wrapper as `RUSTC_WRAPPER` (`RUSTC` stays the real compiler, never the wrapper), which serves a unit from the cache or falls through to this driver's scheduler, and reports every served unit to the broker so the unit list, critical path and provenance stay complete. Empty when no cache is named. `workspaceRoot` names the checkout whose local fleet facts the chain reads; without it the checkout of the process is searched, so a caller that must not read the machine names a root of its own. */
export function compilerWrapperEnvironmentV1(scheduler: string, laneRoot: string, environment: Readonly<Record<string, string | undefined>>, workspaceRoot?: string): Record<string, string> {
  const root = environment.SEMIO_UNIT_CACHE_ROOT, wrapper = environment.SEMIO_UNIT_CACHE_WRAPPER;
  if (!root || !wrapper || environment.SEMIO_UNIT_CACHE === "off") return {};
  return { SEMIO_UNIT_CACHE_SERIAL_LOCAL_FINAL: "1", ...unitCacheChainEnvironmentV1({ wrapper, cacheRoot: root, lane: NATIVE_BUILD_UNIT_CACHE_LANE_V1, laneRoot, inner: [scheduler, environment.RUSTC ?? "rustc"], focus: [], ...(workspaceRoot === undefined ? {} : { workspaceRoot }), slots: Number(environment.SEMIO_UNIT_CACHE_SLOTS ?? availableParallelism()), ...(environment.SEMIO_UNIT_CACHE_LIGHT_SLOTS ? { lightSlots: Number(environment.SEMIO_UNIT_CACHE_LIGHT_SLOTS) } : {}), environment, features: { buildScripts: true, brokerReplay: "on" }, ...(environment.SEMIO_UNIT_CACHE_TOOLCHAIN ? { toolchain: environment.SEMIO_UNIT_CACHE_TOOLCHAIN } : {}) }) };
}

/** 🪓️ Whether a unit ended because the warden cancelled it above its runtime ceiling: its exit is the `SIGTERM` the cancel sends (`128 + 15`) and the peak it reached is above the ceiling of its crate and target, the budget of its kind or its carving budget (`runtimeCeilingOfCommandV1`). The peak of such a unit is a lower bound of what it needs, and the one measurement a refused retry would otherwise never produce.
 * @see ./🏔️ceiling/🟦️.ts */
export function unitCeilingCancelledV1(policy: CompileBudgetPolicyV1, unit: Pick<UnitRecordV1, "key" | "exit" | "peakRssBytes" | "peakChargedBytes">): boolean {
  const parts = unitKeyPartsV1(unit.key), peak = unitPeakBytesV1(unit.peakRssBytes, unit.peakChargedBytes ?? 0);
  if (unit.exit !== 128 + 15 || !parts || !(peak > 0)) return false;
  const entry = carvingOfUnitV1(policy, parts);
  return Math.ceil(peak / 1048576) > Math.max(unitBudgetMegabytesV1(policy, unit.key), entry?.budgetMegabytes ?? 0);
}

/** 🪜️ The observation of one compiled unit that succeeded or was cancelled at its ceiling (`unitCeilingCancelledV1`), `null` for any other failed unit and for a cached one: peak, measured output footprint, wall, CPU and remaining critical path, at the time the unit ended. A cancelled unit teaches the forecast the peak it reached, so the next admission sizes it above its ceiling (and queues it for a larger machine, `unitBeyondHostV1`) instead of killing it at the same ceiling again. */
export function unitObservationV1(unit: UnitRecordV1, remainingMs: number, outputBytes: number): UnitObservationV1 | null {
  return (unit.exit === 0 || unitCeilingCancelledV1(UNIT_CEILING_POLICY_V1, unit)) && !unit.cache ? { v: 1, key: unit.key, peakRssBytes: unit.peakRssBytes, peakChargedBytes: unit.peakChargedBytes ?? 0, pressured: unit.pressured ?? false, outputBytes, wallMs: Math.max(0, unit.endMs - unit.startMs), cpuMs: unit.userMs + unit.sysMs, remainingMs: Math.max(0, Math.round(remainingMs)), atMs: unit.endMs, ...unit.lines === undefined ? {} : { lines: unit.lines } } : null;
}

/** 📈️ Only a successful local compiler completion supplies a forecast measurement. */
export function localUnitObservationV1(unit: UnitRecordV1, outputBytes: (artifact: string) => number): UnitObservationV1 | null {
  if (unit.cache || unit.exit !== 0 && !unitCeilingCancelledV1(UNIT_CEILING_POLICY_V1, unit) || !unit.peakRssBytes || unit.lines === undefined || !unit.localInputKey) return null;
  const row = unitObservationV1(unit, Math.max(0, unit.endMs - unit.startMs), outputBytes(unit.artifact));
  return row && { ...row, key: localObservationKey(unit.key, unit.localInputKey) };
}

/** 🪜️ Recorded observations of a finished build: every successful unit's observation with its remaining critical path by unit artifact; they refine the rows recorded as the units completed (same key and time). */
export function unitObservationsV1(units: readonly UnitRecordV1[], remainingMs: ReadonlyMap<string, number>, outputBytes: ReadonlyMap<string, number>): UnitObservationV1[] {
  return units.filter((unit) => unit.exit === 0 && !unit.cache).map((unit) => { const bytes = outputBytes.get(unit.artifact); if (bytes === undefined) throw refuseNativeBuildV1("failed","admission.unit-output-footprint-was-never-measured",{key:String(unit.key)}); return unitObservationV1(unit, remainingMs.get(unit.artifact) ?? 0, bytes)!; });
}

/** 📄️ The names of a unit's compiler outputs among the entries of its directory, excluding cache metadata and its atomic temporary files. */
export function unitOutputNamesV1(artifact: string, entries: readonly string[]): readonly string[] {
  const stem = basename(artifact);
  return entries.filter((name) => (name.startsWith(stem + ".") || name.startsWith("lib" + stem + ".")) && !/(?:\.semio-(?:key|unit|run)(?:\.[0-9a-f]{6})?|\.d\.semio-canonical)$/u.test(name));
}

/** 🖨️ The bytes of a unit's compiler outputs, excluding cache metadata and its atomic temporary files. */
export function unitOutputBytesV1(artifact: string, entries: readonly string[], size: (name: string) => number): number {
  return unitOutputNamesV1(artifact, entries).reduce((sum, name) => sum + size(name), 0);
}

/** 🧰️ Declares the complete locked host selection for scheduler provisioning and offline planning. */
export function schedulerCargoSelectionV1(examples=false,mode:"prototype"|"release"="release"):Readonly<{manifest:string;args:readonly string[]}>{
 const manifest=fileURLToPath(new URL("./📦️packages/🦀️rust/Cargo.toml",import.meta.url));return Object.freeze({manifest,args:Object.freeze(["build","--locked",...(mode==="release"?["--release"]:["--profile",mode]),"--manifest-path",manifest,"--bins",...(examples?["--examples"]:[])])});
}

/** 🔖️ Returns only executables held by the current toolchain, environment and scheduler source receipt. */
export function readSchedulerExecutablesV1(targetDirectory:string,toolchain:string,environment:Readonly<Record<string,string|undefined>>,report?:(line:string)=>void):ReadonlyMap<string,string>|undefined{
 const {manifest}=schedulerCargoSelectionV1();const held=schedulerReceiptHoldsV1(readSchedulerReceiptV1(join(targetDirectory,schedulerReceiptFileV1())),schedulerIdentityV1(toolchain,environment),manifest);
 try{if(held){const digest=schedulerSourceDigestV1(manifest);if([...held.values()].every(path=>schedulerExecutableMatchesV1(path,digest)))return held;}}catch{}
 if(report)try{report("Scheduler receipt or source proof is unavailable / Scheduler-Quittung oder Quellnachweis ist nicht verfügbar");}catch{}
 return undefined;
}

/** 🛑️ How a cargo process ended, as the compilation failure names it: its exit code, or the signal that ended it and whether this build sent it (`deadline` of its lease, `abort` of its signal) or something else did (the host, memory pressure), so a killed compile is never reported as a plain exit 1. */
export function cargoEndStatusV1(code: number | null, signal: string | null, stoppedBy: "deadline" | "abort" | undefined): string {
  return code !== null ? String(code) : `signal ${signal ?? "unknown"}${stoppedBy === undefined ? " (not sent by this build)" : ` (sent by this build after ${stoppedBy})`}`;
}

/** 🛠️ Compiles the scheduler crate for its admitted host profile and returns its executables by name, examples included on request. */
export async function buildSchedulerV1(options: Readonly<{ cwd: string; targetDirectory: string; buildDirectory: string; environment: Readonly<Record<string, string | undefined>>; examples?: boolean; arguments?:readonly string[]; toolchain?: string; control: CompilerAdmissionControl; storage:NativeStorageReservationV1;sourceBoundary:CargoSourceBoundaryPolicyV1 }>): Promise<ReadonlyMap<string, string>> {
  requireNativeStorageReservationV1(options.storage,options.control);await options.storage.recheck();for(const path of [options.targetDirectory,options.buildDirectory,...["CARGO_HOME","TMPDIR","TMP","TEMP"].map(name=>{const path=options.environment[name];if(!path)throw refuseNativeBuildV1("invalid","admission.bounded-scheduler-environment-required",{name:String(name)});return path;})])requireNativeStoragePathV1(options.storage.backing.root,path);
  compilerAdmissionBudgetV1(options.control);const signal = options.control.signal;
  const selection=schedulerCargoSelectionV1(options.examples),args=options.arguments??selection.args,manifest=schedulerSelectedManifestV1(args,options.cwd);
  const receiptFile=join(options.targetDirectory,schedulerReceiptFileV1()),identity=options.toolchain&&!options.examples?schedulerIdentityV1(options.toolchain,options.environment):undefined,sourceDigest=schedulerSourceDigestV1(manifest),held=identity?schedulerReceiptHoldsV1(readSchedulerReceiptV1(receiptFile),identity,manifest):undefined;if(held&&[...held.values()].every(path=>schedulerExecutableMatchesV1(path,sourceDigest)))return held;
  const graph=await captureCargoCompilationGraphV1({workspaceRoot:options.cwd,cwd:options.cwd,program:"cargo",prefix:[],args,environment:options.environment,maximumOutputBytes:cargoPlanningOutputBytesV1},options.control,actualCargoCompilerPlanningPortV1());await admitCargoSourceBoundariesV1(graph,options.cwd,options.sourceBoundary,options.control,actualCargoSourceAdmissionPortV1(options.environment,options.cwd,options.storage));await options.storage.recheck();
  const child = spawn(registeredToolExecutableV1("cargo"), [...lockedCargoArgumentsV1(args),"--message-format=json-render-diagnostics"], {windowsHide:true, cwd: options.cwd, env: { ...options.environment, CARGO_TARGET_DIR: options.targetDirectory, CARGO_UNSTABLE_MTIME_ON_USE: "true", CARGO_BUILD_BUILD_DIR: options.buildDirectory, RUSTC_WRAPPER: "", CARGO_BUILD_RUSTC_WRAPPER: "", SEMIO_SCHEDULER_SOURCE_DIGEST: sourceDigest }, stdio: ["ignore", "pipe", "pipe"], detached: process.platform !== "win32" });
  let stoppedBy: "deadline" | "abort" | undefined;
  const cancel = (why: "deadline" | "abort"): void => { stoppedBy ??= why; terminateOwnedChildTree(child); }, onAbort = (): void => cancel("abort");
  const stopDeadline = watchResourceLeaseControlDeadlineV1(options.control, () => cancel("deadline"));
  signal.addEventListener("abort", onAbort, { once: true });
  const settled = new Promise<string>((accept) => { child.once("error", (error) => accept(`error ${error.message}`)); child.once("close", (code, ended) => accept(cargoEndStatusV1(code, ended, stoppedBy))); });
  if (signal.aborted) onAbort();
  try {
    const [status,{executables,diagnostics,executableLimitExceeded}] = await Promise.all([settled,captureSchedulerOutputV1(child.stdout!,child.stderr!).catch(async error=>{
      terminateOwnedChildTree(child);
      await settled;
      checkResourceLeaseControl(options.control);
      throw error;
    })]);
    checkResourceLeaseControl(options.control);
    if (status !== "0" || !executables.has("semio-build-scheduler")) throw refuseNativeBuildV1("failed","admission.build-scheduler-compilation-failed",{status,diagnostics});
    if (executableLimitExceeded) throw refuseNativeBuildV1("invalid","admission.build-scheduler-executable-receipt-could-not-be");
    if(identity){
      await options.storage.recheck();
      for(const path of executables.values()){
        checkResourceLeaseControl(options.control);
        requireNativeStoragePathV1(options.storage.backing.root,path);
        detachSchedulerExecutableV1(path);
      }
    }
    try{requireSchedulerSourceProofV1(executables.get("semio-build-scheduler")!,sourceDigest,schedulerSourceDigestV1(manifest));}finally{checkResourceLeaseControl(options.control);}
    if(identity){
      const receipt=captureSchedulerReceiptV1(identity,manifest,executables);
      if(!receipt)throw refuseNativeBuildV1("invalid","admission.build-scheduler-executable-receipt-could-not-be");
      if(schedulerReceiptSourceDigestV1(receipt.inputs)!==sourceDigest)throw refuseNativeBuildV1("failed","admission.build-scheduler-source-receipt-changed");
      writeSchedulerReceiptV1(receiptFile,receipt);
    }
    return executables;
  } finally { stopDeadline(); signal.removeEventListener("abort", onAbort); }
}
