import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./offline-reconnect.json" with { type: "json" };

for (const row of fixture.cases) test(`reconnect during an offline refill with outcome ${row.outcome} and ${row.online} online events`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  let notify!: () => void, entered!: () => void;
  const held = new Promise<void>(resolve => { notify = resolve; });
  const began = new Promise<void>(resolve => { entered = resolve; });
  const handlers = new Map<string, (event: unknown) => void>(), notices: string[] = [];
  let transfers = 0;
  const self = {
    location: { href: "https://draw.example/semio-offline.js" },
    registration: { update: async () => {} },
    clients: { matchAll: async () => [{ url: "https://draw.example/", postMessage: (message: { type: string }) => { notices.push(message.type); } }] },
    addEventListener: (name: string, handler: (event: unknown) => void) => handlers.set(name, handler),
  };
  new Script("const RELEASE = { files: [] };\n" + script).runInNewContext({
    self, URL, AbortController, setTimeout, clearTimeout,
    caches: { open: async () => ({}) }, console: { warn() {} },
    fillReleaseV1: async () => {
      if (++transfers !== 1) return;
      entered();
      await held;
      if (row.outcome === "network") throw new TypeError("Network interrupted");
      if (row.outcome === "http") throw new Error("release.fetch-failed 503 draw.js");
      if (row.outcome === "idle") throw new Error("release.transfer-idle draw.js");
      if (row.outcome === "stale") throw new Error("release.fetch-failed 404 draw.js");
    },
  });
  const send = (data: { type: string; reconnected?: boolean }) => {
    let task!: Promise<void>;
    handlers.get("message")!({ data, waitUntil: (work: Promise<void>) => { task = work; } });
    return task;
  };
  const initial = send({ type: "semio.rest" });
  await began;
  const online = Array.from({ length: row.online }, () => send(fixture.message));
  assert.equal(transfers, 1);
  notify();
  await Promise.all([initial, ...online]);
  assert.equal(transfers, row.transfers);
  assert.deepEqual(notices, row.notices);
});
