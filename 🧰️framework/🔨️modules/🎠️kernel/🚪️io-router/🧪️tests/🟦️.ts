/** 🧪️ Runs the language-agnostic route fixture against `IoEntryGraph`, with graphlib as the independent oracle. */

import graphlib from "graphlib";
import { describe, expect, it, vi } from "vitest";
import { descriptorIoEntries, fetchDescriptorManifest } from "../../🛂️descriptor-admission/🟦️.ts";
import { dialectCoordinate, parseDialectCoordinate, type IoEntryDescriptor, type IoFidelity } from "../../../🚪️io/🧬️schema/📦️packages/🟦️typescript/🟦️.ts";
import fixture from "../../../🚪️io/🧭️route/🧫️fixtures/🔣️.json" with { type: "json" };
import { IO_ROUTE_MAX_HOPS, IoEntryGraph } from "../🟦️.ts";

const RANK: Record<IoFidelity, number> = { Lossy: 0, Semantic: 1, Canonical: 2, Exact: 3 };
const FIDELITIES: readonly IoFidelity[] = ["Lossy", "Semantic", "Canonical", "Exact"];
const encoder = new TextEncoder();

type Answer = { route: string[]; fidelity: IoFidelity } | null;

function bytewise(left: readonly string[], right: readonly string[]): number {
  for (let index = 0; index < left.length && index < right.length; index++) {
    const order = Buffer.compare(encoder.encode(left[index]), encoder.encode(right[index]));
    if (order !== 0) return order;
  }
  return left.length - right.length;
}

/** 🔮️ graphlib's Dijkstra names the fidelity level and hop count, its adjacency enumerates the tied routes. */
function oracle(edges: readonly (readonly string[])[], from: string, into: string, maxHops: number): Answer {
  const limit = Math.min(maxHops, IO_ROUTE_MAX_HOPS);
  if (from === into) return null;
  for (let floor = 3; floor >= 0; floor--) {
    const graph = new graphlib.Graph({ directed: true });
    graph.setNode(from);
    graph.setNode(into);
    for (const [source, target, fidelity] of edges) if (RANK[fidelity as IoFidelity] >= floor) graph.setEdge(source!, target!, RANK[fidelity as IoFidelity]);
    const length = graphlib.alg.dijkstra(graph, from, () => 1)[into]!.distance;
    if (length > limit) continue;
    const routes: string[][] = [];
    const walk = (node: string, path: string[]): void => {
      if (path.length === length) {
        if (node === into) routes.push(path);
        return;
      }
      for (const next of graph.successors(node) ?? []) walk(next, [...path, next]);
    };
    walk(from, []);
    const route = routes.sort(bytewise)[0]!;
    const weakest = Math.min(...route.map((target, index) => graph.edge(index === 0 ? from : route[index - 1]!, target) as number));
    return { route, fidelity: FIDELITIES[weakest]! };
  }
  return null;
}

describe("shared io route fixture", () => {

  it("keeps descriptor IO entries on the admitted manifest identity", async () => {
    const row = fixture.cases[0]!;
    const entries = row.edges.map(([from, into, fidelity]) => ({from:parseDialectCoordinate(from!),into:parseDialectCoordinate(into!),fidelity,sniffs:false}));
    const descriptor = {manifest:{pluginId:"fixture",apps:[],examples:[]},contributions:{ioEntries:entries}};
    const fetch = vi.spyOn(globalThis,"fetch").mockResolvedValue(new Response(JSON.stringify(descriptor),{headers:{"content-type":"application/json"}}));
    try {
      const manifest = await fetchDescriptorManifest("fixture","https://example.test/fixture/bridge.js");
      const rendererManifest: Pick<typeof manifest, "pluginId"> = manifest;
      expect(descriptorIoEntries(rendererManifest)).toEqual(entries);
      expect(descriptorIoEntries({pluginId:rendererManifest.pluginId})).toEqual([]);
    } finally { fetch.mockRestore(); }
  });

  it("states the route limit of the router", () => expect(fixture.maxHops).toBe(IO_ROUTE_MAX_HOPS));

  for (const testCase of fixture.cases) {
    it(testCase.name, () => {
      const entries: IoEntryDescriptor[] = testCase.edges.map(([from, into, fidelity]) => ({ from: parseDialectCoordinate(from!), into: parseDialectCoordinate(into!), fidelity: fidelity as IoFidelity, sniffs: false }));
      const graphs = [entries, [...entries].reverse()].map((ordered) => IoEntryGraph.build(ordered.map((entry, index) => ({ pluginId: `p${index}`, entries: [entry] }))));
      for (const query of testCase.queries as { from: string; into: string; maxHops?: number; route: string[] | null; fidelity?: IoFidelity }[]) {
        const maxHops = query.maxHops ?? IO_ROUTE_MAX_HOPS;
        const label = `${query.from} -> ${query.into} within ${maxHops}`;
        const expected: Answer = query.route ? { route: query.route, fidelity: query.fidelity! } : null;
        expect(oracle(testCase.edges, query.from, query.into, maxHops), `oracle ${label}`).toEqual(expected);
        for (const graph of graphs) {
          let actual: Answer = null;
          try {
            const route = graph.route(parseDialectCoordinate(query.from), parseDialectCoordinate(query.into), maxHops);
            actual = { route: route.hops.map((hop) => dialectCoordinate(hop.into)), fidelity: route.fidelity };
          } catch (error) {
            expect((error as Error).message).toContain("no io route");
          }
          expect(actual, label).toEqual(expected);
        }
      }
    });
  }
});
