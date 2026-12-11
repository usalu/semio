/** 🧊️ Subject of the lateral spread: `abductionDeg` turns a revolute bone out of the sagittal plane for the front and plan views only; the elevation never changes, children ride on the spread bone, clips interpolate it and the validator bounds it. The oracle (🐍️.py) is numpy for the three-dimensional chain, shapely for the extents and python-jsonschema for the validator rules.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️lateral-spread/🔣️.json — the vectors
 * @see https://numpy.org/doc/stable/reference/generated/numpy.matmul.html
 */
import { readFileSync, readdirSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, BoneOffset, Pose, Shape, Viewpoint } from "../../🧬️schema/🟦️.ts";
import type { EvaluatedShape, EvaluatedState } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveFrames, solveRig } from "../../🔨️modules/🦴️rig/🟦️.ts";

type Extent = { minX: number; maxX: number; minY: number; maxY: number };
type Vectors = {
  asset: string;
  scale: number;
  poses: Record<string, { bones: Record<string, BoneOffset> }>;
  shapes: Record<Viewpoint, Shape[]>;
  cases: { name: string; pose: string; transitionAt?: number; extents: Record<string, Partial<Extent>> }[];
  displacements: { name: string; pose: string; bone: string }[];
  boneZ: { bone: string; z: number; shapes: Record<Viewpoint, Shape[]>; cases: { name: string; pose: string; extents: Record<string, Partial<Extent>> }[]; limits: { name: string; z: number }[] };
  limits: { name: string; bone: string; joint: "revolute" | "fixed" | "prismatic"; abductionDeg: number }[];
};

