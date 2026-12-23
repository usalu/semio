/** 🧾️ A batch carries the reference line of an envelope: the canonical lines of the byte-reference fixture travel and read back.
 * The expected tail is `flags = 8 | LEB128 length | UTF-8 line`, built here by hand. Run with `vitest` or `node --test`. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { decodeDocumentBackboneEnvelopeBatchExact, encodeDocumentBackboneEnvelopeBatchExact } from "../../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../🎮️mutation/🧱️byte-reference/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url), "utf8"));

const leb = (value: number): number[] => (value < 128 ? [value] : [(value & 127) | 128, ...leb(value >>> 7)]);

const envelope = (references: string) => ({
  mutation_id: "m",
  document_id: "d",
  actor: "a",
  dependencies: [],
  observed: null,
  target: [],
  diff: { schema: "s", payload: Uint8Array.of(1) },
  inverse: { schema: "s", payload: Uint8Array.of(2) },
  timestamp: { actor: 1n, physical_ms: 2n, logical: 3n },
  transaction: null,
  verb: null,
  line: null,
  references,
});

test("a reference line is written behind flag 8 and reads back", () => {
  for (const row of fixture.lines) {
    const bytes = encodeDocumentBackboneEnvelopeBatchExact([envelope(row.line)]);
    const line = new TextEncoder().encode(row.line);
    const tail = [8, ...leb(line.length), ...line];
    assert.deepEqual([...bytes.subarray(bytes.length - tail.length)], tail, row.name);
    assert.equal(decodeDocumentBackboneEnvelopeBatchExact(bytes)[0]!.references, row.line, row.name);
  }
});
