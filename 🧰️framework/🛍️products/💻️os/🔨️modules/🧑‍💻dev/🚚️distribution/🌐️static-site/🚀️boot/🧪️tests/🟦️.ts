/** 🧪️ Optional browser services leave startup usable when access is refused. */
import { expect, spyOn, test } from "bun:test";
import { createHash } from "node:crypto";
import { JSDOM } from "jsdom";
import { startStaticSiteV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const body = Uint8Array.from(fixture.part);
const digest = createHash("sha256").update(body).digest("hex");

async function inBrowser(run: (document: Document, navigator: Navigator) => Promise<void>, services: Record<string, unknown> = {}) {
  const { window } = new JSDOM("", { url: "https://forms.example/" });
  const { document, navigator } = window;
  const indexedDB = { open: () => {
    const request = { result: { close() {} }, onsuccess: () => {} };
    queueMicrotask(() => request.onsuccess());
    return request;
  } };
  const overrides = { document, navigator, indexedDB, WebAssembly: { Suspending() {}, promising() {} } };
  const supplied = { ...Object.getOwnPropertyDescriptors(overrides), ...Object.getOwnPropertyDescriptors(services) };
  const original = Object.fromEntries(Object.keys(supplied).map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]));
  try {
    for (const [key, descriptor] of Object.entries(supplied)) Object.defineProperty(globalThis, key, { ...descriptor, configurable: true });
    await run(document, navigator);
  } finally {
    for (const [key, descriptor] of Object.entries(original)) {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
    window.close();
  }
}

for (const entry of fixture.cases) {
  test(entry.name, async () => {
    const prefix = entry.release ? `/r/${entry.release}` : "";
    const part = { path: `${prefix}/semio-parts/${digest}.gzpart`, bytes: body.length };
    const succeed = <T>(operation: string, value: T): T => {
      if (operation === entry.refused) throw new DOMException(operation, "SecurityError");
      return value;
    };
    const caches = { open: async () => succeed("open", {
      keys: async () => succeed("keys", [new Request("https://forms.example/parts/old.gz")]),
      delete: async () => succeed("delete", true),
      match: async () => succeed("match", undefined),
      put: async () => {},
    }) };
    const requested: string[] = [];
    const fetch = async (path: string) => {
      requested.push(path);
      return new Response(body);
    };
    const logged = spyOn(console, "error").mockImplementation(() => {});
    try {
      await inBrowser(async (document, navigator) => {
        Object.defineProperty(navigator, "locks", { value: {
          query: async () => succeed("query", { held: [] }),
          request: async (_name: string, _options: LockOptions, run: () => Promise<never>) => {
            succeed("request", undefined);
            return run();
          },
        } });
        await startStaticSiteV1({ version: 1, entries: [], files: [{ path: "/app.wasm", load: "startup" as const, bytes: body.length, type: "application/wasm", sha256: digest, parts: [part] }] });
        expect(requested).toEqual([part.path]);
        expect(document.getElementById("semio-loader")?.textContent).toBeUndefined();
        expect(logged).not.toHaveBeenCalled();
      }, { get caches() { return succeed("access", caches); }, fetch });
    } finally {
      logged.mockRestore();
    }
  });
}

for (const state of fixture.persistence) {
  test(`startup remains usable when persistent storage is ${state}`, async () => {
    const permission = Promise.withResolvers<boolean>();
    let requested = false;
    const logged = spyOn(console, "error").mockImplementation(() => {});
    try {
      await inBrowser(async (document, navigator) => {
        Object.defineProperty(navigator, "storage", { value: { persist() {
          requested = true;
          if (state === "refused") throw new DOMException("Persistence refused", "SecurityError");
          return permission.promise;
        } } });
        const startup = startStaticSiteV1({ version: 1, entries: [], files: [] });
        let timer: ReturnType<typeof setTimeout> | undefined;
        const unsettled = new Promise<boolean>(resolve => { timer = setTimeout(() => resolve(false), 80); });
        try {
          expect(await Promise.race([startup.then(() => true), unsettled])).toBe(true);
          expect(requested).toBe(true);
          expect(document.getElementById("semio-loader") === null).toBe(true);
          expect(logged).not.toHaveBeenCalled();
        } finally {
          clearTimeout(timer);
          permission.resolve(false);
          await startup;
        }
      });
    } finally {
      logged.mockRestore();
    }
  });
}

