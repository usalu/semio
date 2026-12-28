import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import routeSchema from "../../../../🧬️schema/🚶️route/🔣️.json";
import { effectiveRouteDuration, headingAt, positionAt, routeLength, routeVertices } from "../../🔨️modules/🧪️playground/🚶️movement/🟦️.ts";
import { CurvePath, CubicBezierCurve3, Vector3 } from "three";
import { INITIAL_STATE, sanitize, STORAGE_VERSION, TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { composePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🧩️compose/🟦️.ts";
import { sampleChannel, timedOf } from "../../🔨️modules/🧪️playground/🧊️model/🎞️retime/🟦️.ts";

describe("movement", () => {
  const placement = { xM: 0, zM: 0, path: [{ xM: 3, zM: 0 }, { xM: 3, zM: 4 }], startS: 2, durationS: 14 };
  it("keeps the curve inside authored coordinate bounds and reuses geometry", () => {
    const vertices = routeVertices(placement);
    expect(vertices.every(({ point }) => point.xM >= 0 && point.xM <= 3 && point.zM >= 0 && point.zM <= 4)).toBe(true);
    expect(routeVertices(placement)).toBe(vertices);
  });
  it("travels by distance and holds at the window ends", () => {
    expect(positionAt(placement, 0, 20)).toEqual({ xM: 0, zM: 0 });
    expect(positionAt(placement, 9, 20).zM).toBeGreaterThan(0);
    expect(positionAt(placement, 20, 20)).toEqual({ xM: 3, zM: 4 });
  });
  it("handles coincident points and zero length routes", () => {
    expect(positionAt({ ...placement, path: [{ xM: 0, zM: 0 }] }, 9, 20)).toEqual({ xM: 0, zM: 0 });
  });
  it("faces along each segment, including at the final point", () => {
    expect(headingAt(placement, 3, 20)).toBeLessThan(45);
    expect(headingAt(placement, 9, 20)).toBeGreaterThan(45);
    expect(headingAt(placement, 20, 20)).toBeCloseTo(90, 0);
  });
  it("derives automatic duration from curve length and speed", () => {
    const route = { ...placement, autoTiming: true, speedMS: 2 };
    const duration = effectiveRouteDuration(route, 20);
    expect(duration).toBeCloseTo(routeLength(route) / 2);
    expect(positionAt(route, route.startS + duration, 20)).toEqual({ xM: 3, zM: 4 });
    expect(effectiveRouteDuration({ ...route, speedMS: 0 }, 20)).toBe(14);
    expect(effectiveRouteDuration({ ...placement, autoTiming: true }, 20)).toBeCloseTo(routeLength(placement) / 1.4);
  });
  it("agrees with Three.js distance-based smooth curve sampling", () => {
    const route = { ...placement, path: [{ xM: 3, zM: 2 }, { xM: 4, zM: 5 }] };
    const curve = new CurvePath<Vector3>();
    const first = new CubicBezierCurve3(new Vector3(0, 0, 0), new Vector3(1, 2 / 3, 0), new Vector3(2.5, 1.2, 0), new Vector3(3, 2, 0));
    const second = new CubicBezierCurve3(new Vector3(3, 2, 0), new Vector3(3.5, 2.8, 0), new Vector3(11 / 3, 4, 0), new Vector3(4, 5, 0));
    first.arcLengthDivisions = second.arcLengthDivisions = 2048;
    curve.add(first); curve.add(second);
    expect(routeLength(route)).toBeCloseTo(curve.getLength(), 2);
    for (const fraction of [0, 0.1, 0.5, 0.9, 1]) {
      const expected = curve.getPoint(fraction)!;
      const actual = positionAt(route, 2 + fraction * 14, 20);
      expect(actual.xM).toBeCloseTo(expected.x, 2);
      expect(actual.zM).toBeCloseTo(expected.y, 2);
    }
  });
  it("preserves routes in storage and share links", () => {
    const valid = new Ajv().compile(routeSchema);
    const actor = { ...TRACK_DEFAULTS, id: "one", asset: "walker", xM: 0, zM: 0, yawDeg: 0, pick: null, offsetS: 0, mirrored: false, path: placement.path };
    const state = { ...INITIAL_STATE, playground: { ...INITIAL_STATE.playground, placements: [actor] } };
    const saved = sanitize({ version: STORAGE_VERSION, state }, ["dark-line"]).playground.placements[0];
    const shared = playgroundFromParams(playgroundToParams(state.playground))?.placements[0];
    expect(valid(saved) && valid(shared)).toBe(true);
    expect(saved?.path).toEqual(placement.path);
    expect(shared?.path).toEqual(placement.path);
    expect(valid({ ...actor, path: [{ xM: "3", zM: 4 }] })).toBe(false);
  });
  it("keys the same route into the 3D timeline", () => {
    const document = { version: "semio.model/v1" as const, id: "empty", title: { en: "Empty", de: "Leer" }, nodes: [], solids: [], meshes: [], skins: [], materials: [], variants: [], poses: [], animations: [] };
    const scene = composePlayground([{ id: "one", document, xM: 0, zM: 0, yawDeg: 0, animation: null, pose: null, window: null, plantNode: null, route: placement }], { id: "scene", timelineS: 20, floor: null });
    const animation = scene.animations[0]!;
    const track = animation.tracks.find((entry) => "node" in entry.target && entry.target.node === "slot-0" && entry.target.path === "translation")!;
    const point = positionAt(placement, 9, 20);
    const sampled = sampleChannel(timedOf(animation, track), 9);
    expect(sampled[0]).toBeCloseTo(point.zM, 2);
    expect(sampled[2]).toBeCloseTo(point.xM, 2);
    const turn = animation.tracks.find((entry) => "node" in entry.target && entry.target.node === "slot-0" && entry.target.path === "rotation")!;
    expect(sampleChannel(timedOf(animation, turn), 9)[1]).toBeCloseTo(Math.sin(headingAt(placement, 9, 20) * Math.PI / 360), 2);
  });
});
