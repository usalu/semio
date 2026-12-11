/** 🦴️ Subject of the forward kinematics of a two-link arm against hand-computed vectors; gl-matrix `mat2d` and d3-hierarchy are the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🦴️forward-kinematics/🔣️.json — the vectors
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { glMatrix, mat2d, vec2 } from "gl-matrix";
import { stratify } from "d3-hierarchy";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Rig } from "../../🧬️schema/🟦️.ts";
import { apply, compose, invert, parentFirstOrder, solveRig } from "../../🔨️modules/🦴️rig/🟦️.ts";

type Placement = { x: number; y: number; angleDeg: number };
type Offset = { angleDeg?: number; dx?: number; dy?: number };
type Case = { name: string; root: Placement; offsets: Record<string, Offset>; expected: Record<string, { origin: number[]; tip: number[]; angleDeg: number }> };
const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🦴️forward-kinematics/🔣️.json", import.meta.url), "utf8"));
const rig = fixture.rig as Rig;
glMatrix.setMatrixArrayType(Array);
const round = (value: number): number => Math.round(value * 1e9) / 1e9;
const closeTo = (actual: number, expected: number, digits: number): void => assert.ok(Math.abs(actual - expected) < 0.5 * 10 ** -digits, `${actual} is not close to ${expected}`);
const angleOf = (m: readonly number[]): number => (((Math.atan2(m[1]!, m[0]!) * 180) / Math.PI + 360) % 360);
const BROKEN = (): { name: string; rig: Rig }[] => [
  { name: "missing-parent", rig: { ...rig, bones: rig.bones.map((b) => (b.id === "elbow" ? { ...b, parent: "nowhere" } : b)) } },
  { name: "root-with-parent", rig: { ...rig, bones: rig.bones.map((b) => (b.id === "shoulder" ? { ...b, parent: "plate" } : b)) } },
  { name: "cycle", rig: { ...rig, bones: rig.bones.map((b) => (b.id === "elbow" ? { ...b, parent: "plate" } : b)) } },
  { name: "second-root", rig: { ...rig, bones: [...rig.bones, { ...rig.bones[1]!, id: "second-root", parent: null }] } },
];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "named-cases": {
      subject: () => ({
        projection: (fixture.cases as Case[]).map((c) => {
          const world = solveRig(rig, c.offsets, c.root);
          return Object.fromEntries(Object.entries(c.expected).map(([id, e]) => {
            const bone = rig.bones.find((b) => b.id === id)!;
            const origin = apply(world[id]!, 0, 0);
            const tip = apply(world[id]!, bone.lengthM, 0);
            closeTo(origin.x, e.origin[0]!, 12);
            closeTo(origin.y, e.origin[1]!, 12);
            closeTo(tip.x, e.tip[0]!, 12);
            closeTo(tip.y, e.tip[1]!, 12);
            closeTo(angleOf(world[id]!), (e.angleDeg + 360) % 360, 9);
            return [id, { origin: [round(origin.x), round(origin.y)], tip: [round(tip.x), round(tip.y)], angleDeg: round(angleOf(world[id]!)) }];
          }));
        }),
      }),
      oracle: () => ({
        projection: (fixture.cases as Case[]).map((c) => {
          const world: Record<string, mat2d> = {};
          for (const bone of rig.bones) {
            const offset = c.offsets[bone.id] ?? {};
            const m = mat2d.create();
            if (bone.parent === null) {
              mat2d.translate(m, m, [c.root.x, c.root.y]);
              mat2d.rotate(m, m, (c.root.angleDeg * Math.PI) / 180);
            } else mat2d.copy(m, world[bone.parent]!);
            const joint = bone.joint as { type: string; minDeg?: number; maxDeg?: number; axisDeg?: number; minM?: number; maxM?: number };
            let angle = bone.angleDeg;
            let travel = [0, 0];
            if (joint.type === "revolute") angle += Math.min(joint.maxDeg!, Math.max(joint.minDeg!, offset.angleDeg ?? 0));
            if (joint.type === "prismatic") {
              const axis = (joint.axisDeg! * Math.PI) / 180;
              const along = Math.min(joint.maxM!, Math.max(joint.minM!, (offset.dx ?? 0) * Math.cos(axis) + (offset.dy ?? 0) * Math.sin(axis)));
              travel = [along * Math.cos(axis), along * Math.sin(axis)];
            }
            mat2d.translate(m, m, [bone.x + travel[0]!, bone.y + travel[1]!]);
            mat2d.rotate(m, m, (angle * Math.PI) / 180);
            world[bone.id] = m;
          }
          return Object.fromEntries(Object.keys(c.expected).map((id) => {
            const bone = rig.bones.find((b) => b.id === id)!;
            const origin = vec2.transformMat2d(vec2.create(), [0, 0], world[id]!);
            const tip = vec2.transformMat2d(vec2.create(), [bone.lengthM, 0], world[id]!);
            return [id, { origin: [round(origin[0]!), round(origin[1]!)], tip: [round(tip[0]!), round(tip[1]!)], angleDeg: round(angleOf(world[id]!)) }];
          }));
        }),
      }),
    },
    "random-chain": {
      subject: () => {
        const world = solveRig(rig, { shoulder: { angleDeg: 33 }, elbow: { angleDeg: 71 }, slider: { dx: 0.13 } }, { x: 0.7, y: -0.2, angleDeg: 17 });
        return { projection: [...world.slider!].map(round) };
      },
      oracle: () => {
        const rad = (d: number) => (d * Math.PI) / 180;
        const m = mat2d.create();
        mat2d.translate(m, m, [0.7, -0.2]);
        mat2d.rotate(m, m, rad(17));
        mat2d.rotate(m, m, rad(33));
        mat2d.translate(m, m, [1, 0]);
        mat2d.rotate(m, m, rad(71));
        mat2d.translate(m, m, [0.5 + 0.13, 0]);
        return { projection: [...m].map(round) };
      },
    },
    "affine-algebra": {
      subject: () => {
        const { a, b, composeAB, applyPoint } = fixture.affine;
        assert.deepEqual(compose(a, b), composeAB);
        const p = apply(applyPoint.matrix, applyPoint.point[0], applyPoint.point[1]);
        assert.deepEqual([p.x, p.y], applyPoint.result);
        const m = compose(a, [0.6, 0.8, -0.8, 0.6, 1, 2]);
        const identity = compose(m, invert(m));
        [1, 0, 0, 1, 0, 0].forEach((v, i) => closeTo(identity[i]!, v, 12));
        assert.throws(() => invert([0, 0, 0, 0, 1, 1]), /singular/);
        let singular = false;
        try { invert([0, 0, 0, 0, 1, 1]); } catch (error) { singular = /singular/.test((error as Error).message); }
        return { projection: { compose: compose(a, b).map(round), point: [round(p.x), round(p.y)], identity: identity.map(round), singularRefused: singular } };
      },
      oracle: () => {
        const { a, b, applyPoint } = fixture.affine;
        const product = mat2d.multiply(mat2d.create(), a, b);
        const point = vec2.transformMat2d(vec2.create(), applyPoint.point, applyPoint.matrix);
        const m = mat2d.multiply(mat2d.create(), a, [0.6, 0.8, -0.8, 0.6, 1, 2]);
        const inverse = mat2d.invert(mat2d.create(), m)!;
        return { projection: { compose: [...product].map(round), point: [round(point[0]!), round(point[1]!)], identity: [...mat2d.multiply(mat2d.create(), m, inverse)].map(round), singularRefused: mat2d.invert(mat2d.create(), [0, 0, 0, 0, 1, 1]) === null } };
      },
    },
    "parent-first": {
      subject: () => {
        const order = parentFirstOrder({ ...rig, bones: [...rig.bones].reverse() }).map((b) => b.id);
        for (const bone of rig.bones) if (bone.parent !== null) assert.ok(order.indexOf(bone.parent) < order.indexOf(bone.id));
        const messages: Record<string, RegExp> = { "missing-parent": /missing parent/, "root-with-parent": /must not have a parent/, cycle: /cycle/, "second-root": /no parent but is not the rig root/ };
        const refused = Object.fromEntries(BROKEN().map((broken) => {
          assert.throws(() => parentFirstOrder(broken.rig), messages[broken.name]!);
          return [broken.name, true];
        }));
        return { projection: { parentFirst: true, refused } };
      },
      oracle: () => {
        const tree = (candidate: Rig) => stratify<{ id: string; parent: string | null }>().id((b) => b.id).parentId((b) => b.parent)(candidate.bones.map((b) => ({ id: b.id, parent: b.parent })));
        const root = tree({ ...rig, bones: [...rig.bones].reverse() });
        const seen = new Set<string>();
        let parentFirst = true;
        root.each((node) => {
          const parent = (node.data as { parent: string | null }).parent;
          if (parent !== null && !seen.has(parent)) parentFirst = false;
          seen.add(node.id!);
        });
        return { projection: { parentFirst, refused: Object.fromEntries(BROKEN().map((broken) => { try { tree(broken.rig); return [broken.name, false]; } catch { return [broken.name, true]; } })) } };
      },
    },
  },
});
