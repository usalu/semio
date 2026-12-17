/** 🧮️ The units of work of the model sweep: every asset is one unit, except an asset estimated above the target of a shard, which is split into disjoint groups of clips and poses (the first group also carries the shared checks of the asset: volume, exports, geometry); the estimate is fitted to measured assets (coefficients in the budget fixture) from what drives the time: the clips, their frames times the bones, and the poses. The plan of the catalog is a fixture that the quick scenario proves against the real assets, so every machine packs the same shards.
 *
 * Checks that compare files with each other, and what a split does to them: the FBX triangle count against the GLB scene of its scale and the bounds of the presentation pose need the GLB of the default pose, which every group therefore exports too (as a reference, owned by one group); the member list and bytes of the ZIP are compared per group against the files of that group, and one more unit per split asset, `<asset>#zip`, makes the complete file set and the one ZIP and checks the member list, sizes and checksums against the files without parsing any of them (the groups did that), so no check is weakened; its seconds are the share `zipShare` of the whole asset (the making).
 *
 * @see ../🟦️.ts — the case that runs the units
 * @see ../../../🧫️fixtures/🧊️model-catalog-plan/🔣️.json — the plan the units are cut from
 * @see ../../../🧫️fixtures/🧊️model-catalog-budget/🔣️.json — the coefficients and the unsettled assets
 */
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import type { Asset } from "../../../🧬️schema/🟦️.ts";
import { frameTimes } from "../../../🔨️modules/🧊️volume/🟦️.ts";
import { type Unit } from "../../🧰️support/🧩️shards/🟦️.ts";

/** 📋️ What drives the time of one asset: its rig size, presentation pose, poses (without key poses) and clips with their frame counts. */
export type PlanAsset = { readonly bones: number; readonly defaultPose: string; readonly poses: readonly string[]; readonly clips: readonly (readonly [string, number, number])[] };

/** 🔢️ The coefficients of the estimate (seconds), the shard target, the long budget of a case and the assets whose shards run last. */
export type Coefficients = { readonly budgetSeconds: number; readonly targetSeconds: number; readonly baseSeconds: number; readonly perClipSeconds: number; readonly perKiloBoneFrameSeconds: number; readonly perPoseSeconds: number; readonly zipShare: number; readonly megabytesPerKiloBoneFrame: number; readonly megabytesPerClip: number; readonly megabytesPerPose: number; readonly consumedShare: number; readonly reserveMegabytes: number; readonly unsettled: readonly string[] };

/** 🧩️ One unit of the sweep: an asset (`group` null) or one group of a split asset; `rest` marks the unit that runs the shared checks, `zip` the unit that makes the complete set of a split asset and checks its ZIP. */
export type CaseUnit = Unit & { readonly asset: string; readonly group: null | { readonly clips: readonly string[]; readonly poses: readonly string[] }; readonly rest: boolean; readonly zip: boolean };

/** 🪙️ The most samples the files of a clip hold per animated channel: the exports write the key times of a channel and, between two keys whose ease is not `step`, every frame of the way; a clip never holds more than its frame count. Every key series (the pose keys and each track) adds its own keys and moving frames, so the union of their times is bounded by the sum. */
export const keyedFrames = (clip: Pick<Asset["clips"][number], "durationS" | "fps" | "keys" | "tracks">): number => {
  const series: readonly { readonly ease: (index: number) => string; readonly times: readonly number[] }[] = [
    { ease: (i) => clip.keys[i]!.ease, times: clip.keys.map((k) => k.t) },
    ...clip.tracks.map((track) => ({ ease: () => track.ease as string, times: track.keys.map((k) => k.t) })),
  ];
  const held = series.reduce((sum, { ease, times }) => sum + times.reduce((inner, t, i) => inner + 1 + (i + 1 < times.length && ease(i) !== "step" ? Math.ceil((times[i + 1]! - t) * clip.fps) : 0), 0), 1);
  return Math.min(frameTimes(clip as never).length, held);
};

/** 📋️ The plan entry of an asset. */
export const planOf = (asset: Asset): PlanAsset => ({
  bones: asset.rig.bones.length,
  defaultPose: asset.presentation.defaultPose,
  poses: asset.poses.filter((p) => p.key !== true).map((p) => p.id),
  clips: asset.clips.map((c) => [c.id, frameTimes(c).length, keyedFrames(c)] as const),
});

const clipSeconds = (plan: PlanAsset, frames: number, c: Coefficients): number => c.perClipSeconds + (c.perKiloBoneFrameSeconds * plan.bones * frames) / 1000;

/** ⏱️ The estimated seconds of a whole asset. */
export const estimateOf = (plan: PlanAsset, c: Coefficients): number => c.baseSeconds + plan.clips.reduce((sum, [, frames]) => sum + clipSeconds(plan, frames, c), 0) + plan.poses.length * c.perPoseSeconds;

