/** 🏁 Verifies the pinned, complete editor speed evidence before publication. */
import { createHash } from "node:crypto";
import { lstat,open,realpath } from "node:fs/promises";
import { constants } from "node:fs";
import { join,resolve } from "node:path";
import modelOracle from "./bim-speed-models.json";

export type SpeedIdentityV1 = { candidateSha256: string; releaseSha256: string; componentSha256: string; sourceCut: string; provenanceSha256: string; suiteSha256: string };
const identities = ["candidateSha256", "releaseSha256", "componentSha256", "sourceCut", "provenanceSha256", "suiteSha256"] as const;
export const bimSpeedFixtureIdsV1: Readonly<Record<string, string>> = { house: "house", office: "office", empty: "__none__" };
export const bimSpeedModelsV1: Readonly<Record<string, { asset: string | null; fingerprint: string }>> = modelOracle;
const models = ["house", "office", "empty"] as const;
const digest = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const fail = (message: string): never => { throw Error(message); };
const check = (condition: unknown, message: string): void => { if (!condition) fail(message); };
const validNumber = (n: unknown) => typeof n === "number" && Number.isFinite(n) && n >= 0;
export const bimSpeedActionsV1: Readonly<Record<string, readonly [number, number]>> = { "hover.plan": [24,16], "hover.world": [24,16], "wallPreview.plan": [8,16], "drag.plan": [8,16], "commitWall.plan": [10,100], "commitWall.world": [10,100], "commitDrag.plan": [8,100], "commitDrag.world": [8,100], "changeProperty.plan": [8,100], "changeProperty.world": [8,100], "undo.plan": [4,100], "undo.world": [4,100], "switchStorey.plan": [8,100], "switchStorey.world": [8,100], "switchStorey.section": [8,100] };
/** 🪟️ An initially empty model has no hover target or other storey until one is authored. */
export const speedCanMissV1 = (model: string, name: string) => model === "empty" && /^(hover\.(plan|world)|switchStorey\.(plan|world|section))$/u.test(name);
const emptySkips = new Set(["schedule: no schedule offers Show", "switchStorey: the plan never changed"]);
const nearestRank95 = (values: number[]) => [...values].sort((a, b) => a - b)[Math.ceil(values.length * .95) - 1];
export const measured = (row: any, target: number) => {
  if (!Array.isArray(row.observationsMs) || row.observationsMs.length !== row.count || !row.observationsMs.every(validNumber)) return false;
  if (!row.count) return row.p95Ms === null;
  const p95 = nearestRank95(row.observationsMs);
  return p95 <= target && row.p95Ms === Math.round(p95 * 10) / 10 && row.met === true;
};
const geometryCollections = ["walls", "storeys", "openings", "slabs", "roofs", "columns", "beams", "curtain_walls", "stairs"] as const;
const record = (value: unknown): Record<string, unknown> | null => value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : null;

function normalizedAxis(value: unknown): unknown {
  if (typeof value === "number") {
    if (!Number.isFinite(value)) throw Error("Invalid native wall axis");
    return Math.round(value * 1_000_000);
  }
  if (Array.isArray(value)) return value.map(normalizedAxis);
  const object = record(value);
  return object ? Object.fromEntries(Object.keys(object).sort().map(key => [key, normalizedAxis(object[key])])) : value;
}

/** 🏗️ Identifies the selected native BIM document by entity identity and wall geometry before editing. */
export function bimSpeedModelFingerprintV1(document: unknown, model: string): string {
  const snapshot = record(document);
  const project = record(snapshot?.project)?.name;
  if (snapshot?.schema !== "s.bim.model@1" || (model !== "empty" && typeof project !== "string")) throw Error("Invalid native speed document");
  const collections = model === "empty" ? geometryCollections.filter(key => key !== "storeys") : geometryCollections;
  const keys = collections.map(key => {
    const value = snapshot[key];
    if (value !== undefined && !record(value)) throw Error("Invalid native speed collection " + key);
    return Object.keys(record(value) ?? {}).sort();
  });
  const walls = (keys[0] ?? []).map(key => {
    const wall = record(record(snapshot.walls)?.[key]);
    if (typeof wall?.storey !== "string" || !record(wall.axis)) throw Error("Invalid native speed wall " + key);
    return [key, wall.storey, normalizedAxis(wall.axis)];
  });
  return digest(JSON.stringify([snapshot.schema, model === "empty" ? null : project, keys, walls]));
}

