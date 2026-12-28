/** ⏸️ Stationary actions preserve route distance and independent clip time. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { VectorKeyframeTrack } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { preparePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🏭️prepare/🟦️.ts";
import { encodePlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";
import type { Asset } from "@teaching/staffage";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { placementPlaybackPatch, routePlayback, routePlaybackTimes } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { INITIAL_STATE } from "../../🔨️modules/💾️persistence/🟦️.ts";

const bus = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-bus/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const actor: Placement = { ...TRACK_DEFAULTS, id: "bus", asset: bus.id, xM: 0, zM: 0, yawDeg: 0, pick: { kind: "clip", clip: "depart" }, offsetS: 0, mirrored: false, loop: false, autoTiming: false, durationS: 5, speedMS: 2, path: [{ xM: 10, zM: 0 }], dwells: [{ at: 0.5, clip: "layover-shutdown", durationS: 3 }] };

describe("stationary route actions", () => {
  it("holds the anchor and plays the action before continuing unchanged travel", () => {
    for (const [time, distance] of [[0, 0], [1, 2], [2.5, 5], [4, 5], [5.49, 5], [6.5, 7], [8, 10]]) expect(routePlayback(bus, actor, time, 20).distanceM).toBeCloseTo(distance, 5);
    expect(routePlayback(bus, actor, 4, 20).query).toMatchObject({ kind: "clip", clip: "layover-shutdown", timeS: expect.closeTo(1.5, 5) });
    expect(routePlayback(bus, actor, 6.5, 20).query).toMatchObject({ kind: "clip", clip: "depart", timeS: 3.5 });
    const times = routePlaybackTimes(bus, actor, 20);
    const track = new VectorKeyframeTrack(".position", [...times], times.flatMap((time) => [routePlayback(bus, actor, time, 20).position.xM, 0, 0]));
    const sample = (track as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
    for (const [time, distance] of [[1, 2], [4, 5], [6.5, 7]]) expect(sample.evaluate(time)[0]).toBeCloseTo(distance, 3);
  });
  it("uses authored duration and retains a held action in a shared address", () => {
    const authored = { ...actor, dwells: [{ at: 0.5, clip: "layover-shutdown", durationS: null }] };
    expect(routePlayback(bus, authored, 4, 20).durationS).toBeCloseTo(11);
    const paused = { ...authored, ...placementPlaybackPatch(bus, authored, 4, 20) };
    expect(routePlayback(bus, paused, 9, 20).query).toMatchObject({ kind: "clip", clip: "layover-shutdown", timeS: expect.closeTo(1.5, 5) });
    const restored = playgroundFromParams(playgroundToParams({ ...INITIAL_STATE.playground, placements: [paused] }));
    expect(restored!.placements[0]?.dwells).toEqual(authored.dwells);
  });
  it("orders multiple actions at one anchor and holds the last pose when extended", () => {
    const subject = { ...actor, dwells: [{ at: 0.5, clip: "layover-shutdown", durationS: 2 }, { at: 0.5, clip: "depart", durationS: 14 }] };
    expect(routePlayback(bus, subject, 3, 30).query).toMatchObject({ clip: "layover-shutdown", timeS: expect.closeTo(0.5, 5) });
    const later = routePlayback(bus, subject, 17, 30);
    expect(later.distanceM).toBeCloseTo(5);
    expect(later.query).toMatchObject({ clip: "depart", timeS: 11 });
    expect(routePlayback(bus, subject, 21, 30).distanceM).toBeCloseTo(10);
  });
  it("supports waits at the first and final waypoint", () => {
    const subject = { ...actor, dwells: [{ at: 0, clip: "layover-shutdown", durationS: 2 }, { at: 1, clip: "layover-shutdown", durationS: 3 }] };
    expect(routePlayback(bus, subject, 1, 20).distanceM).toBeCloseTo(0);
    expect(routePlayback(bus, subject, 8, 20).distanceM).toBeCloseTo(10);
    expect(routePlayback(bus, subject, 8, 20).query).toMatchObject({ clip: "layover-shutdown", timeS: expect.closeTo(1, 5) });
    expect(routePlayback(bus, subject, 12, 20).distanceM).toBeCloseTo(10);
  });
  it("does not alter the underlying authored motion and clip time across a wait", () => {
    const moving: Placement = { ...actor, autoTiming: true, speedMS: 16 / 11, durationS: null, path: [{ xM: 16, zM: 0 }], dwells: [] };
    const waiting = { ...moving, dwells: [{ at: 0.5, clip: "layover-shutdown", durationS: 3 }] };
    const base = routePlayback(bus, moving, 10, 30);
    const after = routePlayback(bus, waiting, 13, 30);
    expect(after.distanceM).toBeCloseTo(base.distanceM, 4);
    expect(after.query).toEqual(base.query);
  });
  it("keeps the anchor fixed in independently decoded GLB and FBX", async () => {
    const scene = await preparePlayground({ placements: [actor], assets: new Map([[bus.id, bus]]), scale: 100, view: "light-solid", style: "realistic", language: "en", timelineS: 10 });
    const bytes = (format: "glb" | "fbx"): ArrayBuffer => { const data = encodePlaygroundModel(scene, format, { report: () => undefined }); return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer; };
    const gltf = await new GLTFLoader().parseAsync(bytes("glb"), "");
    const fbx = new FBXLoader().parse(bytes("fbx"), "");
    for (const animation of [gltf.animations[0]!, fbx.animations[0]!]) {
      const position = animation.tracks.find((entry) => entry.name.includes("slot-0") && entry.name.endsWith(".position"))!;
      expect(position).toBeDefined();
      const sample = (position as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      for (const time of [1, 3, 4, 5, 6.5, 8]) expect(sample.evaluate(time)[2]).toBeCloseTo(routePlayback(bus, actor, time, 10).position.xM, 2);
    }
  });
  it("exports the stationary car tailgate action without moving its anchor", async () => {
    const car = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-car/🔣️.json"), "utf8")) as { asset: Asset }).asset;
    const placed = { ...actor, id: "car", asset: car.id, pick: { kind: "clip" as const, clip: "drive-by" }, dwells: [{ at: 0.5, clip: "park-and-open-hatch", durationS: 9 }] };
    const scene = await preparePlayground({ placements: [placed], assets: new Map([[car.id, car]]), scale: 100, view: "light-solid", style: "realistic", language: "en", timelineS: 15 });
    const bytes = (format: "glb" | "fbx"): ArrayBuffer => { const data = encodePlaygroundModel(scene, format, { report: () => undefined }); return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer; };
    const gltf = await new GLTFLoader().parseAsync(bytes("glb"), "");
    const fbx = new FBXLoader().parse(bytes("fbx"), "");
    for (const animation of [gltf.animations[0]!, fbx.animations[0]!]) {
      const tracks = animation.tracks;
      const hatch = tracks.find((track) => track.name.includes("hatch") && track.name.endsWith(".quaternion"));
      expect(hatch, tracks.map((track) => track.name).join(", ")).toBeDefined();
      const sample = (hatch as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      const closed = Array.from(sample.evaluate(4)), opened = Array.from(sample.evaluate(9));
      expect(closed.reduce((sum, value, i) => sum + Math.abs(value - opened[i]!), 0)).toBeGreaterThan(0.1);
    }
    expect(routePlayback(car, placed, 4, 15).position.xM).toBeCloseTo(routePlayback(car, placed, 9, 15).position.xM, 5);
  });
  it("resumes the remaining stationary action after the scene clock advances", () => {
    const paused = { ...actor, ...placementPlaybackPatch(bus, actor, 4, 20) };
    const resumed = { ...paused, ...placementPlaybackPatch(bus, paused, 9, 20) };
    expect(routePlayback(bus, resumed, 9, 20).query).toMatchObject({ clip: "layover-shutdown", timeS: expect.closeTo(1.5, 5) });
    expect(routePlayback(bus, resumed, 10, 20).distanceM).toBeCloseTo(5, 5);
    expect(routePlayback(bus, resumed, 11, 20).distanceM).toBeCloseTo(6, 5);
  });
  it("plays a standalone action at a stationary placement without adding phantom travel", () => {
    const subject = { ...actor, path: [], autoTiming: false, durationS: 5, dwells: [{ at: 0, clip: "layover-shutdown", durationS: null }] };
    const reading = routePlayback(bus, subject, 3, 20);
    expect(reading.position.xM).toBe(0);
    expect(reading.durationS).toBe(6);
    expect(reading.query).toMatchObject({ clip: "layover-shutdown", timeS: 3 });
  });
  it("preserves close anchors and precise durations in shared addresses", () => {
    const dwells = [{ at: 0.9996, clip: "layover-shutdown", durationS: 0.0007 }, { at: 1, clip: "depart", durationS: null }];
    const scene = { ...INITIAL_STATE.playground, placements: [{ ...actor, phases: [{ at: 0.9996, clip: "depart" }], dwells }] };
    const restored = playgroundFromParams(playgroundToParams(scene))!.placements[0]!;
    expect(restored.dwells).toEqual(dwells);
    expect(restored.phases).toEqual([{ at: 0.9996, clip: "depart" }]);
  });
});
