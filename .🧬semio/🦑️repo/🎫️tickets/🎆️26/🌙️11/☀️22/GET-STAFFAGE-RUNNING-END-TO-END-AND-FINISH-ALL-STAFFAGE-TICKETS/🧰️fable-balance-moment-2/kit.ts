/** 🧰️ What the fixes of this lane share: the state of a clip at a time as full joint offsets, the centre of mass and the anchors of that state in the root frame, limbs that keep their feet where they stand while the body above them is re-posed, and the writing of states back as clip keys.
 *
 * The root frame is the frame of `solveChain` with the root at the origin: a clip with ground `auto` puts the lowest contact on the ground and a planted clip solves the root along x, so a foot that keeps its place in the root frame keeps the body where it was, and a foot moved by `-s` in that frame moves the body by `s` over it.
 *
 * @see ../🧰️fable-balance-moment/body.ts — `solveLimb`, the damped least-squares limb solver
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts — `sampleClip`, key offsets merge per channel onto the pose */
import type { Asset, BoneOffset, Clip, ClipKey } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { type SolvedFrame, solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { balanceInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { momentBalanceOf, momentInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";
import { type Limb, solveLimb } from "../🧰️fable-balance-moment/body.ts";
import { zeroMomentPoint } from "../🧰️fable-balance-moment/measure.ts";

/** 📐️ A point or direction in the root frame: x ahead, y up, z left. */
export type V3 = readonly [number, number, number];

/** 🎚️ Every channel of every bone. */
export type Offsets = Record<string, { angleDeg: number; abductionDeg: number; twistDeg: number; dx: number; dy: number; dz: number }>;

/** 🧍️ The state of a clip at a time: the joint offsets, the root pitch and the frames in the root frame. */
export type State = { readonly t: number; readonly offsets: Offsets; readonly rootAngleDeg: number; readonly frames: Record<string, SolvedFrame> };

const CHANNELS = [["angleDeg", 4], ["abductionDeg", 4], ["twistDeg", 4], ["dx", 5], ["dy", 5], ["dz", 5]] as const;
const round = (value: number, digits: number): number => Number(value.toFixed(digits));

/** 🎞️ The clip of an asset by id. */
export const clipOf = (asset: Asset, id: string): Clip => asset.clips.find((clip) => clip.id === id)!;

/** 🦴️ The frames of a set of offsets in the root frame. */
export const framesOf = (asset: Asset, offsets: Offsets, rootAngleDeg: number): Record<string, SolvedFrame> => solveChain(asset.rig, offsets, { x: 0, y: 0, angleDeg: rootAngleDeg });

/** 📸️ The state of a clip at a time, with offsets that may be edited. */
export function stateAt(asset: Asset, clip: Clip, t: number): State {
  const sample = sampleClip(asset, clip, t);
  const offsets = Object.fromEntries(Object.entries(sample.offsets).map(([id, o]) => [id, { ...o }])) as Offsets;
  return { t, offsets, rootAngleDeg: sample.root.angleDeg, frames: framesOf(asset, offsets, sample.root.angleDeg) };
}

/** 📍️ A point of a bone frame in the root frame. */
export const pointOf = (frame: SolvedFrame, x: number, y: number, z = 0): V3 => [frame.frame.o[0] + x * frame.frame.u[0] + y * frame.frame.v[0] + z * frame.frame.w[0], frame.frame.o[1] + x * frame.frame.u[1] + y * frame.frame.v[1] + z * frame.frame.w[1], frame.frame.o[2] + x * frame.frame.u[2] + y * frame.frame.v[2] + z * frame.frame.w[2]];

/** 🪝️ An anchor in the root frame. */
export function anchorAt(asset: Asset, frames: Record<string, SolvedFrame>, id: string): V3 {
  const anchor = asset.anchors.find((candidate) => candidate.id === id)!;
  return pointOf(frames[anchor.bone]!, anchor.x, anchor.y, anchor.z ?? 0);
}

/** ⚖️ The centre of mass in the root frame and the mass: every massed bone at its centre (the middle of the bone for a uniform mass), as the structure solver places its weights. */
export function comOf(asset: Asset, frames: Record<string, SolvedFrame>): { at: V3; kg: number } {
  let [x, y, z, kg] = [0, 0, 0, 0];
  for (const bone of asset.rig.bones) {
    const mass = bone.mass;
    if (!mass || !(mass.kg > 0)) continue;
    const uniform = mass.distribution === "uniform" && bone.lengthM > 0;
    const p = pointOf(frames[bone.id]!, uniform ? bone.lengthM / 2 : mass.comX, mass.comY);
    x += p[0] * mass.kg; y += p[1] * mass.kg; z += p[2] * mass.kg; kg += mass.kg;
  }
  return { at: [x / kg, y / kg, z / kg], kg };
}

/** 🦵️ A limb from the bone that spreads it down to the bone of its anchor. */
export function limbOf(asset: Asset, abduct: string, anchor: string): Limb {
  const foot = asset.anchors.find((candidate) => candidate.id === anchor)!.bone;
  const parents = new Map(asset.rig.bones.map((bone) => [bone.id, bone.parent]));
  const path: string[] = [];
  for (let at: string | null | undefined = foot; at; at = parents.get(at)) path.unshift(at);
  const index = path.indexOf(abduct);
  if (index < 0) throw new Error(`${abduct} is not above ${foot}`);
  return { top: abduct, foot, abduct, second: index + 1 < path.length - 1 ? path[index + 1]! : null, anchors: [anchor] };
}

/** 🎯️ Solves the limbs of `offsets` in place so that each anchor stands where it stood in `before`, moved by `shift`, with the pitch and roll its bone had there; returns the largest miss in metres. */
export function hold(asset: Asset, limbs: readonly Limb[], before: State, offsets: Offsets, shift: V3 = [0, 0, 0]): number {
  let miss = 0;
  for (const limb of limbs) {
    const anchor = asset.anchors.find((candidate) => candidate.id === limb.anchors[0])!;
    const frame = before.frames[anchor.bone]!, at = pointOf(frame, anchor.x, anchor.y, anchor.z ?? 0);
    miss = Math.max(miss, solveLimb(asset, limb, offsets, before.rootAngleDeg, [at[0] + shift[0], at[1] + shift[1], at[2] + shift[2]], frame.frame.u[1], frame.frame.w[1]));
  }
  return miss;
}

/** 🗝️ A clip key that shows `offsets`: the pose and ease of `template` and every channel that differs from that pose. */
export function keyOf(asset: Asset, template: ClipKey, t: number, offsets: Offsets): ClipKey {
  const pose = asset.poses.find((candidate) => candidate.id === template.pose)!;
  const bones: Record<string, BoneOffset> = {};
  for (const bone of asset.rig.bones) {
    const now = offsets[bone.id]!, posed = (pose.bones[bone.id] ?? {}) as Record<string, number>, out: Record<string, number> = {};
    for (const [channel, digits] of CHANNELS) if (Math.abs(now[channel] - (posed[channel] ?? 0)) > 1e-9) out[channel] = round(now[channel], digits);
    if (Object.keys(out).length) bones[bone.id] = out;
  }
  return { t: round(t, 6), pose: template.pose, ease: template.ease, ...(Object.keys(bones).length ? { bones } : {}) } as ClipKey;
}

/** 🔁️ The key of a clip that is in force at a time. */
export function keyBefore(clip: Clip, t: number): ClipKey {
  let at = 0;
  clip.keys.forEach((key, index) => { if (key.t <= t + 1e-9) at = index; });
  return clip.keys[at]!;
}

/** 🆕️ Replaces a clip of the asset by a copy with `changes`: the evaluator caches the planted root of a clip by the identity of the clip object, so a clip that was sampled is never edited in place. */
export function fresh(asset: Asset, clip: Clip, changes: Partial<Clip> = {}): Clip {
  const next = { ...clip, ...changes } as Clip, clips = asset.clips as Clip[];
  clips[clips.findIndex((candidate) => candidate.id === clip.id)] = next;
  return next;
}

/** ✍️ Re-keys a clip at `times` (its own key times when absent): `edit` receives the state of the clip as it is and changes the offsets; a time that is not a key of the clip becomes a smooth key on the pose in force. Returns the re-keyed clip, which replaces the clip of the asset, and the largest value `edit` returned (a limb miss). */
export function rekey(asset: Asset, clip: Clip, times: readonly number[] | null, edit: (state: State) => number | void): { clip: Clip; miss: number } {
  const at = times ?? clip.keys.map((key) => key.t);
  let worst = 0;
  const keys = at.map((t) => {
    const state = stateAt(asset, clip, t);
    worst = Math.max(worst, edit(state) ?? 0);
    const from = keyBefore(clip, t), exact = Math.abs(from.t - t) < 1e-9;
    return keyOf(asset, exact ? from : { ...from, ease: from.ease === "step" ? "step" : "smooth" }, t, state.offsets);
  });
  return { clip: fresh(asset, clip, { keys }), miss: worst };
}

/** 🕰️ The key times of a clip with `parts - 1` more times between neighbours inside `[from, to]`. */
export function denser(clip: Clip, from: number, to: number, parts: number): number[] {
  const out: number[] = [];
  clip.keys.forEach((key, index) => {
    out.push(key.t);
    const next = clip.keys[index + 1]?.t ?? (clip.loop && Math.abs(key.t - clip.durationS) > 1e-9 ? clip.durationS : null);
    if (next !== null && key.t >= from - 1e-9 && next <= to + 1e-9) for (let k = 1; k < parts; k++) out.push(key.t + ((next - key.t) * k) / parts);
  });
  return out;
}

/** 🌊️ A smooth step from 0 at `a` to 1 at `b`. */
export const ramp = (t: number, a: number, b: number): number => { const u = Math.max(0, Math.min(1, (t - a) / (b - a))); return u * u * (3 - 2 * u); };

/** 🔬️ One judged instant of a clip as the rule sees it: the centre of mass, the zero-moment point, the loaded patches and the verdict. */
export type Instant = { readonly t: number; readonly judged: boolean; readonly cause?: string; readonly normNm: number; readonly com: V3; readonly zmp: readonly [number, number]; readonly patches: readonly { id: string; x: number; z: number; length: number; width: number }[] };

/** 🔎️ The rule at one time of a clip. */
export function instantOf(asset: Asset, clip: Clip, t: number): Instant {
  const physical = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
  const structure = solveStructure(physical);
  const balance = momentBalanceOf(asset, t, physical, structure);
  const ids = [...new Set([...physical.contacts, ...asset.structure.supports])].filter((id) => physical.anchors[id]);
  const groundY = ids.length ? ids.reduce((sum, id) => sum + physical.anchors[id]!.at.y, 0) / ids.length : 0;
  const zmp = zeroMomentPoint(structure, groundY);
  return { t, judged: balance !== null, ...(balance?.cause ? { cause: balance.cause } : {}), normNm: balance?.normNm ?? 0, com: [structure.centreOfMass.x, structure.centreOfMass.y, structure.centreOfMass.z], zmp: [zmp.x, zmp.z], patches: ids.map((id) => ({ id, x: physical.anchors[id]!.at.x, z: physical.anchors[id]!.z, length: physical.anchors[id]!.anchor.footprintLengthM ?? 0, width: physical.anchors[id]!.anchor.footprintWidthM ?? 0 })) };
}

/** ⏱️ Every time at which the gate or the measurement judges a clip. */
export const judgedTimes = (clip: Clip, samples = 9): number[] => [...new Set([...momentInstants(clip, samples), ...balanceInstants(clip, samples)])].sort((a, b) => a - b);

/** 📋️ The failing instants of a clip. */
export const failing = (asset: Asset, clip: Clip, samples = 9): Instant[] => judgedTimes(clip, samples).map((t) => instantOf(asset, clip, t)).filter((instant) => instant.cause !== undefined);

/** 🖨️ One line per instant: time, verdict, centre of mass, zero-moment point and the span of the loaded patches along x and z. */
export function line(instant: Instant): string {
  const xs = instant.patches.flatMap((p) => [p.x - p.length / 2, p.x + p.length / 2]), zs = instant.patches.flatMap((p) => [p.z - p.width / 2, p.z + p.width / 2]);
  const mm = (value: number): string => (value * 1000).toFixed(0);
  return `${instant.t.toFixed(4)} ${instant.judged ? (instant.cause ?? "ok").padEnd(8) : "unjudged"} ${instant.normNm.toFixed(2).padStart(8)} com ${mm(instant.com[0])},${mm(instant.com[1])},${mm(instant.com[2])} zmp ${mm(instant.zmp[0])},${mm(instant.zmp[1])} x ${xs.length ? `${mm(Math.min(...xs))}..${mm(Math.max(...xs))}` : "-"} z ${zs.length ? `${mm(Math.min(...zs))}..${mm(Math.max(...zs))}` : "-"} ${instant.patches.map((p) => p.id).join(",")}`;
}

/** 🚚️ Moves the body by `by` (metres along the ground, or `[along, up]`) over feet that stay where they stand, for the keys of a clip between `from` and `to`: a clip without root motion takes its root from its pose, so the keys change to a key pose `id` (the pose of those keys with its root moved and its own `texts`) and every limb `when` accepts (all when absent) is solved back onto its foot. Returns the clip, which replaces the clip of the asset, and the largest limb miss in metres. */
export function shiftRoot(asset: Asset, clip: Clip, from: number, to: number, id: string, texts: { readonly title: { en: string; de: string }; readonly description: { en: string; de: string } }, by: number | readonly [number, number], limbs: readonly Limb[], when: (limb: number, timeS: number) => boolean = () => true): { clip: Clip; miss: number } {
  const [dx, dy] = typeof by === "number" ? [by, 0] : by;
  const inside = (key: ClipKey): boolean => key.t >= from - 1e-9 && key.t <= to + 1e-9;
  const pose = asset.poses.find((candidate) => candidate.id === clip.keys.find(inside)!.pose)!;
  if (!clip.keys.filter(inside).every((key) => key.pose === pose.id)) throw new Error(`the keys of ${clip.id} between ${from} and ${to} use more than one pose`);
  const states = clip.keys.map((key) => (inside(key) ? stateAt(asset, clip, key.t) : null));
  const poses = asset.poses as Asset["poses"][number][];
  if (!poses.some((candidate) => candidate.id === id)) poses.splice(poses.indexOf(pose) + 1, 0, { ...structuredClone(pose), id, ...texts, key: true, root: { ...(pose.root ?? {}), x: round((pose.root?.x ?? 0) + dx, 5), ...(dy !== 0 ? { y: round((pose.root?.y ?? 0) + dy, 5) } : {}) } } as Asset["poses"][number]);
  let miss = 0;
  const keys = clip.keys.map((key, index) => {
    const state = states[index];
    if (!state) return key;
    miss = Math.max(miss, hold(asset, limbs.filter((_, limb) => when(limb, key.t)), state, state.offsets, [-dx, -dy, 0]));
    return keyOf(asset, { ...key, pose: id }, key.t, state.offsets);
  });
  return { clip: fresh(asset, clip, { keys }), miss };
}
