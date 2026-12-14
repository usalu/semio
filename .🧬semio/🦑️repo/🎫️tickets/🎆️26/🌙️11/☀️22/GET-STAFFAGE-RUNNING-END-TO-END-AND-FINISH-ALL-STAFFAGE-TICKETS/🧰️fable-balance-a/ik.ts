/** 🪝️ The tools the keyers of this folder share on top of `gait.ts`: the full offsets a key states (pose plus overrides, as the engine reads them), the body in the frame of its root for such offsets (the engine's own `solveChain`), the Newton placement of anchors by a few joint angles, the write of solved angles back into a key, a key sampled from the clip as it is, and the world places of anchors as the engine evaluates them. Nothing here writes a catalog file.
 * @see ../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts — the Newton solve, the profiles, the trial copy and its measure
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts — how a key is read and how the planted root is driven */
import { apply, solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { round, solve, type Angles, type At } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";

/** 🎚️ The offsets of every bone as a key states them. */
export type Offsets = Record<string, { angleDeg?: number; abductionDeg?: number; twistDeg?: number; dx?: number; dy?: number }>;

/** 🧍️ A body posed by offsets, in the frame of its root. */
export type Posed = { readonly anchor: (id: string) => At; readonly angleDeg: (bone: string) => number };

const CHANNELS = ["angleDeg", "abductionDeg", "twistDeg", "dx", "dy"] as const;

/** 🔑️ The offsets a key states: its pose with the key's overrides on top, as the engine merges them. */
export function keyOffsets(asset: any, key: any): Offsets {
  const pose = asset.poses.find((p: any) => p.id === key.pose);
  return Object.fromEntries(asset.rig.bones.map((bone: any) => [bone.id, { ...pose.bones[bone.id], ...key.bones?.[bone.id] }]));
}

/** 🧍️ The body the offsets pose, with the root at the origin. */
export function posed(asset: any, offsets: Offsets): Posed {
  const frames = solveChain(asset.rig, offsets as any, { x: 0, y: 0, angleDeg: 0 });
  return {
    anchor: (id) => {
      const anchor = asset.anchors.find((a: any) => a.id === id);
      const solved = frames[anchor.bone]!;
      const flat = apply(solved.affine, anchor.x, anchor.y);
      return { x: flat.x + (anchor.z ?? 0) * solved.frame.w[0], y: flat.y + (anchor.z ?? 0) * solved.frame.w[1] };
    },
    angleDeg: (bone) => (Math.atan2(frames[bone]!.affine[1], frames[bone]!.affine[0]) * 180) / Math.PI,
  };
}

/** ↩️ An angle difference in degrees folded into −180° to 180°. */
export const fold = (deg: number): number => deg - 360 * Math.round(deg / 360);

/** 🎯️ The offsets with the angles of `bones` solved so that every residual of the posed body vanishes (lengths in metres, angles as `fold(…) · π / 900`); throws when the placement is out of reach. */
export function place(asset: any, offsets: Offsets, bones: readonly string[], residual: (body: Posed) => number[], label: string): Offsets {
  const withAngles = (angles: Angles): Offsets => ({ ...offsets, ...Object.fromEntries(bones.map((bone) => [bone, { ...offsets[bone], angleDeg: angles[bone]! }])) });
  const solved = solve(bones, Object.fromEntries(bones.map((bone) => [bone, offsets[bone]?.angleDeg ?? 0])), (angles) => residual(posed(asset, withAngles(angles))), label);
  return withAngles(Object.fromEntries(bones.map((bone) => [bone, round(solved[bone]!)])));
}

/** ✍️ Writes the offsets of `bones` into the key as overrides, every channel that differs from the key's pose (the angle of a turning joint always). */
export function state(asset: any, key: any, offsets: Offsets, bones: readonly string[]): void {
  const pose = asset.poses.find((p: any) => p.id === key.pose);
  key.bones ??= {};
  for (const bone of bones) {
    const turns = asset.rig.bones.find((candidate: any) => candidate.id === bone).joint.type !== "prismatic";
    const over: Record<string, number> = turns ? { angleDeg: round(offsets[bone]?.angleDeg ?? 0) } : {};
    for (const channel of CHANNELS.slice(1)) if ((offsets[bone]?.[channel] ?? 0) !== (pose.bones[bone]?.[channel] ?? 0)) over[channel] = round(offsets[bone]?.[channel] ?? 0, 6);
    if (Object.keys(over).length > 0) key.bones[bone] = over;
    else delete key.bones[bone];
  }
}

/** 🧷️ A key at `timeS` that states what the clip shows there: the pose of the key before it and every bone that any key of the clip overrides or that differs from that pose. */
export function sampledKey(asset: any, clip: any, timeS: number): any {
  const before = [...clip.keys].reverse().find((key: any) => key.t <= timeS) ?? clip.keys[0];
  const pose = asset.poses.find((p: any) => p.id === before.pose);
  const offsets = sampleClip(asset, clip, timeS).offsets as Offsets;
  const stated = new Set<string>(clip.keys.flatMap((key: any) => Object.keys(key.bones ?? {})));
  const key = { t: timeS, pose: before.pose, ease: "smooth", bones: {} };
  const bones = asset.rig.bones.map((bone: any) => bone.id).filter((bone: string) => stated.has(bone) || CHANNELS.some((channel) => Math.abs((offsets[bone]?.[channel] ?? 0) - (pose.bones[bone]?.[channel] ?? 0)) > 1e-9));
  state(asset, key, offsets, bones);
  return key;
}

/** 🌍️ The world places of anchors, the world angles of bones and the root as the engine evaluates the clip at a time. */
export function world(asset: any, clipId: string, timeS: number): { readonly root: At; readonly anchor: (id: string) => At; readonly angleDeg: (bone: string) => number; readonly contacts: readonly string[] } {
  const evaluated = evaluate(asset, { kind: "clip", clip: clipId, timeS } as any) as any;
  return { root: { x: evaluated.root.x, y: evaluated.root.y }, anchor: (id) => ({ x: evaluated.anchors[id].at.x, y: evaluated.anchors[id].at.y }), angleDeg: (bone) => (evaluated.bones[bone].angleRad * 180) / Math.PI, contacts: evaluated.contacts };
}

/** 🧵️ The cubic Hermite value at `t` between `(t0, v0)` with slope `m0` and `(t1, v1)` with slope `m1`. */
export function hermite(t: number, t0: number, v0: number, m0: number, t1: number, v1: number, m1: number): number {
  const d = t1 - t0;
  const u = (t - t0) / d;
  return (2 * u ** 3 - 3 * u ** 2 + 1) * v0 + (u ** 3 - 2 * u ** 2 + u) * d * m0 + (-2 * u ** 3 + 3 * u ** 2) * v1 + (u ** 3 - u ** 2) * d * m1;
}
