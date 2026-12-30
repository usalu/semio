import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./foreground-cache-write.json" with { type: "json" };

for (const owner of fixture.owners) test(`verified asset can paint while a ${owner} cache write is held`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const fill = (await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8")).replace("export async function", "async function");
  const file = {
    path: fixture.path, bytes: Buffer.byteLength(fixture.payload),
    sha256: createHash("sha256").update(fixture.payload).digest("hex"),
  };
  const writing = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const listeners = new Map<string, (event: unknown) => void>(), notices: string[] = [];
  let cached: Response | undefined, fetches = 0;
  const base = "https://draw.example/";
  new Script("const RELEASE = " + JSON.stringify({ files: [file] }) + ";\n" + fill + "\n" + script).runInNewContext({
    Blob, URL, Response, Uint8Array, crypto, AbortController, setTimeout, clearTimeout,
    self: {
      location: { href: base + "semio-offline.js" },
      clients: { matchAll: async () => [{ url: base, postMessage: (message: { type: string }) => notices.push(message.type) }] },
      addEventListener: (type: string, handler: (event: unknown) => void) => listeners.set(type, handler),
    },
    caches: { open: async () => ({
      match: async () => cached?.clone(),
      put: async (_: string, response: Response) => {
        writing.resolve();
        await finish.promise;
        cached = response;
      },
    }) },
    fetch: async () => { fetches++; return new Response(fixture.payload); },
    console: { warn() {} },
  });
  const dispatch = (type: string, fields: object) => {
    let lifetime!: Promise<void>, answer: Promise<Response> | undefined;
    listeners.get(type)!({
      ...fields, waitUntil: (work: typeof lifetime) => { lifetime = work; },
      respondWith: (response: typeof answer) => { answer = response; },
    });
    return { lifetime, answer };
  };
  const fetchAsset = () => dispatch("fetch", { request: new Request(base + fixture.path) });
  const original = owner === "foreground" ? fetchAsset() : dispatch("message", { data: { type: "semio.rest" } });
  let later: ReturnType<typeof fetchAsset> | undefined, guard: ReturnType<typeof setTimeout> | undefined;
  try {
    await writing.promise;
    later = fetchAsset();
    const answers = [original.answer, later.answer].filter((answer): answer is Promise<Response> => !!answer);
    const paints = await Promise.race([
      Promise.all(answers.map(async response => (await response).text())),
      new Promise<never>((_, reject) => {
        guard = setTimeout(() => reject(new Error("a verified response was held by cache publication")), fixture.guardMs);
      }),
    ]);
    assert.deepEqual(paints, answers.map(() => fixture.payload));
    assert.equal(fetches, 1);
    assert.equal(cached, undefined);
    assert.ok(!notices.includes("semio.ready"));
  } finally {
    clearTimeout(guard);
    finish.resolve();
    await Promise.all([original.lifetime, later?.lifetime]);
  }
  assert.equal(await cached?.text(), fixture.payload);
  assert.equal(notices.includes("semio.ready"), owner === "offline refill");
});
