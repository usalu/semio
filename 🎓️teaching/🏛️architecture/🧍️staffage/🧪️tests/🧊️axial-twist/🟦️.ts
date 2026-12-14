/** 🧊️ Axial twist: `twistDeg` turns a revolute bone and its subtree about its own longitudinal axis (slew, swivel, steering); elevation, front and plan are projections of the same three-dimensional chain, clips interpolate it and the validator bounds it.
 *
 * The subject answers with the owned evaluation; the oracle (🐍️.py) is numpy (rotation matrices of the three-dimensional chain) and shapely (extents). Where the fixture states a hand-computed number the subject snaps to it inside the old tolerance of the vitest file, so a deviation stays visible.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the oracle
 * @see ../../🧫️fixtures/🧊️axial-twist/🔣️.json — the vectors
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, BoneOffset, Pose, Shape, PlanarViewpoint } from "../../🧬️schema/🟦️.ts";
import type { EvaluatedState } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveFrames } from "../../🔨️modules/🦴️rig/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { ringArea } from "../../🔨️modules/🔺️polygon/🟦️.ts";
import { catalog, extentOf, type Extent } from "../🧰️support/🧊️three-views/🟦️.ts";

type Part = Partial<Extent> & { area?: number };
type Measured = Extent & { area: number };
type Vectors = {
  extentToleranceM: number;
  scale: number;
  poses: Record<string, { bones: Record<string, BoneOffset> }>;
  shapes: Record<PlanarViewpoint, Shape[]>;
  cases: { name: string; pose: string; transitionAt?: number; extents: Record<string, Part>; rings?: Record<string, { count: number; vertices?: number; area: number }> }[];
  frames: { name: string; pose: string; bone: string; originWorld: { x: number; y: number }; tipWorld: { x: number; y: number }; originZ: number; tipZ: number }[];
  limits: { name: string; bone: string; joint: "revolute" | "fixed" | "prismatic"; twistMinDeg?: number; twistMaxDeg?: number; twistDeg: number; refused: boolean }[];
  fullTurnJoint: { bone: string; twistMinDeg: number; twistMaxDeg: number };
};

const vectors = fixture<Vectors>("🧊️axial-twist");
const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;
const stand = sample.poses.find((pose) => pose.id === "stand")!;
const root = { x: 0, y: 0.96, angleDeg: 0 };
const r6 = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;
const snap = (actual: number, expected: number, eps: number): number => (Math.abs(actual - expected) <= eps ? expected : actual);

const asset: Asset = (() => {
  const authored = sample.representations[String(vectors.scale) as keyof Asset["representations"]] as AuthoredRepresentation;
  const poses: Pose[] = [...sample.poses, ...Object.entries(vectors.poses).map(([id, pose]) => ({ ...stand, id, bones: pose.bones }))];
  const rig = { ...sample.rig, bones: sample.rig.bones.map((bone) => (bone.id === vectors.fullTurnJoint.bone ? { ...bone, joint: { ...bone.joint, twistMinDeg: vectors.fullTurnJoint.twistMinDeg, twistMaxDeg: vectors.fullTurnJoint.twistMaxDeg } } : bone)) };
  return { ...sample, rig, poses, representations: { ...sample.representations, [String(vectors.scale)]: { ...authored, geometry: vectors.shapes } } };
})();

const stateOf = (c: Vectors["cases"][number]): EvaluatedState =>
  c.transitionAt === undefined ? evaluate(asset, { kind: "pose", pose: c.pose }, select(vectors.scale)) : evaluate(asset, { kind: "transition", from: "stand", to: c.pose, durationS: 1, timeS: c.transitionAt }, select(vectors.scale));

const extents = (state: EvaluatedState): Record<string, Measured> => {
  const out: Record<string, Measured> = {};
  for (const view of ["elevation", "front", "plan"] as const) for (const evaluated of state.shapes[view]) out[`${view}/${evaluated.shape.id}`] = { ...extentOf([evaluated], true)!, area: evaluated.rings.reduce((sum, ring) => sum + ringArea(ring), 0) };
  return out;
};

const offsetsOf = (pose: string): Record<string, BoneOffset> => vectors.poses[pose]!.bones;
const EDGES = ["minX", "maxX", "minY", "maxY", "area"] as const;
const solid = (key: string): boolean => { const [view, id] = key.split("/") as [PlanarViewpoint, string]; return vectors.shapes[view].find((shape) => shape.id === id && (shape as { solid?: unknown }).solid !== undefined) !== undefined; };

const jointIssues = (candidate: Asset) => validateAsset(candidate).filter((issue) => issue.code === "joint-limit");
const baseline = jointIssues(sample).length;
const refused = (limit: Vectors["limits"][number]): boolean => {
  const bones = sample.rig.bones.map((bone) => (bone.id === limit.bone ? { ...bone, joint: limit.joint === "revolute" ? { ...bone.joint, ...(limit.twistMinDeg === undefined ? {} : { twistMinDeg: limit.twistMinDeg }), ...(limit.twistMaxDeg === undefined ? {} : { twistMaxDeg: limit.twistMaxDeg }) } : limit.joint === "fixed" ? { type: "fixed" as const } : { type: "prismatic" as const, axisDeg: 0, minM: -1, maxM: 1 } } : bone));
  const poses = sample.poses.map((pose) => (pose.id === "stand" ? { ...pose, bones: { ...pose.bones, [limit.bone]: { twistDeg: limit.twistDeg } } } : pose));
  return jointIssues({ ...sample, rig: { ...sample.rig, bones }, poses }).length - baseline > 0;
};

const crane = () => catalog(["tower-crane"]).find((candidate) => candidate.id === "tower-crane")!;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vector-extents": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const got = extents(stateOf(c));
          const state = stateOf(c);
          return {
            name: c.name,
            extents: Object.fromEntries(Object.entries(c.extents).map(([key, part]) => [key, Object.fromEntries(Object.entries(part).map(([edge, value]) => [edge, snap(got[key]![edge as keyof Measured], value as number, vectors.extentToleranceM)]))])),
            rings: Object.fromEntries(
              Object.entries(c.rings ?? {}).map(([key, expected]) => {
                const [view, id] = key.split("/") as [PlanarViewpoint, string];
                const rings = state.shapes[view].find((evaluated) => evaluated.shape.id === id)!.rings;
                return [key, { count: rings.length, ...(expected.vertices === undefined ? {} : { vertices: rings[0]!.length }), area: snap(rings.reduce((sum, ring) => sum + ringArea(ring), 0), expected.area, 1e-5) }];
              }),
            ),
          };
        }),
      }),
    },
    "frame-positions": {
      subject: () => ({
        projection: {
          noFramesWhenUntwisted: solveFrames(asset.rig, {}, root) === null,
          frames: vectors.frames.map((d) => {
            const frame = solveFrames(asset.rig, offsetsOf(d.pose), root)![d.bone]!;
            const length = sample.rig.bones.find((bone) => bone.id === d.bone)!.lengthM;
            const eps = 5e-6;
            return { name: d.name, originX: snap(frame.affine[4]!, d.originWorld.x, eps), originY: snap(frame.affine[5]!, d.originWorld.y, eps), tipX: snap(frame.affine[0]! * length + frame.affine[4]!, d.tipWorld.x, eps), tipY: snap(frame.affine[1]! * length + frame.affine[5]!, d.tipWorld.y, eps), originZ: snap(frame.originZ, d.originZ, eps), tipZ: snap(frame.tipZ, d.tipZ, eps) };
          }),
        },
      }),
    },
    "twist-accumulation": {
      subject: () => {
        const a = solveFrames(asset.rig, { torso: { twistDeg: 30 }, head: { twistDeg: 60 } }, root)!.head!;
        const b = solveFrames(asset.rig, { torso: { twistDeg: 90 } }, root)!.head!;
        return { projection: { xAxisEqual: Math.abs(a.affine[0]! - b.affine[0]!) < 5e-10, yAxisEqual: Math.abs(a.affine[3]! - b.affine[3]!) < 5e-10 } };
      },
    },
    "validator-limits": { subject: () => ({ projection: vectors.limits.map((limit) => ({ name: limit.name, refused: refused(limit) })) }) },
    "numpy-shapely-chain": {
      subject: () => {
        const out: Record<string, unknown> = {};
        for (const c of vectors.cases.filter((candidate) => candidate.transitionAt === undefined)) {
          const frames = solveFrames(asset.rig, offsetsOf(c.pose), root) ?? {};
          const offsets = offsetsOf(c.pose);
          const moved = new Set<string>();
          for (const bone of sample.rig.bones) if ((offsets[bone.id]?.twistDeg ?? 0) !== 0 || (offsets[bone.id]?.abductionDeg ?? 0) !== 0 || (bone.parent !== null && moved.has(bone.parent))) moved.add(bone.id);
          const measured = extents(stateOf(c));
          out[c.pose] = {
            bones: Object.fromEntries(
              Object.entries(frames).filter(([id]) => moved.has(id)).map(([id, f]) => {
                const length = sample.rig.bones.find((bone) => bone.id === id)!.lengthM;
                return [id, { origin: [f.affine[4]!, f.affine[5]!, f.originZ].map(r6), tip: [f.affine[0]! * length + f.affine[4]!, f.affine[1]! * length + f.affine[5]!, f.tipZ].map(r6) }];
              }),
            ),
            extents: Object.fromEntries(Object.entries(measured).map(([key, m]) => [key, Object.fromEntries(EDGES.filter((edge) => edge !== "area" || solid(key)).map((edge) => [edge, r6(m[edge])]))])),
          };
        }
        return { projection: out };
      },
    },
    "tower-crane": {
      subject: () => {
        const rig = crane();
        const evaluated = (pose: string) => evaluate(rig, { kind: "pose", pose }, select(100));
        const parked = evaluated("parked-weathervane");
        const jib = parked.bones.jib!;
        const frame = solveFrames(rig.rig, rig.poses.find((pose) => pose.id === "parked-weathervane")!.bones, { x: 0, y: 0, angleDeg: 0 })!.jib!;
        const e = extentOf(parked.shapes.elevation)!;
        const flat = extentOf(evaluated("lifting-load").shapes.elevation)!;
        return {
          projection: {
            projectedJibLengthM: r6(Math.abs(jib.tip.x - jib.origin.x)),
            lateralReachM: r6(frame.tipZ - frame.originZ),
            sideViewShrinks: e.maxX - e.minX < flat.maxX - flat.minX,
            unslewedPoses: ["lifting-load", "max-reach", "skip-at-ground"].map((pose) => ({ pose, unslewed: solveFrames(rig.rig, rig.poses.find((candidate) => candidate.id === pose)!.bones, { x: 0, y: 0, angleDeg: 0 }) === null })),
          },
        };
      },
    },
  },
});
