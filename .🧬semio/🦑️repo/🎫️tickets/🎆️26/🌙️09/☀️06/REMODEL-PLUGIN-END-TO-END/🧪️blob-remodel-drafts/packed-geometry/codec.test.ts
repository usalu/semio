import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { packGeometry, unpackGeometry } from "./codec.ts";

const fixture = JSON.parse(readFileSync(new URL("./fixture.json", import.meta.url), "utf8"));
const geometry = (c: any) => ({
  positions: Float32Array.from(c.positions),
  colors: c.colors && Uint8Array.from(c.colors),
  normals: c.normals && Int8Array.from(c.normals),
  confidence: c.confidence && Uint8Array.from(c.confidence),
  classification: c.classification && Uint8Array.from(c.classification),
  indices: c.indices && Uint32Array.from(c.indices),
});

for (const c of fixture.cases) {
  test(c.name, () => {
    const bytes = packGeometry(geometry(c))!;
    assert.equal(Buffer.from(bytes).toString("hex"), c.hex);
    const back = unpackGeometry(bytes)!;
    assert.deepEqual([...back.positions], c.decoded);
    for (const field of ["colors", "normals", "confidence", "classification", "indices"] as const) assert.deepEqual(back[field] && [...back[field]!], c[field]);
    if (bytes.length > 40) assert.equal(unpackGeometry(bytes.subarray(0, bytes.length - 1)), null);
  });
}

test("refuses mismatched fields and indices out of range", () => {
  assert.equal(packGeometry({ positions: Float32Array.of(0, 0, 0), colors: Uint8Array.of(1) }), null);
  assert.equal(packGeometry({ positions: Float32Array.of(0, 0, 0), indices: Uint32Array.of(1) }), null);
  assert.equal(packGeometry({ positions: Float32Array.of(0, NaN, 0) }), null);
});
