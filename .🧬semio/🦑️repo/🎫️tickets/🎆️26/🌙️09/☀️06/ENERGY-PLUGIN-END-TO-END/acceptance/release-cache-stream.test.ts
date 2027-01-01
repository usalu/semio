import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { runInNewContext } from "node:vm";
import { writeStaticSiteStorageWorker } from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import fixture from "./release-cache-stream.fixture.json";

const origin = "http://localhost";
const digest = (body: string) => createHash("sha256").update(body).digest("hex").slice(0, 16);

test("the published worker streams path-keyed payloads and still verifies content-keyed bytes", async () => {
  const generated = resolve(import.meta.dirname, "../🗑️generated");
  mkdirSync(generated, { recursive: true });
  const dir = mkdtempSync(join(generated, "cache-stream-"));
  const large = Object.fromEntries(fixture.assets.filter(asset => asset.kind !== "path").map(asset => [
    fixture.tree + asset.path, digest(asset.kind === "hash" ? asset.body : "a different released body"),
  ]));
  large[fixture.tree + fixture.lookup.alias] = large[fixture.tree + fixture.lookup.target];
  try {
    await writeStaticSiteStorageWorker(dir, { trees: [fixture.tree], large }, "");
    const program = await Bun.file(join(dir, "storage-worker.js")).text();
    const seen = new Map<string, { bytes: string; type: string | null }>();
    const stoppers: Promise<unknown>[] = [];
    let buffers = 0, abandoned = 0;
    let wait = 0;
    let networkGate: Promise<void> | undefined;
    let networkStarts = 0;
    let ownerSignal: AbortSignal | undefined;
    const lookups: Array<string | undefined> = [];
    const cache = {
      async match() { return undefined; },
      async keys(query?: string) {
        lookups.push(query);
        const keys = query === undefined ? [...seen.keys()] : seen.has(query) ? [query] : [];
        return keys.map(key => new Request(origin + key));
      },
      async put(key: string, value: Response) {
        if (key.endsWith("quota.dat")) {
          const stream = value.body!;
          const cancel = stream.cancel.bind(stream);
          stream.cancel = (...arguments_) => { abandoned++; return cancel(...arguments_); };
          throw new DOMException("controlled quota", "QuotaExceededError");
        }
        const bytes = await value.text();
        seen.set(key, { bytes, type: value.headers.get("content-type") });
      },
    };
    const listeners = new Map<string, (event: unknown) => void>();
    runInNewContext(program, {
      addEventListener: (name: string, handler: (event: unknown) => void) => listeners.set(name, handler),
      location: { origin }, console, URL, TextEncoder, TextDecoder, Uint8Array, Uint32Array, AbortController, AbortSignal, Response, Request, Headers, crypto,
      caches: { open: async () => cache },
      fetch: async (request: Request, options?: RequestInit) => {
        networkStarts++;
        if (networkGate) {
          ownerSignal ??= options?.signal ?? undefined;
          await networkGate;
        }
        const asset = fixture.assets.find(row => origin + fixture.tree + row.path === request.url)!;
        const response = new Response(asset.body, { status: asset.status, headers: { "content-type": "application/x-bem-test" } });
        const clone = response.clone.bind(response);
        response.clone = () => {
          const cloneResponse = clone();
          const arrayBuffer = cloneResponse.arrayBuffer.bind(cloneResponse);
          cloneResponse.arrayBuffer = () => { buffers++; return arrayBuffer(); };
          return cloneResponse;
        };
        return response;
      },
    });
    for (const asset of fixture.assets) {
      buffers = 0;
      abandoned = 0;
      const path = fixture.tree + asset.path;
      const key = large[path] ? "/semio-release/" + large[path] : path;
      const response = await new Promise<Response>(resolve => {
        listeners.get("fetch")!({
          clientId: "a", request: new Request(origin + path),
          respondWith: resolve, waitUntil: (promise: Promise<unknown>) => { stoppers.push(promise); },
        });
      });
      expect(response.status).toBe(asset.status);
      expect(await response.text()).toBe(asset.body);
      await Promise.all(stoppers.splice(0));
      expect(buffers).toBe(asset.buffers);
      expect(abandoned).toBe(asset.cache === "quota" ? 1 : 0);
      expect(seen.get(key)).toEqual(asset.cache === "stored" ? { bytes: asset.body, type: "application/x-bem-test" } : undefined);
      const available: boolean[] = await new Promise(resolve => {
        listeners.get("message")!({
          data: { type: "semio.startup-availability", paths: [path] },
          ports: [{ postMessage: resolve }],
          waitUntil: () => { wait++; },
        });
      });
      expect(available).toEqual([asset.cache === "stored"]);
    }
    lookups.length = 0;
    seen.set(fixture.lookup.unlisted, {bytes: "older release", type: null});
    const paths = fixture.lookup.paths.map(path => path && !path.startsWith("/") ? fixture.tree + path : path);
    const available: boolean[] = await new Promise(resolve => {
      listeners.get("message")!({
        data: {type: "semio.startup-availability", paths},
        ports: [{postMessage: resolve}],
        waitUntil: () => { wait++; },
      });
    });
    expect(available).toEqual(fixture.lookup.expected);
    expect(lookups).toEqual(fixture.lookup.queried.map(asset => {
      const path = fixture.tree + asset;
      return large[path] ? "/semio-release/" + large[path] : path;
    }));
    expect(wait).toBe(fixture.assets.length + 1);

    const law = fixture.cancelledWait;
    const originGate = Promise.withResolvers<void>();
    networkGate = originGate.promise;
    networkStarts = 0;
    const demand = (clientId: string) => new Promise<Response>((resolve, reject) => {
      listeners.get("fetch")!({
        clientId, request: new Request(origin + fixture.tree + law.asset, {headers: {"x-semio-startup": law.download}}),
        respondWith: (response: Promise<Response>) => { response.then(resolve, reject); },
        waitUntil: (promise: Promise<unknown>) => { stoppers.push(promise); },
      });
    });
    const cancel = (client: string) => listeners.get("message")!({
      source: {id: client}, data: {type: "semio.startup-cancel", downloadId: law.download}, ports: [],
    });
    const first = demand(law.owner);
    try {
      await Bun.sleep(0);
      expect(networkStarts).toBe(1);
      const waiting = demand(law.waiting);
      let outcome = "pending";
      void waiting.then(() => { outcome = "resolved"; }, error => { outcome = error.name; });
      await Bun.sleep(0);
      cancel(law.stranger);
      await Bun.sleep(0);
      expect(outcome).toBe("pending");
      cancel(law.waiting);
      await Bun.sleep(0);
      expect(outcome).toBe("AbortError");
      expect(networkStarts).toBe(1);
      expect(ownerSignal?.aborted).toBe(false);
    } finally { originGate.resolve(); }
    expect(await (await first).text()).toBe(fixture.assets[0].body);
    await Promise.all(stoppers.splice(0));
    expect(networkStarts).toBe(1);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
