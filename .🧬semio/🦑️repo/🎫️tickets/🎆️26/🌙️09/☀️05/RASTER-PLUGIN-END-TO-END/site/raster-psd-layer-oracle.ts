import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import flatMap from "lodash/flatMap";

type Layer = { ordinal: number; children?: Layer[] };
const [path, ...extra] = process.argv.slice(2);
assert.ok(path && !extra.length, "Provide one layered PSD placement fixture");
const rows = (await readFile(path, "utf8")).trim().split("\n");
for (const row of rows) {
  const [offset, sequence, expected] = row.split("|");
  assert.ok(offset && sequence && expected);
  const existing = Number(offset);
  const events = sequence.split(",");
  const stack: Layer[][] = [[]];
  for (const [ordinal, kind] of events.entries()) {
    if (kind === "E") {
      stack.push([]);
    } else if (kind === "S") {
      assert.ok(stack.length > 1);
      const children = stack.pop()!;
      stack.at(-1)!.push({ ordinal, children });
    } else {
      assert.equal(kind, "P");
      stack.at(-1)!.push({ ordinal });
    }
  }
  assert.equal(stack.length, 1);
  const reverse = (layers: Layer[], parent: number | null): string[] =>
    flatMap([...layers].reverse(), layer => [
      `${layer.ordinal}:${parent ?? "-"}:${parent === null ? existing : 0}`,
      ...reverse(layer.children ?? [], layer.ordinal),
    ]);
  assert.equal(reverse(stack[0]!, null).join(","), expected);

  const base = Array.from({ length: existing }, (_, ordinal) => ({ ordinal: -ordinal - 1 }));
  const present = new Map<number, Layer>();
  for (const insertion of expected.split(",")) {
    const [position, parent, index] = insertion.split(":");
    const ordinal = Number(position);
    const layers = parent === "-" ? base : present.get(Number(parent))?.children;
    assert.ok(layers);
    const next = events[ordinal] === "S" ? { ordinal, children: [] } : { ordinal };
    layers.splice(Number(index), 0, next);
    present.set(ordinal, next);
  }
  assert.deepEqual(base.slice(0, existing).map(layer => layer.ordinal), Array.from({ length: existing }, (_, i) => -i - 1));
  assert.deepEqual(base.slice(existing), stack[0]);
}
console.log(`Independent forward nesting and lodash traversal matched ${rows.length} native insertion vectors`);
