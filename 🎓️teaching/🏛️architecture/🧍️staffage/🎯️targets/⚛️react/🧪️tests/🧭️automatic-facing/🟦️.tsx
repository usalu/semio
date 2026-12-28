/** 🧭️ Automatic direction follows only unambiguous signed locomotion. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { preparePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🏭️prepare/🟦️.ts";
import { encodePlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";
import type { Asset } from "@teaching/staffage";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { motionCompatibility, routePlayback } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { INITIAL_STATE, sanitize } from "../../🔨️modules/💾️persistence/🟦️.ts";

const athlete = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/👤️humans/volleyball-player/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const backpedal = athlete.clips.find((clip) => clip.id === "backpedal")!;
const actor: Placement = { ...TRACK_DEFAULTS, id: "athlete", asset: athlete.id, xM: 0, zM: 0, yawDeg: 0, pick: { kind: "clip", clip: backpedal.id }, offsetS: 0, mirrored: false, loop: true, path: [{ xM: 4, zM: 0 }], autoTiming: true, speedMS: 2 };

describe("automatic signed facing", () => {
  it("faces backward for unambiguous negative authored velocity without an override", () => {
    const sample = routePlayback(athlete, actor, 1, 10);
    expect(sample.distanceM).toBeCloseTo(2);
    expect(sample.heading).toBeCloseTo(180);
  });
  it("preserves explicit forward or backward choices", () => {
    expect(routePlayback(athlete, { ...actor, facing: "forward" }, 1, 10).heading).toBeCloseTo(0);
    expect(routePlayback(athlete, { ...actor, facing: "backward" }, 1, 10).heading).toBeCloseTo(180);
  });
  it("does not infer from lateral or contradictory metadata", () => {
    const lateral = { ...backpedal, inPlaceVelocity: { forwardMS: -2, leftMS: 1 } };
    const subject = { ...athlete, clips: athlete.clips.map((clip) => clip.id === lateral.id ? lateral : clip) };
    expect(motionCompatibility(subject, lateral, "backward")).toBe("unknown");
    expect(routePlayback(subject, actor, 1, 10).heading).toBeCloseTo(0);
  });
  it("round-trips an automatic phase and explicit route override", () => {
    const scene = { ...INITIAL_STATE.playground, placements: [{ ...actor, facing: "forward" as const, phases: [{ at: 0.5, clip: backpedal.id, facing: "automatic" as const }] }] };
    const restored = playgroundFromParams(playgroundToParams(scene))!.placements[0]!;
    expect(restored.facing).toBe("forward");
    expect(restored.phases?.[0]?.facing).toBe("automatic");
  });
  it("keeps incoming facing during a wait and resolves the next phase independently", () => {
    const forward = { ...backpedal, id: "forward-test", inPlaceVelocity: { forwardMS: 2, leftMS: 0 } };
    const subject = { ...athlete, clips: [...athlete.clips, forward] };
    const phased = { ...actor, pick: { kind: "clip" as const, clip: forward.id }, autoTiming: false, durationS: 4, phases: [{ at: 0.5, clip: backpedal.id }], dwells: [{ at: 0.5, clip: backpedal.id, durationS: 2 }] };
    expect(routePlayback(subject, phased, 1, 10).heading).toBeCloseTo(0);
    expect(routePlayback(subject, phased, 3, 10).heading).toBeCloseTo(0);
    expect(routePlayback(subject, phased, 4.1, 10).heading).toBeCloseTo(180);
  });
  it("exports inferred backward direction in independently decoded GLB and FBX", async () => {
    const scene = await preparePlayground({ placements: [actor], assets: new Map([[athlete.id, athlete]]), scale: 100, view: "light-solid", style: "realistic", language: "en", timelineS: 2 });
    const bytes = (format: "glb" | "fbx"): ArrayBuffer => { const data = encodePlaygroundModel(scene, format, { report: () => undefined }); return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer; };
    const gltf = await new GLTFLoader().parseAsync(bytes("glb"), ""), fbx = new FBXLoader().parse(bytes("fbx"), "");
    for (const animation of [gltf.animations[0]!, fbx.animations[0]!]) {
      const position = animation.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".position"));
      const rotation = animation.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".quaternion"));
      expect(position).toBeDefined(); expect(rotation).toBeDefined();
      const sample = (track: unknown) => (track as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      for (const time of [0.2, 0.6, 1, 1.8]) {
        expect(sample(position).evaluate(time)[2]).toBeCloseTo(routePlayback(athlete, actor, time, 2).position.xM, 2);
        expect(Math.abs(sample(rotation).evaluate(time)[1]!)).toBeCloseTo(1, 3);
      }
    }
  });
  it("updates automatic facing when the selected clip changes but preserves an override", () => {
    const forward = { ...backpedal, id: "forward-test", inPlaceVelocity: { forwardMS: 2, leftMS: 0 } };
    const subject = { ...athlete, clips: [...athlete.clips, forward] };
    const changed = { ...actor, pick: { kind: "clip" as const, clip: forward.id } };
    expect(routePlayback(subject, actor, 1, 10).heading).toBeCloseTo(180);
    expect(routePlayback(subject, changed, 1, 10).heading).toBeCloseTo(0);
    expect(routePlayback(subject, { ...changed, facing: "backward" }, 1, 10).heading).toBeCloseTo(180);
  });
  it("infers from signed advance and monotone authored root without names", () => {
    const advanced = { ...backpedal, id: "signed-advance", inPlaceVelocity: undefined, advanceM: -1.12 };
    const advanceAsset = { ...athlete, clips: [...athlete.clips, advanced] };
    expect(routePlayback(advanceAsset, { ...actor, pick: { kind: "clip", clip: advanced.id } }, 1, 10).heading).toBeCloseTo(180);
    const car = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-car/🔣️.json"), "utf8")) as { asset: Asset }).asset;
    const clip = car.clips.find((entry) => entry.id === "drive-by")!;
    const reversed = { ...car, poses: car.poses.map((pose) => ({ ...pose, ...(pose.root === undefined ? {} : { root: { ...pose.root, x: -(pose.root.x ?? 0) } }) })) };
    const driven = { ...actor, asset: car.id, pick: { kind: "clip" as const, clip: clip.id }, path: [{ xM: 24, zM: 0 }], speedMS: 5, loop: false };
    expect(routePlayback(reversed, driven, 2.8, 10).heading).toBeCloseTo(180);
    expect(routePlayback(reversed, driven, 2.8, 10).distanceM).toBeCloseTo(8, 4);
  });
  it("leaves nonfinite lateral metadata unknown", () => {
    const invalid = { ...backpedal, inPlaceVelocity: { forwardMS: -2, leftMS: Number.NaN } };
    expect(motionCompatibility(athlete, invalid, "backward")).toBe("unknown");
  });
  it("keeps positive and negative explicit overrides in local state", () => {
    const positive = { ...backpedal, id: "forward-test", inPlaceVelocity: { forwardMS: 2, leftMS: 0 } };
    const subject = { ...athlete, clips: [...athlete.clips, positive] };
    const overridden = { ...actor, facing: "backward" as const, pick: { kind: "clip" as const, clip: positive.id }, phases: [{ at: 0.5, clip: backpedal.id, facing: "automatic" as const }] };
    expect(routePlayback(subject, overridden, 0.5, 10).heading).toBeCloseTo(180);
    expect(motionCompatibility(subject, positive, "backward")).toBe("opposite");
    const restored = sanitize({ version: 1, state: { ...INITIAL_STATE, playground: { ...INITIAL_STATE.playground, placements: [overridden] } } }, []).playground.placements[0]!;
    expect(restored.facing).toBe("backward");
    expect(restored.phases?.[0]?.facing).toBe("automatic");
  });
});
