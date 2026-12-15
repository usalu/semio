/** 🥞 Runs the stages of one instant of the check (evaluate, thermal, structure, then each authored scale state and its depictions) one by one and prints the first frames of the stack of the stage that throws, to tell an asset defect from a code defect.
 * The first line says in which thread it runs and how many frames of a trivial recursion its stack holds, because a worker thread has a smaller stack than the main thread.
 * Usage: `bun stack-trace.ts <asset document json> pose <pose id>` or `... clip <clip id> <timeS>`; `stack-trace-worker.ts` runs the same in a worker thread. */
import { readFileSync } from "node:fs";
import { isMainThread } from "node:worker_threads";
import { PLANAR_VIEWPOINTS, SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { VIEWS, type EvaluationQuery } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depictResolved, resolveDepiction } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { sharedOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveThermalAt } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";

const frames = (depth = 0): number => {
  try {
    return frames(depth + 1);
  } catch {
    return depth;
  }
};
console.log(`${isMainThread ? "main thread" : "worker thread"}: stack holds ${frames()} trivial frames`);
const [file, kind, id, time] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset as Asset;
const query: EvaluationQuery = kind === "pose" ? { kind: "pose", pose: id! } : { kind: "clip", clip: id!, timeS: Number(time) };
const stage = <T>(name: string, run: () => T): T | undefined => {
  try {
    const value = run();
    console.log(`ok ${name}`);
    return value;
  } catch (error) {
    const lines = ((error as Error).stack ?? String(error)).split("\n");
    console.log(`THROWS ${name}: ${(error as Error).message}\n${lines.slice(0, 14).join("\n")}\n… ${lines.length} frames, last:\n${lines.slice(-6).join("\n")}`);
    return undefined;
  }
};
const physical = stage("evaluate", () => evaluate(asset, query));
const thermal = stage("thermal", () => solveThermalAt(asset, query));
const structure = physical && stage("structure", () => solveStructure(physical));
for (const denominator of SCALE_DENOMINATORS) {
  if (asset.representations[`${denominator}`]?.status !== "authored") continue;
  const state = stage(`state 1:${denominator}`, () => evaluate(asset, query, { kind: "scale", scale: { denominator } }));
  if (state === undefined) continue;
  const shared = sharedOf();
  for (const viewpoint of PLANAR_VIEWPOINTS) for (const view of VIEWS) {
    const options = { ...defaultDepictionOptions("realistic", view, "en", denominator, viewpoint), profile: { id: "unchecked", minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0 } };
    stage(`depict 1:${denominator} ${viewpoint} ${view}`, () => depictResolved(state, options, resolveDepiction(asset, options), { ...(thermal ? { thermal } : {}), ...(structure ? { structure } : {}) }, shared));
  }
}
