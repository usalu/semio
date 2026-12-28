import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import type { Asset } from "@teaching/staffage";
import schema from "../../../../🧬️schema/🚶️route/🔣️.json";
import { INITIAL_STATE, sanitize, STORAGE_VERSION, TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { nextPhaseFraction, phaseFractionAt, routeClips, routeQuery } from "../../🔨️modules/🧪️playground/🎞️timeline/🟦️.ts";

import { tabulate } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { composePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🧩️compose/🟦️.ts";
import { sampleChannel, timedOf } from "../../🔨️modules/🧪️playground/🧊️model/🎞️retime/🟦️.ts";

const asset = { presentation: { defaultClip: "walk" }, poses: [], clips: [{ id: "walk", durationS: 1, advanceM: 2 }, { id: "run", durationS: 1, advanceM: 4 }] } as unknown as Asset;
const actor = { ...TRACK_DEFAULTS, id: "one", asset: "walker", xM: 0, zM: 0, yawDeg: 0, pick: { kind: "clip" as const, clip: "walk" }, offsetS: 0, mirrored: false, path: [{ xM: 6, zM: 0 }], durationS: 8, autoTiming: true, speedMS: 2, phases: [{ at: 0.5, clip: "run" }] };

describe("route clip phases", () => {
  it("adds distinct phase boundaries and refuses collisions when repositioning", () => {
    expect(nextPhaseFraction([])).toBe(0.5);
    expect(nextPhaseFraction([{ at: 0.5, clip: "run" }])).toBe(0.25);
    const phases = [{ at: 0.5, clip: "run" }, { at: 0.25, clip: "walk" }];
    expect(phaseFractionAt(phases, 1, 0.5)).toBeNull();
    expect(phaseFractionAt(phases, 1, 0.75)).toBe(0.75);
    const changed = { ...actor, phases: [phases[0]!, { ...phases[1]!, at: 0.75 }] };
    expect(routeClips(asset, changed, changed.pick, 10).map((part) => part.pick)).toEqual([changed.pick, { kind: "clip", clip: "run" }, { kind: "clip", clip: "walk" }]);
    expect(routeQuery(asset, changed, changed.pick, 2.5, 10)).toMatchObject({ kind: "clip", clip: "walk" });
  });
  it("times clips by distance and respects the manual duration", () => {
    const windows = routeClips(asset, actor, actor.pick, 10);
    expect(windows.map(({ startS, endS, speed }) => [startS, endS, speed])).toEqual([[0, 1.5, 1], [1.5, 3, 0.5]]);
    expect(routeQuery(asset, actor, actor.pick, 2.5, 10)).toEqual({ kind: "clip", clip: "run", timeS: 0.5 });
    expect(routeClips(asset, { ...actor, autoTiming: false }, actor.pick, 10).map(({ endS }) => endS)).toEqual([4, 8]);
  });
  it("keys both clips into the 3D timeline", () => {
    const animation = (id: string, value: number) => tabulate({ id, title: { en: id, de: id }, durationS: 1, loop: true, events: [] }, [{ target: { node: "body", path: "translation" }, interpolation: "linear", times: [0, 1], values: [value, 0, 0, value, 0, 0] }]);
    const document = { version: "semio.model/v1" as const, id: "body", title: { en: "Body", de: "Körper" }, nodes: [{ id: "body", parent: null, translation: [0, 0, 0] as const, rotation: [0, 0, 0, 1] as const, scale: [1, 1, 1] as const }], solids: [], meshes: [], skins: [], materials: [], variants: [], poses: [], animations: [animation("walk", 1), animation("run", 2)] };
    const reordered = { ...actor, phases: [{ at: 0.75, clip: "walk" }, { at: 0.5, clip: "run" }] };
    const segments = routeClips(asset, reordered, reordered.pick, 10).map((entry) => ({ animation: entry.pick!.kind === "clip" ? entry.pick!.clip : "walk", window: { ...entry, offsetS: 0, loop: true, holdS: null, clipS: 1 } }));
    const scene = composePlayground([{ id: "one", document, xM: 0, zM: 0, yawDeg: 0, animation: "walk", pose: null, window: segments[0]!.window, plantNode: null, segments }], { id: "scene", timelineS: 3, floor: null });
    const track = scene.animations[0]!.tracks.find((item) => "node" in item.target && item.target.node === "p0-body" && item.target.path === "translation")!;
    expect(sampleChannel(timedOf(scene.animations[0]!, track), 1)[0]).toBe(1);
    expect(sampleChannel(timedOf(scene.animations[0]!, track), 2)[0]).toBe(2);
    expect(sampleChannel(timedOf(scene.animations[0]!, track), 2.5)[0]).toBe(1);
    expect(routeQuery(asset, reordered, reordered.pick, 2.5, 10)).toMatchObject({ kind: "clip", clip: "walk" });
  });
  it("validates and round trips the speed, opt-out and phases", () => {
    const state = { ...INITIAL_STATE, playground: { ...INITIAL_STATE.playground, placements: [actor] } };
    const saved = sanitize({ version: STORAGE_VERSION, state }, ["dark-line"]).playground.placements[0]!;
    const shared = playgroundFromParams(playgroundToParams(state.playground))!.placements[0]!;
    const validate = new Ajv().compile(schema);
    for (const result of [saved, shared]) {
      expect(validate(result)).toBe(true);
      expect(result.phases).toEqual(actor.phases);
      expect(result.speedMS).toBe(2);
      expect(result.autoTiming).toBe(true);
    }
  });
});
