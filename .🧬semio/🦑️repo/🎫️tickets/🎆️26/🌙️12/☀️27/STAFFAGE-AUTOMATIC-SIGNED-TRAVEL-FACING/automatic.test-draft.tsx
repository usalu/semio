/** 🧭️ Automatic direction follows only unambiguous signed locomotion. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import type { Asset } from "@teaching/staffage";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { motionCompatibility, routePlayback } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { INITIAL_STATE } from "../../🔨️modules/💾️persistence/🟦️.ts";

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
});
