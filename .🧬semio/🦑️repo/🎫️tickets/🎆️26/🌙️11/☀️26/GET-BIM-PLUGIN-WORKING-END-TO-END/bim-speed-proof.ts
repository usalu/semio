/** 🏁 Verifies the pinned, complete editor speed evidence before publication. */
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

export type SpeedIdentityV1 = { candidateSha256: string; releaseSha256: string; componentSha256: string; sourceCut: string; provenanceSha256: string; suiteSha256: string };
const identities = ["candidateSha256", "releaseSha256", "componentSha256", "sourceCut", "provenanceSha256", "suiteSha256"] as const;
const models = ["house", "office", "empty"] as const;
const digest = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const fail = (message: string): never => { throw Error(message); };
const check = (condition: unknown, message: string): void => { if (!condition) fail(message); };
const validNumber = (n: unknown) => typeof n === "number" && Number.isFinite(n) && n >= 0;
const actions: Record<string, [number, number]> = { "hover.plan": [24,16], "hover.world": [24,16], "wallPreview.plan": [8,16], "drag.plan": [8,16], "commitWall.plan": [10,100], "commitWall.world": [10,100], "commitDrag.plan": [1,100], "commitDrag.world": [1,100], "changeProperty.plan": [8,100], "changeProperty.world": [8,100], "undo.plan": [4,100], "undo.world": [4,100], "switchStorey.plan": [8,100], "switchStorey.world": [8,100], "switchStorey.section": [8,100] };
/** 🪟️ An initially empty model has no hover target or other storey until one is authored. */
export const speedCanMissV1 = (model: string, name: string) => model === "empty" && /^(hover\.(plan|world)|switchStorey\.(plan|world|section))$/u.test(name);
const emptySkips = new Set(["schedule: no schedule offers Show", "switchStorey: the plan never changed"]);
export const measured = (row: any, target: number) => {
  if (!Array.isArray(row.observationsMs) || row.observationsMs.length !== row.count || !row.observationsMs.every(validNumber)) return false;
  if (!row.count) return row.p95Ms === null;
  const sorted = [...row.observationsMs].sort((a, b) => a - b);
  const p95 = sorted[Math.ceil(sorted.length * .95) - 1];
  return p95 <= target && row.p95Ms === Math.round(p95 * 10) / 10 && row.met === true;
};
const gestures = ["panPlan", "zoomPlan", "zoomWorld", "orbitWorld"];

/** 📏 Checks the authored full-profile action and frame targets without trusting reported verdicts. */
export function checkBimSpeedReportV1(report: any, model: string): void {
  check(models.includes(model as any) && report?.model === model && report.samples === 8, "Wrong model or profile");
  check(Array.isArray(report.failures) && report.failures.length === 0 && Array.isArray(report.skipped) && report.skipped.every((skip: unknown) => model === "empty" && typeof skip === "string" && emptySkips.has(skip)), "Failed or skipped speed operation");
  check(report.open && validNumber(report.open.plan) && validNumber(report.open.world), "Missing complete opening frame");
  check(report.actions && typeof report.actions === "object" && report.frames && typeof report.frames === "object", "Missing measurements");
  for (const [name, [count, target]] of Object.entries(actions)) {
    const row = report.actions[name];
    check(row && Number.isSafeInteger(row.count) && row.count >= 0 && Number.isSafeInteger(row.withoutVisibleChange) && row.withoutVisibleChange >= 0 && row.count + row.withoutVisibleChange === count && row.targetMs === target && Number.isSafeInteger(row.blankFrames) && row.blankFrames === 0, "Incomplete action " + name);
    check((speedCanMissV1(model, name) || row.count === count) && measured(row, target), "Missed action " + name);
  }
  if (model !== "empty") check(report.actions["openSchedule.schedule"]?.count === 1 && validNumber(report.actions["openSchedule.schedule"].p95Ms), "Missing schedule observation");
  for (const name of gestures) {
    const row = report.frames[name];
    check(row && Number.isSafeInteger(row.count) && row.count > 0 && row.targetMs === 16.7 && measured(row, 16.7), "Missed frame interval " + name);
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

/** 🔒 Validates canonical proof bytes, identity, report hashes and measured gate values. */
export async function verifyBimSpeedProofV1(bytes: Uint8Array, expected: SpeedIdentityV1, reportRoot: string) {
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  const parsed = JSON.parse(text);
  const proof = bimSpeedProofV1(parsed, Object.fromEntries(models.map(model => [model, parsed?.reports?.[model]?.sha256])));
  check(text === JSON.stringify(proof, null, 2) + "\n", "Noncanonical speed proof");
  for (const field of identities) check(proof[field] === expected[field], "Speed proof identity differs: " + field);
  for (const model of models) {
    const data = await readFile(join(reportRoot, model + ".json"));
    check(digest(data) === proof.reports[model]!.sha256, "Speed report digest differs: " + model);
    checkBimSpeedReportV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(data)), model);
  }
  return proof;
}
