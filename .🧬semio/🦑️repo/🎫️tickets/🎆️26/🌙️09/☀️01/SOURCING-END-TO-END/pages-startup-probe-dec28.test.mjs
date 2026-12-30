import assert from "node:assert/strict";
import { runInNewContext } from "node:vm";
import test from "node:test";
import { createCoreStartupProbe, installPagesStartupProbe } from "./pages-startup-probe.mjs";
import coreMessages from "./pages-core-startup-dec28.json" with { type: "json" };
import messages from "./pages-startup-probe-dec28.json" with { type: "json" };

test("startup probe records bounded worker lifecycle facts without affecting the worker", () => {
  class WorkerMock extends EventTarget {
    constructor(url, options) { super(); this.url = url; this.options = options; }
    send(data) { this.dispatchEvent(new MessageEvent("message", { data })); }
  }
  let milliseconds = 0;
  const global = { Worker: WorkerMock, performance: { now: () => ++milliseconds }, Number };
  runInNewContext(`(${installPagesStartupProbe.toString()})()`, global);
  const worker = new global.Worker("worker.mjs", { type: "module" });
  assert.equal(worker instanceof WorkerMock, true);
  assert.deepEqual(worker.options, { type: "module" });
  assert.equal(worker.url, "worker.mjs");
  const probe = global.sourcingSmokeStartup;
  assert.equal(probe.workerObservationAvailable, true);
  assert.equal(probe.workers, 1);
  worker.addEventListener("message", observed => original.push(observed.data));
  const original = [];
  for (const message of messages) {
    const data = message.kind === "core-module" ? { ...message, activationGeneration: BigInt(message.activationGeneration), module: { neverSerialize: true } } : message;
    worker.send(data);
  }
  assert.equal(original.length, messages.length);
  const facts = structuredClone(probe.workerMilestones);
  assert.deepEqual(facts.map(row => row.phase), ["module-fetch", "module-ready", "core-module", "actor-ready"]);
  assert.deepEqual(facts.map(row => row.observedMilliseconds), [1, 2, 3, 4]);
  assert.deepEqual(facts[2], { phase: "core-module", worker: 1, observedMilliseconds: 3, core: "https://site.test/core.wasm", actor: "sourcing", generation: "7" });
  for (let i = 0; i < 140; i++) worker.send(messages[1]);
  assert.equal(probe.workerMilestones.length, 128);
  assert.equal(probe.droppedMilestones, 16);
});

test("lack of worker instrumentation is reported explicitly", () => {
  const global = {};
  runInNewContext(`(${installPagesStartupProbe.toString()})()`, global);
  assert.deepEqual(structuredClone(global.sourcingSmokeStartup), { longTasks: null, workerObservationAvailable: false, workers: 0, workerMilestones: [], droppedMilestones: 0 });
});

test("core diagnostics keep only bounded timing notes from the opted-in worker", () => {
  const probe = createCoreStartupProbe();
  assert.deepEqual(probe.snapshot(), { available: false, events: [], droppedEvents: 0 });
  for (const note of coreMessages.notes) probe.observe(note, "worker.js");
  assert.deepEqual(probe.snapshot(), { available: true, events: coreMessages.expected, droppedEvents: 0 });
  for (let count = 0; count < 130; count++) probe.observe(coreMessages.notes[1], "worker.js");
  const { events, droppedEvents } = probe.snapshot();
  assert.equal(events.length, 128);
  assert.equal(droppedEvents, 4);
  events.length = 0;
  assert.equal(probe.snapshot().events.length, 128);
});

test("startup megabytes and timing are bound to an exact native site", async () => {
  const { webcrypto } = await import("node:crypto");
  const { default: Ajv } = await import("ajv");
  const { nativeSiteIdentityForStartup } = await import("./pages-startup-probe.mjs");
  const { default: cases } = await import("./pages-startup-identity-dec29.json", { with: { type: "json" } });
  const ajv = new Ajv();
  const validate = ajv.compile({ type: "array", items: { type: "object", required: ["name", "site", "native", "changed", "accepted"], properties: { name: { type: "string" }, site: { type: "string", pattern: "^[a-f0-9]{16}$" }, native: { type: "boolean" }, changed: { type: "boolean" }, accepted: { type: "boolean" } } } });
  assert.equal(validate(cases), true);
  for (const row of cases) {
    const metadata = Buffer.from(JSON.stringify({ site: row.site, changed: row.changed }));
    const previous = Buffer.from(JSON.stringify({ site: row.site, changed: false }));
    const sha256 = Buffer.from(await webcrypto.subtle.digest("SHA-256", previous)).toString("hex");
    const identity = () => nativeSiteIdentityForStartup({ file: "semio-site.json", metadata, site: row.native }, { files: [{ path: "semio-site.json", sha256 }] });
    if (row.accepted) assert.equal(identity(), row.site, row.name);
    else assert.throws(identity, undefined, row.name);
  }
});
