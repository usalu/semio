import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./advisory-delivery.json" with { type: "json" };

for (const row of fixture.conditions) test(`worker ${row.operation} when ${row.fault}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const fill = (await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8")).replace("export async function", "async function");
  const base = "https://draw.example/";
  const notices: string[] = [], progress: object[] = [];
  const listeners = new Map<string, (event: unknown) => void>(), entries = new Map<string, Response>();
  const file = {
    path: fixture.asset, bytes: Buffer.byteLength(fixture.payload), start: true,
    sha256: createHash("sha256").update(fixture.payload).digest("hex"),
  };
  let updates = 0, activations = 0;
  const paused = row.fault.startsWith("client enumeration paused"), cancel = "cancel" in row && row.cancel;
  const headerWait = row.fault === "response headers held", enteredFetch = Promise.withResolvers<void>();
  const discovery = Promise.withResolvers<void>();
  const entered = Promise.withResolvers<void>();
  const stored = Promise.withResolvers<void>();
  const current = {
    id: "requesting-tab",
    url: base + "current",
    postMessage(message: { type: string }, ports?: MessagePort[]) {
      notices.push(message.type);
      if (message.type === "semio.progress") progress.push({ ...message });
      if (ports) { ports[0]!.postMessage(true); ports[0]!.close(); }
    },
  };
  const self = {
    location: { href: base + "semio-offline.js" },
    registration: { active: null, update: async () => { updates++; } },
    clients: { matchAll: async () => {
      if (row.fault === "client enumeration unavailable") throw new Error("Cannot list clients");
      if (paused || row.fault === "client enumeration stuck") {
        entered.resolve();
        await discovery.promise;
      }
      return [
        { url: base + "leaving", postMessage() { throw new Error("Cannot deliver to client"); } },
        current,
      ];
    } },
    addEventListener: (name: string, handler: (event: unknown) => void) => listeners.set(name, handler),
    skipWaiting: async () => { activations++; },
  };
  new Script("const RELEASE = " + JSON.stringify({ files: [file] }) + ";\n" + fill + "\n" + script).runInNewContext({
    self, URL, Blob, Response, Uint8Array, crypto, AbortController, MessageChannel, clearTimeout, console: { warn() {} },
    setTimeout: row.fault === "client enumeration stuck" ? (callback: () => void) => setTimeout(callback, 20) : setTimeout,
    caches: { open: async () => ({ match: async (key: string) => entries.get(key)?.clone(), put: async (key: string, response: Response) => { entries.set(key, response); stored.resolve(); } }) },
    fetch: async (_url: string, init: { signal: AbortSignal }) => {
      if (!headerWait) return new Response(row.operation === "stale" ? "changed bytes" : fixture.payload);
      return new Promise<Response>((_, reject) => {
        init.signal.addEventListener("abort", () => reject(init.signal.reason), { once: true });
        enteredFetch.resolve();
      });
    },
  });
  const dispatch = (name: string, event: object = {}) => {
    const tasks: Promise<unknown>[] = [];
    let answer: Promise<Response> | undefined;
    listeners.get(name)!({ ...event, waitUntil: (work: Promise<unknown>) => tasks.push(work), respondWith: (work: Promise<Response>) => { answer = work; } });
    return { answer, lifetime: () => Promise.all(tasks) };
  };
  if (row.operation === "install") {
    const event = dispatch("install");
    try {
      if (headerWait) {
        await withDeadline(enteredFetch.promise);
        assert.deepEqual(notices, []);
        dispatch("message", { data: { type: "semio.cancel" } });
      }
      if (paused) {
        await withDeadline(entered.promise);
        await withDeadline(stored.promise);
        assert.deepEqual(notices, []);
        if (cancel) {
          await new Promise(resolve => setTimeout(resolve, 0));
          dispatch("message", { data: { type: "semio.cancel" } });
        }
        discovery.resolve();
      }
      if (cancel) await assert.rejects(withDeadline(event.lifetime()), { name: "AbortError" });
      else await withDeadline(event.lifetime());
    }
    finally {
      if (headerWait) {
        dispatch("message", { data: { type: "semio.cancel" } });
        await event.lifetime().catch(() => undefined);
      }
      discovery.resolve();
    }
  }
  if (row.operation === "refill") {
    const source = row.requester === "current" ? { ...current } : row.requester === "outside"
      ? { ...current, url: "https://separate.example/other-tab" } : undefined;
    await dispatch("message", { data: { type: "semio.rest" }, source }).lifetime();
  }
  if (row.operation === "asset" || row.operation === "stale") {
    const event = dispatch("fetch", { request: new Request(base + fixture.asset) });
    try {
      if (paused) await withDeadline(entered.promise);
      const response = await withDeadline(event.answer!);
      if (paused) assert.deepEqual(notices, []);
      if (row.operation === "stale") assert.equal(response.type, "error");
      else assert.equal(await response.text(), fixture.payload);
    } finally { discovery.resolve(); }
    await event.lifetime();
  }
  if (row.operation === "update") await dispatch("message", { data: { type: "semio.update" }, source: current }).lifetime();
  assert.equal(activations, 0);
  assert.equal(entries.size, row.retained);
  if (row.retained) assert.equal(await entries.get(base + "__semio/" + file.sha256 + "/" + file.bytes)!.text(), fixture.payload);
  assert.deepEqual(notices, row.notices);
  if (row.operation === "install" && paused && !cancel) {
    assert.deepEqual(progress, [{ type: "semio.progress", done: file.bytes, total: file.bytes }]);
  }
  assert.equal(updates, row.updates);
});

async function withDeadline<T>(work: Promise<T>): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([work, new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(new Error("release work waited for client delivery")), 250);
    })]);
  } finally { clearTimeout(timer); }
}
