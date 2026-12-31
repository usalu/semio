import { strict as assert } from "node:assert";
import fc from "fast-check";
import { replayOrder } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🧪️tests/replay-order.json" with { type: "json" };

type Entry = { id: string; label: string; dependencies: string[] };

function reference(entries: readonly Entry[]): string[] {
  const started = new Set<string>(), complete = new Map<Entry, string>();
  const traverse = (entry: Entry): void => {
    started.add(entry.id);
    for (const id of entry.dependencies) {
      if (started.has(id)) continue;
      const dependency = entries.findLast(row => row.id === id);
      if (dependency) traverse(dependency);
    }
    complete.set(entry, entry.label);
  };
  entries.forEach(traverse);
  return [...complete.values()];
}

for (const { entries, order } of fixture.cases) {
  assert.deepEqual(reference(entries), order);
  assert.deepEqual(replayOrder(entries).map(entry => entry.label), order);
}

const id = fc.constantFrom("a", "b", "c", "d", "absent");
const entry = fc.record({ id, dependencies: fc.array(id, { maxLength: 8 }) });
fc.assert(fc.property(
  fc.array(entry, { maxLength: 25 }),
  fc.array(fc.nat(), { maxLength: 10 }),
  (rows, repeatIndexes) => {
    const entries = rows.map((row, index) => ({ ...row, label: String(index) }));
    const repeats = entries.length ? repeatIndexes.map(index => entries[index % entries.length]!) : [];
    const input = [...entries, ...repeats];
    assert.deepEqual(replayOrder(input).map(row => row.label), reference(input));
  },
), { seed: 29173, numRuns: 1000 });
console.log("Fast-check and the independent recursive oracle agree on 1,000 graphs and all authored cases.");
