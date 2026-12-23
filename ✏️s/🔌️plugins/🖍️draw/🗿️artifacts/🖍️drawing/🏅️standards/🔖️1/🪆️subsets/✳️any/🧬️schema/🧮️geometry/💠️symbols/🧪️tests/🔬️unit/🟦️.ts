/** 💠️ Symbol graph cases shared with Rust; graphlib independently finds cycles and orders definitions. */
import { expect, test } from "bun:test";
import { alg, Graph } from "graphlib";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/💠️symbols/🔣️.json";
import { analyseSymbols, SYMBOL_DEPTH_MAXIMUM, SYMBOL_EXPANDED_MAXIMUM, symbolWouldCycle, type SymbolUse } from "../../🟦️.ts";

const graph = (symbols: readonly SymbolUse[]) => {
  const result = new Graph();
  for (const symbol of symbols) result.setNode(symbol.id);
  for (const symbol of symbols) for (const target of symbol.instances) result.setEdge(symbol.id, target);
  return result;
};

test("limits", () => expect([SYMBOL_DEPTH_MAXIMUM, SYMBOL_EXPANDED_MAXIMUM]).toEqual([fixture.depthLimit, fixture.nodeLimit]));

for (const row of fixture.analysis) test(`analysis: ${row.name}`, () => {
  const symbols = row.symbols as SymbolUse[];
  const actual = analyseSymbols(symbols, row.roots);
  expect(alg.isAcyclic(graph(symbols))).toBe((row.expected as { fault?: string }).fault !== "cycle");
  if ("fault" in actual) {
    expect(actual).toEqual(row.expected as typeof actual);
    return;
  }
  const order = actual.order.map(index => symbols[index]!.id);
  expect({ ...actual, order }).toEqual(row.expected as unknown as { order: string[]; depth: number; expanded: number });
  for (const symbol of symbols) for (const target of symbol.instances) expect(order.indexOf(target)).toBeLessThan(order.indexOf(symbol.id));
});

test("a placement that would close a cycle", () => {
  for (const row of fixture.cycle) {
    const symbols = row.symbols as SymbolUse[];
    expect(symbolWouldCycle(symbols, row.container, row.target)).toBe(row.expected);
    const next = graph(symbols).setEdge(row.container, row.target);
    expect(alg.isAcyclic(next)).toBe(!row.expected);
  }
});

test("nesting depth", () => {
  for (const row of fixture.chain) {
    const symbols = Array.from({ length: row.length }, (_, index) => ({ id: `s${index}`, nodes: 1, instances: index + 1 < row.length ? [`s${index + 1}`] : [] }));
    const actual = analyseSymbols(symbols, { nodes: 0, instances: ["s0"] });
    expect("fault" in actual ? actual.fault : null).toBe(row.expected as "depth" | null);
  }
});
