/** 🧭️ An independent interpreter of list mapping, written only to check the shared cases. */
import { expect, test } from "bun:test";
import law from "./🧫️fixtures/🔣️.json";

type Item = number | string | null | Item[] | { [key: string]: Item };
type Entries = { [key: string]: Item };
type Channel = { name?: string; types: string[]; collection?: boolean };
type Operator = { inputs: Channel[]; outputs: Channel[]; whole?: boolean };

const operators: Record<string, Operator> = {
  ...(law.operators as Record<string, Operator>),
  "math.vector": {
    inputs: [{ name: "x", types: ["number"] }, { name: "y", types: ["number"] }, { name: "z", types: ["number"] }],
    outputs: ["vectorOut", "xOut", "yOut", "zOut", "errors"].map((name) => ({ name, types: [] })),
  },
};

const laws: Record<string, (input: Entries) => Entries> = {
  "test.add": (input) => ({ sum: (input.a as number) + ((input.b as number | undefined) ?? 10) }),
  "test.split": (input) => ({ parts: [input.value as number, (input.value as number) + 1] }),
  "test.sum": (input) => ({ total: (input.items as number[]).reduce((sum, item) => sum + item, 0) * (input.weight as number) }),
  "test.check": (input) => {
    if ((input.value as number) < 0) throw new Error("negative value");
    return { checked: input.value };
  },
  "test.kind": (input) => ({ kind: { $schema: "text", value: Array.isArray(input.value) || isListRecord(input.value) ? "list" : "number" } }),
  "test.forward": (input) => ({ echo: input.a }),
  "math.vector": (input) => {
    const [x, y, z] = ["x", "y", "z"].map((name) => (input[name] as number | undefined) ?? 0);
    return { vectorOut: { $schema: "vector", x, y, z }, xOut: x, yOut: y, zOut: z, errors: [] };
  },
};

function isListRecord(value: Item | undefined): value is Entries {
  return typeof value === "object" && value !== null && !Array.isArray(value) && value.$schema === "list";
}

function expand(value: unknown): Item {
  if (Array.isArray(value)) return value.map(expand);
  if (typeof value !== "object" || value === null) return value as Item;
  const range = (value as { $range?: number }).$range;
  if (range !== undefined) return Array.from({ length: range }, (_, index) => index);
  return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, expand(entry)]));
}

function size(list: Item): number {
  return Array.isArray(list) ? list.length : Object.keys(list as Entries).length - 1;
}

const rows = (lengths: number[]) => (lengths.includes(0) ? 0 : Math.max(0, ...lengths));
const item = (length: number, row: number) => Math.min(row, Math.max(length - 1, 0));

function mapped(operator: Operator, input: Entries): string[] {
  if (operator.whole) return [];
  return operator.inputs
    .filter((channel) => !channel.collection && channel.types.length > 0 && !channel.types.includes("list"))
    .map((channel) => channel.name!)
    .filter((name) => Array.isArray(input[name]) || isListRecord(input[name]));
}

function run(id: string, input: Entries, depth: number, count: { runs: number }): Entries {
  const operator = operators[id]!;
  const names = mapped(operator, input);
  if (names.length === 0) return laws[id]!(input);
  const total = rows(names.map((name) => size(input[name]!)));
  if (total > 65536) throw new Refusal("a node maps at most 65536 items");
  const columns: Record<string, Item[]> = Object.fromEntries(operator.outputs.map((channel) => [channel.name!, []]));
  for (let row = 0; row < total; row++) {
    try {
      const one: Entries = { ...input };
      for (const name of names) {
        const index = item(size(input[name]!), row);
        const entry = (input[name] as Record<number, Item>)[index];
        if (entry === undefined) throw new Error(`the list on ${name} has no item ${index}`);
        one[name] = entry;
      }
      const leaf = mapped(operator, one).length === 0;
      if (!leaf && depth === 8) throw new Error("lists are mapped at most 8 levels deep");
      if (leaf) count.runs++;
      const output = run(id, one, depth + 1, count);
      for (const [name, value] of Object.entries(output)) columns[name]!.push(value);
    } catch (error) {
      if (error instanceof Refusal) throw error;
      throw new Error(`item ${row}: ${(error as Error).message}`);
    }
  }
  return columns;
}

class Refusal extends Error {}

test("the shared cases agree with the independent interpreter", () => {
  for (const row of law.cases as { name: string; operator: string; input: unknown; expected?: unknown; refusal?: string; runs?: number }[]) {
    const count = { runs: 0 };
    let outcome: { expected?: unknown; refusal?: string };
    try {
      outcome = { expected: run(row.operator, expand(row.input) as Entries, 1, count) };
    } catch (error) {
      outcome = { refusal: `invalid input: ${(error as Error).message}` };
    }
    expect(outcome, row.name).toEqual(row.refusal === undefined ? { expected: row.expected } : { refusal: row.refusal });
    if (row.runs !== undefined) expect(count.runs, row.name).toBe(row.runs);
  }
});

test("a list fills a single input on the wire unless its item types exclude it", () => {
  for (const wire of law.wires) {
    const input: Channel = wire.input;
    const { types, items } = wire.output;
    const single = !input.collection && !input.types.includes("list");
    const shared = (values: string[]) => values.some((value) => input.types.includes(value));
    const compatible = single && types.includes("list") ? items.length === 0 || items.includes("list") || shared(items) : shared(types);
    expect(compatible, wire.name).toBe(wire.compatible);
  }
});

test("lists run in step by the longest one", () => {
  for (const row of law.broadcast.rows) expect(rows(row.lengths), JSON.stringify(row)).toBe(row.rows);
  for (const row of law.broadcast.items) expect(item(row.length, row.row), JSON.stringify(row)).toBe(row.item);
});
