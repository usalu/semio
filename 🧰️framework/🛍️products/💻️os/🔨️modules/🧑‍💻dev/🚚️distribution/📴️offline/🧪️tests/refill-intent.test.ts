import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./refill-intent.json" with { type: "json" };
import schema from "./refill-intent.schema.json" with { type: "json" };
import Ajv2020 from "ajv/dist/2020.js";

test("the neutral refill fixture meets its schema", () => {
  const ajv = new Ajv2020({ strict: true });
  assert.equal(ajv.validate(schema, fixture), true, JSON.stringify(ajv.errors));
});

const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");

for (const row of fixture.cases) test(row.name, { timeout: 2000 }, async () => {
  const started = Promise.withResolvers<void>();
  const retire = Promise.withResolvers<void>();
  const base = "https://draw.example/";
  const handlers = new Map<string, (event: unknown) => void>();
  const notices: string[][] = [[], []];
  const clients = notices.map((inbox, index) => ({
    id: String(index),
    url: base + index,
    postMessage: (message: { type: string }) => inbox.push(message.type),
  }));
  let fills = 0;
  let firstSignal: AbortSignal | undefined;
  new Script("const RELEASE = { files: [] };\n" + script).runInNewContext({
    self: {
      location: { href: base + "semio-offline.js" },
      clients: { matchAll: async () => clients },
      addEventListener: (name: string, handler: (event: unknown) => void) => handlers.set(name, handler),
    },
    URL, AbortController, setTimeout, clearTimeout,
    caches: { open: async () => ({}) }, console: { warn() {} },
    fillReleaseV1: async (_release: unknown, { signal }: { signal: AbortSignal }) => {
      if (++fills !== 1) return;
      firstSignal = signal;
      started.resolve();
      await retire.promise;
      signal.throwIfAborted();
    },
  });
  const send = (intent: keyof typeof fixture.messages, tab = 0) => {
    let task: Promise<void> | undefined;
    handlers.get("message")!({
      data: fixture.messages[intent],
      source: clients[tab],
      waitUntil: (work: Promise<void>) => { task = work; },
    });
    assert.ok(task);
    return task;
  };
  const initial = send("start");
  await started.promise;
  const queued = row.intents.map(([intent, tab]) => send(intent as keyof typeof fixture.messages, Number(tab)));
  assert.equal(firstSignal?.aborted, row.intents.some(([intent]) => intent === "pause"));
  retire.resolve();
  await Promise.all([initial, ...queued]);
  assert.equal(fills, row.fills);
  assert.deepEqual(notices, clients.map(() => row.notices));
});
