import assert from "node:assert/strict";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { MessageChannel } from "node:worker_threads";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import Ajv from "ajv";
import { installOrdinaryReadGate, installReadGate } from "./🐍️export-cancellation.mjs";

test("the browser cancellation probe holds the real second read and ignores a different guest receipt", { timeout: 3000 }, async () => {
  const { port1, port2 } = new MessageChannel();
  class Worker extends EventTarget {
    postMessage(data, ...transfer) { port1.postMessage(data, ...transfer); }
  }
  const original = Worker.prototype.postMessage;
  const window = {};
  const observer = { disconnected: false };
  class MutationObserver {
    observe() {}
    disconnect() { observer.disconnected = true; }
  }
  runInNewContext("(" + installReadGate.toString() + ")()", { Worker, window, document: { body: {} }, MutationObserver });
  const worker = new Worker();
  const gate = window.__noteClaimedReadGate;
  const identity = { instance: 3, activationGeneration: 7n, operationId: "19", generation: "5" };
  const entry = offset => ({ kind: "turn", events: [{ kind: "mounted-download-control", payload: { ...identity, action: "read", offset } }] });
  try {
    let posted = once(port2, "message");
    worker.postMessage(entry("0"));
    assert.deepEqual((await posted)[0], entry("0"));
    assert.equal(gate.held, false);
    let delivered = false;
    posted = once(port2, "message").then(value => { delivered = true; return value; });
    worker.postMessage(entry("4096"));
    assert.equal(gate.held, true);
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(delivered, false);

    const receipt = overrides => worker.dispatchEvent(new MessageEvent("message", {
      data: { kind: "result", ok: true, value: { commandIngress: { tag: "mounted-download-ack",
        val: { ...identity, action: "cancel", sourceClosed: true, ...overrides } } } },
    }));
    receipt({ activationGeneration: 8n });
    receipt({ sourceClosed: false });
    assert.equal(gate.closed, false);
    gate.resume();
    assert.deepEqual((await posted)[0], entry("4096"));
    receipt({});
    assert.equal(gate.closed, true);
  } finally {
    gate.restore();
    port1.close();
    port2.close();
  }
  assert.equal(Worker.prototype.postMessage, original);
  assert.equal(observer.disconnected, true);
});

test("the ordinary browser probe holds the second read and admits only the original retirement reply", { timeout: 3000 }, async () => {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️ordinary-export-cancellation.json", import.meta.url), "utf8"));
  const identifier = { type: "string", minLength: 1 };
  const operation = { type: "string", pattern: "^[0-9]+$" };
  const valid = new Ajv().compile({
    type: "object", required: ["owner", "foreignOperationId", "reads", "retirement", "foreignReceipt"],
    properties: {
      owner: { type: "object", required: ["actorId", "instanceId", "operationId"], properties: { actorId: identifier, instanceId: { type: "integer", minimum: 0 }, operationId: operation } },
      foreignOperationId: operation, reads: { type: "array", items: identifier, minItems: 2, maxItems: 2, uniqueItems: true },
      retirement: identifier, foreignReceipt: identifier,
    },
  });
  assert.equal(valid(fixture), true, JSON.stringify(valid.errors));
  const { port1, port2 } = new MessageChannel();
  class Worker extends EventTarget {
    postMessage(data, ...transfer) { port1.postMessage(data, ...transfer); }
  }
  const original = Worker.prototype.postMessage;
  const window = {};
  runInNewContext("(" + installOrdinaryReadGate.toString() + ")()", { Worker, window });
  const gate = window.__noteOrdinaryExportGate;
  const worker = new Worker();
  const owner = { ...fixture.owner, operationId: BigInt(fixture.owner.operationId) };
  const read = requestId => ({ kind: "takeSegmentedDownloadChunk", requestId, ...owner });
  const retire = { kind: "retireSegmentedDownload", requestId: fixture.retirement, activationGeneration: 7n, ...owner };
  const send = async message => {
    const posted = once(port2, "message");
    worker.postMessage(message);
    assert.deepEqual((await posted)[0], message);
  };
  const reply = (requestId, ok) => worker.dispatchEvent(new MessageEvent("message", { data: { kind: "result", requestId, ok } }));
  try {
    await send(read(fixture.reads[0]));
    await send({ ...read(fixture.foreignReceipt), operationId: BigInt(fixture.foreignOperationId) });
    assert.equal(gate.held, false);
    let delivered = false;
    const pending = once(port2, "message").then(([message]) => { delivered = true; return message; });
    worker.postMessage(read(fixture.reads[1]));
    assert.equal(gate.held, true);
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(delivered, false);
    gate.resume();
    assert.deepEqual(await pending, read(fixture.reads[1]));
    await send({ ...retire, requestId: fixture.foreignReceipt, operationId: BigInt(fixture.foreignOperationId) });
    assert.equal(gate.retirementRequests, 0);
    await send(retire);
    assert.equal(gate.retirementRequests, 1);
    reply(fixture.foreignReceipt, true);
    assert.equal(gate.admitted, false);
    reply(fixture.retirement, false);
    assert.equal(gate.admitted, false);
    reply(fixture.retirement, true);
    assert.equal(gate.admitted, true);
  } finally {
    gate.restore();
    port1.close();
    port2.close();
  }
  assert.equal(Worker.prototype.postMessage, original);
});
