/** ⚖️ Equilibrium of seeded random rigid trees: residual below 1e-9 relative, reactions equal to the numpy oracle, joint loads and member cuts consistent with the subtree resultants.
 *
 * @see ./🐍️.py — the numpy oracle that writes `🧫️fixtures/⚖️equilibrium/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { buildState, loadCase, near, type StructureCase } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";

type Tree = StructureCase & { kindOfSupports: string };
const fixture = loadCase("⚖️equilibrium") as unknown as { trees: Tree[]; oracle: { values: Record<string, { fxN: number; fyN: number; momentNm: number }[]> } };

const solved = (tree: Tree) => {
  const result = solveStructure(buildState(tree));
  const forces = [...result.segmentWeights, ...result.applied];
  const scale = 1 + forces.reduce((a, f) => a + Math.hypot(f.fxN, f.fyN), 0);
  const moments = 1 + forces.reduce((a, f) => a + Math.abs(f.at.x * f.fyN - f.at.y * f.fxN) + Math.abs(f.mzNm), 0);
  return { result, scale, moments };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "support-families": {
      subject: () => {
        assert.ok(fixture.trees.length >= 18);
        assert.deepEqual(new Set(fixture.trees.map((t) => t.kindOfSupports)), new Set(["fixed", "pin-roller", "three-pins"]));
        return { projection: { atLeast18Trees: true, families: ["fixed", "pin-roller", "three-pins"] } };
      },
    },
    residual: {
      subject: () => ({
        projection: fixture.trees.map((tree) => {
          const { result, scale, moments } = solved(tree);
          assert.ok(Math.hypot(result.residual.fxN, result.residual.fyN) / scale < 1e-9, tree.case);
          assert.ok(Math.abs(result.residual.mzNm) / moments < 1e-9, tree.case);
          return { case: tree.case, residualVanishes: true };
        }),
      }),
    },
    "oracle-reactions": {
      subject: () => ({
        projection: fixture.trees.map((tree) => {
          const { result, scale, moments } = solved(tree);
          const expected = fixture.oracle.values[tree.case]!;
          result.reactions.forEach((r, i) => {
            assert.ok(near(r.fxN, expected[i]!.fxN, 1e-9, 1e-9 * scale), tree.case);
            assert.ok(near(r.fyN, expected[i]!.fyN, 1e-9, 1e-9 * scale), tree.case);
            if (tree.kindOfSupports === "fixed") assert.ok(near(r.mzNm, expected[i]!.momentNm, 1e-9, 1e-9 * moments), tree.case);
          });
          return { case: tree.case, reactionsMatch: true };
        }),
      }),
    },
    "joint-balance": {
      subject: () => ({
        projection: fixture.trees.map((tree) => {
          const { result, scale } = solved(tree);
          for (const b of tree.bones) {
            const own = [...result.segmentWeights, ...result.applied].filter((f) => f.bone === b.id);
            const kids = tree.bones.filter((c) => c.parent === b.id).map((c) => result.joints[c.id]!);
            const reactions = result.reactions.filter((r) => tree.anchors.find((a) => a.id === r.anchor)!.bone === b.id);
            if (!b.parent) continue;
            const expectedFy = kids.reduce((a, j) => a + j.fyN, 0) - own.reduce((a, f) => a + f.fyN, 0) - reactions.reduce((a, r) => a + r.fyN, 0);
            assert.ok(near(result.joints[b.id]!.fyN, expectedFy, 1e-9, 1e-9 * scale), `${tree.case}/${b.id}`);
          }
          return { case: tree.case, jointsBalance: true };
        }),
      }),
    },
    "root-cut": {
      subject: () => ({
        projection: fixture.trees.map((tree) => {
          const { result, scale, moments } = solved(tree);
          const first = result.members[tree.bones[0]!.id]!.stations[0]!;
          assert.ok(Math.hypot(first.axialN, first.shearN) / scale < 1e-9, tree.case);
          assert.ok(Math.abs(first.momentNm) / moments < 1e-9, tree.case);
          return { case: tree.case, rootCutVanishes: true };
        }),
      }),
    },
    "member-stations": {
      subject: () => ({
        projection: fixture.trees.map((tree) => {
          for (const m of Object.values(solved(tree).result.members)) assert.ok(m.stations.length >= 24, tree.case);
          return { case: tree.case, atLeast24Stations: true };
        }),
      }),
    },
  },
});
