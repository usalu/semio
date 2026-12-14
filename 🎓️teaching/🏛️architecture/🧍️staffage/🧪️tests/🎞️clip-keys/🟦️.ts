/** 🎞️ Key reduction of animation tracks, judged by numpy: every original frame of a signal or of a real clip is re-evaluated from the reduced keys within the tolerance of the export, the raw bone, glyph and colour samples of real clips are replayed against the exported tracks, and the bounds of the reduction (tolerances, the 15 degree turn, the strict order of the time table) are measured from the keys themselves. The subject reduces and evaluates with the owned kernel; `🐍️.py` re-evaluates with `np.interp` and a numpy slerp and python-jsonschema judges the document.
 *
 * Signals are step-like, slow ramps (a drift below the tolerance per frame that adds up above it), kinks and rotations (compared as angles, `q` and `-q` alike, including turns past half a revolution); the clips are the walk, idle-breathing and bag-swing of the sample figure at 30 fps with every original frame of every node track.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../🎞️clip-key-readers/🥒️.feature — three and assimp reading the same keys
 * @see ../../🧫️fixtures/🎞️clip-keys/🔣️.json — the vectors
 * @see https://numpy.org/doc/stable/reference/generated/numpy.interp.html
 */
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { KEY_TOLERANCE, MAX_KEY_ARC_RAD, evaluateKeys, evaluateTrack, reduceKeys, rotationAngle } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";
import { acceptsAnimation, judge, judgeClip, optionsOf, ownTolerance, rawOf, rebuilt, timesOf, tracksOfAnimation, vectors } from "../🧰️support/🎞️clip-keys/🟦️.ts";
import { checkSamples } from "../🧰️support/🎞️track-samples/🟦️.ts";

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "signals-numpy": {
      subject: () => ({ projection: Object.fromEntries(vectors.signals.map((s) => {
        const keys = reduceKeys(timesOf(s), s.samples.flat(), optionsOf(s));
        expect(keys, s.name).toEqual(s.golden);
        return [s.name, judge(s, keys, (t) => evaluateKeys(keys.times, keys.values, optionsOf(s), t))];
      })) }),
    },
    "clip-json-numpy": {
      subject: async () => {
        const facts: Record<string, unknown> = {};
        for (const clip of vectors.clips) {
          const animation = await rebuilt(clip);
          expect(JSON.parse(JSON.stringify(animation))).toEqual(clip.animation);
          expect(acceptsAnimation(clip.animation), JSON.stringify(acceptsAnimation.errors)).toBe(true);
          facts[clip.id] = { schema: true, keys: clip.animation.tracks.map((t) => t.keys.length), ...judgeClip(clip, ownTolerance, tracksOfAnimation(clip).length, (index, t) => evaluateTrack(animation, animation.tracks[index]!, t)) };
        }
        return { projection: facts };
      },
    },
    "raw-samples": {
      subject: async () => {
        const picks = [["cantilever-balcony", "moving-point-load", "forces"], ["courier-with-hand-truck", "push-walk", "thermal"]] as const;
        const assets = await catalogAssetsById(picks.map(([id]) => id));
        const facts: Record<string, unknown> = {};
        const runs: unknown[] = [];
        for (const [id, clip, view] of picks) {
          const { document, records, samples, tracks, worst } = await checkSamples(assets.get(id)!, { style: "realistic", scale: 100, view, poses: [], clips: [clip] }, undefined, true);
          expect(samples).toBeGreaterThan(0);
          expect(tracks).toBeGreaterThan(0);
          facts[`${id}/${clip}/${view}`] = { samples, tracks, withinVector: worst.translation <= KEY_TOLERANCE.vector && worst.scale <= KEY_TOLERANCE.vector, withinRotation: worst.rotation <= KEY_TOLERANCE.rotation, withinColour: worst.colour <= KEY_TOLERANCE.colour };
          runs.push({ name: `${id}/${clip}/${view}`, animations: document.animations, nodes: document.nodes.map((n) => ({ id: n.id, translation: n.translation, rotation: n.rotation, scale: n.scale })), materials: document.materials.map((m) => ({ id: m.id, baseColor: m.baseColor })), samples: records });
        }
        return { raw: rawOf({ runs }), projection: facts };
      },
    },
    "key-bounds": {
      subject: async () => {
        const spin = vectors.signals.find((s) => s.name === "rotation-spin")!;
        const keys = reduceKeys(timesOf(spin), spin.samples.flat(), optionsOf(spin));
        const values = keys.values;
        let arc = 0;
        for (let i = 1; i < keys.times.length; i += 1) if (Math.round((keys.times[i]! - keys.times[i - 1]!) * spin.fps) > 1) arc = Math.max(arc, rotationAngle(values.slice(4 * (i - 1), 4 * i), values.slice(4 * i, 4 * i + 4)));
        let error = 0;
        timesOf(spin).forEach((t, k) => { error = Math.max(error, rotationAngle(evaluateKeys(keys.times, keys.values, optionsOf(spin), t), spin.samples[k]!)); });
        const animations = await Promise.all(vectors.clips.map(rebuilt));
        const strict = (list: readonly number[]): boolean => list.every((v, i) => i === 0 || v > list[i - 1]!);
        const facts = {
          tolerancesAsDocumented: JSON.stringify(KEY_TOLERANCE) === JSON.stringify(vectors.tolerances),
          arcLimitDeg: Math.round((MAX_KEY_ARC_RAD * 180) / Math.PI),
          spinLargestArcDeg: Number(((arc * 180) / Math.PI).toFixed(3)),
          spinArcWithinLimit: arc <= MAX_KEY_ARC_RAD + 1e-12,
          spinErrorWithin: error <= KEY_TOLERANCE.rotation,
          timeTablesStrict: animations.map((animation) => strict(animation.times)),
          trackKeysStrict: animations.map((animation) => animation.tracks.every((track) => strict(track.keys) && track.keys.every((k) => k >= 0 && k < animation.times.length))),
        };
        return { raw: rawOf({ tolerances: KEY_TOLERANCE, maxKeyArcRad: MAX_KEY_ARC_RAD, spin: { fps: spin.fps, kind: spin.kind, samples: spin.samples, keys }, animations }), projection: facts };
      },
    },
  },
});
