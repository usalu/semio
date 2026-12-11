/** 🏗️ Seeded three-dimensional rigid trees (lateral offsets, sagittal angles, abduction, twist, loads with all force components and couples) against numpy: the root reaction, every joint load and member cuts, in all six components, with explicit left-handed to right-handed conversion in the oracle.
 *
 * The subject answers with the owned solver and the stored oracle values, one boolean per tree; `🐍️.py` answers the same statements with numpy.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the numpy oracle that writes `🧫️fixtures/🏗️rigid-trees-3d/🔣️.json`
 * @see https://numpy.org/doc/stable/reference/generated/numpy.cross.html
 */
import { ok } from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, type StructureCase } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

type Row = Record<string, number>;
type Tree = { readonly joints: Record<string, Row>; readonly stations: Record<string, Row[]>; readonly reaction: Row; readonly frames: Record<string, { origin: number[]; u: number[]; v: number[]; w: number[] }> };
const fixture = loadCase("🏗️rigid-trees-3d") as unknown as { trees: StructureCase[]; oracle: { values: Record<string, Tree> } };
const FORCE = ["fxN", "fyN", "fzN"] as const;
const MOMENT = ["mxNm", "myNm", "mzNm"] as const;
const CUT = ["axialN", "shearN", "shearZN", "torsionNm", "momentNm", "momentLateralNm"] as const;

function prepare(tree: StructureCase) {
  const expected = fixture.oracle.values[tree.case]!;
  const state = buildState(tree);
  const result = solveStructure(state);
  const scale = 1 + [...result.segmentWeights, ...result.applied].reduce((a, f) => a + Math.hypot(f.fxN, f.fyN, f.fzN) + Math.hypot(f.mxNm, f.myNm, f.mzNm), 0);
  const close = (a: number, b: number, tol = 1e-9): boolean => Math.abs(a - b) <= tol * Math.max(scale, Math.abs(b));
  return { expected, state, result, scale, close };
}

const perTree = (check: (tree: StructureCase) => void): { projection: Record<string, boolean> } => ({
  projection: Object.fromEntries(fixture.trees.map((tree) => { check(tree); return [tree.case, true]; })),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "tree-coverage": {
      subject: () => {
        ok(fixture.trees.length >= 8);
        return perTree((tree) => {
          ok(tree.bones.some((b) => (b as { z?: number }).z !== undefined && Math.abs((b as { z?: number }).z!) > 0.01));
          ok(tree.bones.some((b) => Math.abs((b as { abductionDeg?: number }).abductionDeg ?? 0) > 5));
          ok(tree.bones.some((b) => Math.abs((b as { twistDeg?: number }).twistDeg ?? 0) > 5));
        });
      },
    },
    "bone-frames": {
      subject: () => perTree((tree) => {
        const { expected, state } = prepare(tree);
        for (const [id, f] of Object.entries(expected.frames)) {
          const frame = state.bones[id]!.frame;
          [frame.o, frame.u, frame.v, frame.w].forEach((vec, i) => [vec.x, vec.y, vec.z].forEach((c, k) => ok(Math.abs(c - [f.origin, f.u, f.v, f.w][i]![k]!) < 1e-9, `${tree.case} ${id}`)));
        }
      }),
    },
    "root-reaction": {
      subject: () => perTree((tree) => {
        const { expected, result, scale, close } = prepare(tree);
        const r = result.reactions[0]!;
        for (const key of [...FORCE, ...MOMENT]) ok(close(r[key], expected.reaction[key]!), `${key}: ${r[key]} vs ${expected.reaction[key]}`);
        for (const [key, v] of Object.entries(result.residual)) ok(Math.abs(v) / scale < 1e-9, key);
      }),
    },
    "joint-loads": {
      subject: () => perTree((tree) => {
        const { expected, result, close } = prepare(tree);
        for (const [id, e] of Object.entries(expected.joints)) {
          const j = result.joints[id]!;
          for (const key of [...FORCE, ...MOMENT, "axialN", "shearN", "shearZN", "torsionNm", "momentNm", "momentLateralNm"] as const) ok(close(j[key], e[key]!), `${id} ${key}: ${j[key]} vs ${e[key]}`);
        }
      }),
    },
    "member-cuts": {
      subject: () => perTree((tree) => {
        const { expected, result, close } = prepare(tree);
        for (const [id, rows] of Object.entries(expected.stations)) {
          const stations = result.members[id]!.stations;
          for (const e of rows) {
            const s = stations.filter((x) => Math.abs(x.s - e.s!) < 1e-9).at(-1)!;
            for (const key of CUT) ok(close(s[key], e[key]!), `${id} ${key} at ${e.s}: ${s[key]} vs ${e[key]}`);
          }
        }
      }),
    },
  },
});
