import { test } from "node:test";
import assert from "node:assert/strict";
import { acceptDocumentEffects, createSinkAdmission } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🚪️document-publication-sink/🟦️.ts";

test("admitted load owns work through publication and quiescence refuses late loads", async () => {
  const gate = createSinkAdmission(), handle = {}, events: string[] = [];
  let resume!: () => void;
  const pending = new Promise<void>(resolve => { resume = resolve; });
  const ports = { admitted: () => gate.current(handle, 4), tokens: [1], effect: () => { events.push("admit"); return (ok: boolean) => events.push("finish:" + ok); }, begin: () => { events.push("begin"); return () => events.push("release"); }, apply: async (observe: (ok: boolean) => void) => { events.push("load"); await pending; events.push("refresh"); observe(true); }, fault: () => events.push("fault") };
  assert.equal(acceptDocumentEffects(ports), true);
  gate.close(handle, 4);
  assert.equal(acceptDocumentEffects(ports), false);
  assert.equal(gate.current({}, 4), true);
  assert.deepEqual(events, ["admit", "begin", "load"]);
  resume();
  await new Promise(resolve => setTimeout(resolve, 0));
  assert.deepEqual(events, ["admit", "begin", "load", "refresh", "finish:true", "release"]);
  gate.open(handle, 4);
  assert.equal(gate.current(handle, 4), true);
});

test("drops and throws settle false and release", async () => {
  for (const mode of ["drop", "throw", "late throw"] as const) {
    const events: string[] = [];
    acceptDocumentEffects({ admitted: () => true, tokens: [1], effect: () => ok => events.push("finish:" + ok), begin: () => () => events.push("release"), apply: async observe => { if (mode === "late throw") observe(true); if (mode !== "drop") throw Error("failure"); }, fault: () => events.push("fault") });
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.deepEqual(events, mode === "drop" ? ["finish:false", "release"] : ["fault", "finish:false", "release"]);
  }
});

import { createPublicationRegistry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-publication/🟦️.ts";

test("exact publication joins the active sink only after refresh", async () => {
  const registry = createPublicationRegistry(), gate = createSinkAdmission(), handle = {}, token = {receiver: 4, operation: 9n, generation: 2n, sequence: 3, attempt: 1};
  const entry = registry.open(handle, 4)!; entry.join.bind(token); registry.terminal(handle, token, {kind: "one", sequence: 3, attempt: 1});
  let resume!: () => void; const paused = new Promise<void>(resolve => {resume = resolve;}); let released = false;
  assert.equal(acceptDocumentEffects({admitted: () => gate.current(handle, 4), tokens: [token], effect: origin => registry.effect(handle, origin), begin: () => () => {released = true;}, apply: async observe => {await paused; observe(true);}, fault: assert.fail}), true);
  let settled = false; const result = entry.join.wait().then(value => {settled = true; return value;});
  await Promise.resolve(); assert.equal(settled, false); assert.equal(released, false);
  resume(); assert.equal(await result, true); await new Promise(resolve => setTimeout(resolve, 0)); assert.equal(released, true); entry.close();
});

test("overlapping retirement gates reopen independently", () => { const gate = createSinkAdmission(), handle = {}; gate.close(handle, 1); gate.close(handle, 1); gate.open(handle, 1); assert.equal(gate.current(handle, 1), false); gate.open(handle, 1); assert.equal(gate.current(handle, 1), true); });

test("uncorrelated accepted passes also own session work", async () => { const events: string[] = []; let resume!: () => void; const wait = new Promise<void>(resolve => {resume = resolve;}); acceptDocumentEffects({admitted: () => true, tokens: [], effect: () => () => {}, begin: () => {events.push("begin"); return () => events.push("release");}, apply: async () => {await wait;}, fault: assert.fail}); assert.deepEqual(events, ["begin"]); resume(); await new Promise(resolve => setTimeout(resolve, 0)); assert.deepEqual(events, ["begin", "release"]); });
