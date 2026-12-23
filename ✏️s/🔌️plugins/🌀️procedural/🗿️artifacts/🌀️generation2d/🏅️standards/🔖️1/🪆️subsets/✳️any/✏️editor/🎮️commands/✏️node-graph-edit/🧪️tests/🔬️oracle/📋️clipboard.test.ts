/** 🔮️ `graphlib` as the independent model of the `🧫️clipboard` cases: a copy is the subgraph induced by the selected nodes, a paste adds it under free ids, a cut removes the selected nodes and wires. */
import { describe, expect, test } from "bun:test";
import { Graph } from "graphlib";
import fixture from "../🧫️clipboard/🔣️.json";

const free = (id: string, taken: Set<string>) => {
  if (!taken.has(id)) return id;
  const stem = id.replace(/_\d+$/, "");
  let serial = 2;
  while (taken.has(`${stem}_${serial}`)) serial++;
  return `${stem}_${serial}`;
};

const documentGraph = () => {
  const graph = new Graph({ multigraph: true });
  fixture.document.widgets.forEach((widget) => graph.setNode(widget.id));
  fixture.document.synapses.forEach((wire) => graph.setEdge(wire.from, wire.to, `${wire.from}:${wire.fromPort}>${wire.to}:${wire.toPort}`, wire.id));
  return graph;
};

const read = (graph: Graph) => ({ nodes: graph.nodes().sort(), wires: graph.edges().map((edge) => graph.edge(edge) as string).sort() });

describe("generation2d clipboard", () => {
  for (const row of fixture.cases) {
    test(row.id, () => {
      const selected = new Set(row.selected.map((id) => id.split(/[#@]/)[0]!));
      const source = documentGraph();
      const nodes = source.nodes().filter((id) => selected.has(id));
      const held = source.edges().filter((edge) => nodes.includes(edge.v) && nodes.includes(edge.w));
      if (row.copy) {
        expect({ nodes: [...nodes].sort(), wires: held.map((edge) => source.edge(edge) as string).sort() }).toEqual(row.copy);
        const target = documentGraph();
        const taken = new Set(target.nodes());
        const names = new Map<string, string>();
        for (const id of nodes) {
          names.set(id, free(id, taken));
          taken.add(names.get(id)!);
          target.setNode(names.get(id)!);
        }
        for (const edge of held) {
          const label = (source.edge(edge) as string).replace(`${edge.v}:`, `${names.get(edge.v)}:`).replace(`>${edge.w}:`, `>${names.get(edge.w)}:`);
          target.setEdge(names.get(edge.v)!, names.get(edge.w)!, label, `copy-${edge.name}`);
        }
        expect(read(target)).toEqual(row.paste!);
      } else {
        expect(nodes).toEqual([]);
      }
      const cut = documentGraph();
      cut.edges().filter((edge) => selected.has(edge.name!)).forEach((edge) => cut.removeEdge(edge));
      nodes.forEach((id) => cut.removeNode(id));
      expect(read(cut)).toEqual(row.cut);
    });
  }
});
