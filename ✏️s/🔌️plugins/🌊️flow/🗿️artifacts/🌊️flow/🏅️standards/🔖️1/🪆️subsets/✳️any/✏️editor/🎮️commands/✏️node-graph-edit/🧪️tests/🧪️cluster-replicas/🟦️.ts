import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

type Op = Readonly<Record<string, any>>;
const corpus = JSON.parse(readFileSync(resolve(import.meta.dir, "../🧫️fixtures/🧫️cluster-replicas/🔣️.json"), "utf8"));

function writes(op: Op): readonly (readonly [string, string | null])[] {
  if (op.set) return [[`field|${op.set[0]}|${op.set[1]}`, op.set[2]]];
  if (op.move) return [[`at|${op.move[0]}`, `${op.move[1]},${op.move[2]}`]];
  if (op.remove) return [[`node|${op.remove}`, null]];
  if (op.add) return [[`node|${op.add[0]}`, "neuron"], [`field|${op.add[0]}|neuronKind`, op.add[1]]];
  if (op.port) return [[`node|${op.port[0]}`, "neuron"], [`field|${op.port[0]}|neuronKind`, op.port[1]], [`channel|${op.port[0]}`, op.port[2]]];
  return [[`wire|${op.wire[3]}|${op.wire[4]}`, JSON.stringify([op.wire[1], op.wire[2]])]];
}

function merged(first: readonly Op[], second: readonly Op[]) {
  const registers = new Map<string, string | null>();
  for (const neuron of corpus.cluster.tree.neurons) registers.set(`node|${neuron.id}`, "neuron");
  for (const wire of corpus.cluster.tree.synapses) registers.set(`wire|${wire.to}|${wire.toPort}`, JSON.stringify([wire.from, wire.fromPort]));
  for (const [key, value] of [...first, ...second].flatMap(writes)) registers.set(key, value);
  const entries = [...registers];
  const nodes = entries.filter(([key, value]) => key.startsWith("node|") && value !== null).map(([key]) => key.slice(5)).sort();
  const fields = entries.filter(([key]) => key.startsWith("field|") && nodes.includes(key.split("|")[1]!)).map(([key, value]) => [...key.split("|").slice(1), value]);
  const wires = entries
    .filter(([key]) => key.startsWith("wire|"))
    .map(([key, value]) => [...(JSON.parse(value!) as string[]), ...key.split("|").slice(1)])
    .filter(([from, , to]) => nodes.includes(from!) && nodes.includes(to!));
  const at = entries
    .filter(([key]) => key.startsWith("at|") && nodes.includes(key.slice(3)))
    .map(([key, value]) => [key.slice(3), ...value!.split(",").map(Number)]);
  const taken: string[] = [];
  const channels = entries
    .filter(([key]) => key.startsWith("channel|") && nodes.includes(key.slice(8)))
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([key, value]) => {
      let free = value!;
      for (let serial = 2; taken.includes(free); serial += 1) free = `${value}_${serial}`;
      taken.push(free);
      return [key.slice(8), free];
    });
  return { nodes, at: at.sort(), fields: fields.sort(), wires: wires.sort(), ...(channels.length ? { channels } : {}) };
}

test("concurrent inner edits of one cluster merge field by field", () => {
  for (const { id, left, right, expected, reversed = expected } of corpus.cases) {
    expect(merged(left, right), id).toEqual(expected);
    expect(merged(right, left), id).toEqual(reversed);
  }
});
