import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
import { blake3 } from "@noble/hashes/blake3.js";

const root = resolve(import.meta.dirname, "../../../../../../..");
const fixture = JSON.parse(readFileSync(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🌱️initial/🪪️identity/🧪️tests/🧫️fixtures/🔣️.json")));
test("the initial-child fixture agrees with independent BLAKE3", () => {
  for (const row of fixture.cases) {
    const u32 = n => { const out = Buffer.alloc(4); out.writeUInt32LE(n); return out; };
    const fields = row.values.map(value => Buffer.from(value));
    const wire = Buffer.concat([Buffer.from(`${fixture.domain}\0`), ...fields.flatMap(field => [u32(field.length), field]), u32(row.ordinal)]);
    assert.equal(wire.length, row.wireBytes, row.id);
    assert.equal(fixture.prefix + Buffer.from(blake3(wire)).toString("hex"), row.expectedId, row.id);
  }
});
