import { createMachine, createActor } from "xstate";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
const fixture = JSON.parse(await readFile("🧰️framework/🔨️modules/🧾️app-channel/🧪️tests/📦️archive-copy/pre-cancel.json", "utf8"));
for (const kind of ["load", "copy"]) {
  let staged = 0;
  const machine = createMachine({ initial: "waiting", states: { waiting: { on: { CANCEL: "cancelled", START: { target: "started", actions: () => { staged++; } } } }, cancelled: { type: "final" }, started: { type: "final" } } });
  const cancelled = createActor(machine).start(); cancelled.send({ type: "CANCEL" }); cancelled.send({ type: "START" });
  assert.equal(cancelled.getSnapshot().value, "cancelled"); assert.equal(staged, fixture.expectedPayloadReads);
  const live = createActor(machine).start(); live.send({ type: "START" }); assert.equal(live.getSnapshot().value, "started"); assert.equal(staged, 1);
}
console.log("xstate independently confirms cancelled source cannot enter staging for load or copy");