/** 👁️ Validates an untimed observable change in the measured viewport. */
export function navigationWitnessV1(kind: unknown, before: unknown, after: unknown): boolean {
  if (kind === "canvas") return Number.isSafeInteger(before) && Number.isSafeInteger(after) && (before as number) >= 0 && (after as number) >= 0 && before !== after;
  if (kind !== "camera") return false;
  const pose = (value: unknown) => {
    const v = record(value);
    if (!v || ![v.position,v.target].every(row => Array.isArray(row) && row.length === 3 && row.every(validNumberOrNegative)) || typeof v.zoom !== "number" || !Number.isFinite(v.zoom) || v.zoom <= 0) return null;
    return JSON.stringify([v.position,v.target,v.zoom]);
  };
  const left=pose(before),right=pose(after);
  return left !== null && right !== null && left !== right;
}
const validNumberOrNegative = (n: unknown) => typeof n === "number" && Number.isFinite(n);

const gestures = ["panPlan", "zoomPlan", "zoomWorld", "orbitWorld"];

/** 📏 Checks the authored full-profile action and frame targets without trusting reported verdicts. */
export function checkBimSpeedReportV1(report: any, model: string): void {
  check(models.includes(model as any) && report?.model === model && report.samples === 8, "Wrong model or profile");
  check(Array.isArray(report.failures) && report.failures.length === 0 && Array.isArray(report.skipped) && report.skipped.every((skip: unknown) => model === "empty" && typeof skip === "string" && emptySkips.has(skip)), "Failed or skipped speed operation");
  check(report.fixture?.id === bimSpeedFixtureIdsV1[model] && Number.isSafeInteger(report.fixture.before) && report.fixture.before >= 0 && Number.isSafeInteger(report.fixture.after) && report.fixture.after > report.fixture.before, "Missing exact applied speed fixture");
  check(report.fixture.fingerprint === bimSpeedModelsV1[model]?.fingerprint, "Wrong native BIM model for speed evidence");
  const renderer = typeof report.renderer === "string" ? report.renderer.trim() : "";
  check(renderer.length > 0 && !/^(?:unknown|unavailable|webgl2?|webkit webgl|angle)$/iu.test(renderer) && !/(?:swiftshader|llvmpipe|softpipe|software rasteri[sz]er|basic render|\bwarp\b)/iu.test(renderer), "Missing or software hardware renderer");
  check(report.open && validNumber(report.open.plan) && validNumber(report.open.world), "Missing complete opening frame");
  check(report.actions && typeof report.actions === "object" && report.frames && typeof report.frames === "object", "Missing measurements");
  for (const [name, [count, target]] of Object.entries(bimSpeedActionsV1)) {
    const row = report.actions[name];
    check(row && Number.isSafeInteger(row.count) && row.count >= 0 && Number.isSafeInteger(row.withoutVisibleChange) && row.withoutVisibleChange >= 0 && row.count + row.withoutVisibleChange === count && row.targetMs === target && Number.isSafeInteger(row.blankFrames) && row.blankFrames === 0, "Incomplete action " + name);
    check((speedCanMissV1(model, name) || row.count === count) && measured(row, target), "Missed action " + name);
  }
  const schedule = report.actions["openSchedule.schedule"];
  if (schedule === undefined) {
    check(model === "empty" && report.skipped.includes("schedule: no schedule offers Show"), "Missing schedule observation");
  } else {
    const samples = schedule.observationsMs;
    check(Array.isArray(samples) && samples.length === 1 && validNumber(samples[0]) &&
      schedule.count === 1 && schedule.p95Ms === Math.round(samples[0] * 10) / 10 &&
      schedule.withoutVisibleChange === 0 && schedule.blankFrames === 0 &&
      schedule.targetMs === null && schedule.met === null, "Invalid schedule observation");
  }
  for (const name of gestures) {
    const row = report.frames[name];
    check(row && Number.isSafeInteger(row.count) && row.count > 0 && row.targetMs === 16.7 && measured(row, 16.7), "Missed frame interval " + name);
    const kind = name.endsWith("Plan") ? "canvas" : "camera", count = name.startsWith("zoom") ? 2 : 1;
    check(Array.isArray(row.witnesses) && row.witnesses.length === count && row.witnesses.every((w: any) => w?.kind === kind && navigationWitnessV1(kind, w.before, w.after)), "Missing navigation witness " + name);
    let offset = 0;
    for (const { observationsMs } of row.witnesses) {
      check(Array.isArray(observationsMs) && observationsMs.length > 0 && observationsMs.every(validNumber)
        && nearestRank95(observationsMs) <= 16.7, "Missed navigation frame interval " + name);
      check(observationsMs.every((value: number, index: number) => row.observationsMs[offset + index] === value), "Mismatched navigation frames " + name);
      offset += observationsMs.length;
    }
    check(offset === row.count, "Incomplete navigation frames " + name);
  }
}

