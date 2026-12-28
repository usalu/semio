/** 🚶️ Samples the ahead translation of an authored, non-looping clip. */
import type { Asset, BoneOffset, Clip } from "../../../🧬️schema/🟦️.ts";
import { clamp, effectiveOffset, sinCosDeg } from "../../🦴️rig/🟦️.ts";
import { ease, hermite, locate, neighbours } from "../🟦️.ts";

type ForwardTravel = { readonly signedDistanceM: number; readonly at: (timeS: number) => number };
const paths = new WeakMap<Asset, WeakMap<Clip, ForwardTravel | null>>();

function forward(asset: Asset, clip: Clip): ForwardTravel | null {
  const keys = clip.keys;
  if (clip.loop || clip.rootMotion !== "none" || keys.length < 2 || keys[0]?.t !== 0 || keys.at(-1)?.t !== clip.durationS || !(clip.durationS > 0)) return null;
  const byId = new Map(asset.poses.map((pose) => [pose.id, pose]));
  const poses = keys.map((key) => byId.get(key.pose));
  if (poses.some((pose) => pose === undefined)) return null;
  const translations = poses.map((pose) => pose?.root?.x ?? 0);
  const times = keys.map((key) => key.t);
  const bone = asset.rig.bones.find((entry) => entry.id === asset.rig.root);
  const joint = bone?.joint;
  let jointForward = 0;
  let jointDistances: readonly number[] | undefined;
  if (bone !== undefined && bone.parent === null && joint?.type === "prismatic") {
    const rotation = poses[0]?.root?.angleDeg ?? 0;
    if (poses.some((pose) => (pose?.root?.angleDeg ?? 0) !== rotation)) return null;
    const axis = joint.axisDeg ?? 0;
    const { cos, sin } = sinCosDeg(axis);
    const offsets: BoneOffset[] = poses.map((pose, index) => ({ ...pose?.bones[bone.id], ...keys[index]?.bones?.[bone.id] }));
    const firstSide = effectiveOffset(bone, offsets[0]).dz;
    if (offsets.some((offset) => Math.abs(effectiveOffset(bone, offset).dz - firstSide) > 1e-8)) return null;
    const distances = offsets.map((offset) => (offset.dx ?? 0) * cos + (offset.dy ?? 0) * sin);
    if (distances.some((value) => !Number.isFinite(value) || Math.abs(value - clamp(value, joint.minM, joint.maxM)) > 1e-8)) return null;
    jointDistances = distances;
    jointForward = sinCosDeg(rotation + axis).cos;
  }
  const along = (index: number): number => translations[index]! + jointForward * (jointDistances?.[index] ?? 0);
  const origin = along(0);
  return {
    signedDistanceM: along(times.length - 1) - origin,
    at: (timeS) => {
      const segment = locate(times, clamp(timeS, 0, clip.durationS), false, clip.durationS);
      const { a, b, ta, tb, w } = segment;
      if (a === b) return along(a) - origin;
      const easing = keys[a]!.ease;
      if (easing !== "smooth") return along(a) - origin + (along(b) - along(a)) * ease(easing, w);
      const { prev, next } = neighbours(times, segment, false, clip.durationS);
      const mix = (values: readonly number[], min?: number, max?: number): number => hermite(values[a]!, values[b]!, ta, tb, w, prev === null ? null : { t: prev.t, v: values[prev.i]! }, next === null ? null : { t: next.t, v: values[next.i]! }, min, max);
      const jointDistance = jointDistances === undefined ? 0 : mix(jointDistances, joint?.type === "prismatic" ? joint.minM : undefined, joint?.type === "prismatic" ? joint.maxM : undefined);
      return mix(translations) + jointForward * jointDistance - origin;
    },
  };
}

/** 📐️ Reads pose-root and bounded prismatic-root movement using the clip's shared scalar interpolation. */
export function keyedForwardTravel(asset: Asset, clip: Clip): ForwardTravel | null {
  let clips = paths.get(asset);
  if (clips === undefined) { clips = new WeakMap(); paths.set(asset, clips); }
  if (!clips.has(clip)) clips.set(clip, forward(asset, clip));
  return clips.get(clip) ?? null;
}