const root = new URL("../../", import.meta.url);
const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("../../🧫️fixtures/🧊️lateral-spread/🔣️.json") as Vectors;
const sample = read("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset as Asset;
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;
const stand = sample.poses.find((pose) => pose.id === "stand")!;
const KEY = String(vectors.scale);
const EDGES = ["minX", "maxX", "minY", "maxY"] as const;
const AXIS = 2000;
const scaled = (values: readonly number[]): number[] => values.map((value) => value * AXIS + 0);
const rootBone = { x: 0, y: 0.96, angleDeg: 0 };

const withPoses = (base: Asset): Asset => {
  const authored = base.representations[KEY as keyof Asset["representations"]] as AuthoredRepresentation;
  const poses: Pose[] = [...base.poses, ...Object.entries(vectors.poses).map(([id, pose]) => ({ ...stand, id, bones: pose.bones }))];
  return { ...base, poses, representations: { ...base.representations, [KEY]: { ...authored, geometry: vectors.shapes } } };
};
const asset = withPoses(sample);

const stateOf = (c: Vectors["cases"][number]): EvaluatedState =>
  c.transitionAt === undefined ? evaluate(asset, { kind: "pose", pose: c.pose }, select(vectors.scale)) : evaluate(asset, { kind: "transition", from: "stand", to: c.pose, durationS: 1, timeS: c.transitionAt }, select(vectors.scale));

function extentOf(shapes: readonly EvaluatedShape[]): Extent | undefined {
  const points = shapes.flatMap((evaluated) => evaluated.rings.flat());
  if (points.length === 0) return undefined;
  const xs = points.map((p) => p.x);
  const ys = points.map((p) => p.y);
  return { minX: Math.min(...xs), maxX: Math.max(...xs), minY: Math.min(...ys), maxY: Math.max(...ys) };
}

const extents = (state: EvaluatedState): Record<string, Extent> => {
  const out: Record<string, Extent> = {};
  for (const view of ["elevation", "front", "plan"] as const) for (const evaluated of state.shapes[view]) out[`${view}/${evaluated.shape.id}`] = extentOf([evaluated])!;
  return out;
};

const picked = (got: Record<string, Extent>, wanted: Record<string, Partial<Extent>>) => Object.fromEntries(Object.entries(wanted).map(([key, part]) => [key, Object.fromEntries(Object.keys(part).map((edge) => [edge, got[key]![edge as keyof Extent]]))]));
const offsetsOf = (pose: string): Record<string, BoneOffset> => (pose === "stand" ? {} : vectors.poses[pose]!.bones);
const length = (id: string): number => sample.rig.bones.find((bone) => bone.id === id)!.lengthM;
const frameRow = (id: string, frame: NonNullable<ReturnType<typeof solveFrames>>[string]) => ({ origin: scaled([frame.affine[4], frame.affine[5], frame.originZ]), tip: scaled([frame.affine[0] * length(id) + frame.affine[4], frame.affine[1] * length(id) + frame.affine[5], frame.tipZ]) });
const nonTransition = vectors.cases.filter((c) => c.transitionAt === undefined);
const jointIssues = (candidate: Asset) => validateAsset(candidate).filter((issue) => issue.code === "joint-limit");

function spreadVerdict(limit: Vectors["limits"][number]): boolean {
  const baseline = jointIssues(sample).length;
  const bones = sample.rig.bones.map((bone) => (bone.id === limit.bone ? { ...bone, joint: limit.joint === "revolute" ? bone.joint : limit.joint === "fixed" ? { type: "fixed" as const } : { type: "prismatic" as const, axisDeg: 0, minM: -1, maxM: 1 } } : bone));
  const poses = sample.poses.map((pose) => (pose.id === "stand" ? { ...pose, bones: { ...pose.bones, [limit.bone]: { abductionDeg: limit.abductionDeg } } } : pose));
  return jointIssues({ ...sample, rig: { ...sample.rig, bones }, poses }).length - baseline > 0;
}

function loopVerdict(field: "abductionDeg" | "twistDeg"): boolean {
  const closing = (candidate: Asset) => validateAsset(candidate).filter((issue) => issue.code === "loop-closing").length;
  const looping = sample.clips.find((clip) => clip.loop && clip.keys.length > 1 && clip.keys[clip.keys.length - 1]!.t >= clip.durationS)!;
  const open: Asset = { ...sample, clips: sample.clips.map((clip) => (clip.id === looping.id ? { ...clip, keys: clip.keys.map((key, i) => (i === clip.keys.length - 1 ? { ...key, bones: { ...key.bones, "arm-l": { ...key.bones?.["arm-l"], [field]: 20 } } } : key)) } : clip)) };
  return closing(open) > closing(sample);
}

const beside = (offset: number): Asset => {
  const z = vectors.boneZ;
  const base = withPoses(sample);
  const authored = base.representations[KEY as keyof Asset["representations"]] as AuthoredRepresentation;
  const bones = base.rig.bones.map((bone) => (bone.id === z.bone ? { ...bone, z: offset } : bone));
  return { ...base, rig: { ...base.rig, bones }, representations: { ...base.representations, [KEY]: { ...authored, geometry: { ...z.shapes, elevation: vectors.shapes.elevation } } } };
};

function gullWings() {
  const folder = new URL("🗂️catalog/", root);
  let gull: Asset | undefined;
  for (const group of readdirSync(folder, { withFileTypes: true }).filter((entry) => entry.isDirectory() && entry.name !== "🎭️styles"))
    try { gull = read(`../../🗂️catalog/${group.name}/herring-gull/🔣️.json`).asset as Asset; break; } catch { continue; }
  const wing = (shoulder: string): ReadonlySet<string> => {
    const bones = new Set([shoulder]);
    for (let grown = true; grown; ) {
      grown = false;
      for (const bone of gull!.rig.bones) if (bone.parent !== null && bones.has(bone.parent) && !bones.has(bone.id)) grown = bones.add(bone.id).size > 0;
    }
    return bones;
  };
  const wide = (pose: string, view: "front" | "plan"): { near: number; far: number } => {
    const state = evaluate(gull!, { kind: "pose", pose }, select(50));
    const lateral = (shoulder: string): Extent => {
      const drawn = state.shapes[view].filter((evaluated) => wing(shoulder).has(evaluated.shape.bone));
      if (drawn.length === 0) throw new Error(`${pose} ${view}: no shapes on the wing of ${shoulder}`);
      return extentOf(drawn)!;
    };
    return { near: -lateral("humerus-n")[view === "front" ? "minX" : "minY"], far: lateral("humerus-f")[view === "front" ? "maxX" : "maxY"] };
  };
  return Object.fromEntries((["front", "plan"] as const).map((view) => {
    const standing = wide("standing", view);
    return [view, Object.fromEntries(["gliding", "gliding-up", "gliding-down", "approach-a", "flare-key", "landing", "touchdown"].map((pose) => {
      const spread = wide(pose, view);
      return [pose, { nearWider: spread.near > standing.near + 0.1, farWider: spread.far > standing.far + 0.1, mirrored: Math.abs(spread.near - spread.far) < 0.08 }];
    }))];
  }));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "extent-vectors": { subject: () => ({ projection: vectors.cases.map((c) => ({ name: c.name, extents: picked(extents(stateOf(c)), c.extents) })) }) },
    "matrices-follow-spread": {
      subject: () => {
        const tipY = (offsets: Record<string, BoneOffset>) => { const m = solveRig(asset.rig, offsets, rootBone)["arm-l"]!; return m[1] * length("arm-l") + m[5]; };
        return { projection: { flat: scaled([tipY({})])[0], spread: scaled([tipY(offsetsOf("arm-60"))])[0] } };
      },
    },
    "no-frames-without-spread": {
      subject: () => {
        const base = extents(evaluate(asset, { kind: "pose", pose: "stand" }, select(vectors.scale)));
        const zero = withPoses({ ...sample, poses: sample.poses.map((pose) => (pose.id === "stand" ? { ...pose, bones: { ...pose.bones, "arm-l": { ...pose.bones["arm-l"], abductionDeg: 0 } } } : pose)) });
        return { projection: { framesNull: solveFrames(asset.rig, {}, rootBone) === null, equalExtents: JSON.stringify(extents(evaluate(zero, { kind: "pose", pose: "stand" }, select(vectors.scale)))) === JSON.stringify(base) } };
      },
    },
    "chain-hand-computed": {
      subject: () => ({ projection: vectors.displacements.map((d) => ({ name: d.name, ...frameRow(d.bone, solveFrames(asset.rig, offsetsOf(d.pose), rootBone)![d.bone]!) })) }),
    },
    "chain-numpy": {
      subject: () => ({
        projection: Object.fromEntries(nonTransition.map((c) => [c.pose, Object.fromEntries(Object.entries(solveFrames(asset.rig, offsetsOf(c.pose), rootBone) ?? {}).map(([id, frame]) => [id, frameRow(id, frame)]))])),
      }),
    },
    "extents-shapely": {
      subject: () => ({ projection: Object.fromEntries(nonTransition.map((c) => { const got = extents(stateOf(c)); return [c.pose, Object.fromEntries(Object.entries(got).filter(([key]) => !key.startsWith("elevation/")).map(([key, extent]) => [key, Object.fromEntries(EDGES.map((edge) => [edge, extent[edge]]))]))]; })) }),
    },
    "spread-limits": { subject: () => ({ projection: vectors.limits.map((limit) => ({ name: limit.name, refused: spreadVerdict(limit) })) }) },
    "loop-closing-spread": { subject: () => ({ projection: { abductionDeg: loopVerdict("abductionDeg"), twistDeg: loopVerdict("twistDeg") } }) },
    "bone-z-extents": {
      subject: () => {
        const z = vectors.boneZ;
        const flat = extents(evaluate(beside(0), { kind: "pose", pose: "stand" }, select(vectors.scale)));
        return {
          projection: {
            cases: z.cases.map((c) => ({ name: c.name, extents: picked(extents(evaluate(beside(z.z), { kind: "pose", pose: c.pose }, select(vectors.scale))), c.extents) })),
            elevationUntouched: JSON.stringify(extents(evaluate(beside(z.z), { kind: "pose", pose: "stand" }, select(vectors.scale)))["elevation/arm"]) === JSON.stringify(flat["elevation/arm"]),
          },
        };
      },
    },
    "bone-z-limits": { subject: () => ({ projection: vectors.boneZ.limits.map((limit) => ({ name: limit.name, refused: validateAsset(beside(limit.z)).some((issue) => issue.code === "bone-lateral") })) }) },
    "herring-gull-wings": { subject: () => ({ projection: gullWings() }) },
  },
});
