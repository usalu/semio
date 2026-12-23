import { appendFileSync, existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, renameSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { quantileR7V1 } from "../../🎟️admission/📐️quantile/🟦️.ts";
import { unitOutputNamesV1 } from "../../🎟️admission/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { runContainedComponentPassV1 } from "../../🧯️warden-retry/🟦️.ts";
import { retryArtifactCompilerTempfailV1 } from "../../🎟️admission/🔁️tempfail/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../🔒️leases/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

const policy = schema.definitions.Policy.const, messages = schema.definitions.Messages.const;
const MiB = 1024 ** 2;
const mebibytes = (bytes: number): string => String(Math.round(bytes / MiB));
const fill = (text: string, values: Readonly<Record<string, string | number>>): string => text.replace(/\{(\w+)\}/gu, (_, name: string) => String(values[name] ?? ""));

/** 🗄️ Names the closed policy of the storage gate: poll and progress intervals, and the growth ledger. */
export const COMPONENT_STORAGE_GATE_POLICY_V1 = policy;

/** 🏃️ One running pass as the gate sees it: what it predicted and the output bytes its finished units already wrote. */
export type StorageRunV1 = Readonly<{ id: string; predictedBytes: number; writtenBytes: number }>;

/** 💰️ What a running pass still charges: its prediction less the bytes it already wrote (the volume's free space already shows those), never negative. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function storageChargeBytesV1(row: Pick<StorageRunV1, "predictedBytes" | "writtenBytes">): number {
  return Math.max(0, row.predictedBytes - row.writtenBytes);
}

/** 🚪️ What the gate reads: the free bytes now, the reserve to keep, the pass asking and the passes running. */
export type StorageGateFactsV1 = Readonly<{ headroomBytes: number; reserveBytes: number; predictedBytes: number; running: readonly StorageRunV1[] }>;

/** 🧾️ What the gate decides: `neededBytes` (prediction plus reserve), `chargedBytes` (what running passes still have to write), `freeBytes` (free now less the charges) and the `shortBytes` that would admit the pass. */
export type StorageGateV1 = Readonly<{ admitted: boolean; neededBytes: number; chargedBytes: number; freeBytes: number; shortBytes: number }>;

/** 🗺️ Limits a corrected root by the host and every distinct additional write mount. */
export function mountHeadroomV1(rootDevice:string,rootBytes:number,hostBytes:number,mounts:readonly Readonly<{device:string;available:number}>[]):number {
 return Math.min(rootBytes,hostBytes,...mounts.filter(row=>row.device!==rootDevice).map(row=>row.available));
}

/** 🧭️ Measures each write device once, resolving a not-yet-created path through its closest existing ancestor. */
export function measureWriteMountsV1(rootDevice:string,targets:readonly string[],stat:(path:string)=>Readonly<{dev:string}>|undefined,available:(path:string)=>number):readonly Readonly<{device:string;available:number;path:string}>[]{
 const seen=new Set([rootDevice]),mounts:{device:string;available:number;path:string}[]=[];
 for(const target of targets){
  let path=target,info=stat(path);
  while(info===undefined){const parent=dirname(path);if(parent===path)throw refuseNativeBuildV1("invalid","component-pass.existing-write-mount-ancestor-required");path=parent;info=stat(path);}
  if(!seen.has(info.dev)){seen.add(info.dev);mounts.push({device:info.dev,available:available(path),path});}
 }
 return mounts;
}

/** 🗺️ Limits a writer by its actual mounts and the host, correcting the backing mount only when it is in that scope. */
export function scopedMountHeadroomV1(rootDevice:string,rootBytes:number,hostBytes:number,mounts:readonly Readonly<{device:string;available:number}>[]):number {
 return Math.min(hostBytes,...mounts.map(row=>row.device===rootDevice?rootBytes:row.available));
}

/** 🧭️ Attributes a pre-Cargo refusal only to a distinct lane device when every other writer and the host have room. */
export function laneStorageShortfallDeviceV1(facts:Readonly<{laneDevice:string;homeDevice:string;hostDevice?:string;hostBytes:number;neededBytes:number;started:number;serial:boolean;mounts:readonly Readonly<{device:string;available:number}>[]}>):string|undefined {
 const independent=facts.laneDevice!==facts.homeDevice||(facts.hostDevice!==undefined&&facts.hostDevice!==facts.laneDevice);
 return facts.serial&&facts.started===0&&independent&&facts.hostBytes>=facts.neededBytes&&facts.mounts.some(row=>row.device===facts.laneDevice&&row.available<facts.neededBytes)&&facts.mounts.every(row=>row.device===facts.laneDevice||row.available>=facts.neededBytes)?facts.laneDevice:undefined;
}

/** 🧭️ Attributes an admitted compiler reserve refusal only when its owned lane is the sole constrained device. */
export function runtimeLaneShortfallDeviceV1(facts:Readonly<{laneDevice:string;homeDevice:string;hostDevice?:string;hostBytes:number;neededBytes:number;stageActive:boolean;effectsStarted:boolean;mounts:readonly Readonly<{device:string;available:number}>[]}>):string|undefined {
 const independent=facts.laneDevice!==facts.homeDevice||(facts.hostDevice!==undefined&&facts.hostDevice!==facts.laneDevice);
 return independent&&!facts.stageActive&&!facts.effectsStarted&&facts.hostBytes>=facts.neededBytes&&facts.mounts.some(row=>row.device===facts.laneDevice&&row.available<facts.neededBytes)&&facts.mounts.every(row=>row.device===facts.laneDevice||row.available>=facts.neededBytes)?facts.laneDevice:undefined;
}

/** 🧱️ Preserves an admitted pass's measured storage requirement for its outer image owner. */
export class NativeBuildStorageShortfallV1 extends Error {
  readonly minimumFreeBytes: number;
  readonly laneDevice: string | undefined;
  constructor(minimumFreeBytes: number, message: string, laneDevice?: string) {
    super(message);
    this.minimumFreeBytes = minimumFreeBytes;
    this.laneDevice = laneDevice;
    this.name = "NativeBuildStorageShortfallV1";
  }
}

export type ProvisionalMountedBackingV1=Readonly<{root:string;parent:string;laneDevice:string;rootDevice:string;parentDevice:string;backingDevice:string;backingInode:string;rootInode:string;parentInode:string;laneInode:string;backingIdentity:string;minimumFreeBytes:number;mounts:readonly Readonly<{path:string;device:string}>[]}>;

/** 🧭️ Captures untrusted physical facts; only the held image owner can verify them. */
export function observeProvisionalMountedBackingV1(root:string,lane:string,backingFilename:string,backingIdentity:string,minimumFreeBytes:number,paths:readonly string[]):ProvisionalMountedBackingV1|undefined{
 try{const parent=dirname(root),r=lstatSync(root,{bigint:true}),p=lstatSync(parent,{bigint:true}),l=lstatSync(lane,{bigint:true}),b=lstatSync(join(parent,backingFilename),{bigint:true});if(paths.length===0||!backingIdentity||!Number.isSafeInteger(minimumFreeBytes)||minimumFreeBytes<=0||!r.isDirectory()||r.isSymbolicLink()||!p.isDirectory()||p.isSymbolicLink()||!l.isDirectory()||l.isSymbolicLink()||!b.isFile()||b.isSymbolicLink()||b.nlink!==1n||r.dev!==l.dev||r.dev===p.dev||b.dev!==p.dev)return undefined;return Object.freeze({root,parent,laneDevice:String(l.dev),rootDevice:String(r.dev),parentDevice:String(p.dev),backingDevice:String(b.dev),backingInode:String(b.ino),rootInode:String(r.ino),parentInode:String(p.ino),laneInode:String(l.ino),backingIdentity,minimumFreeBytes,mounts:Object.freeze(measureWriteMountsV1("",paths,path=>{const value=statSync(path,{throwIfNoEntry:false});return value?{dev:String(value.dev)}:undefined;},()=>0).map(({path,device})=>Object.freeze({path,device})))});}catch{return undefined;}
}

/** 🧱️ The confirmed reserve refusal of an already admitted writer. */
export class NativeBuildReserveShortfallV1 extends Error {
  readonly code = "ENOSPC" as const;
  readonly availableBytes: number;
  readonly reserveBytes: number;
  readonly laneDevice: string | undefined;
  readonly provisionalBacking: ProvisionalMountedBackingV1 | undefined;
  constructor(availableBytes: number, reserveBytes: number, laneDevice?: string, provisionalBacking?: ProvisionalMountedBackingV1) {
    super(`No space left on device for the admitted native build reserve (${mebibytes(availableBytes)} MiB free, ${mebibytes(reserveBytes)} MiB required)`);
    this.availableBytes = availableBytes;
    this.reserveBytes = reserveBytes;
    this.provisionalBacking = provisionalBacking === undefined ? undefined : Object.freeze({...provisionalBacking});
    this.laneDevice = laneDevice;
    this.name = "NativeBuildReserveShortfallV1";
  }
}

/** 🔁️ Re-enters one settled attempt only after the actual owned limiting lane has grown. */
export async function retryNativeBuildLaneStorageV1<T>(run:()=>Promise<T>,ports:Readonly<{signal:AbortSignal;laneDevice:()=>string|undefined;recover:(minimumFreeBytes:number)=>Promise<boolean>;verifyProvisional?:(observation:ProvisionalMountedBackingV1)=>Promise<boolean>;waitProvisional?:(observation:ProvisionalMountedBackingV1,minimumFreeBytes:number)=>Promise<boolean>}>):Promise<T>{
 try{return await run();}catch(error){
  if(ports.signal.aborted)throw ports.signal.reason;
  if(!(error instanceof NativeBuildStorageShortfallV1||error instanceof NativeBuildReserveShortfallV1))throw error;
  const provisional=error instanceof NativeBuildReserveShortfallV1?error.provisionalBacking:undefined;
  if(error.laneDevice===undefined){if(!(error instanceof NativeBuildReserveShortfallV1)||!provisional||provisional.minimumFreeBytes!==error.reserveBytes||provisional.laneDevice!==ports.laneDevice()||!ports.verifyProvisional)throw error;const verified=await ports.verifyProvisional(provisional);if(ports.signal.aborted)throw ports.signal.reason;if(!verified)throw error;}
  else if(error.laneDevice!==ports.laneDevice())throw error;
  if(ports.signal.aborted)throw ports.signal.reason;
  const minimum=error instanceof NativeBuildStorageShortfallV1?error.minimumFreeBytes:error.reserveBytes;
  const recovered=await ports.recover(minimum);if(ports.signal.aborted)throw ports.signal.reason;if(!recovered&&(!provisional||!ports.waitProvisional||!await ports.waitProvisional(provisional,minimum))){if(ports.signal.aborted)throw ports.signal.reason;throw error;}
  if(ports.signal.aborted)throw ports.signal.reason;
  if(provisional&&error.laneDevice===undefined){if(provisional.laneDevice!==ports.laneDevice()||!ports.verifyProvisional)throw error;const verified=await ports.verifyProvisional(provisional);if(ports.signal.aborted)throw ports.signal.reason;if(!verified)throw error;}
  return run();
 }
}

/** 🛣️ Reopens a contained preflight failure after its compiler leases settle, and a pass that ended only on units that waited too long for admission or memory while every run finishes units (stopping after `tempfailStalledRuns` runs without one). */
export async function retryComponentBuildStorageV1<T>(
  run:(control:ResourceLeaseControl,minimumLaneFreeBytes?:number)=>Promise<T>,
  ports:Readonly<{control:ResourceLeaseControl;recoverBacking:(minimumFreeBytes:number)=>Promise<boolean>}>,
):Promise<T>{
  const {signal}=ports.control;
  const attempt=(minimumLaneFreeBytes?:number)=>retryArtifactCompilerTempfailV1(()=>runContainedComponentPassV1(ports.control,control=>run(control,minimumLaneFreeBytes)),{check:()=>signal.throwIfAborted(),signal});
  try{return await attempt();}catch(error){
    signal.throwIfAborted();
    if(!(error instanceof NativeBuildStorageShortfallV1))throw error;
    if(error.laneDevice!==undefined)return attempt(error.minimumFreeBytes);
    if(!await ports.recoverBacking(error.minimumFreeBytes))throw error;
    signal.throwIfAborted();
    return attempt();
  }
}

/** 📏️ Confirms apparent storage pressure before refusing continued compiler writes. */
export function nativeBuildStorageFloorV1(available: number, reserve: number, confirm: () => number): NativeBuildReserveShortfallV1 | undefined {
  if (available >= reserve) return;
  const confirmed = confirm();
  if (confirmed >= reserve) return;
  return new NativeBuildReserveShortfallV1(confirmed, reserve);
}

/** ⚖️ Admits one pass when the free bytes, less what the running passes still have to write, hold its prediction and the reserve. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function storageGateV1(facts: StorageGateFactsV1): StorageGateV1 {
  const neededBytes = facts.predictedBytes + facts.reserveBytes, chargedBytes = facts.running.reduce((sum, row) => sum + storageChargeBytesV1(row), 0), freeBytes = facts.headroomBytes - chargedBytes;
  return Object.freeze({ admitted: freeBytes >= neededBytes, neededBytes, chargedBytes, freeBytes, shortBytes: Math.max(0, neededBytes - freeBytes) });
}

/** ♻️ Whether a finished pass gives up its outputs: the next writer, the largest remaining pass or a stage's whole allocation, must leave the reserve free. Pure and language-agnostic.
 * @see ./🧪️tests/🧫️fixtures/reclaim-demand.json */
export function reclaimDemandV1(facts: Readonly<{ headroomBytes: number; remainingBytes: number; stageBytes: number; reserveBytes: number }>): boolean {
  return facts.headroomBytes < Math.max(facts.remainingBytes, facts.stageBytes) + facts.reserveBytes;
}

/** ✂️ Gives up the files of a finished pass one at a time, in the order given, only while the next writer still `demanded` room, so a lane kept for the next component keeps everything it can. */
export function reclaimWhileV1(files: readonly string[], demanded: () => boolean, remove: (file: string) => number | undefined): Readonly<{ files: number; bytes: number }> {
  let removed = 0, bytes = 0;
  for (const file of files) {
    if (!demanded()) break;
    const size = remove(file);
    if (size !== undefined) { removed++; bytes += size; }
  }
  return Object.freeze({ files: removed, bytes });
}

/** 🧹️ What retiring stale component runs did: how many it removed and the bytes they held. */
export type StorageRetireOutcomeV1 = Readonly<{ runs: number; freedBytes: number }>;

/** 📈️ What growing the image under the gate did: the bytes it gained and, when it gained none, why (`detail`). */
export type StorageGrowOutcomeV1 = Readonly<{ grownBytes: number; detail: string }>;

/** 📈️ Grows the image that holds the pass when the host disk has room above its watermarks; `needBytes` is how far the gate is short. */
export type StorageGrowPortV1 = (request: Readonly<{ needBytes: number }>) => Promise<StorageGrowOutcomeV1>;

/** 🧾️ One thing the gate tried before it refused, rendered into the refusal. */
export type StorageTriedV1 = Readonly<{ name: "retired" | "retiredNone" | "grown" | "growRefused" | "growUnavailable"; values: Readonly<Record<string, string | number>> }>;

/** 🔌️ Everything one admission needs, so it is testable without a build: the numbers, the running passes, the waiting, the collector, cancellation and the log. */
export type StorageGatePortsV1 = Readonly<{
  pass: string; predictedBytes: number; measured: boolean; reserveBytes: number;
  headroom(): number; running(): readonly StorageRunV1[]; settled(): readonly Promise<unknown>[];
  laneShortfall?(neededBytes:number):string|undefined;
  limit?():Readonly<{mount:string;freeBytes:number}>|undefined;
  retire?(request: Readonly<{ needBytes: number }>): Promise<StorageRetireOutcomeV1>;
  reclaim?(request: Readonly<{ needBytes: number }>): Promise<void>;
  grow?: StorageGrowPortV1;
  reconcile?(): void;
  hold?(): void; check(): void; log(line: string): void; now(): number; sleep(milliseconds: number): Promise<void>;
  pollMilliseconds?: number; progressMilliseconds?: number;
}>;

/** 💬️ Renders one closed gate message in both languages on one line (English first, German second), the way the driver logs its other bilingual lines. */
export function describeStorageGateV1(name: "credit" | "waiting" | "reclaiming" | "retiring" | "growing" | "refused", values: Readonly<Record<string, string | number>>, limit?: Readonly<{ mount: string; freeBytes: number }>, tried: readonly StorageTriedV1[] = []): string {
  return (["en", "de"] as const).map((language) => {
    const catalogue = messages[language];
    return fill(catalogue[name], { ...values, unmeasured: values.unmeasured === 1 ? catalogue.unmeasured : "", tried: tried.map((row) => fill(catalogue[row.name], row.values)).join(""), limit: limit === undefined ? "" : fill(catalogue.limit, { mount: limit.mount, free: mebibytes(limit.freeBytes) }) });
  }).join(" / ");
}

/** 🚦️ Admits one pass to the shared build directory: it waits while the free bytes less the running passes' remaining charges cannot hold it (re-read every poll, because a running pass lowers its own charge with every byte it writes, not only when it settles), then asks the cache collector, and refuses with the bilingual error only when all of that failed. The wait line says needed, charged, free and what would release it, every `progressMilliseconds`; cancellation is honored at every wake.
 * @see ./🧬️schema/🔣️.json */
export async function admitPassStorageV1(ports: StorageGatePortsV1): Promise<StorageGateV1> {
  const poll = ports.pollMilliseconds ?? policy.pollMilliseconds, progress = ports.progressMilliseconds ?? policy.progressMilliseconds, unmeasured = ports.measured ? 0 : 1;
  const read = (): StorageGateV1 => storageGateV1({ headroomBytes: ports.headroom(), reserveBytes: ports.reserveBytes, predictedBytes: ports.predictedBytes, running: ports.running() });
  const values = (gate: StorageGateV1, extra: Readonly<Record<string, string | number>> = {}) => ({ pass: ports.pass, needed: mebibytes(gate.neededBytes), predicted: mebibytes(ports.predictedBytes), reserve: mebibytes(ports.reserveBytes), free: mebibytes(gate.freeBytes), charged: mebibytes(gate.chargedBytes), short: mebibytes(gate.shortBytes), running: ports.running().length, written: mebibytes(ports.running().reduce((sum, row) => sum + row.writtenBytes, 0)), unmeasured, ...extra });
  const admit = (value: StorageGateV1): StorageGateV1 => { ports.hold?.(); return value; };
  let gate = read(), said = Number.NEGATIVE_INFINITY;
  while (!gate.admitted && (ports.running().length > 0 || ports.settled().length > 0)) {
    ports.check();
    if (ports.now() - said >= progress) {
      gate = read();
      if (gate.admitted) return admit(gate);
      said = ports.now();
      ports.log(describeStorageGateV1("waiting", values(gate)));
    }
    await Promise.race([...ports.settled(), ports.sleep(poll)]);
    ports.check();
    gate = read();
  }
  if (gate.admitted) return admit(gate);
  gate = read();
  if (gate.admitted) return admit(gate);
  if (ports.reconcile) { ports.check(); ports.reconcile(); ports.check(); gate = read(); if (gate.admitted) return admit(gate); }
  const tried: StorageTriedV1[] = [];
  if (ports.retire) {
    ports.log(describeStorageGateV1("retiring", values(gate)));
    let outcome: StorageRetireOutcomeV1 = { runs: 0, freedBytes: 0 };
    try { outcome = await ports.retire({ needBytes: gate.shortBytes }); } catch { ports.check(); }
    ports.check();
    tried.push(outcome.runs > 0 ? { name: "retired", values: { runs: outcome.runs, freed: mebibytes(outcome.freedBytes) } } : { name: "retiredNone", values: {} });
    gate = read(); if (gate.admitted) return admit(gate);
  }
  if (ports.reclaim) { ports.log(describeStorageGateV1("reclaiming", values(gate))); await ports.reclaim({ needBytes: gate.shortBytes }); ports.check(); gate = read(); if (gate.admitted) return admit(gate); }
  if (ports.grow) {
    ports.log(describeStorageGateV1("growing", values(gate)));
    let outcome: StorageGrowOutcomeV1;
    try { outcome = await ports.grow({ needBytes: gate.shortBytes }); } catch (error) { ports.check(); outcome = { grownBytes: 0, detail: String((error as Error)?.message ?? error).slice(0, 300) }; }
    ports.check();
    ports.reconcile?.();
    tried.push(outcome.grownBytes > 0 ? { name: "grown", values: { grown: mebibytes(outcome.grownBytes) } } : { name: "growRefused", values: { detail: outcome.detail } });
    gate = read(); if (gate.admitted) return admit(gate);
  } else tried.push({ name: "growUnavailable", values: {} });
  throw new NativeBuildStorageShortfallV1(gate.neededBytes, describeStorageGateV1("refused", values(gate), ports.limit?.(), tried), ports.laneShortfall?.(gate.neededBytes));
}

/** 🔑️ The ledger key of one batch: its profile, target and sorted component names, so the same batch finds its own measured growth again. */
export function storageGrowthKeyV1(pass: Readonly<{ profile: string; target: string; packages: readonly Readonly<{ name: string }>[] }>): string {
  return [pass.profile, pass.target, pass.packages.map((row) => row.name).sort().join(",")].join("|");
}

/** 📒️ Appends what one finished batch really wrote (the output bytes of the units it compiled, not the ones replayed from the unit cache) to the growth ledger; a failed write is not fatal (the volume may be the thing that is full). */
export function recordStorageGrowthV1(cacheRoot: string, key: string, bytes: number, atMs: number): void {
  if (!(bytes > 0)) return;
  try { const path = join(cacheRoot, policy.ledgerFile); mkdirSync(dirname(path), { recursive: true }); appendFileSync(path, JSON.stringify({ v: 1, key, bytes, atMs }) + "\n"); } catch { return; }
}

/** 📖️ Reads the growth ledger: the newest `ledgerMaximumRows` measurements per key; torn or foreign lines are skipped. */
export function readStorageGrowthV1(cacheRoot: string): ReadonlyMap<string, readonly number[]> {
  const path = join(cacheRoot, policy.ledgerFile), rows = new Map<string, number[]>();
  if (!existsSync(path)) return rows;
  for (const line of readFileSync(path, "utf8").split("\n")) {
    try { const row = JSON.parse(line) as { v?: number; key?: unknown; bytes?: unknown }; if (row.v === 1 && typeof row.key === "string" && typeof row.bytes === "number" && row.bytes > 0) rows.set(row.key, [...rows.get(row.key) ?? [], row.bytes].slice(-policy.ledgerMaximumRows)); } catch { continue; }
  }
  return rows;
}

/** 🎓️ Raises a batch’s computed storage footprint when enough recorded growth measurements predict a larger allocation. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function learnedBatchBytesV1(computed: Readonly<{ bytes: number; measured: boolean }>, rows: readonly number[] | undefined): Readonly<{ bytes: number; measured: boolean }> {
  if (rows === undefined || rows.length < policy.ledgerMinimumRows) return computed;
  const learned = Math.ceil(quantileR7V1(rows, policy.ledgerQuantile));
  return learned > computed.bytes ? Object.freeze({ bytes: learned, measured: true }) : computed;
}

/** 🪜️ What one stage was measured to write (the deepest drop of the image's free bytes while it ran, its temporaries included) for an input of `inputBytes`. */
export type StageGrowthV1 = Readonly<{ growthBytes: number; inputBytes: number }>;

/** 📒️ Appends one measured stage to the stage growth ledger; a measurement that shows nothing is not kept and a failed write is not fatal. */
export function recordStageGrowthV1(cacheRoot: string, stage: string, sample: StageGrowthV1, atMs: number): void {
  if (!(sample.growthBytes > 0) || !(sample.inputBytes > 0)) return;
  try { const path = join(cacheRoot, policy.stageLedgerFile); mkdirSync(dirname(path), { recursive: true }); appendFileSync(path, JSON.stringify({ v: 1, stage, ...sample, atMs }) + "\n"); } catch { return; }
}

/** 📖️ Reads the stage growth ledger: the newest `stageMaximumRows` measurements per stage; torn or foreign lines are skipped. */
export function readStageGrowthV1(cacheRoot: string): ReadonlyMap<string, readonly StageGrowthV1[]> {
  const path = join(cacheRoot, policy.stageLedgerFile), rows = new Map<string, StageGrowthV1[]>();
  if (!existsSync(path)) return rows;
  for (const line of readFileSync(path, "utf8").split("\n")) {
    try { const row = JSON.parse(line) as { v?: number; stage?: unknown; growthBytes?: unknown; inputBytes?: unknown }; if (row.v === 1 && typeof row.stage === "string" && typeof row.growthBytes === "number" && row.growthBytes > 0 && typeof row.inputBytes === "number" && row.inputBytes > 0) rows.set(row.stage, [...rows.get(row.stage) ?? [], { growthBytes: row.growthBytes, inputBytes: row.inputBytes }].slice(-policy.stageMaximumRows)); } catch { continue; }
  }
  return rows;
}

/** 🎯️ The free bytes a stage writer must find: the greatest measured growth per input byte of its stage, for this input, plus the margin, never under the floor and never over the allocation; without a measurement or an input the whole allocation. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🪜️stage-headroom.py */
export function stageHeadroomBytesV1(facts: Readonly<{ inputBytes: number; allocationBytes: number; samples: readonly StageGrowthV1[] }>): number {
  if (facts.samples.length < policy.stageMinimumRows || !(facts.inputBytes > 0)) return facts.allocationBytes;
  const ratio = Math.max(...facts.samples.map((row) => row.growthBytes / row.inputBytes));
  return Math.min(facts.allocationBytes, Math.max(policy.stageFloorBytes, Math.ceil((ratio * facts.inputBytes * (10000 + policy.stageMarginBasisPoints)) / 10000)));
}

/** ♻️ The identities a batch adds to the shared build directory: those no earlier batch of the lane already accounted, which it then records in `present`. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function batchAdditionsV1(identities: ReadonlySet<string>, present: Set<string>): ReadonlySet<string> {
  const added = new Set([...identities].filter((identity) => !present.has(identity)));
  for (const identity of identities) present.add(identity);
  return added;
}


/** 🧷️ One output file a finished unit left in its lane: its path, byte size and modification time in nanoseconds (decimal text). */
export type RetainedFileV1 = Readonly<{ path: string; size: number; modifiedNs: string }>;

/** 🏷️ One unit an earlier attempt finished, by its admission history key, with every output file it recorded. */
export type RetainedUnitV1 = Readonly<{ key: string; files: readonly RetainedFileV1[] }>;

/** 🪪️ What must be equal between the attempt that finished units and the attempt that would credit them: the held lane, the content-addressed source snapshot and the toolchain digest. */
export type RetainedContextV1 = Readonly<{ lane: string; source: string; toolchain: string }>;

/** 🗃️ The units one invocation's earlier attempts finished under one context. */
export type RetainedAttemptV1 = Readonly<RetainedContextV1 & { units: readonly RetainedUnitV1[] }>;

/** 🪙️ What a batch predicted for one of its units, by the same history key. */
export type RetainedChargeV1 = Readonly<{ key: string; bytes: number }>;

/** 🗂️ The witness an invocation keeps between its attempts; its lane keeps a copy for the next component built there. */
export type RetainedLedgerV1 = { attempt: RetainedAttemptV1 | undefined };

/** 🔬️ What a file looks like now: its size and modification time, or nothing when it is absent or not a regular file. */
export type RetainedObservationV1 = Readonly<{ size: number; modifiedNs: string }> | undefined;

/** 🤝️ Credits a batch only for units an earlier attempt of the same invocation finished in the same held lane, from the same source snapshot, with the same toolchain, whose recorded output files are all present now with the recorded size and modification time; a unit that is unknown, ambiguous (its key or one of its files claimed twice), without files or with any file that differs earns nothing, and a credit never exceeds what the batch predicted for the unit. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py
 * @see ./🧬️schema/🔣️.json */
export function retainedCreditBytesV1(current: RetainedContextV1, attempt: RetainedAttemptV1 | undefined, charges: readonly RetainedChargeV1[], observe: (path: string) => RetainedObservationV1): number {
  if (attempt === undefined || !current.lane || !current.source || !current.toolchain || attempt.lane !== current.lane || attempt.source !== current.source || attempt.toolchain !== current.toolchain) return 0;
  const count = <T>(rows: readonly T[], name: (row: T) => string): ReadonlyMap<string, number> => rows.reduce((seen, row) => seen.set(name(row), (seen.get(name(row)) ?? 0) + 1), new Map<string, number>());
  const chargeCounts = count(charges, (row) => row.key), unitCounts = count(attempt.units, (row) => row.key), pathCounts = count(attempt.units.flatMap((row) => row.files), (row) => row.path);
  const present = (file: RetainedFileV1): boolean => { const seen = observe(file.path); return seen !== undefined && seen.size === file.size && seen.modifiedNs === file.modifiedNs; };
  return charges.reduce((sum, charge) => {
    const unit = chargeCounts.get(charge.key) === 1 && unitCounts.get(charge.key) === 1 ? attempt.units.find((row) => row.key === charge.key) : undefined;
    return unit === undefined || unit.files.length === 0 || !unit.files.every((file) => pathCounts.get(file.path) === 1 && present(file)) ? sum : sum + Math.min(Math.max(0, charge.bytes), unit.files.reduce((total, file) => total + file.size, 0));
  }, 0);
}

/** 🪙️ What a batch still has to write after the units an earlier attempt of the same invocation proved present in the held lane: its prediction less the verified credit (`retainedCreditBytesV1`), never below zero, with the credit itself. The volume's free space already shows the present bytes, so charging them again made a warm final pass look as cold as the first. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py
 * @see ./🧬️schema/🔣️.json */
export function retainedBatchBytesV1(batch: Readonly<{ bytes: number; charges: readonly RetainedChargeV1[] }>, current: RetainedContextV1, attempt: RetainedAttemptV1 | undefined, observe: (path: string) => RetainedObservationV1): Readonly<{ bytes: number; credit: number }> {
  const credit = Math.min(Math.max(0, batch.bytes), retainedCreditBytesV1(current, attempt, batch.charges, observe));
  return Object.freeze({ bytes: batch.bytes - credit, credit });
}

/** 🧭️ How far the units an earlier attempt finished match a batch: which part of the context differs, how many units were recorded and planned, how many keys agree and how many of those still have every recorded file unchanged. It names the reason of a credit of zero. Pure and language-agnostic.
 * @see ./🧪️tests/🧫️fixtures/retained-match.json */
export function retainedMatchV1(current: RetainedContextV1, attempt: RetainedAttemptV1, charges: readonly RetainedChargeV1[], observe: (path: string) => RetainedObservationV1): Readonly<{ differs: readonly (keyof RetainedContextV1)[]; recorded: number; planned: number; matched: number; present: number }> {
  const planned = new Set(charges.map((row) => row.key)), matched = attempt.units.filter((unit) => planned.has(unit.key));
  const present = matched.filter((unit) => unit.files.every((file) => { const seen = observe(file.path); return seen !== undefined && seen.size === file.size && seen.modifiedNs === file.modifiedNs; }));
  return Object.freeze({ differs: Object.freeze((["lane", "source", "toolchain"] as const).filter((name) => current[name] !== attempt[name])), recorded: attempt.units.length, planned: charges.length, matched: matched.length, present: present.length });
}

/** 🧮️ Adds the units one more attempt finished to the invocation's witness: under the same context the units of the earlier attempts stay (a unit finished again replaces its record), under any other context only this attempt's units remain. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function mergeRetainedAttemptV1(prior: RetainedAttemptV1 | undefined, next: RetainedAttemptV1): RetainedAttemptV1 {
  if (prior === undefined || prior.lane !== next.lane || prior.source !== next.source || prior.toolchain !== next.toolchain) return next;
  const replaced = new Set(next.units.map((row) => row.key));
  return Object.freeze({ lane: next.lane, source: next.source, toolchain: next.toolchain, units: Object.freeze([...prior.units.filter((row) => !replaced.has(row.key)), ...next.units]) });
}

/** 🔎️ Observes one file as the witness records it: a regular file only (a link or a missing file is nothing). */
export function observeRetainedFileV1(path: string): RetainedObservationV1 {
  try { const info = lstatSync(path, { bigint: true }); return info.isFile() ? Object.freeze({ size: Number(info.size), modifiedNs: String(info.mtimeNs) }) : undefined; } catch { return undefined; }
}

/** 📖️ The witness the components before left in the lane, or nothing when there is none or it cannot be trusted. */
export function readRetainedAttemptV1(lane: string): RetainedAttemptV1 | undefined {
  try {
    const value = JSON.parse(readFileSync(join(lane, policy.retainedFile), "utf8")) as RetainedAttemptV1;
    const file = (row: RetainedFileV1): boolean => typeof row?.path === "string" && Number.isSafeInteger(row.size) && typeof row.modifiedNs === "string";
    return value.lane === lane && typeof value.source === "string" && typeof value.toolchain === "string" && Array.isArray(value.units) && value.units.every((unit) => typeof unit?.key === "string" && Array.isArray(unit.files) && unit.files.every(file)) ? value : undefined;
  } catch { return undefined; }
}

/** 📝️ Leaves the witness in its lane for the next component built there; a lane that cannot take it only loses the credit. */
export function writeRetainedAttemptV1(attempt: RetainedAttemptV1): void {
  try {
    const path = join(attempt.lane, policy.retainedFile), temporary = `${path}.${process.pid}`;
    writeFileSync(temporary, JSON.stringify(attempt));
    renameSync(temporary, path);
  } catch { void 0; }
}

/** 📌️ Records one finished unit from the files of its directory it wrote; a unit with no file, or one that cannot be observed, is not recorded. */
export function retainedUnitOfV1(key: string, directory: string, names: readonly string[], observe: (path: string) => RetainedObservationV1 = observeRetainedFileV1): RetainedUnitV1 | undefined {
  const files = names.map((name) => { const path = join(directory, name), seen = observe(path); return seen === undefined ? undefined : Object.freeze({ path, size: seen.size, modifiedNs: seen.modifiedNs }); });
  return names.length === 0 || files.some((row) => row === undefined) ? undefined : Object.freeze({ key, files: Object.freeze(files as RetainedFileV1[]) });
}

/** 🧾️ Brings the witness up to what this driver run has finished or restored so far, before the next admission reads it: the newest record of each output decides, a successful one counts with the files present now, a superseded one (the next compile must rebuild it) also ends the earlier witness of its key, and repeating it changes nothing.
 * @see ./🧪️tests/ledger-before-admission.test.ts */
export function retainRunUnitsV1(ledger: RetainedLedgerV1, context: RetainedContextV1, records: readonly Readonly<{ key: string; artifact: string; exit: number }>[], superseded: ReadonlySet<object>, list: (directory: string) => readonly string[] = (directory) => { try { return readdirSync(directory); } catch { return []; } }, observe: (path: string) => RetainedObservationV1 = observeRetainedFileV1): void {
  if (records.length === 0) return;
  const listed = new Map<string, readonly string[]>(), rebuilt = new Set<string>(), finished: RetainedUnitV1[] = [];
  for (const record of new Map(records.map((row) => [row.artifact, row])).values()) {
    if (superseded.has(record)) rebuilt.add(record.key);
    else if (record.exit === 0) {
      const directory = dirname(record.artifact);
      if (!listed.has(directory)) listed.set(directory, list(directory));
      const unit = retainedUnitOfV1(record.key, directory, unitOutputNamesV1(record.artifact, listed.get(directory)!), observe);
      if (unit !== undefined) finished.push(unit);
    }
  }
  const prior = ledger.attempt && { ...ledger.attempt, units: ledger.attempt.units.filter((unit) => !rebuilt.has(unit.key)) };
  ledger.attempt = mergeRetainedAttemptV1(prior, Object.freeze({ ...context, units: Object.freeze(finished) }));
}

/** 💳️ Credits present bytes once per lane in the order batches consume them.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function creditPresentBytesV1<T extends Readonly<{bytes:number}>>(rows:readonly T[],lane:(row:T)=>string,present:(lane:string)=>number):readonly (T & Readonly<{credit:number}>)[]{
 const left=new Map<string,number>();
 return rows.map(row=>{const key=lane(row),available=left.get(key)??Math.max(0,present(key)),credit=Math.min(row.bytes,available);left.set(key,available-credit);return {...row,bytes:row.bytes-credit,credit};});
}

/** 📏️ Measures existing dependency and build outputs for one Cargo profile without counting incremental sessions. */
export function measurePresentDepsBytesV1(roots:readonly string[],profile:string):number{
 const name=profile==="dev"?"debug":profile,seen=new Set<string>();
 const files=(path:string):number=>{let total=0;try{for(const entry of readdirSync(path,{withFileTypes:true})){const child=join(path,entry.name);if(entry.isDirectory())total+=files(child);else if(entry.isFile()){try{total+=statSync(child).size;}catch{}}}}catch{}return total;};
 for(const root of roots){let children:string[]=[];try{children=readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name);}catch{}
  for(const path of [join(root,name),...children.map(child=>join(root,child,name))]){seen.add(join(path,"deps"));seen.add(join(path,"build"));}
 }
 return [...seen].reduce((sum,path)=>sum+files(path),0);
}
