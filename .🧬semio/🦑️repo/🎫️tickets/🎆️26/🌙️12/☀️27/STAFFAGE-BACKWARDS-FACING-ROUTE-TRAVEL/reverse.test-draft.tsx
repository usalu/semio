/** ↩️ Ordered path progress and signed reverse wheel travel agree. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { sampleClip, type Asset } from "@teaching/staffage";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { routePlayback } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { INITIAL_STATE } from "../../🔨️modules/💾️persistence/🟦️.ts";

const car = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🚜️vehicles/city-car/🔣️.json"), "utf8")) as { asset: Asset }).asset;
const clip = car.clips.find((entry) => entry.id === "drive-by")!;
const subject: Asset = { ...car, poses: car.poses.map((pose) => ({ ...pose, ...(pose.root === undefined ? {} : { root: { ...pose.root, x: -pose.root.x } }), bones: Object.fromEntries(Object.entries(pose.bones).map(([id, bone]) => [id, id.startsWith("wheel-") ? { ...bone, angleDeg: -(bone.angleDeg ?? 0) } : bone])) })) };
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
});
