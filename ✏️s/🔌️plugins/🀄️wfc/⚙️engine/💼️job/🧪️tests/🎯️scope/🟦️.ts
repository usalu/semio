/** 🔮️ Independent oracle of the scoped-solving fixture: naive arc consistency plus exhaustive choice over the scope. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🎯️scope/🔣️.json";

type Case = { id: string; weights: number[]; allowed: number[][]; nodes: number; edges: number[][]; pins: number[][]; domains: (number[] | null)[] | null; scope: number[] | null; outcomes: number[][][] };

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

function outcomes(problem: Case): number[][][] {
  const full = problem.weights.map((_, pattern) => pattern);
  const base = Array.from({ length: problem.nodes }, (_, node) => (problem.domains?.[node] ?? full).filter(value => problem.pins.every(([pinned, pattern]) => pinned !== node || pattern === value)));
  const scope = [...new Set(problem.scope ?? base.keys())].filter(node => node < problem.nodes);
  const found = new Map<string, number[][]>();
  const choose = (index: number, domains: number[][]) => {
    const closed = closure(problem, domains);
    if (!closed) return;
    if (index === scope.length) {
      found.set(JSON.stringify(closed), closed);
      return;
    }
    for (const value of closed[scope[index]!]!) choose(index + 1, closed.map((domain, node) => (node === scope[index] ? [value] : domain)));
  };
  choose(0, base);
  return [...found.keys()].sort().map(key => found.get(key)!);
}
//#endregion 🔮️Oracle

//#region 🧪️Cases
describe("wfc engine scope fixture", () => {
  for (const problem of fixture.cases as Case[]) {
    test(problem.id, () => {
      expect([...problem.outcomes].map(state => JSON.stringify(state)).sort()).toEqual(outcomes(problem).map(state => JSON.stringify(state)));
    });
  }
});
//#endregion 🧪️Cases
