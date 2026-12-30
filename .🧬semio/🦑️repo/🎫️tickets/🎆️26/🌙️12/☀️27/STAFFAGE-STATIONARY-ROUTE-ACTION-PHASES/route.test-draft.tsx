/** ⏸️ Stationary actions preserve route distance and independent clip time. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { VectorKeyframeTrack } from "three";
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
    expect(routePlayback(bus, actor, 4, 20).query).toMatchObject({ kind: "clip", clip: "layover-shutdown", timeS: 1.5 });
    expect(routePlayback(bus, actor, 6.5, 20).query).toMatchObject({ kind: "clip", clip: "depart", timeS: 3.5 });
    const times = routePlaybackTimes(bus, actor, 20);
    const track = new VectorKeyframeTrack(".position", [...times], times.flatMap((time) => [routePlayback(bus, actor, time, 20).position.xM, 0, 0]));
    const sample = track.createInterpolant();
    for (const [time, distance] of [[1, 2], [4, 5], [6.5, 7]]) expect(sample.evaluate(time)[0]).toBeCloseTo(distance, 3);
  });
  it("uses authored duration and retains a held action in a shared address", () => {
    const authored = { ...actor, dwells: [{ at: 0.5, clip: "layover-shutdown", durationS: null }] };
    expect(routePlayback(bus, authored, 4, 20).durationS).toBeCloseTo(11);
    const paused = { ...authored, ...placementPlaybackPatch(bus, authored, 4, 20) };
    expect(routePlayback(bus, paused, 9, 20).query).toMatchObject({ kind: "clip", clip: "layover-shutdown", timeS: 1.5 });
    const restored = playgroundFromParams(playgroundToParams({ ...INITIAL_STATE.playground, placements: [paused] }));
    expect(restored.placements[0]?.dwells).toEqual(authored.dwells);
  });
});
