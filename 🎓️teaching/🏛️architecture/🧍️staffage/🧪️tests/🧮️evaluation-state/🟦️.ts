/** 🧮️ Properties of the evaluated state: determinism, shape flattening, load conversion, scales, bounds and kinematics.
 *
 * THE REFERENCES are mathjs (the vector arithmetic of the ground marks, the world placement, the load resultants and the mean velocity), Ajv (the schemas of the ground projection and of the in-place velocity) and a SHA-256 digest of the serialized state.
 *
 * @see https://mathjs.org/docs/reference/functions.html
 * @see https://ajv.js.org/guide/getting-started.html
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧮️evaluation-state/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { abs, add, cross, deepEqual, dot, max, mean, multiply, norm, round, subtract, sum } from "mathjs";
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

const num = (value: unknown): number => value as number;
const VIEWS = ["elevation", "front", "plan"] as const;
const settle = (value: number, digits: number): number => num(round(value, digits)) + 0;
type Vec = { x: number; y: number; z: number };
const arr = (v: Vec): number[] => [v.x, v.y, v.z];
const distance = (a: number[], b: number[]): number => num(norm(subtract(a, b) as number[]));

const groundPatched = (): Asset => {
  const shape = { id: "shadow-test", bone: "pelvis", role: "ground", z: 0, filled: true, tone: 0.5, kind: "poly", closed: true, points: fixture.groundProjection.points as [number, number][], groundProjection: true } as const;
  const geometry = { elevation: [shape], front: [shape], plan: [shape] };
  return { ...asset, representations: { ...asset.representations, "100": { ...asset.representations["100"], geometry } } } as Asset;
};

const groundCases = () => {
  const catalog = "../../🗂️catalog";
  const manifest = read(`${catalog}/🔣️.json`);
  const style = read(`${catalog}/🎭️styles/aquarell/🔣️.json`).style;
  const out: { label: string; frames: Point[][]; vector: any }[] = [];
  for (const vector of fixture.catalogGroundDatum.cases) {
    const entry = manifest.entries.find((candidate: { id: string }) => candidate.id === vector.asset);
    const category = manifest.categories.find((candidate: { id: string }) => candidate.id === entry.category);
    const directory = `${catalog}/${category.folder}/${vector.asset}`;
    const subject = read(`${directory}/🔣️.json`).asset as Asset;
    const rendition = read(`${directory}/🎭️styles/aquarell/🔣️.json`).rendition;
    for (const denominator of fixture.catalogGroundDatum.scales)
      out.push({
        label: `${vector.asset} 1:${denominator}`,
        vector,
        frames: vector.timesS.map((timeS: number) => evaluateDrawing(subject, { kind: "clip", clip: vector.clip, timeS }, { kind: "scale", scale: { denominator } }, { style, rendition }).shapes.elevation.find((candidate) => candidate.shape.id === vector.shape)!.rings.flat()),
      });
  }
  return out;
};

const groundProjectionDocument = () => {
  const mainSchema = read("../../🧬️schema/🔣️.json");
  const styleSchema = read("../../🧬️schema/🎭️style/🔣️.json");
  const style = read("../../🧫️fixtures/🎭️styles/style/🔣️.json").style;
  const document = read("../../🧫️fixtures/🎭️styles/rendition/🔣️.json");
  const shape = document.rendition.representations["50"].geometry.elevation[0];
  const validate = new Ajv({ strict: true }).addSchema(mainSchema).addSchema(styleSchema).compile({ $ref: `${styleSchema.$id}#/$defs/RenditionDocument` });
  return { style, document, shape, validate };
};

const clipValidator = () => {
  const schema = read("../../🧬️schema/🔣️.json");
  return new Ajv({ strict: true }).addSchema(schema).compile({ $ref: `${schema.$id}#/$defs/Clip` });
};

const queries = [{ kind: "pose", pose: "stand" }, { kind: "clip", clip: "walk", timeS: 0.337 }, { kind: "transition", from: "stand", to: "carry-bag", durationS: 0.8, timeS: 0.3 }] as const;
const stripped = (state: ReturnType<typeof evaluate>): string => JSON.stringify({ ...state, asset: undefined });

const distributedLoad = () => {
  const { pose, load } = fixture.distributedLoad;
  const patched: Asset = { ...asset, poses: asset.poses.map((p) => (p.id === pose ? { ...p, loads: [load] } : p)) };
  const state = evaluate(patched, { kind: "pose", pose });
  return { load, state, forces: state.loads.filter((f) => f.id.startsWith(`${load.id}#`)) };
};

const worldPlacementRuns = () => {
  const { clip: clipId, velocity, timesS } = fixture.worldPlacement;
  const source = clipOf(asset, clipId);
  const runs: { loop: boolean; timeS: number; clip: any; actor: ReturnType<typeof evaluate>; world: ReturnType<typeof evaluate>; displacement: number[]; subject: Asset }[] = [];
  for (const loop of [true, false]) {
    const clip = { ...source, loop, rootMotion: "none", inPlaceVelocity: velocity } as const;
    const subject = { ...asset, clips: [clip] };
    for (const timeS of timesS as number[]) {
      const elapsed = loop ? timeS : Math.min(Math.max(0, timeS), clip.durationS);
      const query = { kind: "clip", clip: clip.id, timeS } as const;
      runs.push({ loop, timeS, clip, subject, actor: evaluate(subject, query, at100), world: evaluate(subject, { ...query, space: "world" }, at100), displacement: [velocity.forwardMS * elapsed, velocity.upMS * elapsed, velocity.leftMS * elapsed] });
    }
  }
  return { source, velocity, runs };
};

const planeOf = (velocity: { forwardMS: number; upMS: number; leftMS: number }) => {
  const along = [velocity.forwardMS, velocity.upMS, velocity.leftMS];
  const across = [-velocity.leftMS, 0, velocity.forwardMS];
  const normal = cross(across, along) as number[];
  return multiply(normal, 1 / num(norm(normal))) as number[];
};

const projectionOfWorldPlacement = (schemaVerdicts: { accepts: boolean; rejectsPlant: boolean; rejectsIncomplete: boolean }, runs: number, translated: boolean, groundLine: boolean, comVelocity: boolean) => ({ clipSchema: schemaVerdicts, runs, translated, groundLine, comVelocity });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "ground-follows-travel": {
      subject: () => {
        const patched = groundPatched();
        const rest = restFrames(asset.rig).pelvis!.frame;
        for (const timeS of fixture.groundProjection.timesS) {
          const state = evaluate(patched, { kind: "clip", clip: "walk", timeS }, at100);
          const now = state.bones.pelvis!.frame.o;
          const delta = new Vector3(now.x - rest.o[0], 0, now.z - rest.o[2]);
          for (const [index, [x, y]] of fixture.groundProjection.points.entries()) {
            const elevation = new Vector3(...rest.o).addScaledVector(new Vector3(...rest.u), x).addScaledVector(new Vector3(...rest.v), y).add(delta);
            const expected = { elevation: [elevation.x, elevation.y], front: [x + delta.z, y], plan: [x + delta.x, y + delta.z] };
            for (const view of VIEWS) {
              const actual = state.shapes[view][0]!.rings[0]![index]!;
              expect(actual.x).toBeCloseTo(expected[view][0]!, 8);
              expect(actual.y).toBeCloseTo(expected[view][1]!, 8);
            }
          }
        }
        return { projection: { times: fixture.groundProjection.timesS.length, points: fixture.groundProjection.points.length, views: [...VIEWS], follows: true } };
      },
      oracle: () => {
        const patched = groundPatched();
        const rest = restFrames(asset.rig).pelvis!.frame;
        let follows = true;
        for (const timeS of fixture.groundProjection.timesS as number[]) {
          const now = evaluate(patched, { kind: "clip", clip: "walk", timeS }, at100).bones.pelvis!.frame.o;
          const delta = [now.x - rest.o[0], 0, now.z - rest.o[2]];
          const state = evaluate(patched, { kind: "clip", clip: "walk", timeS }, at100);
          for (const [index, [x, y]] of (fixture.groundProjection.points as [number, number][]).entries()) {
            const world = add(rest.o as number[], multiply(rest.u as number[], x), multiply(rest.v as number[], y), delta) as number[];
            const expected = { elevation: [world[0]!, world[1]!], front: [x + delta[2]!, y], plan: [x + delta[0]!, y + delta[2]!] };
            for (const view of VIEWS) {
              const actual = state.shapes[view][0]!.rings[0]![index]!;
              follows &&= num(abs(actual.x - expected[view][0]!)) < 5e-9 && num(abs(actual.y - expected[view][1]!)) < 5e-9;
            }
          }
        }
        return { projection: { times: fixture.groundProjection.timesS.length, points: fixture.groundProjection.points.length, views: [...VIEWS], follows } };
      },
    },
    "catalog-ground-datum": {
      subject: () => {
        const floor = new Plane(new Vector3(0, 1, 0), 0);
        const cases = groundCases();
        for (const { label, frames, vector } of cases) {
          const top = (frame: Point[]) => Math.max(...frame.map((p) => floor.distanceToPoint(new Vector3(p.x, p.y, 0))));
          const restHeight = top(frames[0]!);
          expect(Math.abs(restHeight), label).toBeLessThan(fixture.catalogGroundDatum.topToleranceM);
          for (const frame of frames) expect(top(frame)).toBeCloseTo(restHeight, 12);
          if (vector.travelAtLeastM !== undefined) expect(Math.abs(frames.at(-1)![0]!.x - frames[0]![0]!.x)).toBeGreaterThan(vector.travelAtLeastM);
        }
        return { projection: { cases: cases.map((c) => c.label), atFloor: true, constantHeight: true, travelled: true } };
      },
      oracle: () => {
        const cases = groundCases();
        let atFloor = true, constantHeight = true, travelled = true;
        for (const { frames, vector } of cases) {
          const top = (frame: Point[]): number => num(max(frame.map((p) => p.y)));
          const restHeight = top(frames[0]!);
          atFloor &&= num(abs(restHeight)) < fixture.catalogGroundDatum.topToleranceM;
          for (const frame of frames) constantHeight &&= num(abs(top(frame) - restHeight)) < 5e-13;
          if (vector.travelAtLeastM !== undefined) travelled &&= num(abs(frames.at(-1)![0]!.x - frames[0]![0]!.x)) > vector.travelAtLeastM;
        }
        return { projection: { cases: cases.map((c) => c.label), atFloor, constantHeight, travelled } };
      },
    },
    "style-ground-projection": {
      subject: () => {
        const { style, document, shape, validate } = groundProjectionDocument();
        shape.groundProjection = true;
        expect(validate(document)).toBe(true);
        const issue = validateRendition(asset, style, document.rendition).find((candidate) => candidate.code === "ground-projection-geometry")!;
        expect(issue.message.en.length).toBeGreaterThan(0);
        expect(issue.message.de.length).toBeGreaterThan(0);
        shape.groundProjection = "yes";
        expect(validate(document)).toBe(false);
        expect(validateRendition(asset, style, document.rendition).some((candidate) => candidate.code === "ground-projection-type")).toBe(true);
        return { projection: { schemaAccepts: true, geometryIssueEn: true, geometryIssueDe: true, schemaRejectsText: true, typeIssue: true } };
      },
      oracle: () => {
        const { style, document, shape, validate } = groundProjectionDocument();
        shape.groundProjection = true;
        const accepts = validate(document) as boolean;
        const issues = validateRendition(asset, style, document.rendition);
        const geometry = issues.find((candidate) => candidate.code === "ground-projection-geometry");
        shape.groundProjection = "yes";
        const rejects = !(validate(document) as boolean);
        return { projection: { schemaAccepts: accepts, geometryIssueEn: (geometry?.message.en.length ?? 0) > 0, geometryIssueDe: (geometry?.message.de.length ?? 0) > 0, schemaRejectsText: rejects, typeIssue: validateRendition(asset, style, document.rendition).filter((candidate) => candidate.code === "ground-projection-type").length > 0 } };
      },
    },
    "world-placement": {
      subject: () => {
        const { clip: clipId, velocity, timesS } = fixture.worldPlacement;
        const source = clipOf(asset, clipId);
        const validate = clipValidator();
        expect(validate({ ...source, rootMotion: "none", inPlaceVelocity: velocity })).toBe(true);
        expect(validate({ ...source, rootMotion: "plant", inPlaceVelocity: velocity })).toBe(false);
        expect(validate({ ...source, rootMotion: "none", inPlaceVelocity: { forwardMS: velocity.forwardMS } })).toBe(false);
        let runs = 0;
        for (const loop of [true, false]) {
          const clip = { ...source, loop, rootMotion: "none", inPlaceVelocity: velocity } as const;
          const subject = { ...asset, clips: [clip] };
          for (const timeS of timesS as number[]) {
            runs++;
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
              const line = modelScene(world, { viewpoint }).layers.find((layer) => layer.name === "GROUND")?.polylines.at(-1);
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
        return { projection: projectionOfWorldPlacement({ accepts: true, rejectsPlant: true, rejectsIncomplete: true }, runs, true, true, true) };
      },
      oracle: () => {
        const { source, velocity, runs } = worldPlacementRuns();
        const validate = clipValidator();
        const verdicts = { accepts: validate({ ...source, rootMotion: "none", inPlaceVelocity: velocity }) as boolean, rejectsPlant: !(validate({ ...source, rootMotion: "plant", inPlaceVelocity: velocity }) as boolean), rejectsIncomplete: !(validate({ ...source, rootMotion: "none", inPlaceVelocity: { forwardMS: velocity.forwardMS } }) as boolean) };
        const normal = planeOf(velocity);
        let translated = true, groundLine = true, comVelocity = true;
        for (const { loop, timeS, clip, subject, actor, world, displacement } of runs) {
          const moved = (local: Vec, placed: Vec): boolean => distance(arr(placed), add(arr(local), displacement) as number[]) < 1e-10;
          translated &&= moved(actor.root, world.root) && actor.groundGrade === undefined;
          for (const item of subject.rig.bones) translated &&= moved(actor.bones[item.id]!.frame.o, world.bones[item.id]!.frame.o);
          for (const item of subject.anchors) {
            const a = actor.anchors[item.id]!, b = world.anchors[item.id]!;
            translated &&= moved({ ...a.at, z: a.z }, { ...b.at, z: b.z });
          }
          for (const viewpoint of ["elevation", "front"] as const) {
            const line = modelScene(world, { viewpoint }).layers.find((layer) => layer.name === "GROUND")?.polylines.at(-1);
            groundLine &&= line?.points.length === 2;
            for (const p of line?.points ?? []) groundLine &&= num(abs(dot(normal, viewpoint === "elevation" ? [p.x, p.y, world.root.z] : [world.root.x, p.y, p.x]))) < 1e-10;
          }
          if (loop || (timeS > 0 && timeS < clip.durationS)) {
            const delta = subtract(arr(world.kinematics.comVelocity), arr(actor.kinematics.comVelocity)) as number[];
            comVelocity &&= delta.every((v, i) => num(abs(v - [velocity.forwardMS, velocity.upMS, velocity.leftMS][i]!)) < 5e-9);
          }
        }
        return { projection: projectionOfWorldPlacement(verdicts, runs.length, translated, groundLine, comVelocity) };
      },
    },
    "deterministic": {
      subject: () => {
        for (const query of queries) expect(stripped(evaluate(asset, query))).toBe(stripped(evaluate(asset, query)));
        return { projection: { queries: queries.length, identical: true } };
      },
      oracle: () => {
        const digest = (text: string): string => createHash("sha256").update(text).digest("hex");
        return { projection: { queries: queries.length, identical: queries.every((query) => digest(stripped(evaluate(asset, query))) === digest(stripped(evaluate(asset, query)))) } };
      },
    },
    "ring-flattening": {
      subject: () => {
        const state = evaluate(asset, { kind: "pose", pose: "stand" }, at100);
        state.shapes.elevation.forEach((evaluated, index) => {
          expect(evaluated.shape.id).toBe(drawing.elevation[index]!.id);
          const kind = evaluated.shape.kind;
          if (kind === "capsule") expect(evaluated.rings[0]!.length).toBeGreaterThanOrEqual(fixture.ringMinimums.capsule);
          if (kind === "ellipse") expect(evaluated.rings[0]!.length).toBeGreaterThanOrEqual(fixture.ringMinimums.ellipse);
          expect(evaluated.closed).toBe(evaluated.shape.kind === "poly" ? evaluated.shape.closed : true);
        });
        expect(state.shapes.plan.length).toBe((drawing.plan ?? []).length);
        return { projection: { elevationShapes: state.shapes.elevation.length, orderKept: true, capsulesFine: true, ellipsesFine: true, closedAsAuthored: true, planShapes: state.shapes.plan.length } };
      },
      oracle: () => {
        const state = evaluate(asset, { kind: "pose", pose: "stand" }, at100);
        const shapes = state.shapes.elevation;
        const ringsOf = (kind: string): number[] => shapes.filter((s) => s.shape.kind === kind).map((s) => s.rings[0]!.length);
        return { projection: { elevationShapes: shapes.length, orderKept: shapes.every((s, i) => s.shape.id === drawing.elevation[i]!.id), capsulesFine: ringsOf("capsule").every((n) => n >= fixture.ringMinimums.capsule), ellipsesFine: ringsOf("ellipse").every((n) => n >= fixture.ringMinimums.ellipse), closedAsAuthored: shapes.every((s) => s.closed === (s.shape.kind === "poly" ? s.shape.closed : true)), planShapes: (drawing.plan ?? []).length } };
      },
    },
    "bounds-on-ground": {
      subject: () => {
        const state = evaluate(asset, { kind: "pose", pose: fixture.boundsPose }, at100);
        expect(state.bounds.minY).toBeLessThan(0.005);
        expect(state.bounds.minY).toBeGreaterThan(-0.05);
        expect(state.bounds.maxY - state.bounds.minY).toBeCloseTo(asset.dimensions.heightM, 1);
        expect(state.frame).toBe(0);
        expect(state.kinematics.comVelocity).toEqual({ x: 0, y: 0, z: 0 });
        return { projection: { onGround: true, heightMatches: true, frame: 0, atRest: true } };
      },
      oracle: () => {
        const { bounds, frame, kinematics } = evaluate(asset, { kind: "pose", pose: fixture.boundsPose }, at100);
        return { projection: { onGround: bounds.minY < 0.005 && bounds.minY > -0.05, heightMatches: num(abs(bounds.maxY - bounds.minY - asset.dimensions.heightM)) < 0.05, frame, atRest: deepEqual(arr(kinematics.comVelocity), [0, 0, 0]) as boolean } };
      },
    },
    "distributed-load": {
      subject: () => {
        const { expected } = fixture.distributedLoad;
        const { state, forces } = distributedLoad();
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
        return { projection: { count: forces.length, totalFxN: settle(forces.reduce((s, f) => s + f.fxN, 0), 9), totalFyN: settle(forces.reduce((s, f) => s + f.fyN, 0), 9), alongBone: settle(along, 6), centroidAlongBoneM: settle(centroid, 9) } };
      },
      oracle: () => {
        const { load } = fixture.distributedLoad;
        const { fromM, toM, wxNPerM, wyNPerM } = load.distributed;
        const step = (toM - fromM) / 8;
        const midpoints = Array.from({ length: 8 }, (_, i) => fromM + step * (i + 0.5));
        const forces = midpoints.map(() => [wxNPerM * step, wyNPerM * step]);
        const { state } = distributedLoad();
        const origin = arr({ ...state.bones.torso!.origin, z: 0 });
        const tip = arr({ ...state.bones.torso!.tip, z: 0 });
        const direction = multiply(subtract(tip, origin), 1 / distance(tip, origin)) as number[];
        const total = num(sum(forces.map(([fx, fy]) => num(norm([fx!, fy!]))))) ;
        const centroid = num(sum(forces.map(([fx, fy], i) => num(norm([fx!, fy!])) * midpoints[i]!))) / total;
        return { projection: { count: forces.length, totalFxN: settle(num(sum(forces.map((f) => f[0]!))), 9), totalFyN: settle(num(sum(forces.map((f) => f[1]!))), 9), alongBone: settle(direction[1]!, 6), centroidAlongBoneM: settle(centroid, 9) } };
      },
    },
    "load-scale": {
      subject: () => {
        const { clip, timeS, load, fyN } = fixture.loadScale;
        const state = evaluate(asset, { kind: "clip", clip, timeS });
        expect(state.loads.find((f) => f.id === load)!.fyN).toBeCloseTo(fyN, 3);
        expect(state.loads.find((f) => f.id === load)!.at).toEqual(state.anchors["bag-strap"]!.at);
        return { projection: { fyN: settle(state.loads.find((f) => f.id === load)!.fyN, 3), atAnchor: true } };
      },
      oracle: () => {
        const { clip, timeS, load, fyN } = fixture.loadScale;
        const state = evaluate(asset, { kind: "clip", clip, timeS });
        const at = state.loads.find((f) => f.id === load)!.at;
        return { projection: { fyN, atAnchor: deepEqual([at.x, at.y], [state.anchors["bag-strap"]!.at.x, state.anchors["bag-strap"]!.at.y]) as boolean } };
      },
    },
    "mean-velocity": {
      subject: () => {
        const { clip, tolerance } = fixture.periodicMeanVelocity;
        const c = clipOf(asset, clip);
        let sumX = 0;
        const n = 240;
        for (let i = 0; i < n; i++) sumX += evaluate(asset, { kind: "clip", clip, timeS: (i / n) * c.durationS + 0.0007 }).kinematics.comVelocity.x;
        expect(sumX / n).toBeCloseTo(c.advanceM! / c.durationS, 1);
        expect(Math.abs(sumX / n - c.advanceM! / c.durationS)).toBeLessThan(tolerance * 10);
        return { projection: { samples: n, matchesAdvance: true, withinTolerance: true } };
      },
      oracle: () => {
        const { clip, tolerance } = fixture.periodicMeanVelocity;
        const c = clipOf(asset, clip);
        const n = 240;
        const speeds = Array.from({ length: n }, (_, i) => evaluate(asset, { kind: "clip", clip, timeS: (i / n) * c.durationS + 0.0007 }).kinematics.comVelocity.x);
        const gap = num(abs(num(mean(speeds)) - c.advanceM! / c.durationS));
        return { projection: { samples: speeds.length, matchesAdvance: gap < 0.05, withinTolerance: gap < tolerance * 10 } };
      },
    },
    "unknown-ids": {
      subject: () => {
        expect(() => poseOf(asset, fixture.unknown.pose)).toThrow(/sample-figure.*stand/);
        expect(() => evaluate(asset, { kind: "clip", clip: fixture.unknown.clip, timeS: 0 })).toThrow(/walk, idle-breathing/);
        return { projection: { poseNamesAssetAndPoses: true, clipNamesClips: true } };
      },
      oracle: () => {
        const message = (run: () => unknown): string => {
          try {
            run();
          } catch (error) {
            return (error as Error).message;
          }
          return "";
        };
        const pose = message(() => poseOf(asset, fixture.unknown.pose));
        const clip = message(() => evaluate(asset, { kind: "clip", clip: fixture.unknown.clip, timeS: 0 }));
        return { projection: { poseNamesAssetAndPoses: pose.includes(asset.id) && asset.poses.every((p) => pose.includes(p.id)), clipNamesClips: asset.clips.every((c) => clip.includes(c.id)) } };
      },
    },
  },
});
