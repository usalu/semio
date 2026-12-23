/** 🔮️ Independent oracle of the restore refusal fixture: two inputs match when their canonical sets are equal. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🚪️restore-refusal/🔣️.json";

type Problem = { weights: number[]; nodes: number; pins: number[][]; domains: (number[] | null)[] | null; scope: number[] | null };
type Case = { id: string; inputs: Partial<Problem>; declare?: number[] | null; refusal: string | null };

//#region 🔮️Oracle
const problem = fixture.problem as unknown as Problem;
const set = (values: string[]) => JSON.stringify([...new Set(values)].sort());
const pins = (of: Problem) => set(of.pins.filter(([node]) => node! < of.nodes).map(([node, pattern]) => `${node}:${pattern}`));
const restrictions = (of: Problem) => set(Array.from({ length: of.nodes }, (_, node) => (of.domains?.[node] ?? [...of.weights.keys()]).map(pattern => `${node}:${pattern}`)).flat());
const scope = (nodes: number[] | null) => (nodes === null ? "all" : set(nodes.filter(node => node < problem.nodes).map(String)));

function verdict(entry: Case): string | null {
  const restored = { ...problem, ...entry.inputs };
  if (pins(restored) !== pins(problem)) return "pins";
  if ("declare" in entry && scope(entry.declare!) !== scope(problem.scope)) return "scope";
  if (restrictions(restored) !== restrictions(problem)) return "restrictions";
  return null;
}
//#endregion 🔮️Oracle

//#region 🧪️Cases
describe("wfc engine restore refusal fixture", () => {
  for (const entry of fixture.cases as Case[]) {
    test(entry.id, () => {
      expect(verdict(entry)).toBe(entry.refusal);
    });
  }
});
//#endregion 🧪️Cases
