/** 🧪️ Runs the staged service worker in a `node:vm` realm against a plain static server: a first install keeps only the start files, the rest follows on request and only then counts as ready, and a changed site is never mixed in. Digests are checked against `node:crypto`. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { createContext, Script } from "node:vm";
import { releaseSiteV1, stageReleaseV1 } from "../../🏷️release/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

async function worker(output: string, base: string, active: boolean, entries: Map<string, Response>) {
  const listeners = new Map<string, (event: any) => void>(), told: { type: string; fetched?: boolean }[] = [];
  let updates = 0;
  const store = { match: async (key: string) => entries.get(key)?.clone(), put: async (key: string, value: Response) => void entries.set(key, value), keys: async () => [...entries.keys()].map(url => ({ url })), delete: async (request: { url: string }) => entries.delete(request.url) };
  const self = {
    location: { href: new URL("semio-offline.js", base).href },
    registration: { active: active ? {} : null, update: async () => void updates++ },
    clients: { matchAll: async () => [{ postMessage: (message: { type: string }) => told.push(message) }], claim: async () => undefined },
    addEventListener: (type: string, listener: (event: any) => void) => listeners.set(type, listener),
    skipWaiting: async () => undefined,
  };
  const realm = createContext({ self, caches: { open: async () => store }, fetch, Response, URL, crypto, AbortController, AbortSignal, Uint8Array, console: { warn() {}, error() {} } });
  new Script(await readFile(join(output, "semio-offline.js"), "utf8")).runInContext(realm);
  const dispatch = async (type: string, event: Record<string, unknown> = {}) => {
    let work: Promise<unknown> | undefined;
    listeners.get(type)!({ ...event, waitUntil: (promise: Promise<unknown>) => (work = promise), respondWith: (promise: Promise<Response>) => (work = Promise.resolve(promise)) });
    return work;
  };
  const get = async (path: string, method = "GET") => await dispatch("fetch", { request: { method, url: new URL(path.split("/").map(encodeURIComponent).join("/"), base).href } }) as Response;
  const visit = async (path: string) => await dispatch("fetch", { request: new Proxy(new Request(new URL(path, base)), { get: (request, key) => key === "mode" ? "navigate" : Reflect.get(request, key, request) }) }) as Response | undefined;
  return { dispatch, get, visit, told, updates: () => updates };
}

test("a first install keeps the start files, the rest follows and only then is ready, and a changed site is not mixed in", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-"));
  const source = join(root, "distribution"), output = join(root, "release");
  const server = createServer(async (request, response) => {
    try {
      response.end(await readFile(join(output, decodeURIComponent(request.url!.slice(1)))));
    } catch {
      response.writeHead(404).end();
    }
  });
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    const release = await stageReleaseV1({ source, output, start: fixture.start, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const stored = (entries: Map<string, Response>) => release.files.filter(file => entries.has(new URL("__semio/" + file.sha256, base).href)).map(file => file.path).sort();
    const needed = release.files.filter(file => file.start).map(file => file.path).sort();
    assert.deepEqual(release.files.filter(file => !file.start && !file.path.startsWith("LICENSES")).map(file => file.path).sort(), [...fixture.later].sort());

    const entries = new Map<string, Response>(), first = await worker(output, base, false, entries);
    await first.dispatch("install");
    assert.deepEqual(stored(entries), needed);
    assert.equal(await (await first.get("b/later.js")).text(), fixture.files["b/later.js"]);
    assert.ok(!first.told.some(message => message.type === "semio.ready"));
    await first.dispatch("message", { data: { type: "semio.rest" } });
    assert.equal(stored(entries).length, release.files.length);
    for (const file of release.files) assert.equal(createHash("sha256").update(new Uint8Array(await entries.get(new URL("__semio/" + file.sha256, base).href)!.clone().arrayBuffer())).digest("hex"), file.sha256, file.path);
    assert.equal(first.told.filter(message => message.type === "semio.ready" && message.fetched).length, 1);

    server.close();
    const head = await first.get("a/engine.txt", "HEAD");
    assert.equal(head.status, 200);
    assert.equal(await head.text(), "");
    assert.equal(await (await first.get("a/🖌️font.txt")).text(), fixture.files["a/🖌️font.txt"]);
    const recovered = (await first.visit("editor/scene?zoom=2"))!;
    assert.equal(recovered.status, 200);
    assert.equal(await recovered.text(), await readFile(join(output, "404.html"), "utf8"));
    await once(server.listen(Number(new URL(base).port), "127.0.0.1"), "listening");

    const update = new Map<string, Response>();
    await (await worker(output, base, true, update)).dispatch("install");
    assert.equal(stored(update).length, release.files.length);

    const interrupted = new Map<string, Response>(), old = await worker(output, base, false, interrupted);
    await old.dispatch("install");
    await writeFile(join(output, "b/later.js"), "export const later = 2;");
    await rm(join(output, "a/engine.txt"));
    await old.dispatch("message", { data: { type: "semio.rest" } });
    assert.ok(!old.told.some(message => message.type === "semio.ready"));
    assert.ok(old.told.some(message => message.type === "semio.rest-stopped") && old.told.some(message => message.type === "semio.stale"));
    assert.ok(old.updates() > 0);
    assert.equal((await old.get("b/later.js")).type, "error");
    assert.ok(!stored(interrupted).includes("b/later.js"));
  } finally {
    server.closeAllConnections();
    server.close();
    await rm(root, { recursive: true, force: true });
  }
});
