import { writeFileSync } from "node:fs";
import { KEY_TOLERANCE, MAX_KEY_ARC_RAD, reduceKeys, type KeyOptions } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { modelNodePoseOf, modelOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { evaluateDrawing } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { sampleFigure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";

const FPS = 30;
const times = (n: number): number[] => Array.from({ length: n }, (_, k) => k / FPS);
const unit = (axis: number[], angle: number): number[] => {
  const n = Math.hypot(...axis);
  const s = Math.sin(angle / 2) / n;
  return [axis[0]! * s, axis[1]! * s, axis[2]! * s, Math.cos(angle / 2)];
};
type Signal = { name: string; kind: "vector" | "rotation" | "colour"; interpolation: "linear" | "step"; width: number; fps: number; samples: number[][]; expectKeys?: number };
const signals: Signal[] = [];
const add = (s: Signal): void => void signals.push(s);
const level = (k: number): number => (k < 20 ? 0 : k < 41 ? 0.25 : -1.5);
add({ name: "hold-then-jump-step", kind: "vector", interpolation: "step", width: 3, fps: FPS, samples: times(61).map((_, k) => [level(k), 2 * level(k), 7]), expectKeys: 3 });
add({ name: "hold-then-jump-linear", kind: "vector", interpolation: "linear", width: 3, fps: FPS, samples: times(61).map((_, k) => [level(k), 2 * level(k), 7]), expectKeys: 6 });
add({ name: "slow-ramp", kind: "vector", interpolation: "linear", width: 3, fps: FPS, samples: times(301).map((t) => [0.5 + 2e-6 * t, -1 - 3e-6 * t, 4 + 1e-8 * t]), expectKeys: 2 });
add({ name: "kink", kind: "vector", interpolation: "linear", width: 3, fps: FPS, samples: times(201).map((_, k) => [k < 99 ? 0 : 0.5 * (k - 99) / FPS, 1, -1]), expectKeys: 3 });
add({ name: "noisy-sine", kind: "vector", interpolation: "linear", width: 3, fps: FPS, samples: times(121).map((t, k) => [Math.sin(2 * Math.PI * t), 0.3 * Math.cos(3 * t) + 1e-4 * Math.sin(k * 7.3), 0.001 * k]) });
const axis = [0.6, 0, 0.8];
add({ name: "rotation-constant-sign-flips", kind: "rotation", interpolation: "linear", width: 4, fps: FPS, samples: times(61).map((_, k) => unit([1, 2, 2], 0.7).map((v) => (k % 2 === 0 ? v : -v))), expectKeys: 2 });
add({ name: "rotation-slow-ramp-sign-flips", kind: "rotation", interpolation: "linear", width: 4, fps: FPS, samples: times(301).map((t, k) => unit(axis, 0.02 * t).map((v) => (k % 3 === 1 ? -v : v))), expectKeys: 2 });
add({ name: "rotation-spin", kind: "rotation", interpolation: "linear", width: 4, fps: FPS, samples: times(61).map((t) => unit([1, 2, 2], 3 * t)) });
add({ name: "rotation-wobble", kind: "rotation", interpolation: "linear", width: 4, fps: FPS, samples: times(91).map((t) => unit([0.3 * Math.sin(t), 1, 0.2], 0.4 * Math.sin(2 * t) + 3.0)) });
add({ name: "colour-ramp", kind: "colour", interpolation: "linear", width: 4, fps: FPS, samples: times(91).map((t) => [0.2 + 1e-4 * t, 0.3 - 2e-4 * t, 0.4, 1]), expectKeys: 2 });
add({ name: "colour-step", kind: "colour", interpolation: "step", width: 3, fps: FPS, samples: times(61).map((_, k) => [k < 30 ? 0.1 : 0.9, 0.5, 0.5]), expectKeys: 2 });
const options = (s: Signal): KeyOptions => ({ kind: s.kind, width: s.width as 3 | 4, interpolation: s.interpolation });
const out = signals.map((s) => {
  const keys = reduceKeys(times(s.samples.length), s.samples.flat(), options(s));
  return { ...s, golden: keys };
});

const asset = sampleFigure();
const clipOut: Record<string, unknown>[] = [];
for (const id of ["walk", "idle-breathing", "bag-swing"]) {
  const document = await modelOf(asset, { style: "realistic", scale: 50, view: "light-solid", poses: [], clips: [id], clipFps: FPS });
  const animation = document.animations[0]!;
  const clip = asset.clips.find((c) => c.id === id)!;
  const count = Math.ceil(clip.durationS * FPS - 1e-9);
  const frames = [...Array.from({ length: count }, (_, k) => k / FPS), clip.durationS];
  const poses = frames.map((timeS) => modelNodePoseOf(evaluateDrawing(asset, { kind: "clip", clip: id, timeS })));
  const samples = animation.tracks.map((track) => {
    const target = track.target as { node: string; path: "translation" | "rotation" | "scale" };
    return poses.map((pose) => [...(pose[target.node]![target.path as "translation" | "rotation"] as number[])]);
  });
  clipOut.push({ id, fps: FPS, frames, animation, samples });
  console.log(id, frames.length, animation.times.length, animation.tracks.map((t) => t.keys.length).join(","));
}
const fixture = { description: "Key reduction of animation tracks: synthetic signals with the keys the reduction gives (golden) and real clips of the sample figure with every original frame, so that any reader can re-evaluate the reduced keys at every frame time.", tolerances: KEY_TOLERANCE, maxKeyArcRad: MAX_KEY_ARC_RAD, tolerancesFbx: { vectorM: 2e-5, quaternionComponent: 2e-4 }, signals: out, clips: clipOut };
writeFileSync("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🎞️clip-keys/🔣️.json", JSON.stringify(fixture, null, 1).replace(/\[\s*(-?[\d.e+-]+(?:,\s*-?[\d.e+-]+)*)\s*\]/g, (_m, body: string) => `[${body.replace(/\s+/g, "")}]`) + "\n");
console.log(out.map((s) => `${s.name}: ${s.samples.length} -> ${s.golden.times.length}${s.expectKeys === undefined ? "" : ` (expect ${s.expectKeys})`}`).join("\n"));
