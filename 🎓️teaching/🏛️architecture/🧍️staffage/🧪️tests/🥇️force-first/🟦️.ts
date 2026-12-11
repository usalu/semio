/** 🥇️ Subject of the force-first support solution: `solveForceFirst` against the plain projection; numpy (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🥇️force-first/🔣️.json — the seeded stiffness matrices and wrenches
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { solveForceFirst, solveSemiDefinite } from "../../🔨️modules/🏗️structure/🟦️.ts";

type Row = { readonly d: readonly number[]; readonly k: number };
type Vectors = { readonly tolerance: number; readonly cases: { readonly name: string; readonly rank: number; readonly rows: readonly Row[]; readonly f: readonly number[] }[] };
const vectors = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🥇️force-first/🔣️.json", import.meta.url), "utf8")) as Vectors;
const stiffness = (rows: readonly Row[]): number[][] => Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (__, j) => rows.reduce((sum, row) => sum + row.k * row.d[i]! * row.d[j]!, 0)));
const times = (k: readonly (readonly number[])[], u: readonly number[]): number[] => k.map((row) => row.reduce((sum, value, i) => sum + value * u[i]!, 0));
const force = (at: readonly number[], d: readonly number[]): number[] => [...d, at[1]! * d[2]! - at[2]! * d[1]!, at[2]! * d[0]! - at[0]! * d[2]!, at[0]! * d[1]! - at[1]! * d[0]!];
const round = (value: number): number => Math.round(value * 1e9) / 1e9;
const closeTo = (actual: number, expected: number, digits: number): void => assert.ok(Math.abs(actual - expected) < 0.5 * 10 ** -digits, `${actual} is not close to ${expected}`);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "wall-hung-boiler": {
      subject: () => {
        const rail = [0, 0.3325, 0];
        const rest = [0, -0.3325, 0];
        const k = stiffness([{ d: force(rail, [1, 0, 0]), k: 1 }, { d: force(rail, [0, 1, 0]), k: 1 }, { d: force(rail, [0, 0, 1]), k: 1 }, { d: force(rest, [0, 0, 1]), k: 1 }]);
        const weight = force([0.0000672, 0.0063, -0.165], [0, -291.7478375, 0]);
        const solved = solveForceFirst(k, weight);
        const left = times(k, solved.u).map((value, i) => weight[i]! - value);
        for (const i of [0, 1, 2]) assert.ok(Math.abs(left[i]!) < 1e-9);
        closeTo(left[5]!, -291.7478375 * 0.0000672, 9);
        closeTo(solved.unbalanced, 291.7478375 * 0.0000672, 9);
        const plain = times(k, solveSemiDefinite(k, weight).u).map((value, i) => weight[i]! - value);
        assert.ok(Math.abs(plain[0]!) > 1e-3);
        return { projection: { forceBalanced: true, momentResidual: round(left[5]!), unbalanced: round(solved.unbalanced), plainLeavesForce: Math.abs(plain[0]!) > 1e-3 } };
      },
    },
    "seeded-supports": {
      subject: () => {
        assert.deepEqual(new Set(vectors.cases.map((c) => c.rank)), new Set([1, 2, 3, 4, 5]));
        const projection = vectors.cases.map((c) => {
          const k = stiffness(c.rows);
          const solved = solveForceFirst(k, c.f);
          const given = times(k, solved.u);
          const left = (u: readonly number[]): number => Math.hypot(...times(k, u).slice(0, 3).map((value, i) => c.f[i]! - value));
          const never = left(solved.u) <= left(solveSemiDefinite(k, c.f).u) + 1e-9 * (1 + Math.hypot(...c.f));
          assert.ok(never, c.name);
          return { name: c.name, rank: c.rank, wrench: given.map(round), neverMoreForceThanPlain: never };
        });
        return { projection };
      },
    },
    "full-rank": {
      subject: () => {
        const k = stiffness([[1, 0, 0], [0, 1, 0], [0, 0, 1]].flatMap((d) => [{ d: force([0.3, 0, 0.2], d), k: 1 }, { d: force([-0.4, 0.1, -0.3], d), k: 0.5 }, { d: force([0.1, 0.5, 0.4], d), k: 2 }]));
        const f = [12, -340, 5, 7, -3, 21];
        const [first, plain] = [solveForceFirst(k, f), solveSemiDefinite(k, f)];
        first.u.forEach((value, i) => closeTo(value, plain.u[i]!, 9));
        assert.ok(first.unbalanced < 1e-9);
        return { projection: { u: first.u.map(round), unbalancedZero: first.unbalanced < 1e-9 } };
      },
    },
  },
});