for (const entry of fixture.tabLocks) {
  test(entry.name, async () => {
    const inquiry = Promise.withResolvers<LockManagerSnapshot>();
    let held: LockInfo[] = [];
    let queried = false;
    await inBrowser(async (document, navigator) => {
      Object.defineProperty(navigator, "locks", { value: {
        query: async () => {
          queried = true;
          return entry.pending ? inquiry.promise : { held };
        },
        request: async (name: string, { mode }: LockOptions, run: () => Promise<never>) => {
          held = [{ name, mode, clientId: "current" }];
          if (entry.concurrent) held.push({ name, mode, clientId: "other" });
          return run();
        },
      } });
      const startup = startStaticSiteV1({ version: 1, entries: [], files: [] });
      let alarm: ReturnType<typeof setTimeout> | undefined;
      try {
        expect(await Promise.race([
          startup.then(() => true),
          new Promise<boolean>(resolve => { alarm = setTimeout(() => resolve(false), 80); }),
        ])).toBe(true);
        expect(queried).toBe(true);
        expect(document.getElementById("semio-loader")).toBeNull();
        expect(document.getElementById("semio-second-tab") !== null).toBe(entry.notice);
      } finally {
        clearTimeout(alarm);
        inquiry.resolve({ held });
        await startup;
      }
    });
  });
}

for (const state of fixture.storageProbe.failures) {
  test(`a browser storage probe offers recovery when ${state}`, async () => {
    let closed = false;
    const request: { onblocked?: () => void; onsuccess?: () => void; result: { close(): void } } = {
      result: { close() { closed = true; } },
    };
    const indexedDB = { open: () => {
      if (state === "blocked") queueMicrotask(() => request.onblocked?.());
      return request;
    } };
    const timeout = setTimeout;
    let reloaded = false;
    const location = { reload() { reloaded = true; } };
    await inBrowser(async document => {
      let alarm: ReturnType<typeof setTimeout> | undefined;
      const observed = new Promise<boolean>(resolve => { alarm = timeout(() => resolve(false), 80); });
      try {
        const startup = startStaticSiteV1({ version: 1, entries: [], files: [] });
        expect(await Promise.race([startup.then(() => true), observed])).toBe(true);
        expect(document.querySelector("#semio-loader [role=status]")?.textContent).toBe(fixture.storageProbe.status);
        request.onsuccess?.();
        expect(closed).toBe(true);
        const retry = document.querySelector<HTMLButtonElement>("#semio-loader button");
        expect(retry?.textContent).toBe(fixture.storageProbe.retry);
        retry?.click();
        expect(reloaded).toBe(true);
      } finally { clearTimeout(alarm); }
    }, { indexedDB, location, setTimeout: (callback: () => void, delay?: number) => timeout(callback, delay === fixture.storageProbe.deadline ? 0 : delay) });
  });
}

const parts = fixture.concurrent.parts.map(data => {
  const payload = Uint8Array.from(data), digest = createHash("sha256").update(payload).digest("hex");
  return { path: `/r/0123456789ab/semio-parts/${digest}.gzpart`, bytes: payload.length, payload };
});
const manifest = { version: 1 as const, entries: [], files: [{ path: "/app.wasm", load: "startup" as const, bytes: parts.length, type: "application/wasm", sha256: digest, parts }] };

test("startup bounds concurrent part requests and fetches each address once", async () => {
  const requested: string[] = [];
  let active = 0, peak = 0;
  let observer: MutationObserver | undefined, initialText: string | null, repeats = 0, statusContainsOnlyText = false;
  const fetch = async (path: string) => {
    if (!observer) {
      const label = document.querySelector("#semio-loader > div")!;
      initialText = label.textContent;
      statusContainsOnlyText = label.getAttribute("role") === "status" && label.children.length === 0;
      observer = new document.defaultView!.MutationObserver(records => {
        for (const record of records) for (const node of record.addedNodes) if (node.textContent === initialText) repeats++;
      });
      observer.observe(label, { childList: true });
    }
    requested.push(path);
    peak = Math.max(peak, ++active);
    await new Promise(resolve => setTimeout(resolve, 5));
    active--;
    return new Response(parts.find(part => part.path === path)!.payload);
  };
  await inBrowser(async document => {
    try {
      await startStaticSiteV1({ ...manifest, files: [{ ...manifest.files[0]!, parts: [...parts, parts[0]!] }] });
    } finally { observer?.disconnect(); }
    expect(peak).toBe(fixture.concurrent.peak);
    expect(requested.toSorted()).toEqual(parts.map(part => part.path).toSorted());
    expect(repeats).toBe(fixture.concurrent.repeatAnnouncements);
    expect(statusContainsOnlyText).toBe(true);
    expect(document.getElementById("semio-loader")).toBeNull();
  }, { fetch, caches: undefined });
});

