/** 🔮️ The oracle of the flow graph index: graphlib decides which wires close a cycle and what a node reaches, and a second
 * implementation of the ranked admission counts the wires it walks, on small cases and on chain, fan and grid graphs of
 * 2,000 nodes and 4,000 wires. */

import { alg, Graph } from "graphlib";
import { describe, expect, it } from "vitest";
import fixture from "./🧫️fixtures/🔣️.json";

type Wire = readonly [string, string];

function shapeWires(shape: string): Wire[] {
  const wires: Wire[] = [];
  const add = (from: number, to: number) => wires.push([`n${from}`, `n${to}`]);
  if (shape === "chain") {
    for (let i = 0; i < 1999; i += 1) add(i, i + 1);
    for (let i = 0; i < 1998; i += 1) add(i, i + 2);
    for (let i = 0; i < 3; i += 1) add(i, i + 3);
  } else if (shape === "fan") {
    for (let i = 1; i < 2000; i += 1) add(0, i);
    for (let i = 1; i < 1999; i += 1) add(i, 1999);
    for (let i = 1; i < 4; i += 1) add(i, i + 1);
  } else {
    for (let row = 0; row < 40; row += 1)
      for (let column = 0; column < 50; column += 1) {
        const at = row * 50 + column;
        if (column < 49) add(at, at + 1);
        if (row < 39) add(at, at + 50);
      }
    for (let at = 0, diagonals = 0; diagonals < 90; at += 1)
      if (at % 50 < 49) {
        add(at, at + 51);
        diagonals += 1;
      }
  }
  return wires;
}

function arranged(shape: string, arrangement: string): Wire[] {
  const wires = shapeWires(shape);
  if (arrangement === "lastFirst") return wires.reverse();
  if (arrangement === "turned") return wires.map(([from, to], index) => (index % 200 === 199 ? [to, from] : [from, to]));
  return wires;
}

function refusedByGraphlib(wires: readonly Wire[]): number[] {
  const kept = new Graph();
  const refused: number[] = [];
  wires.forEach(([from, to], index) => {
    if (from === to || (kept.hasNode(from) && kept.hasNode(to) && alg.preorder(kept, [to]).includes(from))) refused.push(index);
    else kept.setEdge(from, to);
  });
  return refused;
}

function reachedByGraphlib(wires: readonly Wire[], start: readonly string[]): string[] {
  const graph = new Graph();
  for (const [from, to] of wires) graph.setEdge(from, to);
  const found = [...new Set(start)].sort();
  const seen = new Set(found);
  for (let at = 0; at < found.length; at += 1)
    for (const next of graph.successors(found[at]!) ?? [])
      if (!seen.has(next)) {
        seen.add(next);
        found.push(next);
      }
  return found;
}

function rankedAdmission(wires: readonly Wire[]): { refused: number[]; visits: number } {
  const ids = new Map<string, number>();
  const id = (name: string) => ids.get(name) ?? ids.set(name, ids.size).get(name)!;
  const ends = wires.map(([from, to]) => [id(from), id(to)] as const);
  const count = ids.size;
  let visits = 0;
  const all: number[][] = Array.from({ length: count }, () => []);
  for (const [from, to] of ends) all[from]!.push(to);
  const rank = new Array<number>(count).fill(0);
  const seen = new Array<boolean>(count).fill(false);
  let free = count;
  for (let root = 0; root < count; root += 1) {
    if (seen[root]) continue;
    seen[root] = true;
    const stack: [number, number][] = [[root, 0]];
    while (stack.length) {
      const top = stack[stack.length - 1]!;
      const to = all[top[0]]![top[1]];
      if (to === undefined) {
        rank[top[0]] = --free;
        stack.pop();
        continue;
      }
      top[1] += 1;
      visits += 1;
      if (!seen[to]) {
        seen[to] = true;
        stack.push([to, 0]);
      }
    }
  }
  const out: number[][] = Array.from({ length: count }, () => []);
  const into: number[][] = Array.from({ length: count }, () => []);
  const byRank = (left: number, right: number) => rank[left]! - rank[right]!;
  const admit = (from: number, to: number): boolean => {
    if (from === to) return false;
    if (rank[from]! > rank[to]!) {
      const after = [to];
      const marked = new Set(after);
      for (let at = 0; at < after.length; at += 1)
        for (const next of out[after[at]!]!) {
          visits += 1;
          if (next === from) return false;
          if (rank[next]! < rank[from]! && !marked.has(next)) {
            marked.add(next);
            after.push(next);
          }
        }
      const before = [from];
      marked.add(from);
      for (let at = 0; at < before.length; at += 1)
        for (const previous of into[before[at]!]!) {
          visits += 1;
          if (rank[previous]! > rank[to]! && !marked.has(previous)) {
            marked.add(previous);
            before.push(previous);
          }
        }
      const moved = [...before.sort(byRank), ...after.sort(byRank)];
      const ranks = moved.map((node) => rank[node]!).sort((left, right) => left - right);
      moved.forEach((node, index) => (rank[node] = ranks[index]!));
    }
    out[from]!.push(to);
    into[to]!.push(from);
    return true;
  };
  return { refused: ends.flatMap(([from, to], index) => (admit(from, to) ? [] : [index])), visits };
}

describe("flow graph index oracle", () => {
  it("refuses the same wires and reaches the same nodes on the small cases", () => {
    for (const row of fixture.cases) {
      const wires = row.wires as unknown as Wire[];
      expect([row.name, refusedByGraphlib(wires)]).toEqual([row.name, row.refused]);
      expect([row.name, rankedAdmission(wires).refused]).toEqual([row.name, row.refused]);
      expect([row.name, reachedByGraphlib(wires, row.start)]).toEqual([row.name, row.reached]);
    }
  });

  it("stays within the visit bounds on graphs of 2,000 nodes and 4,000 wires", { timeout: 60_000 }, () => {
    for (const row of fixture.shapes) {
      const wires = arranged(row.shape, row.arrangement);
      expect([wires.length, new Set(wires.flat()).size]).toEqual([fixture.wires, fixture.nodes]);
      const ranked = rankedAdmission(wires);
      expect([row.shape, row.arrangement, ranked.refused]).toEqual([row.shape, row.arrangement, row.refused]);
      expect([row.shape, row.arrangement, refusedByGraphlib(wires)]).toEqual([row.shape, row.arrangement, row.refused]);
      expect(ranked.visits).toBeLessThanOrEqual(row.admissionVisits);
      expect(reachedByGraphlib(wires, ["n0"]).length).toBe(row.reachedFromFirst);
    }
  });
});
