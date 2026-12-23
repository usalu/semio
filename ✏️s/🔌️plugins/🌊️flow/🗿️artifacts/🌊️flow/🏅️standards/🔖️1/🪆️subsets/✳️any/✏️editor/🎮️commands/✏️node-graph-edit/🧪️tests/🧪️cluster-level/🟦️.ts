import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

type Wire = readonly [string, string, string, string];
type Row = Readonly<Record<string, any>>;
const corpus = JSON.parse(readFileSync(resolve(import.meta.dir, "../🧫️fixtures/🧫️cluster-level/🔣️.json"), "utf8"));

const boundary = new Map<string, "input" | "output">(corpus.body.neurons.filter((neuron: Row) => neuron.kind === "input" || neuron.kind === "output").map((neuron: Row) => [neuron.id, neuron.kind]));

function apply(neurons: Set<string>, wires: Wire[], row: Row): { neurons: Set<string>; wires: Wire[] } | null {
  if (row.operation === "insert") {
    if (row.kind !== "clusterInput" && row.kind !== "clusterOutput") return null;
    const id = row.kind === "clusterInput" ? "__in_1" : "__out_1";
    boundary.set(id, row.kind === "clusterInput" ? "input" : "output");
    return { neurons: new Set([...neurons, id]), wires };
  }
  if (row.operation === "connect") {
    const source = boundary.get(row.sourceNodeId), target = boundary.get(row.targetNodeId);
    if (source === "output" || target === "input") return null;
    const wire: Wire = [row.sourceNodeId, source ? "" : row.sourcePortId, row.targetNodeId, target ? "" : row.targetPortId];
    return { neurons, wires: [...wires.filter((known) => known[2] !== wire[2] || known[3] !== wire[3]), wire] };
  }
  return { neurons: new Set([...neurons].filter((id) => !row.nodeIds.includes(id))), wires: wires.filter((wire) => !row.nodeIds.includes(wire[0]) && !row.nodeIds.includes(wire[2])) };
}

test("the rows of an opened cluster edit its body", () => {
  let neurons = new Set<string>(corpus.body.neurons.map((neuron: Row) => neuron.id)), wires: Wire[] = corpus.body.wires;
  for (const { id, row, neurons: kept, wires: drawn } of corpus.steps) {
    ({ neurons, wires } = apply(neurons, wires, row)!);
    expect([...neurons].sort(), id).toEqual(kept);
    expect(wires.map(String).sort(), id).toEqual(drawn.map(String).sort());
  }
  for (const { id, row } of corpus.refused) expect(apply(neurons, wires, row), id).toBeNull();
});
