/** 🚥️ Boot progress laws, checked against ICU language tags, lodash sums and a real download. */
import { describe, expect, it } from "bun:test";
import { isFunction, sumBy } from "lodash";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { bootChunkNames } from "../../🖱️ui/🎨️styling/🏗️builder/🌐️vite/🚥️boot-progress/🟦️.ts";
import { BOOT_PROGRESS_LANGUAGES, bootLanguages, bootProgressScript, bootProgressTotals, missingBootRequirements, replaceRefusedStorage, trackBootDownload, type BootFile } from "../🟦️.ts";

const scopeWith = (present: string[]) => ({
  WebAssembly: present.includes("webassembly") || present.includes("jspi") ? {
    ...(present.includes("webassembly") ? { instantiate() {} } : {}),
    ...(present.includes("jspi") ? { Suspending() {}, promising() {} } : {}),
  } : null,
  Worker: present.includes("workers") ? function Worker() {} : undefined,
  DecompressionStream: present.includes("decompression") ? function DecompressionStream() {} : undefined,
  document: { createElement: () => ({ getContext: () => (present.includes("webgl2") ? {} : null) }) },
  crypto: present.includes("secure-context") ? { subtle: {} } : {},
});

describe("boot progress", () => {
  it("speaks the preferred offered language, else every offered one", () => {
    for (const row of fixture.languages) {
      expect(bootLanguages(row.preferred, fixture.offered)).toEqual(row.spoken);
      const known = row.preferred.map((tag) => new Intl.Locale(tag).language).find((language) => fixture.offered.includes(language));
      expect(row.spoken).toEqual(known ? [known] : fixture.offered);
    }
    expect(Object.keys(BOOT_PROGRESS_LANGUAGES)).toEqual(fixture.offered);
    for (const language of Object.values(BOOT_PROGRESS_LANGUAGES)) expect(Object.keys(language.requirements)).toEqual(fixture.requirements.required);
  });

  it("sums the awaited bytes into a whole percentage", () => {
    for (const row of fixture.totals) {
      const files = row.files as unknown as BootFile[];
      const loaded = row.loaded as unknown as Record<string, number>;
      expect(bootProgressTotals(files, loaded)).toEqual(row.expected);
      expect(sumBy(files, ([path, bytes]) => Math.min(loaded[path] ?? 0, bytes))).toBe(row.expected.loaded);
    }
  });

  it("names exactly the missing features", () => {
    for (const row of fixture.requirements.scopes) {
      const scope = scopeWith(row.present);
      expect(isFunction(scope.WebAssembly?.instantiate)).toBe(!row.missing.includes("webassembly"));
      expect(missingBootRequirements(fixture.requirements.required, scope)).toEqual(row.missing);
    }
  });

  it("gives a page whose browser refuses storage memory in its place, and leaves a working one alone", async () => {
    const working = { localStorage: { length: 0 }, indexedDB: { open: () => ({}) } };
    expect(replaceRefusedStorage(working)).toBe(false);
    const locked = Object.defineProperty({ navigator: {}, indexedDB: undefined }, "localStorage", { configurable: true, get: () => { throw new DOMException("blocked", "SecurityError"); } }) as any;
    replaceRefusedStorage(locked);
    const order: string[] = [];
    let release = () => {};
    const first = locked.navigator.locks.request("doc", async () => new Promise<void>((done) => { order.push("first"); release = done; }));
    const second = locked.navigator.locks.request("doc", () => void order.push("second"));
    const busy = locked.navigator.locks.request("doc", { ifAvailable: true }, (lock: unknown) => void order.push(lock === null ? "taken" : "free"));
    void Promise.resolve().then(() => Promise.resolve()).then(() => setTimeout(() => release(), 5));
    await Promise.all([first, second, busy]);
    expect(order).toEqual(["first", "taken", "second"]);
    const refusals = [
      Object.defineProperty({ indexedDB: { open: () => ({}) } }, "localStorage", { configurable: true, get: () => { throw new DOMException("blocked", "SecurityError"); } }),
      { localStorage: { length: 0 }, indexedDB: { open: () => { throw new DOMException("blocked", "SecurityError"); } } },
    ] as any[];
    for (const scope of refusals) {
      expect(replaceRefusedStorage(scope)).toBe(true);
      expect(scope.indexedDB).toBeUndefined();
      scope.localStorage.setItem("a", 1);
      expect([scope.localStorage.getItem("a"), scope.localStorage.length, scope.localStorage.key(0), scope.sessionStorage.getItem("a")]).toEqual(["1", 1, "a", null]);
    }
  });

  it("awaits the chunks of the first screen and no later ones", () => {
    expect(bootChunkNames(fixture.chunks.bundle)).toEqual(fixture.chunks.first);
  });

  it("reports a download that is refused, unreachable or cut off", async () => {
    const cut = () => new Response(new ReadableStream({ pull: (controller) => controller.error(new Error("cut")) }));
    const rows: [string, () => Promise<unknown>][] = [
      ["refused", () => trackBootDownload("refused", new Response(null, { status: 500 }), "test.boot-failure")],
      ["unreachable", () => trackBootDownload("unreachable", Promise.reject(new TypeError("unreachable")), "test.boot-failure").catch(() => {})],
      ["cut", async () => (await trackBootDownload("cut", cut(), "test.boot-failure")).arrayBuffer().catch(() => {})],
    ];
    const port = new BroadcastChannel("test.boot-failure");
    for (const [url, run] of rows) {
      const message = new Promise((done) => (port.onmessage = ({ data }) => done(data)));
      await run();
      expect(await message).toEqual({ url, failed: true });
    }
    port.close();
  });

  it("reports the downloaded bytes without changing them", async () => {
    const bytes = new Uint8Array(400_000).map((_, index) => index % 251);
    const seen: { url: string; loaded: number }[] = [];
    const port = new BroadcastChannel("test.boot-progress");
    const last = new Promise<void>((done) => {
      port.onmessage = ({ data }) => {
        seen.push(data);
        if (data.loaded === bytes.length) done();
      };
    });
    const tracked = await trackBootDownload("https://host/a.bin", new Response(bytes, { headers: { "content-type": "application/wasm" } }), "test.boot-progress");
    expect(tracked.headers.get("content-type")).toBe("application/wasm");
    expect(new Uint8Array(await tracked.arrayBuffer())).toEqual(bytes);
    await last;
    port.close();
    expect(seen.at(-1)).toEqual({ url: "https://host/a.bin", loaded: bytes.length });
  });

  it("emits a page script that parses", () => {
    expect(() => new Function(bootProgressScript(["jspi"], "#root [data-ready]", "[]/*semio-boot-files*/"))).not.toThrow();
  });
});