/** ✂️ The units of one asset: whole when its estimate fits the target, else groups packed first-fit decreasing over its clips and poses (capacity: the target less the base and the reference pose every group exports). */
export function unitsOfAsset(id: string, plan: PlanAsset, c: Coefficients): CaseUnit[] {
  const whole = estimateOf(plan, c);
  if (whole <= c.targetSeconds) return [{ id, asset: id, seconds: whole, group: null, rest: true, zip: false }];
  const items = [
    ...plan.clips.map(([clip, frames]) => ({ kind: "clip" as const, id: clip, seconds: clipSeconds(plan, frames, c) })),
    ...plan.poses.map((pose) => ({ kind: "pose" as const, id: pose, seconds: c.perPoseSeconds })),
  ].sort((a, b) => b.seconds - a.seconds || (a.id < b.id ? -1 : 1));
  const capacity = c.targetSeconds - c.baseSeconds - c.perPoseSeconds;
  const groups: { seconds: number; clips: string[]; poses: string[] }[] = [];
  for (const item of items) {
    const group = groups.find((g) => g.seconds + item.seconds <= capacity) ?? (groups.push({ seconds: 0, clips: [], poses: [] }), groups[groups.length - 1]!);
    group.seconds += item.seconds;
    (item.kind === "clip" ? group.clips : group.poses).push(item.id);
  }
  const order = (ids: readonly string[], all: readonly string[]): string[] => all.filter((x) => ids.includes(x));
  return groups.map((g, index) => ({
    id: `${id}#${index + 1}`,
    asset: id,
    seconds: c.baseSeconds + c.perPoseSeconds + g.seconds,
    group: { clips: order(g.clips, plan.clips.map(([clip]) => clip)), poses: order(g.poses, plan.poses) },
    rest: index === 0,
    zip: false,
  }));
}

/** 🗜️ The unit that makes the complete file set of a split asset and checks its one ZIP. */
/** 💾️ The most disk a unit keeps at once, in megabytes: every clip (by the frames its files hold, `keyedFrames`: keys and the frames between two eased keys, not the dense timeline of a sparsely keyed clip) and pose it exports (files and the ZIP of the group, fitted to the measured exports of barista, used-washbasin-vanity and beach-volleyball-player and rounded up), and for the zip unit, which removes each file once it is in the ZIP, the `consumedShare` of that; plus the reserve. */
export function peakMegabytes(unit: CaseUnit, plan: PlanAsset, c: Coefficients): number {
  const clips = unit.group === null ? plan.clips : plan.clips.filter(([id]) => unit.group!.clips.includes(id));
  const poses = unit.group === null ? plan.poses.length : unit.group.poses.length;
  const files = c.megabytesPerKiloBoneFrame * clips.reduce((sum, [, , keyed]) => sum + (plan.bones * keyed) / 1000, 0) + c.megabytesPerClip * clips.length + c.megabytesPerPose * poses;
  return (unit.zip ? c.consumedShare : 1) * files + c.reserveMegabytes;
}

export const zipUnitOf = (id: string, plan: PlanAsset, c: Coefficients): CaseUnit => ({ id: `${id}#zip`, asset: id, seconds: c.zipShare * estimateOf(plan, c), group: null, rest: false, zip: true });

/** 🧩️ Every unit of the catalog: the units of the assets in the order of the plan, then the zip unit of every split asset. */
export function unitsOf(assets: Readonly<Record<string, PlanAsset>>, c: Coefficients): CaseUnit[] {
  const units = Object.entries(assets).flatMap(([id, plan]) => unitsOfAsset(id, plan, c));
  return [...units, ...Object.entries(assets).filter(([id]) => units.some((u) => u.asset === id && u.group !== null)).map(([id, plan]) => zipUnitOf(id, plan, c))];
}

/** ✍️ Writes the plan fixture of the catalog: `bun 🟦️.ts <out.json>` reads every asset of the catalog. */
if (import.meta.main) {
  const { assetPathsFromFiles, readStreamedAsset } = await import("../../../🔨️modules/🗂️catalog/📥️files/🟦️.ts");
  const assets: Record<string, PlanAsset> = {};
  for (const entry of [...(await assetPathsFromFiles())].sort((a, b) => (a.folder < b.folder ? -1 : 1))) assets[entry.folder] = planOf((await readStreamedAsset(entry)).asset);
  writeFileSync(process.argv[2] ?? fileURLToPath(new URL("../../../🧫️fixtures/🧊️model-catalog-plan/🔣️.json", import.meta.url)), `${JSON.stringify({ assets }, null, 1)}\n`);
}

/** 🪜️ The three stages of the sweep in the order they run: the units of the settled assets, the zip units of the split settled assets, the units of the unsettled assets. */
export const stagesOf = (units: readonly CaseUnit[], unsettled: ReadonlySet<string>): CaseUnit[][] => [
  units.filter((u) => !u.zip && !unsettled.has(u.asset)),
  units.filter((u) => u.zip && !unsettled.has(u.asset)),
  units.filter((u) => unsettled.has(u.asset)),
];