test("cancelling startup stops in-flight parts and offers a fresh attempt", async () => {
  const began = Promise.withResolvers<void>();
  let requests = 0, cancelled = 0, retrying = false;
  const fetch = (path: string, init?: RequestInit): Promise<Response> => {
    if (retrying) return Promise.resolve(new Response(parts.find(part => part.path === path)!.payload));
    requests++;
    began.resolve();
    return new Promise((_, reject) => {
      const signal = init?.signal;
      if (!signal) { reject(new Error("expected a cancellable download")); return; }
      signal.addEventListener("abort", () => { cancelled++; reject(signal.reason); }, { once: true });
    });
  };
  await inBrowser(async document => {
    const startup = startStaticSiteV1(manifest);
    await began.promise;
    document.querySelector<HTMLButtonElement>("#semio-loader button")!.click();
    await startup;
    expect(cancelled).toBe(fixture.concurrent.peak);
    expect(requests).toBe(cancelled);
    expect(document.getElementById("semio-loader")?.textContent).toContain("Download paused");
    retrying = true;
    const loaded = Promise.withResolvers<void>();
    const observer = new document.defaultView!.MutationObserver(() => {
      if (!document.getElementById("semio-loader")) { observer.disconnect(); loaded.resolve(); }
    });
    observer.observe(document.body, { childList: true });
    document.querySelector<HTMLButtonElement>("#semio-loader button")!.click();
    await loaded.promise;
  }, { fetch, caches: undefined });
});

test("startup fetches the required core and leaves declared optional parts for demand", async () => {
  const required = Uint8Array.of(1,2,3), optional = Uint8Array.of(4,5,6);
  const part = (bytes: Uint8Array) => ({ path: "/semio-parts/" + createHash("sha256").update(bytes).digest("hex") + ".gzpart", bytes: bytes.length });
  const first = part(required), later = part(optional), requested: string[] = [];
  const file = (path: string, load: "startup" | "on-demand", selected: typeof first) => ({ path, load, type: "application/wasm", bytes: 3, sha256: digest, parts: [selected] });
  await inBrowser(async document => {
    await startStaticSiteV1({ version: 1, entries: [], files: [file("/process.core.wasm", "startup", first), file("/extension.core.wasm", "on-demand", later)] });
    expect(requested).toEqual([first.path]);
    expect(document.getElementById("semio-loader")).toBeNull();
  }, { caches: undefined, fetch: async (url: string) => { requested.push(url); return new Response(url === first.path ? required : optional); } });
});

test("preloads the entry while startup bytes are pending and executes it after they arrive", async () => {
  const part = { path: `/semio-parts/${digest}.gzpart`, bytes: body.length };
  const entryRan = `static-site-entry-${crypto.randomUUID()}`;
  const source = `data:text/javascript,${encodeURIComponent(`globalThis[${JSON.stringify(entryRan)}] = true`)}`;
  const globals = globalThis as Record<string, unknown>;
  const requested = Promise.withResolvers<void>();
  const response = Promise.withResolvers<Response>();
  try {
    await inBrowser(async document => {
      const loaded = startStaticSiteV1({ version: 1, entries: [source], files: [{ path: "/app.wasm", load: "startup", bytes: body.length, type: "application/wasm", sha256: digest, parts: [part] }] });
      await requested.promise;
      try {
        expect(document.head.querySelector<HTMLLinkElement>('link[rel="modulepreload"]')?.href).toBe(source);
        expect(globals[entryRan]).toBeUndefined();
      } finally {
        response.resolve(new Response(body));
        await loaded;
      }
      expect(globals[entryRan]).toBe(true);
    }, { caches: undefined, fetch: () => { requested.resolve(); return response.promise; } });
  } finally { delete globals[entryRan]; }
});

test("startup retains cached optional parts for later use", async () => {
  const required = Uint8Array.of(1), optional = Uint8Array.of(2), stale = Uint8Array.of(3);
  const part = (bytes: Uint8Array) => ({ path: "/semio-parts/" + createHash("sha256").update(bytes).digest("hex") + ".gzpart", bytes: bytes.length });
  const first=part(required), later=part(optional), old=part(stale), deleted: string[]=[];
  const cache={keys:async()=>[new Request('https://forms.example'+later.path),new Request('https://forms.example'+old.path)],delete:async (request:Request)=>{deleted.push(new URL(request.url).pathname);return true},match:async()=>undefined,put:async()=>{}};
  const file=(path:string,load:"startup"|"on-demand",piece:typeof first)=>({path,load,type:"application/wasm",bytes:1,sha256:digest,parts:[piece]});
  await inBrowser(async()=>{
    await startStaticSiteV1({version:1,entries:[],files:[file('/base','startup',first),file('/extra','on-demand',later)]});
    expect(deleted).toEqual([old.path]);
  },{caches:{open:async()=>cache},fetch:async()=>new Response(required)});
});

