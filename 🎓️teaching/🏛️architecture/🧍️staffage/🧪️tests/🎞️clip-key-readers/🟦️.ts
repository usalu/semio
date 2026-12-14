/** 🎞️ Key reduction of animation tracks, read back by three and assimp: three's keyframe interpolants evaluate the reduced keys of the signals, three's `FBXLoader` and assimp (`assimpjs`) read the FBX the owned writer wrote from the reduced keys of the sample-figure clips, and every original frame is within the tolerance of its kind. The subject evaluates with the owned kernel.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../🎞️clip-keys/🥒️.feature — the numpy case
 * @see ../../🧫️fixtures/🎞️clip-keys/🔣️.json — the vectors
 * @see https://threejs.org/docs/#api/en/animation/KeyframeTrack
 */
import { expect } from "vitest";
import { InterpolateDiscrete, InterpolateLinear, Quaternion, QuaternionKeyframeTrack, VectorKeyframeTrack } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { evaluateKeys, evaluateTrack, reduceKeys } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { writeFbx } from "../../🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { loadFbx, sampleFigure } from "../🧰️support/🧊️.ts";
import { judge, judgeClip, optionsOf, ownTolerance, rebuilt, timesOf, tracksOfAnimation, vectors, type Signal } from "../🧰️support/🎞️clip-keys/🟦️.ts";

/** 🧊️ Three's interpolant of keys: linear, spherical or held. Three stores keys as `Float32Array` by default, which cannot show 1e-9, so the buffer types of the two track classes are set to double precision, as `KeyframeTrack.TimeBufferType` and `ValueBufferType` allow. */
for (const track of [VectorKeyframeTrack, QuaternionKeyframeTrack]) Object.assign(track.prototype, { TimeBufferType: Float64Array, ValueBufferType: Float64Array });
const threeAt = (s: Pick<Signal, "kind" | "interpolation">, keys: { times: readonly number[]; values: readonly number[] }): ((timeS: number) => readonly number[]) => {
  const track = s.kind === "rotation" ? new QuaternionKeyframeTrack(".q", [...keys.times], [...keys.values]) : new VectorKeyframeTrack(".v", [...keys.times], [...keys.values], s.interpolation === "step" ? InterpolateDiscrete : InterpolateLinear);
  const interpolant = (track as unknown as { createInterpolant(): { evaluate(t: number): ArrayLike<number> } }).createInterpolant();
  return (timeS) => Array.from(interpolant.evaluate(timeS));
};

const fbxOptions = (id: string) => ({ style: "realistic", clip: id, scale: 50, clipFps: 30 }) as const;
const pathName = { translation: "position", rotation: "quaternion", scale: "scale" } as const;
const fbxTolerance = { vector: vectors.tolerancesFbx.vectorM, rotation: vectors.tolerancesFbx.quaternionComponent, angle: false };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "signals-three": {
      subject: () => ({ projection: Object.fromEntries(vectors.signals.map((s) => {
        const keys = reduceKeys(timesOf(s), s.samples.flat(), optionsOf(s));
        return [s.name, judge(s, keys, (t) => evaluateKeys(keys.times, keys.values, optionsOf(s), t))];
      })) }),
      oracle: () => ({ projection: Object.fromEntries(vectors.signals.map((s) => [s.name, judge(s, s.golden, threeAt(s, s.golden))])) }),
    },
    "clip-fbx-three": {
      subject: async () => {
        const facts: Record<string, unknown> = {};
        for (const clip of vectors.clips) {
          const animation = await rebuilt(clip);
          facts[clip.id] = judgeClip(clip, ownTolerance, tracksOfAnimation(clip).length, (index, t) => evaluateTrack(animation, animation.tracks[index]!, t));
        }
        return { projection: facts };
      },
      oracle: async () => {
        const facts: Record<string, unknown> = {};
        for (const clip of vectors.clips) {
          const scene = loadFbx(await writeFbx(sampleFigure(), fbxOptions(clip.id)));
          const read = scene.animations[0]!;
          let found = 0;
          const interpolants = new Map<number, (t: number) => number[]>();
          for (const { track, index } of tracksOfAnimation(clip)) {
            const target = track.target as { node: string; path: "translation" | "rotation" | "scale" };
            const candidate = read.tracks.find((item: { name: string }) => item.name === `${target.node}.${pathName[target.path]}`);
            if (candidate === undefined) continue;
            found++;
            const interpolant = candidate.createInterpolant();
            interpolants.set(index, (t) => Array.from(interpolant.evaluate(t)));
          }
          facts[clip.id] = judgeClip(clip, fbxTolerance, found, (index, t) => interpolants.get(index)!(t));
        }
        return { projection: facts };
      },
    },
    "clip-fbx-assimp": {
      subject: async () => {
        const facts: Record<string, unknown> = {};
        for (const clip of vectors.clips) {
          const animation = await rebuilt(clip);
          facts[clip.id] = judgeClip(clip, ownTolerance, tracksOfAnimation(clip).length, (index, t) => evaluateTrack(animation, animation.tracks[index]!, t));
        }
        return { projection: facts };
      },
      oracle: async () => {
        const module = await (await import(/* @vite-ignore */ "assimpjs" as string) as { default: () => Promise<any> }).default();
        const facts: Record<string, unknown> = {};
        for (const clip of vectors.clips) {
          const list = new module.FileList();
          list.AddFile("model.fbx", await writeFbx(sampleFigure(), fbxOptions(clip.id)));
          const result = module.ConvertFileList(list, "assjson");
          expect(result.IsSuccess(), String(result.GetErrorCode())).toBe(true);
          const scene = JSON.parse(new TextDecoder().decode(result.GetFile(0).GetContent())) as { animations: { tickspersecond: number; channels: { name: string; positionkeys: [number, number[]][]; rotationkeys: [number, number[]][]; scalingkeys: [number, number[]][] }[] }[] };
          const read = scene.animations[0]!;
          const evaluators = new Map<number, (t: number) => number[]>();
          for (const { track, index } of tracksOfAnimation(clip)) {
            const target = track.target as { node: string; path: "translation" | "rotation" | "scale" };
            const channel = read.channels.find((item) => item.name === target.node);
            if (channel === undefined) continue;
            const keys = target.path === "translation" ? channel.positionkeys : target.path === "rotation" ? channel.rotationkeys : channel.scalingkeys;
            const at = (t: number): number[] => {
              const seconds = keys.map(([ticks]) => ticks / read.tickspersecond);
              let hi = seconds.findIndex((s) => s >= t);
              if (hi < 0) hi = seconds.length - 1;
              const lo = Math.max(0, hi - (seconds[hi]! > t ? 1 : 0));
              const f = seconds[hi]! === seconds[lo]! ? 0 : (t - seconds[lo]!) / (seconds[hi]! - seconds[lo]!);
              const a = keys[lo]![1], b = keys[hi]![1];
              if (target.path !== "rotation") return a.map((v, c) => v + (b[c]! - v) * f);
              const q = new Quaternion(a[1], a[2], a[3], a[0]).slerp(new Quaternion(b[1], b[2], b[3], b[0]), f);
              return [q.x, q.y, q.z, q.w];
            };
            evaluators.set(index, at);
          }
          facts[clip.id] = judgeClip(clip, fbxTolerance, evaluators.size, (index, t) => evaluators.get(index)!(t));
          list.delete();
          result.delete();
        }
        return { projection: facts };
      },
    },
  },
});
