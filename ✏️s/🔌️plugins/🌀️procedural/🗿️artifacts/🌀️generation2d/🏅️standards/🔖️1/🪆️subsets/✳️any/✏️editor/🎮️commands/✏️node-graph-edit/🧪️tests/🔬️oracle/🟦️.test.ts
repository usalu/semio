/** 🔮️ Independent model of the `🧫️graph-authoring` cases over `graphlib`: duplicate, paste, reconnect and the edits inside a cluster give the nodes and wires the guest is held to. */
import { describe, expect, test } from "bun:test";
import { alg, Graph } from "graphlib";
import fixture from "../🧫️graph-authoring/🔣️.json";

type Wire = { from: string; to: string; fromPort: string; toPort: string; id?: string };
type Level = { nodes: string[]; wires: Wire[] };

const line = (wire: Wire) => `${wire.from}:${wire.fromPort}>${wire.to}:${wire.toPort}`;

const free = (id: string, taken: Set<string>) => {
  if (!taken.has(id)) return id;
  const stem = id.replace(/_\d+$/, "");
  let serial = 2;
  while (taken.has(`${stem}_${serial}`)) serial++;
  return `${stem}_${serial}`;
};

const copy = (level: Level, ids: string[], source: Level) => {
  const names = new Map<string, string>();
  const taken = new Set(level.nodes);
  for (const id of ids.filter((id) => source.nodes.includes(id))) {
    names.set(id, free(id, taken));
    taken.add(names.get(id)!);
  }
  const copies = source.wires.filter((wire) => names.has(wire.from) && names.has(wire.to)).map((wire) => ({ ...wire, from: names.get(wire.from)!, to: names.get(wire.to)! }));
  level.nodes.push(...names.values());
  level.wires.push(...copies);
};

const acyclic = (level: Level) => {
  const graph = new Graph({ multigraph: true });
  level.nodes.forEach((node) => graph.setNode(node));
  level.wires.forEach((wire, index) => graph.setEdge(wire.from, wire.to, true, String(index)));
  return alg.isAcyclic(graph);
};

const connect = (level: Level, wire: Wire) => {
  const next = { nodes: level.nodes, wires: [...level.wires.filter((held) => !(held.to === wire.to && held.toPort === wire.toPort)), wire] };
  if (!level.nodes.includes(wire.from) || !level.nodes.includes(wire.to) || !acyclic(next)) return false;
  level.wires = next.wires;
  return true;
};

const apply = (level: Level, row: any, inside: boolean) => {
  if (row.operation === "duplicate") copy(level, row.nodeIds, { nodes: [...level.nodes], wires: [...level.wires] });
  if (row.operation === "paste") {
    const pasted = JSON.parse(row.text);
    copy(level, pasted.widgets.map((widget: any) => widget.id), { nodes: pasted.widgets.map((widget: any) => widget.id), wires: pasted.synapses });
  }
  const end = (id: string, port: string) => (inside && /^__(in|out)_/.test(id) ? "" : port);
  if (row.operation === "connect" || row.operation === "reconnect") {
    const old = level.wires.find((wire) => wire.id === row.synapseId);
    level.wires = level.wires.filter((wire) => wire !== old);
    const wire = { id: row.synapseId, from: row.sourceNodeId, to: row.targetNodeId, fromPort: end(row.sourceNodeId, row.sourcePortId), toPort: end(row.targetNodeId, row.targetPortId) };
    if (!connect(level, wire) && old) level.wires.push(old);
  }
  if (row.operation === "delete") {
    level.nodes = level.nodes.filter((node) => !row.nodeIds.includes(node));
    level.wires = level.wires.filter((wire) => !row.nodeIds.includes(wire.from) && !row.nodeIds.includes(wire.to) && !row.synapseIds.includes(wire.id));
  }
  if (row.operation === "insert" && row.kind === "clusterInput") {
    let serial = 1;
    while (level.nodes.includes(`__in_${serial}`)) serial++;
    level.nodes.push(`__in_${serial}`);
  }
};

describe("graph authoring cases", () => {
  for (const scenario of fixture.cases as any[]) {
    if (scenario.refused) continue;
    test(scenario.id, () => {
      const document: Level = { nodes: scenario.before.widgets.map((widget: any) => widget.id), wires: scenario.before.synapses.map((wire: any) => ({ ...wire })) };
      let inner: Level | undefined;
      if (scenario.path) {
        const tree = scenario.before.widgets.find((widget: any) => widget.id === scenario.path[0]).tree;
        inner = { nodes: tree.neurons.map((neuron: any) => neuron.id), wires: tree.synapses.map((wire: any) => ({ ...wire })) };
      }
      scenario.operations.forEach((row: any) => apply(inner ?? document, row, inner !== undefined));
      expect([...document.nodes].sort()).toEqual(scenario.expect.nodes);
      expect(document.wires.map(line).sort()).toEqual(scenario.expect.wires);
      expect(acyclic(document)).toBe(true);
      if (inner) {
        expect([...inner.nodes].sort()).toEqual(scenario.expect.inner.nodes);
        expect(inner.wires.map(line).sort()).toEqual(scenario.expect.inner.wires);
      }
    });
  }
});