/** 🧾 Produces the closed canonical proof after the governed run and candidate recheck. */
export function bimSpeedProofV1(identity: SpeedIdentityV1, hashes: Record<string, string>) {
  for (const field of identities) check(typeof identity[field] === "string" && /^[a-f0-9]{64}$/u.test(identity[field]), "Invalid identity " + field);
  for (const model of models) check(typeof hashes[model] === "string" && /^[a-f0-9]{64}$/u.test(hashes[model]!), "Invalid report digest " + model);
  const { candidateSha256, releaseSha256, componentSha256, sourceCut, provenanceSha256, suiteSha256 } = identity;
  const reports = Object.fromEntries(models.map(model => [model, { file: model + ".json", sha256: hashes[model] }]));
  return { schema: "semio.bim.pages-speed-proof/v1", candidateSha256, releaseSha256, componentSha256, sourceCut, provenanceSha256, suiteSha256, reports };
}

export const BIM_SPEED_REPORT_MAX_BYTES_V1=16*1024*1024;

/** 📊 Reads a bounded physical benchmark report for an admitted model. */
export async function readSpeedReportV1(root:string,model:string,signal?:AbortSignal):Promise<Buffer>{
  check(models.some(value=>value===model),"Unknown speed model");
  signal?.throwIfAborted();
  const path=join(root,model+".json"),before=await lstat(path,{bigint:true});
  check(before.isFile()&&!before.isSymbolicLink(),"Physical speed report required");
  check(before.size>0n&&before.size<=BigInt(BIM_SPEED_REPORT_MAX_BYTES_V1),"Bounded speed report size required");
  const same=(a:typeof before,b:typeof before)=>a.dev===b.dev&&a.ino===b.ino&&a.mode===b.mode&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
  const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  try {
    const opened=await file.stat({bigint:true});check(opened.isFile()&&same(before,opened),"Speed report changed before reading");
    const bytes=Buffer.alloc(Number(before.size)+1);let offset=0;
    while(offset<bytes.length){signal?.throwIfAborted();const result=await file.read(bytes,offset,bytes.length-offset,offset);if(!result.bytesRead)break;offset+=result.bytesRead;}
    const after=await file.stat({bigint:true}),named=await lstat(path,{bigint:true});
    check(offset===Number(before.size)&&same(before,after)&&same(before,named)&&await realpath(path)===path,"Speed report changed during reading");
    signal?.throwIfAborted();return bytes.subarray(0,offset);
  }finally{await file.close();}
}

/** 🔒 Validates canonical proof bytes, identity, report hashes and measured gate values. */
export async function verifyBimSpeedProofV1(bytes: Uint8Array, expected: SpeedIdentityV1, reportRoot: string, signal?:AbortSignal) {
  signal?.throwIfAborted();
  const root=resolve(reportRoot);check(await realpath(root)===root,"Physical speed evidence directory required");
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  const parsed = JSON.parse(text);
  const proof = bimSpeedProofV1(parsed, Object.fromEntries(models.map(model => [model, parsed?.reports?.[model]?.sha256])));
  check(text === JSON.stringify(proof, null, 2) + "\n", "Noncanonical speed proof");
  for (const field of identities) check(proof[field] === expected[field], "Speed proof identity differs: " + field);
  for (const model of models) {
    const data = await readSpeedReportV1(root,model,signal);
    check(digest(data) === proof.reports[model]!.sha256, "Speed report digest differs: " + model);
    checkBimSpeedReportV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(data)), model);
  }
  return proof;
}
