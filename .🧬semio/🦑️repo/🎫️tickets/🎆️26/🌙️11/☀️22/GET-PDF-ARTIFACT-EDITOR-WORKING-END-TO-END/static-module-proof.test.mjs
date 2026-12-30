import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { expectedFactory } from "./static-module-proof.mjs";

const fixture = JSON.parse(await readFile(new URL("./static-module-proof-vectors.json", import.meta.url), "utf8"));

test("the emitted gzip rewrite only targets declared editor core names", () => {
  assert.equal(expectedFactory(fixture.raw, fixture.keys), fixture.served);
  assert.notEqual(expectedFactory(fixture.raw, fixture.keys), fixture.tampered);
  assert.throws(() => expectedFactory(fixture.raw, { ...fixture.keys, "extra.core3.wasm": { raw: "extra.core3.wasm" } }), /does not reference/u);
});
