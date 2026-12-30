import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { summarizeTransfer, transferQueryKind } from "./startup-transfer.mjs";

const fixture = JSON.parse(readFileSync(new URL("./startup-transfer-vectors.json", import.meta.url), "utf8"));

test("classifies neutral query shapes without reproducing values", () => {
  for (const [query, expected] of fixture.queries) assert.equal(transferQueryKind(query), expected);
});

test("counts completed direct bytes and distinguishes incomplete and cached requests", () => {
  assert.deepEqual(summarizeTransfer(fixture.rows), { totals: fixture.totals, largest: fixture.largest });
});
