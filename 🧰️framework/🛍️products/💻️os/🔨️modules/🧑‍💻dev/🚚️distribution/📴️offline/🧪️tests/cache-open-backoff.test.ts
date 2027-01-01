import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./cache-open-backoff.json" with { type: "json" };

for (const failure of fixture.probeFailures) for (const offline of [false, true]) test(`startup assets share a ${failure} cache probe and recover (offline: ${offline})`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const fill = (await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8")).replace("export async function", "async function");
  const entries = Object.entries(fixture.files);
  const files = entries.map(([path, body]) => ({
    path, bytes: Buffer.byteLength(body), sha256: createHash("sha256").update(body).digest("hex"),
  }));
  const base = "https://draw.example/";
  const alarms = new Map<number, { run: () => void; delay: number }>();
  const firstOpen = Promise.withResolvers<void>(), stranded = Promise.withResolvers<void>();
  let next = 0, clock = 0, opens = 0, recovered = false;
  const network: string[] = [];
  const connectivity = { onLine: true };
  let onFetch!: (event: unknown) => void;
  new Script("const RELEASE = " + JSON.stringify({ files }) + ";\n" + fill + "\n" + script).runInNewContext({
    Blob, URL, Response, Uint8Array, crypto, AbortController, DOMException,
    Date: { now: () => clock },
    self: {
      location: { href: base + "semio-offline.js" }, navigator: connectivity,
      clients: { matchAll: async () => [] },
      addEventListener(type: string, handler: typeof onFetch) { if (type === "fetch") onFetch = handler; },
    },
    setTimeout: (run: () => void, delay: number) => { alarms.set(++next, { run, delay }); return next; },
    clearTimeout: (id: number) => alarms.delete(id),
    caches: { open: async () => {
      opens++;
      firstOpen.resolve();
      if (!recovered) {
        if (failure === "refused") throw new DOMException("CacheStorage denied", "SecurityError");
        await stranded.promise;
      }
      return { match: async (key: string) => {
        const path = files.find(file => key.endsWith(`/__semio/${file.sha256}/${file.bytes}`))!.path;
        return new Response(fixture.files[path as keyof typeof fixture.files]);
      } };
    } },
    fetch: async (url: string) => {
      const path = new URL(url).pathname.slice(1) as keyof typeof fixture.files;
      network.push(path);
      return new Response(fixture.files[path]);
    },
    console: { warn() {} },
  });
  const request = async (path: string) => {
    let reply!: Promise<Response>, lifetime!: Promise<void>;
    onFetch({
      request: new Request(base + path),
      waitUntil: (work: typeof lifetime) => { lifetime = work; },
      respondWith: (response: typeof reply) => { reply = response; },
    });
    const [response] = await Promise.all([reply, lifetime]);
    return response.text();
  };
  const startup = Promise.all([request(entries[0]![0]), request(entries[1]![0])]);
  try {
    await firstOpen.promise;
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(opens, 1);
    if (failure === "stalled") {
      const deadline = [...alarms.values()][0]!;
      assert.equal(deadline.delay, fixture.probeDeadline);
      clock = fixture.probeDeadline;
      deadline.run();
    }
    assert.deepEqual(await startup, entries.slice(0, 2).map(([, body]) => body));

    recovered = true;
    clock += fixture.retryDelay - 1;
    assert.equal(await request(entries[2]![0]), entries[2]![1]);
    assert.equal(opens, 1);
    assert.deepEqual([...network].sort(), entries.map(([path]) => path).sort());
    assert.equal(alarms.size, 0);

    if (offline) connectivity.onLine = false;
    else clock++;
    assert.equal(await request(entries[0]![0]), entries[0]![1]);
    assert.equal(opens, 2);
    assert.equal(network.length, entries.length);
    connectivity.onLine = true;
    assert.equal(await request(entries[1]![0]), entries[1]![1]);
    assert.equal(opens, 3);
    assert.equal(network.length, entries.length);
    assert.equal(alarms.size, 0);
  } finally { stranded.resolve(); }
});