test("pausing startup also cancels a part body that already returned headers", async () => {
  const pulling = Promise.withResolvers<void>();
  let cancelled: unknown;
  const body = new ReadableStream<Uint8Array>({
    pull() { pulling.resolve(); },
    cancel(reason) { cancelled = reason; },
  }, { highWaterMark: 0 });
  await inBrowser(async document => {
    const startup = startStaticSiteV1({ ...manifest, files: [{ ...manifest.files[0]!, parts: [parts[0]!] }] });
    await pulling.promise;
    document.querySelector<HTMLButtonElement>("#semio-loader button")!.click();
    let alarm: ReturnType<typeof setTimeout> | undefined;
    try {
      const deadline = new Promise<boolean>(resolve => { alarm = setTimeout(() => resolve(false), fixture.pausedResponse.settlementMs); });
      expect(await Promise.race([startup.then(() => true), deadline])).toBe(true);
      expect(cancelled).toMatchObject({ name: "AbortError", message: fixture.pausedResponse.reason });
      expect(body.locked).toBe(false);
      expect(document.getElementById("semio-loader")?.textContent).toContain(fixture.pausedResponse.reason);
    } finally { clearTimeout(alarm); }
  }, { fetch: async () => new Response(body), caches: undefined });
});

for (const operation of fixture.pausedCache.operations) {
  test(`pausing startup settles even when Cache Storage ${operation} is still pending`, async () => {
    const entered = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    const cacheCall = async <T>(name: string, value: T): Promise<T> => {
      if (name === operation) { entered.resolve(); await release.promise; }
      return value;
    };
    const cache = {
      keys: () => cacheCall("keys", [new Request("https://forms.example/parts/old.gz")]),
      delete: () => cacheCall("delete", true),
      match: () => cacheCall("match", undefined),
      put: () => cacheCall("put", undefined),
    };
    const part = { path: `/semio-parts/${digest}.gzpart`, bytes: body.length };
    await inBrowser(async document => {
      const startup = startStaticSiteV1({ ...manifest, files: [{ ...manifest.files[0]!, parts: [part] }] });
      let alarm: ReturnType<typeof setTimeout> | undefined;
      try {
        await entered.promise;
        document.querySelector<HTMLButtonElement>("#semio-loader button")!.click();
        const deadline = new Promise<boolean>(resolve => { alarm = setTimeout(() => resolve(false), fixture.pausedCache.settlementMs); });
        expect(await Promise.race([startup.then(() => true), deadline])).toBe(true);
        expect(document.getElementById("semio-loader")?.textContent).toContain(fixture.pausedCache.reason);
      } finally {
        clearTimeout(alarm);
        release.resolve();
        await startup;
      }
    }, { caches: { open: () => cacheCall("open", cache) }, fetch: async () => new Response(body) });
  });
}

test("startup reads the verified network parts when opening the optional cache exceeds its wait", async () => {
  const cache = Promise.withResolvers<undefined>();
  const timeout = setTimeout, requested: string[] = [];
  const part = { path: `/semio-parts/${digest}.gzpart`, bytes: body.length };
  await inBrowser(async document => {
    const startup = startStaticSiteV1({ ...manifest, files: [{ ...manifest.files[0]!, parts: [part] }] });
    let alarm: ReturnType<typeof setTimeout> | undefined;
    try {
      const deadline = new Promise<boolean>(resolve => { alarm = timeout(() => resolve(false), fixture.pausedCache.settlementMs); });
      expect(await Promise.race([startup.then(() => true), deadline])).toBe(true);
      expect(requested).toEqual([part.path]);
      expect(document.getElementById("semio-loader")).toBeNull();
    } finally {
      clearTimeout(alarm);
      cache.resolve(undefined);
      await startup;
    }
  }, {
    caches: { open: () => cache.promise },
    fetch: async (path: string) => { requested.push(path); return new Response(body); },
    setTimeout: (callback: () => void, delay?: number) => timeout(callback, delay === fixture.pausedCache.fallbackMs ? 0 : delay),
  });
});
