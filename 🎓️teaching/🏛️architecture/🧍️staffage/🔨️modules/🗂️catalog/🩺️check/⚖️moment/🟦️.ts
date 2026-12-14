/** ⚖️ Moment balance of a clip: the rule the check CLI will gate on once the assets pass, and the measurement CLI that lists, per asset and clip, the worst moment residual at {@link balanceInstants}.
 *
 * `repo tools exec bun -- <this file> [--asset <id>] [--category <id>] [--catalog <root>] [--samples 9] [--json]`
 *
 * The structure solver balances forces first and leaves what the supports cannot carry as a residual moment: a resultant that leaves every patch of the active contacts. Taken about the centre of mass, the residual is the weight times the distance by which the resultant lies outside the patches, so the tolerance is physical: {@link MOMENT_TOLERANCE_M} of the weight (see {@link momentTolerance}).
 * A failing instant is classified by where the centre of mass lies against the box of the active patches: `lateral` (beyond them sideways: the body must sway over the standing foot, which needs the sideways channel `swayMinM`/`swayMaxM` of the pelvis joint), `along` (beyond them ahead or behind: pitch, the keyer must steer the resultant) or `polygon` (inside the box, the patches share the load unevenly).
 *
 * @see ../🟦️.ts — the check CLI that reports and, behind `--moments`, gates the rule
 * @see ../../../🏗️structure/🟦️.ts — `solveStructure`, the residual and the centre of pressure
 * @see https://en.wikipedia.org/wiki/Zero_moment_point — the resultant inside the support polygon */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument, Clip } from "../../../../🧬️schema/🟦️.ts";
import type { EvaluatedState, EvaluationQuery, JobControl, StructuralResult } from "../../../🔗️contracts/🟦️.ts";
import { evaluate } from "../../../🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../🏗️structure/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../📥️files/🟦️.ts";
import { balanceInstants } from "../🟦️.ts";

/** 📏️ How far, in metres, the resultant of weight and inertia may lie outside the patches of the active contacts: the 1 mm to which the rig and its anchors are authored. */
export const MOMENT_TOLERANCE_M = 1e-3;

/** 🏷️ Why an instant fails: the centre of mass lies beyond the active patches sideways (`lateral`) or ahead and behind (`along`), or inside their box (`polygon`). */
export type MomentCause = "lateral" | "along" | "polygon";

/** 📐️ The moment balance of one instant: the residual moment about the centre of mass (about the walking direction `x`, the vertical `y` and the lateral `z`), the tolerance and the cause when it fails. */
export type MomentBalance = { readonly timeS: number; readonly mxNm: number; readonly myNm: number; readonly mzNm: number; readonly normNm: number; readonly toleranceNm: number; readonly cause?: MomentCause; readonly overhangM?: number };

/** 🧮️ The tolerance in N·m: the weight times {@link MOMENT_TOLERANCE_M}, at least a millionth of the weight times a metre. */
export const momentTolerance = (structure: StructuralResult): number => Math.max(1e-6, structure.totalMassKg * structure.gravityMS2 * MOMENT_TOLERANCE_M);

/** ⚖️ The residual moment of a solved instant about its centre of mass: `M₀ − c × R` of the residual force and moment about the origin, so it does not depend on the reference point when the forces balance. */
export function momentResidual(structure: StructuralResult): readonly [number, number, number] {
  const { fxN, fyN, fzN, mxNm, myNm, mzNm } = structure.residual;
  const { x, y, z } = structure.centreOfMass;
  return [mxNm - (y * fzN - z * fyN), myNm - (z * fxN - x * fzN), mzNm - (x * fyN - y * fxN)];
}

function causeOf(asset: Asset, structure: StructuralResult): { readonly cause: MomentCause; readonly overhangM: number } {
  const { x, z } = structure.centreOfMass;
  const patches = structure.reactions.filter((reaction) => reaction.active).map((reaction) => {
    const anchor = asset.anchors.find((candidate) => candidate.id === reaction.anchor);
    return { x: reaction.at.x, z: reaction.z, l: (anchor?.footprintLengthM ?? 0) / 2, w: (anchor?.footprintWidthM ?? 0) / 2 };
  });
  const gap = (value: number, low: number, high: number): number => Math.max(low - value, value - high, 0);
  const lateral = gap(z, Math.min(...patches.map((p) => p.z - p.w)), Math.max(...patches.map((p) => p.z + p.w)));
  const along = gap(x, Math.min(...patches.map((p) => p.x - p.l)), Math.max(...patches.map((p) => p.x + p.l)));
  return lateral === 0 && along === 0 ? { cause: "polygon", overhangM: 0 } : lateral >= along ? { cause: "lateral", overhangM: lateral } : { cause: "along", overhangM: along };
}

