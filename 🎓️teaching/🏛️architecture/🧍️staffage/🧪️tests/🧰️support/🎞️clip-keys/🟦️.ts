/** 🎞️ What the key cases share: the vectors of the fixture, the facts of a signal and of a clip judged by whoever evaluates the keys, and the clips of the sample figure rebuilt by the owned model.
 *
 * @see ../../🎞️clip-keys/🥒️.feature — the numpy case
 * @see ../../🎞️clip-key-readers/🥒️.feature — the three and assimp case
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { Quaternion } from "three";
import { type Animation, type KeyOptions } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { modelOf } from "../../../🔨️modules/🧊️volume/🟦️.ts";
import { sampleFigure } from "../🧊️.ts";

export type Signal = { name: string; kind: "vector" | "rotation" | "colour"; interpolation: "linear" | "step"; width: 3 | 4; fps: number; samples: number[][]; expectKeys?: number; golden: { times: number[]; values: number[] } };
export type Clip = { id: string; fps: number; frames: number[]; animation: Animation; samples: number[][][] };
export type Vectors = { tolerances: { vector: number; rotation: number; colour: number }; maxKeyArcRad: number; tolerancesFbx: { vectorM: number; quaternionComponent: number }; signals: Signal[]; clips: Clip[] };
export const vectors = JSON.parse(readFileSync(new URL("../../../🧫️fixtures/🎞️clip-keys/🔣️.json", import.meta.url), "utf8")) as Vectors;
export const schema = JSON.parse(readFileSync(new URL("../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json", import.meta.url), "utf8"));
export const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(schema);
export const acceptsAnimation = ajv.compile({ $ref: `${schema.$id}#/$defs/Animation` });
export const timesOf = (s: Signal): number[] => s.samples.map((_, k) => k / s.fps);
export const optionsOf = (s: Signal): KeyOptions => ({ kind: s.kind, width: s.width, interpolation: s.interpolation });
export const rawOf = (document: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify(document));
export const NODE_TRACKS = (animation: Animation) => animation.tracks.map((track, index) => ({ track, index })).filter(({ track }) => "node" in track.target);

/** 📏️ The angle between two unit quaternions, resolved to 1e-12 (`acos` of the dot product cannot see 1e-9). */
export const turnBetween = (a: Quaternion, b: Quaternion): number => {
  const d = a.clone().invert().multiply(b);
  return 2 * Math.atan2(Math.hypot(d.x, d.y, d.z), Math.abs(d.w));
};
export const quaternionOf = (v: readonly number[]): Quaternion => new Quaternion(v[0], v[1], v[2], v[3]).normalize();

/** 🧮️ The facts of a signal, whoever evaluates the keys: `at(t)` is the value of the reduced keys at the time `t`. */
export function judge(s: Signal, keys: { times: readonly number[]; values: readonly number[] }, at: (timeS: number) => readonly number[]): Record<string, unknown> {
  const times = timesOf(s);
  const tolerance = vectors.tolerances[s.kind];
  let worst = 0;
  times.forEach((t, k) => {
    const got = at(t);
    const want = s.samples[k]!;
    worst = Math.max(worst, s.kind === "rotation" ? turnBetween(quaternionOf(got), quaternionOf(want)) : Math.max(...want.map((v, c) => Math.abs(v - got[c]!))));
  });
  let arc = 0;
  if (s.kind === "rotation")
    for (let i = 1; i < keys.times.length; i++) {
      if (Math.round((keys.times[i]! - keys.times[i - 1]!) * s.fps) <= 1) continue;
      arc = Math.max(arc, turnBetween(quaternionOf(keys.values.slice(i * 4 - 4, i * 4)), quaternionOf(keys.values.slice(i * 4, i * 4 + 4))));
    }
  return {
    keys: s.expectKeys === undefined ? "free" : keys.times.length,
    within: worst <= tolerance,
    endsKept: keys.times[0] === times[0] && (s.interpolation === "step" || Math.abs(keys.times[keys.times.length - 1]! - times[times.length - 1]!) < 1e-12),
    arcWithin: arc <= vectors.maxKeyArcRad + 1e-12,
  };
}

export const tracksOfAnimation = (clip: Clip) => NODE_TRACKS(clip.animation);

/** 🧮️ The facts of a clip when each node track is re-evaluated at every original frame by `at(track, t)`: the owned tolerance for the kernel, the FBX tolerance for the files. */
export function judgeClip(clip: Clip, tolerance: { vector: number; rotation: number; angle: boolean }, found: number, at: (index: number, timeS: number) => readonly number[]): Record<string, unknown> {
  let vectorWorst = 0, rotationWorst = 0;
  for (const { track, index } of tracksOfAnimation(clip)) {
    const rotation = (track.target as { path: string }).path === "rotation";
    clip.frames.forEach((t, k) => {
      const got = at(index, t);
      const want = clip.samples[index]![k]!;
      if (rotation) {
        const sign = got[0]! * want[0]! + got[1]! * want[1]! + got[2]! * want[2]! + got[3]! * want[3]! < 0 ? -1 : 1;
        rotationWorst = Math.max(rotationWorst, tolerance.angle ? turnBetween(quaternionOf(got), quaternionOf(want)) : Math.max(...want.map((v, c) => Math.abs(v - got[c]! * sign))));
      } else vectorWorst = Math.max(vectorWorst, Math.max(...want.map((v, c) => Math.abs(v - got[c]!))));
    });
  }
  return { tracks: tracksOfAnimation(clip).length, found, withinTranslation: vectorWorst <= tolerance.vector, withinRotation: rotationWorst <= tolerance.rotation };
}

export const rebuilt = async (clip: Clip): Promise<Animation> => (await modelOf(sampleFigure(), { style: "realistic", scale: 50, view: "light-solid", poses: [], clips: [clip.id], clipFps: clip.fps })).animations[0]!;
export const ownTolerance = { vector: vectors.tolerances.vector, rotation: vectors.tolerances.rotation, angle: true };
