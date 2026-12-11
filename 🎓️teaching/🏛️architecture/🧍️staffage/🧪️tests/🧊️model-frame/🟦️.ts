/** 🧊️ The frame conversion between the staffage world and the neutral model: points, pseudo-vectors, bone frames, parent-relative placement, the mirrored solid transforms and repeats, and the sample figure's solids tessellated through the pipeline against an independent computation.
 *
 * THE REFERENCE is three.js (`Matrix4.makeBasis`, `Quaternion.setFromRotationMatrix`, `Matrix4.compose`, `Box3`), used for the expected values only; the hand-computed numbers live in `🧫️fixtures/🧊️model-frame/🔣️.json`.
 *
 * The subject answers with the values of the owned frame, skeleton and solid modules, the oracle with the hand-computed vectors and three.js on the output of the same modules.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { bodyOf } from "../🧰️support/🧊️volumes/🟦️.ts";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { type Check, claimed, judge } from "../🧰️support/✅️judge/🟦️.ts";
import { poseModel, restWorldMatrices, tessellateSolid, transformPoint } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { solidOf } from "../../🔨️modules/🧊️volume/🧊️solids/🟦️.ts";
import { basisOf, mirrorRepeat, mirrorTransform, pseudoToNeutral, quaternionOf, rotate, toNeutral, inverseBasis, multiply } from "../../🔨️modules/🧊️volume/🧭️frame/🟦️.ts";
import { placementsOf, skeletonOf } from "../../🔨️modules/🧊️volume/🦴️skeleton/🟦️.ts";
import { restFrames } from "../../🔨️modules/🦴️rig/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { catalogAssetsWithVolume, sampleFigure } from "../🧰️support/🧊️.ts";
import { modelOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type Triple = [number, number, number];
type Frame = { o: Triple; u: Triple; v: Triple; w: Triple };
type Vectors = {
  points: { name: string; staffage: Triple; neutral: Triple }[];
  pseudo: { name: string; staffage: Triple; neutral: Triple }[];
  frames: (Frame & { name: string; translation: Triple; basis: [Triple, Triple, Triple] })[];
  relative: { name: string; parent: Frame; child: Frame; translation: Triple; basis: [Triple, Triple, Triple] }[];
  transforms: { name: string; transform: { translation?: Triple; rotation?: [number, number, number, number]; scale?: Triple } | null; repeat: { count: number; translation?: Triple; rotationAxis?: Triple; rotationRad?: number; origin?: Triple } | null }[];
  probes: Triple[];
  loft: { solid: string; boundsBoneLocal: { min: Triple; max: Triple }; toleranceM: number };
  loftAxes: { base: string; path: Triple[]; rx: number; ry: number; toleranceM: number; cases: { name: string; path?: Triple[]; toleranceM?: number; rotation: [number, number, number, number] | null; rx: Triple; ry: Triple; boundsBoneLocal: { min: Triple; max: Triple } }[] };
};

const vectors = fixture<Vectors>("🧊️model-frame");
const near = (a: readonly number[], b: readonly number[], eps = 1e-9): void => void a.forEach((v, i) => expect(Math.abs(v - b[i]!), `${a} vs ${b}`).toBeLessThanOrEqual(eps));
const FINE = { chordM: 0.002, minSegments: 64, maxSegments: 64 };

const matrixOf = (t?: { translation?: readonly number[]; rotation?: readonly number[]; scale?: readonly number[] } | null): Matrix4 =>
  new Matrix4().compose(new Vector3(...(t?.translation ?? [0, 0, 0])), new Quaternion(...((t?.rotation ?? [0, 0, 0, 1]) as [number, number, number, number])).normalize(), new Vector3(...(t?.scale ?? [1, 1, 1])));

const stepOf = (r: NonNullable<Vectors["transforms"][number]["repeat"]>): Matrix4 => {
  const origin = new Vector3(...(r.origin ?? [0, 0, 0]));
  const turn = new Matrix4().makeTranslation(origin).multiply(new Matrix4().makeRotationAxis(new Vector3(...(r.rotationAxis ?? [0, 1, 0])).normalize(), r.rotationRad ?? 0)).multiply(new Matrix4().makeTranslation(origin.clone().negate()));
  return new Matrix4().makeTranslation(new Vector3(...(r.translation ?? [0, 0, 0]))).multiply(turn);
};

const mirror = new Matrix4().makeScale(1, 1, -1);

const round = (value: number): number => Math.round(value * 1e9) / 1e9;
const rounded = (values: readonly number[]): number[] => values.map((value) => round(value) + 0);
const canonical = (q: readonly number[]): number[] => {
  const sign = (q.find((value) => Math.abs(value) > 1e-6) ?? 1) < 0 ? -1 : 1;
  return rounded(q.map((value) => value * sign));
};

const pointRows = () => ({ points: vectors.points.map((p) => [p.name, rounded(toNeutral(p.staffage))]), pseudo: vectors.pseudo.map((p) => [p.name, rounded(pseudoToNeutral(p.staffage))]) });
const frameRows = () => vectors.frames.map((frame) => {
  const basis = basisOf(frame);
  return { name: frame.name, basis: rounded(basis.flat()), translation: rounded(toNeutral(frame.o)), quaternion: canonical(quaternionOf(basis)) };
});
const relativeRows = () => vectors.relative.map(({ name, parent, child }) => {
  const inverse = inverseBasis(basisOf(parent));
  const delta = toNeutral(child.o).map((v, i) => v - toNeutral(parent.o)[i]!) as Triple;
  return { name, translation: rounded(rotate(inverse, delta)), basis: rounded(multiply(inverse, basisOf(child)).flat()) };
});

const frameChecks: Check[] = vectors.frames.map((frame): Check => [`handed ${frame.name}`, () => {
  const basis = basisOf(frame);
  const q = quaternionOf(basis);
  const oracle = new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(new Vector3(...frame.basis[0]), new Vector3(...frame.basis[1]), new Vector3(...frame.basis[2])));
  expect(Math.abs(q[0] * oracle.x + q[1] * oracle.y + q[2] * oracle.z + q[3] * oracle.w)).toBeCloseTo(1, 12);
  expect(Math.hypot(...q)).toBeCloseTo(1, 12);
  const x = new Vector3(...basis[0]), y = new Vector3(...basis[1]), z = new Vector3(...basis[2]);
  near(x.clone().cross(y).toArray(), z.toArray());
  for (const [axis, column] of [[[1, 0, 0], basis[0]], [[0, 1, 0], basis[1]], [[0, 0, 1], basis[2]]] as const) near(new Vector3(...axis).applyQuaternion(new Quaternion(...q)).toArray(), column, 1e-12);
}]);

const rigChecks: Check[] = [["every local placement of the sample rig equals the solved rest frames", () => {
  const asset = sampleFigure();
  const rest = restFrames(asset.rig);
  const nodes = skeletonOf(asset);
  const world = new Map<string, Matrix4>();
  for (const node of nodes) {
    const local = new Matrix4().compose(new Vector3(...node.translation), new Quaternion(...(node.rotation as [number, number, number, number])), new Vector3(1, 1, 1));
    world.set(node.id, node.parent === null ? local : world.get(node.parent)!.clone().multiply(local));
  }
  for (const bone of asset.rig.bones) {
    const f = rest[bone.id]!.frame;
    const expected = new Matrix4().makeBasis(new Vector3(...basisOf(f)[0]), new Vector3(...basisOf(f)[1]), new Vector3(...basisOf(f)[2])).setPosition(new Vector3(...toNeutral(f.o)));
    near(world.get(bone.id)!.toArray(), expected.toArray(), 1e-9);
  }
  expect(placementsOf(asset, Object.fromEntries(Object.entries(rest).map(([id, s]) => [id, s.frame])))[asset.rig.root]!.translation).toEqual(skeletonOf(asset)[0]!.translation);
}]];

const transformChecks: Check[] = vectors.transforms.map(({ name, transform, repeat }): Check => [`mirrors ${name}`, () => {
  const t = mirrorTransform(transform ?? undefined);
  const r = mirrorRepeat(repeat ?? undefined);
  const ours = matrixOf(t);
  const expected = mirror.clone().multiply(matrixOf(transform));
  const count = repeat?.count ?? 1;
  const stepExpected = repeat === null ? new Matrix4() : stepOf(repeat);
  const stepOurs = r === undefined ? new Matrix4() : stepOf(r as never);
  let copyExpected = new Matrix4();
  let copyOurs = new Matrix4();
  for (let k = 0; k < count; k++) {
    for (const probe of vectors.probes) {
      const want = new Vector3(...probe).applyMatrix4(expected).applyMatrix4(new Matrix4()).toArray();
      const wantCopy = new Vector3(...probe).applyMatrix4(matrixOf(transform)).applyMatrix4(copyExpected).applyMatrix4(mirror).toArray();
      const got = new Vector3(...probe).applyMatrix4(ours).applyMatrix4(copyOurs).toArray();
      if (k === 0) near(new Vector3(...probe).applyMatrix4(ours).toArray(), want, 1e-12);
      near(got, wantCopy, 1e-12);
    }
    copyExpected = stepExpected.clone().multiply(copyExpected);
    copyOurs = stepOurs.clone().multiply(copyOurs);
  }
}]);

const worldChecks: Check[] = ["sample-figure", "dairy-cow", "bookshelf", "toaster"].map((id): Check => [id, async () => {
  const asset = id === "sample-figure" ? sampleFigure() : catalogAssetsWithVolume([id]).find((a) => a.id === id);
  if (asset === undefined) return;
  const document = await modelOf(asset, { style: "realistic", scale: 50, view: "light-solid", poses: [asset.presentation.defaultPose], clips: [], at: { kind: "pose", pose: asset.presentation.defaultPose } });
  const nodes = skeletonOf(asset);
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose });
  const states = [
    { frames: Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([k, v]) => [k, v.frame])), world: restWorldMatrices(nodes), weighted: true },
    { frames: Object.fromEntries(Object.entries(state.bones).map(([k, b]) => [k, { o: [b.frame.o.x, b.frame.o.y, b.frame.o.z], u: [b.frame.u.x, b.frame.u.y, b.frame.u.z], v: [b.frame.v.x, b.frame.v.y, b.frame.v.z], w: [b.frame.w.x, b.frame.w.y, b.frame.w.z] }])), world: new Map(Object.entries(poseModel(document, asset.presentation.defaultPose).world)), weighted: false },
  ];
  for (const { frames, world, weighted } of states) {
    for (const solid of bodyOf(asset, 50)) {
      if (!weighted && solid.weights !== undefined) continue;
      const raw = tessellateSolid({ ...solid, node: solid.bone } as never, FINE);
      const ours = tessellateSolid(solidOf(solid, "m"), FINE);
      expect(ours.positions.length, solid.id).toBe(raw.positions.length);
      const f = (frames as Record<string, Frame>)[solid.bone]!;
      const frame = new Matrix4().makeBasis(new Vector3(...f.u), new Vector3(...f.v), new Vector3(...f.w)).setPosition(new Vector3(...f.o));
      for (let i = 0; i < raw.positions.length; i += 3) {
        const staffage = new Vector3(raw.positions[i], raw.positions[i + 1], raw.positions[i + 2]).applyMatrix4(frame);
        near(transformPoint(world.get(solid.bone)!, [ours.positions[i]!, ours.positions[i + 1]!, ours.positions[i + 2]!]), [staffage.z, staffage.y, staffage.x], 1e-8);
      }
      const at = (i: number): Vector3 => new Vector3(ours.positions[i * 3], ours.positions[i * 3 + 1], ours.positions[i * 3 + 2]);
      let volume = 0;
      for (let t = 0; t < ours.indices.length; t += 3) volume += at(ours.indices[t]!).dot(at(ours.indices[t + 1]!).cross(at(ours.indices[t + 2]!))) / 6;
      expect(volume, `${asset.id}/${solid.id} outward`).toBeGreaterThan(0);
    }
  }
}]);

const loftChecks: Check[] = [["torso loft sections", () => {
  const asset = sampleFigure();
  const solid = bodyOf(asset, 50).find((s) => s.id === vectors.loft.solid)!;
  expect(solid.kind).toBe("loft");
  const geometry = tessellateSolid(solidOf(solid, "m"), FINE);
  const box = new Box3();
  for (let i = 0; i < geometry.positions.length; i += 3) box.expandByPoint(new Vector3(geometry.positions[i], geometry.positions[i + 1], -geometry.positions[i + 2]!));
  const { min, max } = vectors.loft.boundsBoneLocal;
  near(box.min.toArray(), min, vectors.loft.toleranceM);
  near(box.max.toArray(), max, vectors.loft.toleranceM);
}]];

const axisChecks: Check[] = vectors.loftAxes.cases.map((c): Check => [c.name, () => {
  const { base, rx, ry } = vectors.loftAxes;
  const [path, toleranceM] = [c.path ?? vectors.loftAxes.path, c.toleranceM ?? vectors.loftAxes.toleranceM];
  const solid = { ...bodyOf(sampleFigure(), 50).find((s) => s.id === base)!, sections: path.map((at) => ({ at, rx, ry, ...(c.rotation ? { rotation: c.rotation } : {}) })) };
  const geometry = tessellateSolid(solidOf(solid as never, "m"), FINE);
  const box = new Box3();
  for (let i = 0; i < geometry.positions.length; i += 3) box.expandByPoint(new Vector3(geometry.positions[i], geometry.positions[i + 1], -geometry.positions[i + 2]!));
  near(box.min.toArray(), c.boundsBoneLocal.min, toleranceM);
  near(box.max.toArray(), c.boundsBoneLocal.max, toleranceM);
  if (c.rotation === null) return;
  const turn = new Quaternion(...c.rotation);
  near(new Vector3(1, 0, 0).applyQuaternion(turn).toArray().map(Math.abs), c.rx, toleranceM);
  near(new Vector3(0, 1, 0).applyQuaternion(turn).toArray().map(Math.abs), c.ry, toleranceM);
}]);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "reflection-points": {
      subject: () => ({ projection: pointRows() }),
      oracle: () => ({ projection: { points: vectors.points.map((p) => [p.name, rounded(p.neutral)]), pseudo: vectors.pseudo.map((p) => [p.name, rounded(p.neutral)]) } }),
    },
    "bone-frame-node": {
      subject: () => ({ projection: { frames: frameRows(), checks: claimed(frameChecks) } }),
      oracle: async () => ({
        projection: {
          frames: vectors.frames.map((frame) => ({
            name: frame.name,
            basis: rounded(frame.basis.flat()),
            translation: rounded(frame.translation),
            quaternion: canonical(new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(new Vector3(...frame.basis[0]), new Vector3(...frame.basis[1]), new Vector3(...frame.basis[2]))).toArray()),
          })),
          checks: await judge(frameChecks),
        },
      }),
    },
    "child-placement": {
      subject: () => ({ projection: { relative: relativeRows(), rig: claimed(rigChecks) } }),
      oracle: async () => ({ projection: { relative: vectors.relative.map(({ name, translation, basis }) => ({ name, translation: rounded(translation), basis: rounded(basis.flat()) })), rig: await judge(rigChecks) } }),
    },
    "mirrored-transform": {
      subject: () => ({ projection: claimed(transformChecks) }),
      oracle: async () => ({ projection: await judge(transformChecks) }),
    },
    "solids-reach-world": {
      subject: () => ({ projection: claimed(worldChecks) }),
      oracle: async () => ({ projection: await judge(worldChecks) }),
    },
    "loft-keeps-sections": {
      subject: () => ({ projection: claimed(loftChecks) }),
      oracle: async () => ({ projection: await judge(loftChecks) }),
    },
    "loft-semi-axes": {
      subject: () => ({ projection: claimed(axisChecks) }),
      oracle: async () => ({ projection: await judge(axisChecks) }),
    },
  },
});
