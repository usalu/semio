/** 🔮️ Independent oracle of the resume fixture: certifies that each case backtracks, drifts and solves as declared. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔁️resume/🔣️.json";

type Case = { id: string; weights: number[]; allowed: number[][]; nodes: number; edges: number[][]; scope: number[] | null; satisfiable: boolean; deadEnd: boolean; drifts: boolean };

//#region 🔮️Oracle
function closure(problem: Case, start: number[][]): number[][] | null {
  const domains = start.map(domain => [...domain]);
  const touches = (a: number, b: number) => problem.allowed.some(([x, y]) => (x === a && y === b) || (x === b && y === a));
  for (let changed = true; changed; ) {
    changed = false;
    for (const [a, b] of problem.edges.flatMap(([a, b]) => [[a!, b!], [b!, a!]])) {
      const kept = domains[a!]!.filter(value => domains[b!]!.some(other => touches(value, other)));
      if (kept.length !== domains[a!]!.length) {
        domains[a!] = kept;
        changed = true;
      }
    }
  }
  return domains.some(domain => domain.length === 0) ? null : domains;
}

function explore(problem: Case): { satisfiable: boolean; deadEnd: boolean } {
  const scope = problem.scope ?? [...Array(problem.nodes).keys()];
  let deadEnd = false;
  const search = (domains: number[][]): boolean => {
    const node = scope.find(candidate => domains[candidate]!.length > 1);
    if (node === undefined) return true;
    let found = false;
    for (const value of domains[node]!) {
      const next = closure(problem, domains.map((domain, index) => (index === node ? [value] : domain)));
      const solved = next !== null && search(next);
      if (!solved) deadEnd = true;
      found ||= solved;
    }
    return found;
  };
  const start = closure(problem, Array.from({ length: problem.nodes }, () => [...problem.weights.keys()]));
  return { satisfiable: start !== null && search(start), deadEnd };
}

function drifts(weights: number[]): boolean {
  const sum = (values: number[]) => values.reduce((total, value) => total + value, 0);
  return weights.some((removed, index) => sum(weights) - removed !== sum(weights.filter((_, other) => other !== index)));
}
//#endregion 🔮️Oracle

//#region 🧪️Cases
describe("wfc engine resume fixture", () => {
  for (const problem of fixture.cases as Case[]) {
    test(problem.id, () => {
      expect({ ...explore(problem), drifts: drifts(problem.weights) }).toEqual({ satisfiable: problem.satisfiable, deadEnd: problem.deadEnd, drifts: problem.drifts });
    });
  }
});
//#endregion 🧪️Cases