/** 🔎️ The moment balance of one solved instant, or `null` when no contact is active (a ballistic phase has no support to balance). */
export function momentBalanceOf(asset: Asset, timeS: number, structure: StructuralResult): MomentBalance | null {
  if (!structure.reactions.some((reaction) => reaction.active)) return null;
  const [mxNm, myNm, mzNm] = momentResidual(structure);
  const normNm = Math.hypot(mxNm, myNm, mzNm);
  const toleranceNm = momentTolerance(structure);
  return { timeS, mxNm, myNm, mzNm, normNm, toleranceNm, ...(normNm > toleranceNm ? causeOf(asset, structure) : {}) };
}

/** ⏱️ The moment balance of a clip at the given instants, supported instants only. */
export function momentBalances(asset: Asset, clip: Clip, times: readonly number[], control: JobControl = {}): MomentBalance[] {
  return times.flatMap((timeS, index) => {
    control.signal?.throwIfAborted();
    control.progress?.(index, times.length, asset.title);
    const query: EvaluationQuery = { kind: "clip", clip: clip.id, timeS };
    const physical: EvaluatedState = evaluate(asset, query);
    const balance = momentBalanceOf(asset, timeS, solveStructure(physical));
    return balance === null ? [] : [balance];
  });
}

/** 🩺️ The moment problems of a clip as check lines: every instant whose residual moment exceeds its tolerance, with its cause. */
export function momentProblems(asset: Asset, clip: Clip, times: readonly number[], control: JobControl = {}): string[] {
  return momentBalances(asset, clip, times, control).filter((balance) => balance.cause !== undefined).map((balance) => `clip ${clip.id}@${balance.timeS.toFixed(3)}: moment residual ${balance.normNm.toFixed(2)} N·m above ${balance.toleranceNm.toFixed(2)} N·m (${balance.cause}${balance.overhangM ? `, resultant ${(balance.overhangM * 1000).toFixed(0)} mm beyond the patches` : ""}; x ${balance.mxNm.toFixed(2)}, z ${balance.mzNm.toFixed(2)})`);
}

/** 🦴️ Whether the rig has a sideways channel: a joint with `swayMinM` or `swayMaxM`. */
export const hasSidewaysChannel = (asset: Asset): boolean => asset.rig.bones.some((bone) => bone.joint.swayMinM !== undefined || bone.joint.swayMaxM !== undefined);

/** 📋️ The worst instant of one clip and the instants over tolerance by cause. */
export type ClipMoments = { readonly asset: string; readonly clip: string; readonly instants: number; readonly failing: number; readonly worst: MomentBalance | null; readonly causes: Readonly<Record<MomentCause, number>>; readonly sidewaysChannel: boolean };

/** 📊️ The measurement of every animated clip of an asset at {@link balanceInstants}. */
export function measureClips(asset: Asset, samples: number, control: JobControl = {}): ClipMoments[] {
  return asset.clips.map((clip) => {
    const balances = momentBalances(asset, clip, balanceInstants(clip, samples), control);
    const causes = { lateral: 0, along: 0, polygon: 0 };
    for (const balance of balances) if (balance.cause !== undefined) causes[balance.cause]++;
    const worst = balances.reduce<MomentBalance | null>((top, balance) => (top === null || balance.normNm / balance.toleranceNm > top.normNm / top.toleranceNm ? balance : top), null);
    return { asset: asset.id, clip: clip.id, instants: balances.length, failing: causes.lateral + causes.along + causes.polygon, worst, causes, sidewaysChannel: hasSidewaysChannel(asset) };
  });
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, category: { type: "string" }, catalog: { type: "string" }, samples: { type: "string", default: "9" }, json: { type: "boolean", default: false } } });
  const root = values.catalog ? resolve(values.catalog) : DEFAULT_CATALOG_ROOT;
  const rows: ClipMoments[] = [];
  for (const entry of await assetPathsFromFiles(root)) {
    if (values.asset && entry.folder !== values.asset) continue;
    const asset = (JSON.parse(readFileSync(entry.path, "utf8")) as AssetDocument).asset;
    if ((values.asset && asset.id !== values.asset) || (values.category && asset.category !== values.category) || asset.clips.length === 0) continue;
    try {
      for (const row of measureClips(asset, Number(values.samples))) {
        rows.push(row);
        if (!values.json) console.log(`${row.failing ? "✗" : "✓"} ${row.asset} ${row.clip}: ${row.failing}/${row.instants} over tolerance${row.worst ? `, worst ${row.worst.normNm.toFixed(1)} N·m of ${row.worst.toleranceNm.toFixed(2)} at ${row.worst.timeS.toFixed(3)} s (x ${row.worst.mxNm.toFixed(1)}, z ${row.worst.mzNm.toFixed(1)})` : ""}${row.failing ? `, causes lateral ${row.causes.lateral} along ${row.causes.along} polygon ${row.causes.polygon}` : ""}, sideways channel ${row.sidewaysChannel ? "yes" : "no"}`);
      }
    } catch (error) {
      console.log(`✗ ${asset.id}: ${(error as Error).message}`);
      process.exitCode = 1;
    }
  }
  if (values.json) console.log(JSON.stringify(rows, null, 1));
  else console.log(`${rows.filter((row) => row.failing).length} of ${rows.length} clips over tolerance`);
}
