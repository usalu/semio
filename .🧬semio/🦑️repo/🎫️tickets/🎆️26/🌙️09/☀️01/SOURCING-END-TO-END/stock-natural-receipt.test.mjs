import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";
const cases = JSON.parse(readFileSync(new URL("./stock-natural-receipt.json", import.meta.url), "utf8")).cases;
test("the retained fragment fixture preserves the scalar and cancellation law", () => {
 const [denied, accepted, occupied, cancelled] = cases;
 assert.equal(denied.cursor, 0); assert.equal(denied.receipt, null);
 assert.equal(accepted.cursor, accepted.receipt); assert.deepEqual(accepted.bytes, occupied.bytes);
 assert.equal(new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(accepted.bytes)), "€");
 assert.equal(cancelled.sameOriginal, true); assert.equal(cancelled.retired, true);
});
