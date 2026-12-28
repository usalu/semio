/** ↩️ Ordered path progress and signed reverse wheel travel agree. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { composePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🧩️compose/🟦️.ts";
import { preparePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🏭️prepare/🟦️.ts";
import { encodePlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";
import { sampleClip, type Asset } from "@teaching/staffage";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { motionCompatibility, routeClips, routePlayback, routePlaybackTimes } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { INITIAL_STATE } from "../../🔨️modules/💾️persistence/🟦️.ts";

const car = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-car/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const clip = car.clips.find((entry) => entry.id === "drive-by")!;
const subject: Asset = { ...car, poses: car.poses.map((pose) => ({ ...pose, ...(pose.root === undefined ? {} : { root: { ...pose.root, x: -(pose.root.x ?? 0) } }), bones: Object.fromEntries(Object.entries(pose.bones).map(([id, bone]) => [id, id.startsWith("wheel-") ? { ...bone, angleDeg: -(bone.angleDeg ?? 0) } : bone])) })) };
const actor: Placement = { ...TRACK_DEFAULTS, id: "car", asset: car.id, xM: 0, zM: 0, yawDeg: 0, pick: { kind: "clip", clip: clip.id }, offsetS: 0, mirrored: false, loop: false, path: [{ xM: 24, zM: 0 }], autoTiming: true, speedMS: 5, facing: "backward" };

describe("backwards facing", () => {
  it("keeps positive progress synchronized with the signed root and wheels", () => {
    const origin = sampleClip(subject, clip, 0);
    for (const time of [0.4, 1.8, 2.8, 3.8, 4.8]) {
      const reading = routePlayback(subject, actor, time, 10), frame = sampleClip(subject, clip, time);
      expect(reading.distanceM).toBeCloseTo(origin.root.x - frame.root.x, 3);
      expect(reading.heading).toBeCloseTo(180, 5);
      expect(reading.query).toMatchObject({ kind: "clip", clip: clip.id, timeS: time });
      const wheel = (frame.offsets["wheel-f"]!.angleDeg - origin.offsets["wheel-f"]!.angleDeg) * Math.PI / 180 * 0.3;
      expect(reading.distanceM).toBeCloseTo(wheel, 3);
    }
  });
  it("round-trips explicit facing", () => {
    const scene = { ...INITIAL_STATE.playground, placements: [{ ...actor, phases: [{ at: 0.5, clip: clip.id, facing: "forward" as const }] }] };
    const restored = playgroundFromParams(playgroundToParams(scene))!.placements[0]!;
    expect(restored.facing).toBe("backward");
    expect(restored.phases?.[0]?.facing).toBe("forward");
  });
  it("matches the real signed in-place backpedal at positive playback rate", () => {
    const athlete = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/👤️humans/volleyball-player/🔣️.json"), "utf8")) as { asset: Asset }).asset;
    const backpedal = athlete.clips.find((entry) => entry.id === "backpedal")!;
    expect(backpedal.inPlaceVelocity).toMatchObject({ forwardMS: -2, leftMS: 0 });
    const backward: Placement = { ...actor, asset: athlete.id, pick: { kind: "clip", clip: backpedal.id }, path: [{ xM: 4, zM: 0 }], speedMS: 2, loop: true };
    const sample = routePlayback(athlete, backward, 1, 10);
    expect(sample.distanceM).toBeCloseTo(2, 4);
    expect(sample.heading).toBeCloseTo(180, 5);
    expect(sample.query).toMatchObject({ kind: "clip", clip: backpedal.id, timeS: 1 });
  });
  it("reports opposite and unknown motion without claiming authored speed matching", () => {
    expect(motionCompatibility(car, clip, "backward")).toBe("opposite");
    const lateral = { ...clip, inPlaceVelocity: { forwardMS: -2, leftMS: 1 } };
    expect(motionCompatibility(car, lateral, "backward")).toBe("unknown");
    const incompatible = { ...actor, speedMS: 5 };
    expect(routeClips(car, incompatible, incompatible.pick, 10)[0]?.timing).toBe("fallback");
    expect(routePlayback(car, incompatible, 1, 10).distanceM).toBeCloseTo(5);
  });
  it("holds incoming direction during a wait and changes at the next phase", () => {
    const two = { ...actor, facing: "forward" as const, autoTiming: false, durationS: 4, phases: [{ at: 0.5, clip: clip.id, facing: "backward" as const }], dwells: [{ at: 0.5, clip: "park-and-open-hatch", durationS: 2 }] };
    expect(routePlayback(subject, two, 1.99, 10).heading).toBeCloseTo(0);
    expect(routePlayback(subject, two, 3, 10).heading).toBeCloseTo(0);
    expect(routePlayback(subject, two, 4.01, 10).heading).toBeCloseTo(180);
  });
  it("exports matching backward position, facing and wheel motion to GLB and FBX", async () => {
    const scene = await preparePlayground({ placements: [actor], assets: new Map([[subject.id, subject]]), scale: 100, view: "light-solid", style: "realistic", language: "en", timelineS: 4.8 });
    const bytes = (format: "glb" | "fbx"): ArrayBuffer => { const data = encodePlaygroundModel(scene, format, { report: () => undefined }); return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer; };
    const gltf = await new GLTFLoader().parseAsync(bytes("glb"), ""), fbx = new FBXLoader().parse(bytes("fbx"), "");
    for (const animation of [gltf.animations[0]!, fbx.animations[0]!]) {
      const position = animation.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".position"));
      const facing = animation.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".quaternion"));
      const wheel = animation.tracks.find((track) => track.name.includes("wheel-f") && track.name.endsWith(".quaternion"));
      expect(position).toBeDefined(); expect(facing).toBeDefined(); expect(wheel).toBeDefined();
      const sample = (track: unknown) => (track as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      const p = sample(position), q = sample(facing), w = sample(wheel);
      for (const time of [0.4, 1.8, 2.8, 3.8, 4.7]) {
        expect(p.evaluate(time)[2]).toBeCloseTo(routePlayback(subject, actor, time, 4.8).position.xM, 2);
        expect(Math.abs(q.evaluate(time)[1]!)).toBeCloseTo(1, 3);
      }
      const first = Array.from(w.evaluate(1.8)), last = Array.from(w.evaluate(3.8));
      expect(first.reduce((sum, value, i) => sum + Math.abs(value - last[i]!), 0)).toBeGreaterThan(0.1);
    }
  });
  it("bakes the facing change after a dwell without a premature turn", async () => {
    const placed = { ...actor, facing: "forward" as const, autoTiming: false, durationS: 4, phases: [{ at: 0.5, clip: clip.id, facing: "backward" as const }], dwells: [{ at: 0.5, clip: "park-and-open-hatch", durationS: 2 }] };
    const document = { version: "semio.model/v1" as const, id: "empty", title: { en: "Empty", de: "Leer" }, nodes: [], solids: [], meshes: [], skins: [], materials: [], variants: [], poses: [], animations: [] };
    const routeSample = { times: routePlaybackTimes(subject, placed, 8), at: (time: number) => routePlayback(subject, placed, time, 8) };
    const scene = composePlayground([{ id: "car", document, xM: 0, zM: 0, yawDeg: 0, animation: null, pose: null, window: null, plantNode: null, route: placed, routeSample }], { id: "scene", timelineS: 8, floor: null });
    const bytes = (format: "glb" | "fbx"): ArrayBuffer => { const data = encodePlaygroundModel(scene, format, { report: () => undefined }); return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer; };
    const gltf = await new GLTFLoader().parseAsync(bytes("glb"), ""), fbx = new FBXLoader().parse(bytes("fbx"), "");
    for (const animation of [gltf.animations[0]!, fbx.animations[0]!]) {
      const facing = animation.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".quaternion"))!;
      const sample = (facing as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      for (const time of [1, 2.5, 3.9]) expect(Math.abs(sample.evaluate(time)[1]!)).toBeLessThan(0.01);
      for (const time of [4.1, 5]) expect(Math.abs(sample.evaluate(time)[1]!)).toBeGreaterThan(0.99);
    }
  });
  it("rejects internal root reversals and conflicting signed metadata", () => {
    const guitar = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🪑️objects/used-steel-string-acoustic-guitar/🔣️.json"), "utf8")) as { asset: Asset }).asset;
    const carry = guitar.clips.find((entry) => entry.id === "carry")!;
    expect(motionCompatibility(guitar, carry, "backward")).toBe("unknown");
    const conflicting = { ...clip, inPlaceVelocity: { forwardMS: -2, leftMS: 0 }, advanceM: 1 };
    expect(motionCompatibility(car, conflicting, "backward")).toBe("unknown");
  });
  it("keeps backward facing and route position during a hold", () => {
    const held = { ...actor, holdS: 2.8, holdRouteS: 2.8 };
    const first = routePlayback(subject, held, 2.8, 10), later = routePlayback(subject, held, 4, 10);
    expect(later.position).toEqual(first.position);
    expect(later.heading).toBeCloseTo(180);
  });
});
