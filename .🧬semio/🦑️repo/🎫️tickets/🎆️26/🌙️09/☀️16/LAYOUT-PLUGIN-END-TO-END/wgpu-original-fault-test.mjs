/** 🧪️ Check passive fault capture and decode against the independent Pack wire corpus. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { decodeOriginalFailure, observeOriginalFrameFaults } from "./wgpu-original-fault.mjs";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🎒️pack/🌱️value/🧪️tests/🧫️fixtures/🧮️wire-materialization/🔣️.json", import.meta.url), "utf8"));
for (const id of ["canonical-null", "interned-repeat-at-limit", "inline-string-at-limit", "array-slots-at-limit", "map-slots-at-limit"]) {
  const row = fixture.cases.find(entry => entry.id === id);
  assert.ok(row, id);
  assert.deepEqual(decodeOriginalFailure(Buffer.from(row.rawHex, "hex")), row.grammar.value, id);
}
const previous = globalThis.Worker;
class FakeWorker extends EventTarget {}
globalThis.Worker = FakeWorker;
try {
  observeOriginalFrameFaults();
  const worker = new Worker();
  worker.dispatchEvent(new MessageEvent("message", { data: { kind: "fault", code: "sample", detail: "test", originalFailure: { format: "pack", bytes: Uint8Array.from(Buffer.from("0001011112", "hex")) } } }));
  assert.deepEqual(globalThis.__semioOriginalFrameFaults, [{ code: "sample", detail: "test", bytes: [0, 1, 1, 17, 18] }]);
  assert.equal(decodeOriginalFailure(globalThis.__semioOriginalFrameFaults[0].bytes), null);
} finally {
  globalThis.Worker = previous;
  delete globalThis.__semioOriginalFrameFaults;
}
console.log("Pack golden vectors and passive worker fault capture passed");
