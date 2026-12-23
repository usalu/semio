import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

type Neuron = { kind: string; params: { channel: string } };

/** 🧩️ An independent reading of the port rule of a function node, over its body's boundary neurons. */
function ports(mode: string, neurons: readonly Neuron[]): { inputs: string[]; outputs: string[] } {
  const boundary = (kind: string) => neurons.filter(neuron => neuron.kind === kind).map(neuron => neuron.params.channel);
  const hidden = mode === "filter" ? ["items", "item", "index"] : mode === "fold" ? ["items", "state", "item", "index"] : [];
  const leading = mode === "filter" ? ["items"] : mode === "fold" ? ["state", "items"] : [];
  const inputs = [...leading, ...boundary("input").filter(port => !hidden.includes(port)), "when", "otherwise"];
  const outputs = mode === "filter" ? ["kept", "rejected"] : mode === "fold" ? ["state", "history"] : boundary("output").filter(port => mode !== "repeat" || port !== "again");
  return { inputs, outputs };
}

for (const row of fixture.cases) {
  test(row.name, () => {
    expect(ports((row.params as { mode?: string }).mode ?? "once", row.tree.neurons as Neuron[])).toEqual({ inputs: row.inputs, outputs: row.outputs });
  });
}
