/** 🚗 Authored motion defaults agree with clip travel and an independent keyframe interpolator.
 * @see ./🥒️.feature */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { NumberKeyframeTrack } from "three";
import { describe, expect, it } from "vitest";
import { sampleClip, type Asset, type Clip } from "@teaching/staffage";
import { naturalSpeedMS, locomotionClip, routeClips } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";

const asset = (folder: string, id: string): Asset => JSON.parse(readFileSync(resolve(import.meta.dirname, `../../../../🗂️catalog/${folder}/${id}/🔣️.json`), "utf8")).asset as Asset;
const clip = (asset: Asset, id: string): Clip => asset.clips.find((candidate) => candidate.id === id)!;
const car = asset("🚜️vehicles", "city-car");
const bus = asset("🚜️vehicles", "city-bus");
const walker = asset("👤️humans", "walking-commuter");
const cyclist = asset("👤️humans", "cyclist");

describe("authored locomotion", () => {
  it("uses authored walking and cycling advancement and selects their moving clips", () => {
    const walk = clip(walker, "walk-cycle"), pedal = clip(cyclist, "pedal-cycle");
    expect(naturalSpeedMS(walker, walk)).toBeCloseTo(walk.advanceM! / walk.durationS, 8);
    expect(naturalSpeedMS(cyclist, pedal)).toBeCloseTo(pedal.inPlaceVelocity!.forwardMS, 8);
    expect(locomotionClip(walker)?.id).toBe("walk-cycle");
    expect(locomotionClip(cyclist)?.id).toBe("pedal-cycle");
    expect(locomotionClip(walker, { kind: "clip", clip: "idle-breathing" })?.id).toBe("idle-breathing");
    expect(locomotionClip(walker, { kind: "pose", pose: walker.presentation.defaultPose })).toBeUndefined();
  });

  it("uses mean authored root displacement for the car and bus", () => {
    for (const [subject, id] of [[car, "drive-by"], [bus, "depart"]] as const) {
      const motion = clip(subject, id);
      const start = sampleClip(subject, motion, 0).root.x;
      const end = sampleClip(subject, motion, motion.durationS).root.x;
      const track = new NumberKeyframeTrack(".position[x]", [0, motion.durationS], [start, end]);
      const interpolator = (track as unknown as { createInterpolant(): { evaluate(timeS: number): ArrayLike<number> } }).createInterpolant();
      const independent = Math.abs(interpolator.evaluate(motion.durationS)[0]! - interpolator.evaluate(0)[0]!) / motion.durationS;
      expect(naturalSpeedMS(subject, motion)).toBeCloseTo(independent, 6);
    }
    expect(naturalSpeedMS(car, clip(car, "drive-by"))).toBeCloseTo(5, 6);
    expect(locomotionClip(car)?.id).toBe("drive-by");
    expect(locomotionClip(bus)?.id).toBe("depart");
    expect(locomotionClip(car, { kind: "clip", clip: "park-and-open-hatch" })?.id).toBe("park-and-open-hatch");
    const track = { startS: 0, durationS: null, speed: 1, loop: true, holdS: null, offsetS: 0, xM: 0, zM: 0, path: [{ xM: 10, zM: 0 }], autoTiming: true, speedMS: 5 };
    expect(routeClips(car, track, { kind: "clip", clip: "drive-by" }, 10)[0]!.speed).toBeCloseTo(1);
    expect(routeClips(car, { ...track, speedMS: 10 }, { kind: "clip", clip: "drive-by" }, 10)[0]!.speed).toBeCloseTo(2);
  });

  it("does not infer sustained travel from an oscillating loop or incomplete keys", () => {
    const drive = clip(car, "drive-by");
    expect(naturalSpeedMS(car, { ...drive, loop: true })).toBe(1.4);
    expect(naturalSpeedMS(car, { ...drive, keys: drive.keys.slice(1) })).toBe(1.4);
    expect(naturalSpeedMS(car, { ...drive, durationS: 0 })).toBe(1.4);
    expect(naturalSpeedMS(car, { ...drive, inPlaceVelocity: { forwardMS: 3, leftMS: 4 }, advanceM: 48 })).toBe(5);
    expect(naturalSpeedMS(car, { ...drive, inPlaceVelocity: { forwardMS: 0, leftMS: 0 }, advanceM: 48 })).toBe(1.4);
  });
});
