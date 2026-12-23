/** 🕸️ The language-agnostic generation2d graph laws, answered by the third-party graph library graphlib. */
import { expect, test } from "bun:test";
import { alg, Graph } from "graphlib";
import fixture from "../../../🧪️tests/🧫️fixtures/🕸️graph-laws/🔣️.json" with { type: "json" };

type Wire = readonly string[];

/** 🧱️ The multigraph of the wires whose two ends are widgets. */
const graphOf = (widgets: readonly string[], synapses: readonly Wire[]): Graph => {
  const graph = new Graph({ directed: true, multigraph: true });
  for (const widget of widgets) graph.setNode(widget);
  for (const [id, from, , to] of synapses) if (graph.hasNode(from!) && graph.hasNode(to!)) graph.setEdge(from!, to!, id, id);
  return graph;
};

for (const row of fixture.connect) test(`connect ${row.name}`, () => {
  const [id, from, fromPort, to, toPort] = row.synapse as [string, string, string, string, string];
  const graph = graphOf(row.widgets, row.synapses);
  let code: string | null = null;
  if (row.synapses.some((wire) => wire[0] === id)) code = "mutation.duplicate-id";
  else if (!graph.hasNode(from) || !graph.hasNode(to)) code = "mutation.target-missing";
  else if (from === to) code = "mutation.invariant";
  else if (row.synapses.some((wire) => wire[1] === from && wire[2] === fromPort && wire[3] === to && wire[4] === toPort)) code = "mutation.no-op";
  else {
    graph.setEdge(from, to, id, id);
    if (!alg.isAcyclic(graph)) code = "mutation.target-mismatch";
  }
  expect(code).toBe(row.refusal?.code ?? null);
});

for (const row of fixture.delete) test(`delete ${row.name}`, () => {
  const incident = (graphOf(row.widgets, row.synapses).nodeEdges(row.id) ?? []).map((edge) => edge.name!);
  expect(incident.sort()).toEqual([...row.removedSynapses]);
});

for (const row of fixture.topology) test(`topology ${row.name}`, () => {
  const graph = graphOf(row.widgets, row.synapses);
  const cycleFree = alg.isAcyclic(graph);
  const depth = new Map<string, number>();
  if (cycleFree) for (const node of alg.topsort(graph)) depth.set(node, Math.max(0, ...(graph.predecessors(node) ?? []).map((before) => depth.get(before)! + 1)));
  expect({ nodeCount: graph.nodeCount(), edgeCount: graph.edgeCount(), depth: Math.max(0, ...depth.values()), cycleFree }).toEqual({ nodeCount: row.nodeCount, edgeCount: row.edgeCount, depth: row.depth, cycleFree: row.cycleFree });
});
