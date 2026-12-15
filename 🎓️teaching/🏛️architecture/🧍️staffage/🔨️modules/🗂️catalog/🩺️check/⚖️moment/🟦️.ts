/** ⚖️ Moment balance of a clip: can the contacts of every instant give the wrench that holds the body? The rule the check CLI gates on with `--moments gate`, and the measurement CLI that lists, per asset and clip, the worst shortfall at {@link momentInstants}.
 *
 * `repo tools exec bun -- <this file> [--asset <id>] [--category <id>] [--catalog <root>] [--samples 9] [--instants] [--json]`
 *
 * The physics (design in `📝️sonnet-moment-design.md`): a foot contact gives (a) a normal force whose centre of pressure lies anywhere inside its patch, so roll and pitch moments only by moving it inside the convex hull of the loaded patches, (b) friction inside the cone `μN`, and (c) a free moment about its normal up to the torsional friction `μ·N·r` (`r` the mean distance of the patch from its centre).
 * The instant is feasible when the ground wrench that cancels weight, inertia and applied loads lies in that cone, see {@link supportFeasibility}; the structure solver's own residual (which is zero only where it can place a centre of pressure per patch and no free moment) is not the criterion and is kept as {@link momentResidual} for diagnosis. The numeric tolerance only absorbs quantisation: the weight times {@link MOMENT_TOLERANCE_M}.
 * A failing instant names its cause: `lateral` (the centre of pressure would have to leave the hull sideways), `along` (ahead or behind: pitch), `yaw` (the free moment beyond the torsional friction), `friction` (the shear beyond `μN`, or a pull).
 * Instants of a discontinuity are judged on both sides: a key, contact or phase edge is evaluated a few finite-difference steps before and after it, because the acceleration of the second difference at the kink itself is a numerical impulse, not a force.
 *
 * @see ./🧮️cone/🟦️.ts — the feasibility programme
 * @see ../🟦️.ts — the check CLI that reports and, behind `--moments`, gates the rule
 * @see ../../../🏗️structure/🟦️.ts — `solveStructure`, the weights, inertial and applied forces
 * @see https://en.wikipedia.org/wiki/Zero_moment_point — the resultant inside the support polygon */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument, Clip } from "../../../../🧬️schema/🟦️.ts";
import type { EvaluatedState, EvaluationQuery, JobControl, StructuralResult, WorldForce } from "../../../🔗️contracts/🟦️.ts";
import { KINEMATIC_STEP_S, evaluate } from "../../../🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../🏗️structure/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../📥️files/🟦️.ts";
import { balanceInstants, markTimes } from "../🟦️.ts";
import { type Patch, supportFeasibility } from "./🧮️cone/🟦️.ts";

/** 📏️ The quantisation the rule absorbs, in metres of centre-of-pressure position: the 1 mm to which rigs, anchors and footprints are authored. */
export const MOMENT_TOLERANCE_M = 1e-3;

/** 🏷️ Why an instant fails: the centre of pressure would leave the hull sideways (`lateral`) or ahead and behind (`along`), the free moment exceeds the torsional friction (`yaw`), or the shear exceeds the friction cone or the contacts would pull (`friction`). */
export type MomentCause = "lateral" | "along" | "yaw" | "friction";

/** 📐️ The moment balance of one instant: the shortfall `normNm` of the contacts (N·m; 0 is feasible), its unmet components about the world axes, the tolerance and the cause when the shortfall exceeds it. */
export type MomentBalance = { readonly timeS: number; readonly mxNm: number; readonly myNm: number; readonly mzNm: number; readonly normNm: number; readonly toleranceNm: number; readonly cause?: MomentCause };

/** 🧮️ The tolerance in N·m: the weight times {@link MOMENT_TOLERANCE_M}, at least a millionth of the weight times a metre. */
export const momentTolerance = (structure: StructuralResult): number => Math.max(1e-6, structure.totalMassKg * structure.gravityMS2 * MOMENT_TOLERANCE_M);

/** 🩻️ The residual moment of the structure solver about the centre of mass: `M₀ − c × R`. Diagnosis only; the solver gives no free moment about a normal and one centre of pressure per patch. */
export function momentResidual(structure: StructuralResult): readonly [number, number, number] {
  const { fxN, fyN, fzN, mxNm, myNm, mzNm } = structure.residual;
  const { x, y, z } = structure.centreOfMass;
  return [mxNm - (y * fzN - z * fyN), myNm - (z * fxN - x * fzN), mzNm - (x * fyN - y * fxN)];
}

const cross = (a: readonly number[], b: readonly number[]): [number, number, number] => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];

