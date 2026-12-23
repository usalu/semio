/** 🧪️ Shared accounting cases, checked against typed array byte lengths and a native Set. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { PAGE, PagedBits, PagedNodes } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import rows from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/🧱️paged-nodes/🔣️.json";

type Amount = { pages: number; entries: number; less?: number };
const validate = new Ajv({ strict: false }).compile(schema);
for (const entryBytes of [8, 16]) for (const row of rows) test(`paged nodes with ${entryBytes} byte entries: ${row.name}`, () => {
  expect(validate(row)).toBe(true);
  const bytes = (amount: Amount) => amount.pages * PAGE * BigUint64Array.BYTES_PER_ELEMENT + amount.entries * entryBytes - (amount.less ?? 0);
  const table = new PagedNodes(entryBytes);
  for (const step of row.steps as { op: string; grant: Amount; done?: Amount; needed?: Amount }[]) {
    const result = step.op === "grow" ? table.grow(bytes(step.grant)) : table.release(bytes(step.grant));
    expect(result).toEqual(step.done === undefined ? { needed: bytes(step.needed!) } : { done: bytes(step.done) });
  }
  expect(table.allocatedBytes).toBe(bytes(row.allocated));
  expect(table.capacity).toBe(row.capacity);
});

test("a paged bit set agrees with a Set over 50,000 bits", () => {
  const bits = new PagedBits(), set = new Set<number>();
  while (bits.capacity < 50_000) bits.grow(Number.MAX_SAFE_INTEGER);
  for (let step = 0; step < 20_000; step++) {
    const at = (step * 7919) % 50_000;
    if (step % 3 === 0) {
      bits.remove(at);
      set.delete(at);
    } else {
      expect(bits.insert(at)).toBe(true);
      set.add(at);
    }
  }
  for (let at = 0; at < 50_000; at++) expect(bits.contains(at)).toBe(set.has(at));
  expect(bits.insert(bits.capacity)).toBe(false);
});
