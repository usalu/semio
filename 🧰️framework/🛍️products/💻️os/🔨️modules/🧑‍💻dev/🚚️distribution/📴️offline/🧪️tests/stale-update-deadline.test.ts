import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./stale-update-deadline.json" with { type: "json" };

test("a hung update check cannot prevent retrying a verified release change", async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const fill = (await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8")).replace("export async function", "async function");
  const file = {
    path: fixture.path, bytes: Buffer.byteLength(fixture.contents),
    sha256: createHash("sha256").update(fixture.contents).digest("hex"),
  };
  const notices: string[] = [], tasks = new Map<number, { run: () => void; delay: number }>();
  const entered = Promise.withResolvers<void>(), firstUpdate = Promise.withResolvers<void>();
  let next = 0, updates = 0;
  let handleFetch!: (event: unknown) => void;
  const base = "https://draw.example/";
  new Script("const RELEASE = " + JSON.stringify({ files: [file] }) + ";\n" + fill + "\n" + script).runInNewContext({
    URL, Blob, Response, Uint8Array, crypto, AbortController,
    self: {
      location: { href: base + "semio-offline.js" },
      registration: { update: () => {
        if (++updates === 1) { entered.resolve(); return firstUpdate.promise; }
        return Promise.resolve();
      } },
      clients: { matchAll: async () => [{
        url: base,
        postMessage: (message: { type: string }) => notices.push(message.type),
      }] },
      addEventListener: (type: string, handler: typeof handleFetch) => { if (type === "fetch") handleFetch = handler; },
    },
    setTimeout: (run: () => void, delay: number) => { tasks.set(++next, { run, delay }); return next; },
    clearTimeout: (key: number) => tasks.delete(key),
    caches: { open: async () => ({ match: async () => undefined }) },
    fetch: async () => new Response(fixture.changed),
    console: { warn() {} },
  });
  const request = () => {
    let lifetime!: Promise<void>, answer!: Promise<Response>;
    handleFetch({
      request: new Request(base + fixture.path),
      waitUntil: (work: typeof lifetime) => { lifetime = work; },
      respondWith: (response: typeof answer) => { answer = response; },
    });
    return { lifetime, answer };
  };
  const first = request();
  try {
    assert.equal((await first.answer).type, "error");
    await entered.promise;
    assert.deepEqual(notices, ["semio.cache-miss", "semio.stale"]);
    const timeouts = [...tasks.values()];
    assert.deepEqual(timeouts.map(timer => timer.delay), [fixture.deadline]);
    timeouts[0]!.run();
    await first.lifetime;
    assert.equal(tasks.size, 0);
    const second = request();
    assert.equal((await second.answer).type, "error");
    await second.lifetime;
    assert.equal(updates, 2);
    assert.deepEqual(notices, ["semio.cache-miss", "semio.stale", "semio.cache-miss", "semio.stale"]);
    assert.equal(tasks.size, 0);
  } finally { firstUpdate.resolve(); }
});
