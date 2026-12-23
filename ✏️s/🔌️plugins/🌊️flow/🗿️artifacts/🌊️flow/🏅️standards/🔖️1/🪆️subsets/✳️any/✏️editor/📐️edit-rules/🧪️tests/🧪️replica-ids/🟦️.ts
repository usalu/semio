import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import corpus from "../🧫️fixtures/🧫️replica-ids/🔣️.json";

type Wire = [string, string, string, string, string];
type Graph = { nodes: string[]; wires: Wire[] };

const stem = (id: string) => /^(.+?)_[0-9a-f]{10}(?:_|$)/.exec(id)?.[1] ?? id;
const replicaId = (seed: string, id: string) => `${stem(id)}_${createHash("sha256").update(`${seed}\0${id}`).digest("hex").slice(0, 10)}`;
const freeId = (id: string, taken: readonly string[]) => {
  if (!taken.includes(id)) return id;
  const base = /^(.*)_[0-9]+$/.exec(id)?.[1] ?? id;
  let serial = 2;
  while (taken.includes(`${base}_${serial}`)) serial += 1;
  return `${base}_${serial}`;
};
const connect = (graph: Graph, wire: Wire) => {
  graph.wires = graph.wires.filter(([, , , node, port]) => node !== wire[3] || port !== wire[4]);
  graph.wires.push(wire);
};

function gesture(base: Graph, ops: readonly Record<string, any>[]): Graph {
  const graph = structuredClone(base);
  for (const op of ops) {
    if (op.add) graph.nodes.push(op.add);
    if (op.wire) connect(graph, [...op.wire] as Wire);
    if (op.remove) {
      graph.nodes = graph.nodes.filter((node) => !op.remove.includes(node));
      graph.wires = graph.wires.filter(([, from, , to]) => !op.remove.includes(from) && !op.remove.includes(to));
    }
    if (op.copy) {
      const copied = graph.nodes.filter((node) => op.copy.includes(node));
      const wires = graph.wires.filter(([, from, , to]) => copied.includes(from) && copied.includes(to));
      const renamed = new Map<string, string>();
      for (const node of copied) {
        const id = freeId(node, graph.nodes);
        renamed.set(node, id);
        graph.nodes.push(id);
      }
      for (const [, from, fromPort, to, toPort] of wires) {
        let serial = 1;
        while (graph.wires.some(([id]) => id === `s${serial}`)) serial += 1;
        connect(graph, [`s${serial}`, renamed.get(from)!, fromPort, renamed.get(to)!, toPort]);
      }
    }
  }
  return graph;
}

function named(base: Graph, after: Graph, seed: string): Graph {
  const nodes = new Map(after.nodes.filter((node) => !base.nodes.includes(node)).map((node) => [node, replicaId(seed, node)]));
  const wires = new Map(after.wires.filter(([id]) => !base.wires.some(([known]) => known === id)).map(([id]) => [id, replicaId(seed, id)]));
  return {
    nodes: after.nodes.map((node) => nodes.get(node) ?? node).sort(),
    wires: after.wires.map(([id, from, fromPort, to, toPort]): Wire => [wires.get(id) ?? id, nodes.get(from) ?? from, fromPort, nodes.get(to) ?? to, toPort]).sort(),
  };
}

test("two replicas that make the same gesture at once mint different node and wire ids", () => {
  for (const { id, base, ops, replicas } of corpus.cases) {
    const after = gesture(base as Graph, ops);
    const results = corpus.seeds.map((seed) => named(base as Graph, after, seed));
    expect(results, id).toEqual(replicas as Graph[]);
    const minted = results.map((graph) => [...graph.nodes, ...graph.wires.map((wire) => wire[0])].filter((name) => !base.nodes.includes(name) && !base.wires.some((wire) => wire[0] === name)));
    expect(minted[0]!.length, id).toBeGreaterThan(0);
    expect(minted[0]!.filter((name) => minted[1]!.includes(name)), id).toEqual([]);
  }
});
