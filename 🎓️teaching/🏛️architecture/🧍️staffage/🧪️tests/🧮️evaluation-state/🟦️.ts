/** 🧮️ Properties of the evaluated state: determinism, shape flattening, load conversion, scales, bounds and kinematics.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧮️evaluation-state/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { Plane, Vector3 } from "three";
import Ajv from "ajv";
import { modelScene } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { validateRendition } from "../../🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import type { Point } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { restFrames } from "../../🔨️modules/🦴️rig/🟦️.ts";
import type { Asset, AuthoredRepresentation } from "../../🧬️schema/🟦️.ts";
import { clipOf, evaluate, evaluateDrawing, poseOf } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = read("../../🧫️fixtures/🧮️evaluation-state/🔣️.json");
const asset = read("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset as Asset;
const at100 = { kind: "scale", scale: { denominator: 100 } } as const;
const drawing = (asset.representations["100"] as AuthoredRepresentation).geometry;

describe("🧮️ evaluation state", () => {
  it("keeps an opted-in planar ground mark on its authored plane while following horizontal travel", () => {
    const shape = { id: "shadow-test", bone: "pelvis", role: "ground", z: 0, filled: true, tone: 0.5, kind: "poly", closed: true, points: fixture.groundProjection.points as [number, number][], groundProjection: true } as const;
    const geometry = { elevation: [shape], front: [shape], plan: [shape] };
    const patched = { ...asset, representations: { ...asset.representations, "100": { ...asset.representations["100"], geometry } } } as Asset;
    const rest = restFrames(asset.rig).pelvis!.frame;
    for (const timeS of fixture.groundProjection.timesS) {
      const state = evaluate(patched, { kind: "clip", clip: "walk", timeS }, at100);
      const now = state.bones.pelvis!.frame.o;
      const delta = new Vector3(now.x - rest.o[0], 0, now.z - rest.o[2]);
      for (const [index, [x, y]] of fixture.groundProjection.points.entries()) {
        const elevation = new Vector3(...rest.o).addScaledVector(new Vector3(...rest.u), x).addScaledVector(new Vector3(...rest.v), y).add(delta);
        const expected = { elevation: [elevation.x, elevation.y], front: [x + delta.z, y], plan: [x + delta.x, y + delta.z] };
        for (const view of ["elevation", "front", "plan"] as const) {
          const actual = state.shapes[view][0]!.rings[0]![index]!;
          expect(actual.x).toBeCloseTo(expected[view][0]!, 8);
          expect(actual.y).toBeCloseTo(expected[view][1]!, 8);
        }
      }
    }
  });

  it("keeps authored watercolor contact washes near the floor through moving clips at all scales", () => {
    const catalog = "../../🗂️catalog";
    const manifest = read(`${catalog}/🔣️.json`);
    const style = read(`${catalog}/🎭️styles/aquarell/🔣️.json`).style;
    const floor = new Plane(new Vector3(0, 1, 0), 0);
    for (const vector of fixture.catalogGroundDatum.cases) {
      const entry = manifest.entries.find((candidate: { id: string }) => candidate.id === vector.asset);
      const category = manifest.categories.find((candidate: { id: string }) => candidate.id === entry.category);
      const directory = `${catalog}/${category.folder}/${vector.asset}`;
      const subject = read(`${directory}/🔣️.json`).asset as Asset;
      const rendition = read(`${directory}/🎭️styles/aquarell/🔣️.json`).rendition;
      for (const denominator of fixture.catalogGroundDatum.scales) {
        const points: Point[][] = vector.timesS.map((timeS: number) => {
          const state = evaluateDrawing(subject, { kind: "clip", clip: vector.clip, timeS }, { kind: "scale", scale: { denominator } }, { style, rendition });
          return state.shapes.elevation.find((candidate) => candidate.shape.id === vector.shape)!.rings.flat();
        });
        const top = (frame: (typeof points)[number]) => Math.max(...frame.map((p) => floor.distanceToPoint(new Vector3(p.x, p.y, 0))));
        const restHeight = top(points[0]!);
        expect(Math.abs(restHeight), `${vector.asset} 1:${denominator}`).toBeLessThan(fixture.catalogGroundDatum.topToleranceM);
        for (const frame of points) expect(top(frame)).toBeCloseTo(restHeight, 12);
        if (vector.travelAtLeastM !== undefined) expect(Math.abs(points.at(-1)![0]!.x - points[0]![0]!.x)).toBeGreaterThan(vector.travelAtLeastM);
      }
    }
  });

  it("validates ground projection in style renditions in both languages", () => {
    const mainSchema = read("../../🧬️schema/🔣️.json");
    const styleSchema = read("../../🧬️schema/🎭️style/🔣️.json");
    const style = read("../../🧫️fixtures/🎭️styles/style/🔣️.json").style;
    const document = read("../../🧫️fixtures/🎭️styles/rendition/🔣️.json");
    const shape = document.rendition.representations["50"].geometry.elevation[0];
    const validate = new Ajv({ strict: true }).addSchema(mainSchema).addSchema(styleSchema).compile({ $ref: `${styleSchema.$id}#/$defs/RenditionDocument` });
    shape.groundProjection = true;
    expect(validate(document)).toBe(true);
    const issue = validateRendition(asset, style, document.rendition).find((candidate) => candidate.code === "ground-projection-geometry")!;
    expect(issue.message.en.length).toBeGreaterThan(0);
    expect(issue.message.de.length).toBeGreaterThan(0);
    shape.groundProjection = "yes";
    expect(validate(document)).toBe(false);
    expect(validateRendition(asset, style, document.rendition).some((candidate) => candidate.code === "ground-projection-type")).toBe(true);
  });

  it("places in-place travel in the world frame and retains actor-relative sampling", () => {
    const { clip: clipId, velocity, timesS } = fixture.worldPlacement;
    const source = clipOf(asset, clipId);
    const schema = read("../../🧬️schema/🔣️.json");
    const validate = new Ajv({ strict: true }).addSchema(schema).compile({ $ref: `${schema.$id}#/$defs/Clip` });
    expect(validate({ ...source, rootMotion: "none", inPlaceVelocity: velocity })).toBe(true);
    expect(validate({ ...source, rootMotion: "plant", inPlaceVelocity: velocity })).toBe(false);
    expect(validate({ ...source, rootMotion: "none", inPlaceVelocity: { forwardMS: velocity.forwardMS } })).toBe(false);
    for (const loop of [true, false]) {
      const clip = { ...source, loop, rootMotion: "none", inPlaceVelocity: velocity } as const;
      const subject = { ...asset, clips: [clip] };
      for (const timeS of timesS as number[]) {
        const elapsed = loop ? timeS : Math.min(Math.max(0, timeS), clip.durationS);
        const displacement = new Vector3(velocity.forwardMS, velocity.upMS, velocity.leftMS).multiplyScalar(elapsed);
        const query = { kind: "clip", clip: clip.id, timeS } as const;
        const actor = evaluate(subject, query, at100);
        const world = evaluate(subject, { ...query, space: "world" }, at100);
        const test = (local: { x: number; y: number; z: number }, placed: { x: number; y: number; z: number }) => {
          expect(new Vector3(placed.x, placed.y, placed.z).distanceTo(new Vector3(local.x, local.y, local.z).add(displacement))).toBeLessThan(1e-10);
        };
        test(actor.root, world.root);
        expect(actor.groundGrade).toBeUndefined();
        const along = new Vector3(velocity.forwardMS, velocity.upMS, velocity.leftMS);
        const across = new Vector3(-velocity.leftMS, 0, velocity.forwardMS);
        const floor = new Plane().setFromNormalAndCoplanarPoint(across.cross(along).normalize(), new Vector3());
        for (const viewpoint of ["elevation", "front"] as const) {
          const line = modelScene(world, { viewpoint }).layers.find(layer => layer.name === "GROUND")?.polylines.at(-1);
          expect(line?.points).toHaveLength(2);
          for (const p of line!.points) {
            const point = viewpoint === "elevation" ? new Vector3(p.x, p.y, world.root.z) : new Vector3(world.root.x, p.y, p.x);
            expect(Math.abs(floor.distanceToPoint(point))).toBeLessThan(1e-10);
          }
        }
        for (const item of subject.rig.bones) test(actor.bones[item.id]!.frame.o, world.bones[item.id]!.frame.o);
        for (const item of subject.anchors) {
          const a = actor.anchors[item.id]!, b = world.anchors[item.id]!;
          test({ ...a.at, z: a.z }, { ...b.at, z: b.z });
        }
        if (loop || (timeS > 0 && timeS < clip.durationS)) {
          expect(world.kinematics.comVelocity.x - actor.kinematics.comVelocity.x).toBeCloseTo(velocity.forwardMS, 8);
          expect(world.kinematics.comVelocity.y - actor.kinematics.comVelocity.y).toBeCloseTo(velocity.upMS, 8);
          expect(world.kinematics.comVelocity.z - actor.kinematics.comVelocity.z).toBeCloseTo(velocity.leftMS, 8);
        }
      }
    }
  });

  it("is bit-for-bit deterministic", () => {
    for (const query of [{ kind: "pose", pose: "stand" }, { kind: "clip", clip: "walk", timeS: 0.337 }, { kind: "transition", from: "stand", to: "carry-bag", durationS: 0.8, timeS: 0.3 }] as const) {
      const strip = (state: ReturnType<typeof evaluate>) => JSON.stringify({ ...state, asset: undefined });
      expect(strip(evaluate(asset, query))).toBe(strip(evaluate(asset, query)));
    }
  });

  it("flattens capsules and ellipses finely enough and keeps authored order", () => {
    const state = evaluate(asset, { kind: "pose", pose: "stand" }, at100);
    state.shapes.elevation.forEach((evaluated, index) => {
      expect(evaluated.shape.id).toBe(drawing.elevation[index]!.id);
      const kind = evaluated.shape.kind;
      if (kind === "capsule") expect(evaluated.rings[0]!.length).toBeGreaterThanOrEqual(fixture.ringMinimums.capsule);
      if (kind === "ellipse") expect(evaluated.rings[0]!.length).toBeGreaterThanOrEqual(fixture.ringMinimums.ellipse);
      expect(evaluated.closed).toBe(evaluated.shape.kind === "poly" ? evaluated.shape.closed : true);
    });
    expect(state.shapes.plan.length).toBe((drawing.plan ?? []).length);
  });

  it("stands the pose on the ground and reports bounds that match the nominal dimensions", () => {
    const state = evaluate(asset, { kind: "pose", pose: fixture.boundsPose }, at100);
    expect(state.bounds.minY).toBeLessThan(0.005);
    expect(state.bounds.minY).toBeGreaterThan(-0.05);
    expect(state.bounds.maxY - state.bounds.minY).toBeCloseTo(asset.dimensions.heightM, 1);
    expect(state.frame).toBe(0);
    expect(state.kinematics.comVelocity).toEqual({ x: 0, y: 0, z: 0 });
  });

  it("converts a distributed load to eight exact resultants", () => {
    const { pose, load, expected } = fixture.distributedLoad;
    const patched: Asset = { ...asset, poses: asset.poses.map((p) => (p.id === pose ? { ...p, loads: [load] } : p)) };
    const state = evaluate(patched, { kind: "pose", pose });
    const forces = state.loads.filter((f) => f.id.startsWith(`${load.id}#`));
    expect(forces.length).toBe(expected.count);
    expect(forces.reduce((s, f) => s + f.fxN, 0)).toBeCloseTo(expected.totalFxN, 9);
    expect(forces.reduce((s, f) => s + f.fyN, 0)).toBeCloseTo(expected.totalFyN, 9);
    const origin = state.bones.torso!.origin;
    const tip = state.bones.torso!.tip;
    const along = ((tip.x - origin.x) * 0 + (tip.y - origin.y)) / Math.hypot(tip.x - origin.x, tip.y - origin.y);
    const total = forces.reduce((s, f) => s + Math.hypot(f.fxN, f.fyN), 0);
    const centroid = forces.reduce((s, f) => s + Math.hypot(f.fxN, f.fyN) * Math.hypot(f.at.x - origin.x, f.at.y - origin.y), 0) / total;
    expect(along).toBeCloseTo(1, 6);
    expect(centroid).toBeCloseTo(expected.centroidAlongBoneM, 9);
  });

  it("scales loads by their track", () => {
    const { clip, timeS, load, fyN } = fixture.loadScale;
    const state = evaluate(asset, { kind: "clip", clip, timeS });
    expect(state.loads.find((f) => f.id === load)!.fyN).toBeCloseTo(fyN, 3);
    expect(state.loads.find((f) => f.id === load)!.at).toEqual(state.anchors["bag-strap"]!.at);
  });

  it("averages the centre-of-mass velocity of a planted loop to the advance per second", () => {
    const { clip, tolerance } = fixture.periodicMeanVelocity;
    const c = clipOf(asset, clip);
    let sum = 0;
    const n = 240;
    for (let i = 0; i < n; i++) sum += evaluate(asset, { kind: "clip", clip, timeS: (i / n) * c.durationS + 0.0007 }).kinematics.comVelocity.x;
    expect(sum / n).toBeCloseTo(c.advanceM! / c.durationS, 1);
    expect(Math.abs(sum / n - c.advanceM! / c.durationS)).toBeLessThan(tolerance * 10);
  });

  it("reports unknown ids with the available ones", () => {
    expect(() => poseOf(asset, fixture.unknown.pose)).toThrow(/sample-figure.*stand/);
    expect(() => evaluate(asset, { kind: "clip", clip: fixture.unknown.clip, timeS: 0 })).toThrow(/walk, idle-breathing/);
  });
});
