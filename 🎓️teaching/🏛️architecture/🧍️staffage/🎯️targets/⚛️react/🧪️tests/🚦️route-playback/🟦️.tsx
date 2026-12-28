/** 🚦️ Route playback tracks authored root movement while manual timing stays independent.
 * @see ./🥒️.feature */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { QuaternionKeyframeTrack, VectorKeyframeTrack } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { evaluate, sampleClip, type Asset } from "@teaching/staffage";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { placementPlaybackPatch, routeClips, routePlayback, routePlaybackTimes } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { preparePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🏭️prepare/🟦️.ts";
import { composePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🧩️compose/🟦️.ts";
import { timedOf } from "../../🔨️modules/🧪️playground/🧊️model/🎞️retime/🟦️.ts";
import { encodePlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";
import { exportComposition } from "../../🔨️modules/🧪️playground/📤️export/🟦️.ts";
import { depictionOptions, figureFrame } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { drawFigure } from "../../🔨️modules/🧮️pipeline/🏁️drawing/🟦️.ts";
import { MARGIN_MM } from "../../🔨️modules/🧪️playground/🧱️compose/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { INITIAL_STATE } from "../../🔨️modules/💾️persistence/🟦️.ts";

const car = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-car/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const bus = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-bus/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const cyclist = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/👤️humans/cyclist/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const clip = car.clips.find((candidate) => candidate.id === "drive-by")!;
const placement: Placement = { ...TRACK_DEFAULTS, id: "car", asset: car.id, xM: 0, zM: 0, yawDeg: 0, pick: { kind: "clip", clip: clip.id }, offsetS: 0, mirrored: false, path: [{ xM: 24, zM: 0 }], autoTiming: true, speedMS: 5, loop: false };

describe("authored route playback", () => {
  it("matches the authored root position and clip time across idle, acceleration and cruise", () => {
    const first = sampleClip(car, clip, 0);
    const origin = first.root.x;
    for (const time of [0, 0.4, 0.8, 1.8, 2.8, 3.8, 4.8]) {
      const sample = routePlayback(car, placement, time, 4.8);
      expect(sample.distanceM).toBeCloseTo(sampleClip(car, clip, time).root.x - origin, 3);
      expect(sample.position.xM).toBeCloseTo(sample.distanceM, 3);
      expect(sample.query).toMatchObject({ kind: "clip", clip: clip.id, timeS: time });
      const current = sampleClip(car, clip, time);
      const wheelTravel = -(current.offsets["wheel-f"]!.angleDeg - first.offsets["wheel-f"]!.angleDeg) * Math.PI / 180 * 0.3;
      expect(sample.distanceM).toBeCloseTo(wheelTravel, 3);
    }
    expect(routePlayback(car, placement, 8, 8).position.xM).toBeCloseTo(24, 5);
  });

  it("follows the Cyclist's keyed braking root joint, including between keys", async () => {
    const brake = cyclist.clips.find(({ id }) => id === "brake-and-stop")!;
    const rootAt = (timeS: number) => evaluate(cyclist, { kind: "clip", clip: brake.id, timeS }).bones[cyclist.rig.root]!.origin.x;
    const origin = rootAt(0);
    const length = rootAt(brake.durationS) - origin;
    const braking: Placement = { ...placement, asset: cyclist.id, pick: { kind: "clip", clip: brake.id }, path: [{ xM: length, zM: 0 }], speedMS: length / brake.durationS };
    expect(routeClips(cyclist, braking, braking.pick, 3).map(({ timing }) => timing)).toEqual(["authored"]);
    const times = routePlaybackTimes(cyclist, braking, 3);
    const samples = times.flatMap((timeS) => [0, 0, routePlayback(cyclist, braking, timeS, 3).distanceM]);
    const track = new VectorKeyframeTrack(".position", [...times], samples) as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } };
    const external = track.createInterpolant();
    for (const timeS of [0, 0.075, 0.25, 0.63, 0.98, 1.4, 1.6]) {
      const expected = rootAt(timeS) - origin;
      expect(routePlayback(cyclist, braking, timeS, 3).distanceM).toBeCloseTo(expected, 5);
      expect(external.evaluate(timeS)[2]).toBeCloseTo(expected, 2);
    }
    const scene = await preparePlayground({ placements: [braking], assets: new Map([[cyclist.id, cyclist]]), scale: 100, view: "light-solid", style: "realistic", language: "en", timelineS: 3 });
    const animation = scene.animations[0]!;
    const plant = animation.tracks.find((entry) => "node" in entry.target && entry.target.node === `p0-${cyclist.rig.root}` && entry.target.path === "translation")!;
    expect(plant).toBeDefined();
    const local = timedOf(animation, plant);
    for (let index = 2; index < local.values.length; index += 3) expect(local.values[index]).toBeCloseTo(0, 5);
    const encoded = encodePlaygroundModel(scene, "glb", { report: () => undefined });
    const gltf = await new GLTFLoader().parseAsync(Uint8Array.from(encoded).buffer, "");
    const position = gltf.animations[0]!.tracks.find((entry) => entry.name.includes("slot-0") && entry.name.endsWith(".position"))!;
    const decoded = (position as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
    for (const timeS of [0.25, 0.63, 0.98, 1.4]) expect(decoded.evaluate(timeS)[2]).toBeCloseTo(rootAt(timeS) - origin, 2);
    const manual = { ...braking, autoTiming: false, durationS: 1.6 };
    expect(routePlayback(cyclist, manual, 0.4, 3).distanceM).toBeCloseTo(length / 4, 5);
  });

  it("keeps the bus at its stop before following its authored departure", () => {
    const depart = bus.clips.find((candidate) => candidate.id === "depart")!;
    const route = { ...placement, asset: bus.id, pick: { kind: "clip" as const, clip: depart.id }, path: [{ xM: 16, zM: 0 }], speedMS: 16 / 11 };
    const origin = sampleClip(bus, depart, 0).root.x;
    for (const time of [0, 2, 4, 5, 6, 8, 9, 10, 11]) expect(routePlayback(bus, route, time, 11).distanceM).toBeCloseTo(sampleClip(bus, depart, time).root.x - origin, 3);
  });

  it("retains manual linear route timing", () => {
    const sample = routePlayback(car, { ...placement, autoTiming: false, durationS: 4.8 }, 0.4, 4.8);
    expect(sample.position.xM).toBeCloseTo(2, 5);
  });

  it("scales constant-speed automatic travel and leaves manual duration unchanged", () => {
    const linear = { ...placement, pick: { kind: "pose" as const, pose: car.presentation.defaultPose }, speed: 2 };
    expect(routePlayback(car, linear, 1, 10).durationS).toBeCloseTo(2.4);
    expect(routePlayback(car, { ...linear, autoTiming: false, durationS: 4.8 }, 1, 10).durationS).toBeCloseTo(4.8);
  });

  it("keeps position continuous at a path-fraction clip boundary", () => {
    const subject = { ...car, clips: [...car.clips, { ...clip, id: "second-drive" }] };
    const phased = { ...placement, phases: [{ at: 0.5, clip: "second-drive" }] };
    const end = routePlayback(subject, phased, 100, 100);
    expect(end.position.xM).toBeCloseTo(24, 4);
    let low = 0, high = end.durationS;
    for (let n = 0; n < 40; n++) { const mid = (low + high) / 2; if (routePlayback(subject, phased, mid, 100).distanceM < 12) low = mid; else high = mid; }
    const before = routePlayback(subject, phased, low - 1e-5, 100), after = routePlayback(subject, phased, high + 1e-5, 100);
    expect(after.distanceM - before.distanceM).toBeLessThan(0.001);
    expect(after.query).toMatchObject({ kind: "clip", clip: "second-drive" });
  });

  it("preserves authored travel beside a phase without a travel profile", () => {
    const stationary = { ...clip, id: "stationary", keys: clip.keys.map((key) => ({ ...key, pose: clip.keys[0]!.pose })) };
    const subject = { ...car, clips: [...car.clips, stationary] };
    const phased = { ...placement, phases: [{ at: 0.5, clip: stationary.id }] };
    const windows = routeClips(subject, phased, phased.pick, 10);
    expect(windows.map(({ timing }) => timing)).toEqual(["authored", "fallback"]);
    const boundary = windows[1]!.startS;
    expect(routePlayback(subject, phased, 0.4, 10).distanceM).toBeCloseTo(0, 5);
    expect(sampleClip(car, clip, boundary).root.x - sampleClip(car, clip, 0).root.x).toBeCloseTo(12, 4);
    const before = routePlayback(subject, phased, boundary - 1e-5, 10);
    const after = routePlayback(subject, phased, boundary + 1e-5, 10);
    expect(after.distanceM - before.distanceM).toBeLessThan(0.001);
    expect(after.query).toMatchObject({ kind: "clip", clip: stationary.id });
    expect(routePlayback(subject, phased, boundary + 1, 10).distanceM).toBeCloseTo(17, 4);
    const times = routePlaybackTimes(subject, phased, 10);
    const values = times.flatMap((time) => { const { position } = routePlayback(subject, phased, time, 10); return [position.zM, 0, position.xM]; });
    const track = new VectorKeyframeTrack(".position", [...times], values);
    const sample = (track as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
    for (const time of [0.4, 1.8, boundary, boundary + 1, 9]) expect(sample.evaluate(time)[2]).toBeCloseTo(routePlayback(subject, phased, time, 10).distanceM, 2);
  });

  it("plays the parked tailgate action after reaching the final waypoint", () => {
    const park = car.clips.find((candidate) => candidate.id === "park-and-open-hatch")!;
    const phased = { ...placement, path: [{ xM: 18, zM: 0 }], phases: [{ at: 2 / 3, clip: park.id }] };
    const [drive, parking] = routeClips(car, phased, phased.pick, 10);
    expect(drive?.timing).toBe("authored");
    const stop = parking!.startS + 4 / parking!.speed;
    const hatchOpen = parking!.startS + 6.5 / parking!.speed;
    expect(routePlayback(car, phased, stop, 10).distanceM).toBeCloseTo(18);
    const reading = routePlayback(car, phased, hatchOpen, 10);
    expect(reading.distanceM).toBeCloseTo(18);
    expect(reading.query).toMatchObject({ kind: "clip", clip: park.id, timeS: expect.closeTo(6.5, 5) });
    expect(parking!.endS).toBeCloseTo(parking!.startS + park.durationS / parking!.speed, 5);
  });

  it("holds position when a clip is held", () => {
    const held = { ...placement, holdS: 1.8 };
    expect(routePlayback(car, held, 2, 20).distanceM).toBeCloseTo(routePlayback(car, held, 8, 20).distanceM, 5);
  });

  it("pauses and resumes in a later phase and round-trips the held route time", () => {
    const subject = { ...car, clips: [...car.clips, { ...clip, id: "second-drive" }] };
    const phased: Placement = { ...placement, phases: [{ at: 0.5, clip: "second-drive" }] };
    const boundary = routeClips(subject, phased, phased.pick, 100)[1]!.startS;
    const time = boundary + 1.8;
    const before = routePlayback(subject, phased, time, 100);
    const held = { ...phased, ...placementPlaybackPatch(subject, phased, time, 100) };
    for (const later of [0, time, time + 20]) {
      const sample = routePlayback(subject, held, later, 100);
      expect(sample.distanceM).toBeCloseTo(before.distanceM, 5);
      expect(sample.query).toEqual(before.query);
    }
    expect(placementPlaybackPatch(subject, held, time, 100)).toEqual({ holdS: null, holdRouteS: undefined });
    const scene = { ...INITIAL_STATE.playground, placements: [held] };
    const restored = playgroundFromParams(playgroundToParams(scene))!;
    expect(restored.placements[0]!.holdRouteS).toBeCloseTo(time, 3);
    expect(restored.placements[0]!.holdS).toBeCloseTo(held.holdS!, 3);
  });

  it("keeps accumulated distance when a non-looping authored clip repeats and pauses", () => {
    const repeated = { ...placement, path: [{ xM: 48, zM: 0 }], loop: true };
    const time = clip.durationS + 1.8;
    const before = routePlayback(car, repeated, time, 20);
    const held = { ...repeated, ...placementPlaybackPatch(car, repeated, time, 20) };
    expect(before.distanceM).toBeGreaterThan(24);
    expect(routePlayback(car, held, 19, 20).distanceM).toBeCloseTo(before.distanceM, 5);
    expect(routePlayback(car, held, 19, 20).query).toEqual(before.query);
  });

  it("keeps a manually timed phase selected while route position stays linear", () => {
    const phased: Placement = { ...placement, autoTiming: false, durationS: 4.8, phases: [{ at: 0.5, clip: "park-and-open-hatch" }] };
    const before = routePlayback(car, phased, 3, 10);
    const held = { ...phased, ...placementPlaybackPatch(car, phased, 3, 10) };
    const after = routePlayback(car, held, 4, 10);
    expect(after.query).toEqual(before.query);
    expect(after.position.xM).toBeGreaterThan(before.position.xM);
  });

  it("bakes the same nonuniform route into 3D and decoded GLB/FBX within a millimetre", async () => {
    const document = { version: "semio.model/v1" as const, id: "empty", title: { en: "Empty", de: "Leer" }, nodes: [], solids: [], meshes: [], skins: [], materials: [], variants: [], poses: [], animations: [] };
    const duration = 4.8;
    const routeSample = { times: routePlaybackTimes(car, placement, duration), at: (time: number) => routePlayback(car, placement, time, duration) };
    const scene = composePlayground([{ id: "car", document, xM: 0, zM: 0, yawDeg: 0, animation: null, pose: null, window: null, plantNode: null, route: placement, routeSample }], { id: "scene", timelineS: duration, floor: null });
    const animation = scene.animations[0]!;
    const channel = timedOf(animation, animation.tracks.find((track) => "node" in track.target && track.target.node === "slot-0" && track.target.path === "translation")!);
    const track = new VectorKeyframeTrack(".position", [...channel.times], [...channel.values]);
    const interpolator = (track as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
    for (let time = 0; time <= duration; time += 0.037) expect(Math.abs(interpolator.evaluate(time)[2]! - routePlayback(car, placement, time, duration).position.xM)).toBeLessThan(0.0011);
    const bytes = (format: "glb" | "fbx"): ArrayBuffer => { const data = encodePlaygroundModel(scene, format, { report: () => undefined }); return data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer; };
    const gltf = await new GLTFLoader().parseAsync(bytes("glb"), "");
    const fbx = new FBXLoader().parse(bytes("fbx"), "");
    for (const animation of [gltf.animations[0]!, fbx.animations[0]!]) {
      const position = animation.tracks.find((entry) => entry.name.includes("slot-0") && entry.name.endsWith(".position"))!;
      expect(position).toBeDefined();
      const decoded = (position as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      for (const time of [0.4, 0.8, 1.8, 2.8, 3.8, 4.7]) expect(Math.abs(decoded.evaluate(time)[2]! - routePlayback(car, placement, time, duration).position.xM)).toBeLessThan(0.002);
    }
  });

  it("anchors the SVG figure at the route position without applying authored root travel twice", async () => {
    const timeS = 1.8;
    const playback = routePlayback(car, placement, timeS, 4.8);
    const { state, scene } = figureFrame(car, playback.query, { view: "dark-line", style: "realistic", viewpoint: "elevation", scale: { denominator: 100 }, language: "en", transparent: true, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } });
    const svg = await exportComposition({ placements: [placement], assets: new Map([[car.id, car]]), scale: 100, view: "dark-line", viewpoint: "elevation", background: "paper", lengthM: 24, depthM: 8, language: "en", timeS, timelineS: 4.8, title: "Route" });
    const nested = new DOMParser().parseFromString(svg, "image/svg+xml").querySelector("g[id='placement-car'] > svg")!;
    const anchor = Number(nested.getAttribute("x")) + scene.metadata.origin.xMm + (state.bones[car.rig.root]?.origin.x ?? 0) * scene.metadata.mmPerMetre;
    expect(anchor).toBeCloseTo(MARGIN_MM + playback.position.xM * scene.metadata.mmPerMetre, 2);
  });

  it("does not shift the live or exported front view sideways during forward travel", async () => {
    const timeS = 1.8;
    const { query } = routePlayback(car, placement, timeS, 4.8);
    const drawing = drawFigure(car, depictionOptions({ view: "dark-line", style: "realistic", viewpoint: "front", scale: { denominator: 100 }, language: "en", transparent: true, annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } }), query);
    const svg = await exportComposition({ placements: [placement], assets: new Map([[car.id, car]]), scale: 100, view: "dark-line", viewpoint: "front", background: "paper", lengthM: 24, depthM: 8, language: "en", timeS, timelineS: 4.8, title: "Route" });
    const nested = new DOMParser().parseFromString(svg, "image/svg+xml").querySelector("g[id='placement-car'] > svg")!;
    const anchor = Number(nested.getAttribute("x")) + drawing.origin.xMm;
    expect(drawing.rootM).toBe(0);
    expect(anchor).toBeCloseTo(MARGIN_MM + 4 * drawing.mmPerMetre, 2);
  });

  it("keeps baked curved-route heading close to live playback", () => {
    const route = { ...placement, path: [{ xM: 6, zM: 0 }, { xM: 6, zM: 6 }, { xM: 12, zM: 6 }] };
    const duration = routePlayback(car, route, 0, 20).durationS;
    const samples = routePlaybackTimes(car, route, duration);
    const values = samples.flatMap((time) => { const half = routePlayback(car, route, time, duration).heading * Math.PI / 360; return [0, Math.sin(half), 0, Math.cos(half)]; });
    const track = new QuaternionKeyframeTrack(".quaternion", [...samples], values);
    const interpolator = (track as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
    for (let time = 0; time <= duration; time += 0.013) {
      const q = interpolator.evaluate(time);
      const yaw = 2 * Math.atan2(q[1]!, q[3]!) * 180 / Math.PI;
      const expected = routePlayback(car, route, time, duration).heading;
      expect(Math.abs(((yaw - expected + 540) % 360) - 180)).toBeLessThan(1);
    }
  });

  it("keeps a stepped root still until the exact key boundary in the baked route", async () => {
    const stepped = { ...clip, keys: clip.keys.map((key, index) => index === 1 ? { ...key, ease: "step" as const } : key) };
    const subject = { ...car, clips: car.clips.map((candidate) => candidate.id === stepped.id ? stepped : candidate) };
    const samples = routePlaybackTimes(subject, placement, 4.8);
    const values = samples.flatMap((time) => { const point = routePlayback(subject, placement, time, 4.8).position; return [point.zM, 0, point.xM]; });
    const track = new VectorKeyframeTrack(".position", [...samples], values);
    const interpolator = (track as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
    for (const time of [2.79, 2.799, 2.79999, 2.8, 2.801]) expect(Math.abs(interpolator.evaluate(time)[2]! - routePlayback(subject, placement, time, 4.8).position.xM)).toBeLessThan(0.002);
    expect(samples.every((time, index) => index === 0 || Math.fround(time) > Math.fround(samples[index - 1]!))).toBe(true);
  });

  it("bakes only the visible cycles even with a very large clip offset", () => {
    const offset = { ...placement, path: [{ xM: 1, zM: 0 }], offsetS: 1e99, loop: true };
    const times = routePlaybackTimes(car, offset, 2);
    expect(times.length).toBeLessThan(500);
    expect(times[0]).toBe(0);
    expect(times.at(-1)).toBe(2);
  });
});
