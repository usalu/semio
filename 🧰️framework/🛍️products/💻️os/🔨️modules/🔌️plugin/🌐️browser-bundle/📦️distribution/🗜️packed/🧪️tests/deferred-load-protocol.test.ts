import assert from "node:assert/strict";
import { test } from "node:test";
import Ajv from "ajv";
import { isPackedDeferredLoadCommand, isPackedDeferredLoadEvent } from "../📨️protocol/🟦️.ts";
import { loadDeferredPackedCoreV1 } from "../🔁️deferred/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./deferred-load-protocol.json" with { type: "json" };

const oracle = new Ajv({strict:false}).compile({...schema, $ref:"#/$defs/PackedDeferredLoadEvent"});

for (const row of fixture.cases) test(`deferred core load event handles ${row.name}`, () => {
  const value = {...fixture.event, ...row.fields};
  assert.equal(oracle(value), row.valid);
  assert.equal(isPackedDeferredLoadEvent(value), row.valid);
});

const commandOracle = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/$defs/PackedDeferredLoadCommand" });

for (const row of fixture.commandCases) test(`deferred core load command handles ${row.name} in the module and worker`, () => {
  const operationId = row.value && "operationId" in row.value ? row.value.operationId : undefined;
  const value = row.codePoints && typeof operationId === "string"
    ? { ...row.value, operationId: operationId.repeat(row.codePoints) }
    : row.value;
  const workerPredicate = new Function(`return (${isPackedDeferredLoadCommand.toString()})`)() as typeof isPackedDeferredLoadCommand;
  assert.equal(commandOracle(value), row.valid);
  assert.equal(isPackedDeferredLoadCommand(value), row.valid);
  assert.equal(workerPredicate(value), row.valid);
});

const workerLoad = new Function(`
  ${isPackedDeferredLoadCommand.toString()}
  return (${loadDeferredPackedCoreV1.toString()})
`)() as typeof loadDeferredPackedCoreV1;

for (const row of fixture.recoveryCases) test(`deferred core load ${row.name}`, async () => {
  const name = `packed-deferred-test:${crypto.randomUUID()}`;
  const channel = new BroadcastChannel(name);
  const owner = new AbortController();
  const stages: [number, number, string][] = [];
  const terminal = Promise.withResolvers<void>();
  const expired = setTimeout(() => {
    const error = new Error("deferred command did not settle");
    owner.abort(error);
    terminal.reject(error);
  }, 2000);
  let loads = 0;
  channel.onmessage = ({ data }) => {
    if (!oracle(data) || !isPackedDeferredLoadEvent(data)) { terminal.reject(new Error("invalid deferred event")); return; }
    stages.push([data.attempt, data.revision, data.stage]);
    if (data.stage === "paused" && data.attempt === 0) {
      for (const fields of row.send) {
        channel.postMessage({ kind: "deferred-load-command", operationId: data.operationId, attempt: data.attempt, ...fields });
      }
    } else if (data.stage === "ready" || data.stage === "cancelled" || data.stage === "failed") terminal.resolve();
  };
  const loader = {
    async load<Module>(_url: string, compile: (response: Response) => Promise<Module>) {
      if (++loads === 1) throw Object.assign(new Error("connection interrupted"), { code: "network" });
      return compile(new Response("verified core"));
    },
  };
  try {
    const load = workerLoad(loader, name, "https://local.invalid/core.wasm", response => response.text(), undefined, owner.signal);
    await Promise.all([
      terminal.promise,
      row.cancelled ? assert.rejects(load, { code: "cancelled" }) : load.then(result => assert.equal(result, "verified core")),
    ]);
    assert.deepEqual(stages, row.stages);
    assert.equal(loads, row.loads);
    assert.equal(owner.signal.aborted, false);
  } finally {
    clearTimeout(expired);
    owner.abort();
    channel.close();
  }
});

for (const row of fixture.ownerCancellationCases) test(`deferred core load ${row.name}`, async () => {
  const name = `packed-deferred-test:${crypto.randomUUID()}`;
  const channel = new BroadcastChannel(name);
  const owner = new AbortController();
  const transfer = Promise.withResolvers<Response>();
  const stages: [number, number, string][] = [];
  const terminal = Promise.withResolvers<void>();
  const expired = setTimeout(() => terminal.reject(new Error("cancelled load did not publish its terminal stage")), 2000);
  let loads = 0;
  channel.onmessage = ({ data }) => {
    if (!oracle(data) || !isPackedDeferredLoadEvent(data)) { terminal.reject(new Error("invalid deferred event")); return; }
    stages.push([data.attempt, data.revision, data.stage]);
    if (data.stage === "ready" || data.stage === "cancelled" || data.stage === "failed") terminal.resolve();
  };
  const loader = {
    async load<Module>(_url: string, compile: (response: Response) => Promise<Module>) {
      loads++;
      return compile(await transfer.promise);
    },
  };
  try {
    if (row.abortBeforeLoad) owner.abort();
    const load = workerLoad(loader, name, "https://local.invalid/core.wasm", response => response.text(), undefined, owner.signal);
    owner.abort();
    transfer.resolve(new Response("late core"));
    await Promise.all([assert.rejects(load, { code: "cancelled" }), terminal.promise]);
    assert.deepEqual(stages, row.stages);
    assert.equal(loads, row.loads);
  } finally {
    clearTimeout(expired);
    channel.close();
  }
});