/** 📍️ The instants at which a clip is judged, ascending: {@link balanceInstants} with every discontinuity (start, end, key, contact, phase, event) replaced by a time before and a time after it, three finite-difference steps away (the second difference of the evaluation reaches one step to each side, and a kink inside that reach is a numerical impulse that decays over about two and a half steps: measured by a fine scan of walking-commuter). */
export function momentInstants(clip: Clip, samples: number): number[] {
  const marks = markTimes(clip), reach = 3 * KINEMATIC_STEP_S;
  const all = balanceInstants(clip, samples).flatMap((timeS) => (marks.some((mark) => Math.abs(mark - timeS) < 1e-9) ? [timeS - reach, timeS + reach].filter((t) => t >= 0 && t <= clip.durationS) : [timeS]));
  return all.sort((a, b) => a - b).filter((timeS, at) => at === 0 || timeS - all[at - 1]! > 1e-9);
}

function patchesOf(asset: Asset, physical: EvaluatedState): Patch[] | null {
  const ids = [...new Set([...physical.contacts, ...asset.structure.supports])];
  const patches: Patch[] = [];
  for (const id of ids) {
    const entry = physical.anchors[id];
    if (!entry) continue;
    const def = entry.anchor;
    if (def.kind !== "contact" && def.kind !== "support" && !asset.structure.supports.includes(id)) continue;
    if ((def.support ?? (def.kind === "contact" ? "contact" : "pin")) !== "contact") return null;
    const rad = ((def.normalDeg ?? 90) * Math.PI) / 180, tilt = ((def.tiltDeg ?? 0) * Math.PI) / 180;
    const n: [number, number, number] = [Math.cos(rad) * Math.cos(tilt), Math.sin(rad) * Math.cos(tilt), Math.sin(tilt)];
    const raw = cross(Math.abs(n[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0], n), size = Math.hypot(...raw);
    const t: [number, number, number] = [raw[0] / size, raw[1] / size, raw[2] / size];
    patches.push({ id, at: [entry.at.x, entry.at.y, entry.z], n, t, t2: cross(n, t), lengthM: def.footprintLengthM ?? 0, widthM: def.footprintWidthM ?? 0, mu: def.frictionCoefficient ?? 0.5 });
  }
  return patches;
}

const wrenchOf = (forces: readonly WorldForce[], c: readonly [number, number, number]): { force: [number, number, number]; moment: [number, number, number] } =>
  forces.reduce((sum, f) => {
    const arm = cross([f.at.x - c[0], f.at.y - c[1], f.z - c[2]], [f.fxN, f.fyN, f.fzN]);
    return { force: [sum.force[0] + f.fxN, sum.force[1] + f.fyN, sum.force[2] + f.fzN], moment: [sum.moment[0] + arm[0] + f.mxNm, sum.moment[1] + arm[1] + f.myNm, sum.moment[2] + arm[2] + f.mzNm] };
  }, { force: [0, 0, 0] as [number, number, number], moment: [0, 0, 0] as [number, number, number] });

/** 🔎️ The moment balance of one solved instant, or `null` when it is not judged: no loaded contact (a ballistic phase has no support to balance), a support that is not a contact (a pin, roller or fixed support transmits any moment) or contacts with different normals. */
export function momentBalanceOf(asset: Asset, timeS: number, physical: EvaluatedState, structure: StructuralResult): MomentBalance | null {
  if (!structure.reactions.some((reaction) => reaction.active)) return null;
  const patches = patchesOf(asset, physical);
  if (patches === null || patches.length === 0) return null;
  const c: [number, number, number] = [structure.centreOfMass.x, structure.centreOfMass.y, structure.centreOfMass.z];
  const external = wrenchOf([...structure.segmentWeights, ...structure.inertialForces, ...structure.applied], c);
  const weightN = structure.totalMassKg * structure.gravityMS2;
  const result = supportFeasibility(patches, { force: [-external.force[0], -external.force[1], -external.force[2]], moment: [-external.moment[0], -external.moment[1], -external.moment[2]], c, weightN });
  if (result === null) return null;
  const toleranceNm = momentTolerance(structure);
  const [mxNm, myNm, mzNm] = result.unmetNm;
  return { timeS, mxNm, myNm, mzNm, normNm: result.shortfallNm, toleranceNm, ...(result.shortfallNm > toleranceNm ? { cause: result.cause! } : {}) };
}

/** ⏱️ The moment balance of a clip at the given instants, judged instants only. */
export function momentBalances(asset: Asset, clip: Clip, times: readonly number[], control: JobControl = {}): MomentBalance[] {
  return times.flatMap((timeS, index) => {
    control.signal?.throwIfAborted();
    control.progress?.(index, times.length, asset.title);
    const query: EvaluationQuery = { kind: "clip", clip: clip.id, timeS };
    const physical = evaluate(asset, query);
    const balance = momentBalanceOf(asset, timeS, physical, solveStructure(physical));
    return balance === null ? [] : [balance];
  });
}

/** 🩺️ The moment problems of a clip as check lines: every instant whose shortfall exceeds its tolerance, with its cause. */
export function momentProblems(asset: Asset, clip: Clip, times: readonly number[], control: JobControl = {}): string[] {
  return momentBalances(asset, clip, times, control).filter((balance) => balance.cause !== undefined).map((balance) => `clip ${clip.id}@${balance.timeS.toFixed(3)}: contacts cannot give the wrench, shortfall ${balance.normNm.toFixed(2)} N·m above ${balance.toleranceNm.toFixed(2)} N·m (${balance.cause}; roll ${balance.mxNm.toFixed(2)}, yaw ${balance.myNm.toFixed(2)}, pitch ${balance.mzNm.toFixed(2)})`);
}

/** 🦴️ Whether the rig has a sideways channel: a joint with `swayMinM` or `swayMaxM`. */
export const hasSidewaysChannel = (asset: Asset): boolean => asset.rig.bones.some((bone) => bone.joint.swayMinM !== undefined || bone.joint.swayMaxM !== undefined);

/** 📋️ The worst instant of one clip and the failing instants by cause. */
export type ClipMoments = { readonly asset: string; readonly clip: string; readonly instants: number; readonly failing: number; readonly worst: MomentBalance | null; readonly causes: Readonly<Record<MomentCause, number>>; readonly sidewaysChannel: boolean };

/** 📊️ The measurement of every animated clip of an asset at {@link momentInstants}. */
export function measureClips(asset: Asset, samples: number, control: JobControl = {}): ClipMoments[] {
  return asset.clips.map((clip) => {
    const balances = momentBalances(asset, clip, momentInstants(clip, samples), control);
    const causes = { lateral: 0, along: 0, yaw: 0, friction: 0 };
    for (const balance of balances) if (balance.cause !== undefined) causes[balance.cause]++;
    const worst = balances.reduce<MomentBalance | null>((top, balance) => (top === null || balance.normNm / balance.toleranceNm > top.normNm / top.toleranceNm ? balance : top), null);
    return { asset: asset.id, clip: clip.id, instants: balances.length, failing: causes.lateral + causes.along + causes.yaw + causes.friction, worst, causes, sidewaysChannel: hasSidewaysChannel(asset) };
  });
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, category: { type: "string" }, catalog: { type: "string" }, samples: { type: "string", default: "9" }, instants: { type: "boolean", default: false }, json: { type: "boolean", default: false } } });
  const root = values.catalog ? resolve(values.catalog) : DEFAULT_CATALOG_ROOT;
  const rows: ClipMoments[] = [];
  for (const entry of await assetPathsFromFiles(root)) {
    if (values.asset && entry.folder !== values.asset) continue;
    const asset = (JSON.parse(readFileSync(entry.path, "utf8")) as AssetDocument).asset;
    if ((values.asset && asset.id !== values.asset) || (values.category && asset.category !== values.category) || asset.clips.length === 0) continue;
    try {
      for (const row of measureClips(asset, Number(values.samples))) {
        rows.push(row);
        if (!values.json) console.log(`${row.failing ? "✗" : "✓"} ${row.asset} ${row.clip}: ${row.failing}/${row.instants} over tolerance${row.worst ? `, worst ${row.worst.normNm.toFixed(1)} N·m of ${row.worst.toleranceNm.toFixed(2)} at ${row.worst.timeS.toFixed(3)} s (roll ${row.worst.mxNm.toFixed(1)}, yaw ${row.worst.myNm.toFixed(1)}, pitch ${row.worst.mzNm.toFixed(1)})` : ""}${row.failing ? `, causes lateral ${row.causes.lateral} along ${row.causes.along} yaw ${row.causes.yaw} friction ${row.causes.friction}` : ""}, sideways channel ${row.sidewaysChannel ? "yes" : "no"}`);
        if (values.instants) {
          const clip = asset.clips.find((candidate) => candidate.id === row.clip)!;
          for (const balance of momentBalances(asset, clip, momentInstants(clip, Number(values.samples)))) console.log(`  ${balance.cause ? "fail" : "ok  "} ${clip.id}@${balance.timeS.toFixed(4)} shortfall ${balance.normNm.toFixed(2)} N·m${balance.cause ? ` ${balance.cause}` : ""} (roll ${balance.mxNm.toFixed(1)}, yaw ${balance.myNm.toFixed(1)}, pitch ${balance.mzNm.toFixed(1)})`);
        }
      }
    } catch (error) {
      console.log(`✗ ${asset.id}: ${(error as Error).message}`);
      process.exitCode = 1;
    }
  }
  if (values.json) console.log(JSON.stringify(rows, null, 1));
  else console.log(`${rows.filter((row) => row.failing).length} of ${rows.length} clips over tolerance`);
}
