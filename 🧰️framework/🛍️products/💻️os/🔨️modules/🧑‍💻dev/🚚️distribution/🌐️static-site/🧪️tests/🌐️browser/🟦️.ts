import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import type { Server } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { gunzipSync, gzipSync } from "node:zlib";
import type { Browser, BrowserContext, Page } from "playwright";
import { publishStaticSite } from "../../🟦️.ts";
import { serveStaticSite } from "../../🗄️host/🟦️.ts";
import { packStaticSite } from "../../📦️pack/🟦️.ts";
import { staticBootText } from "../../🚀️boot/🟦️.ts";
import type { StaticSiteManifest } from "../../🛰️routes/🟦️.ts";
import boot from "../../🚀️boot/🔣️.json" with { type: "json" };
import published from "../🧫️fixtures/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const work = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "b-"));
const packed = join(work, "packed"), checkout = join(work, "checkout");

/** 🧩️ A module exporting `answer() = 42`, padded by a custom section so that packing has to split it. */
function core(padding: number): Uint8Array<ArrayBuffer> {
  const length = (value: number): number[] => value < 128 ? [value] : [(value & 127) | 128, ...length(value >> 7)];
  const section = (id: number, body: number[]): number[] => [id, ...length(body.length), ...body];
  const noise = Array.from({ length: padding }, (_, index) => (index * 2654435761) >>> 24);
  return new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, ...section(1, [1, 96, 0, 1, 127]), ...section(3, [1, 0]), ...section(7, [1, 6, 97, 110, 115, 119, 101, 114, 0, 0]), ...section(10, [1, 4, 0, 65, fixture.answer, 11]), ...section(0, [1, 112, ...noise])]);
}
const put = (root: string, path: string, content: string | Uint8Array) => { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); };
const module = core(fixture.padding);
const encodedPath = "assets/cad.core.wasm.gz.bin";
/** ⏱️ Packing, publishing and starting a browser take longer than a hook may by default; a hook that times out would leave its browser running and the run never ends. */
const SETUP_MS = 60_000;
const provisioned = await import("playwright").then(async ({ chromium }) => existsSync(chromium.executablePath()) ? "chromium" : existsSync("/Applications/Google Chrome.app") ? "chrome" : undefined);

beforeAll(async () => {
  const source = join(work, "dist");
  put(source, "index.html", fixture.index);
  put(source, "assets/app.js", fixture.app);
  put(source, "assets/worker.js", fixture.worker);
  put(source, "assets/core.wasm", module);
  put(source, encodedPath, gzipSync(module, { level: 0 }));
  await packStaticSite({ source, out: packed, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes });
  put(checkout, ".git/HEAD", "ref: refs/heads/main\n");
  put(checkout, "CNAME", `${published.site.host}\n`);
  await publishStaticSite({ source: packed, target: checkout, site: published.site, image: new Uint8Array([137, 80, 78, 71]) });
}, SETUP_MS);
afterAll(() => rmSync(work, { recursive: true, force: true }));

test("packing splits large programs into parts that join to the same bytes", () => {
  const manifest = JSON.parse(readFileSync(join(checkout, "semio-site.json"), "utf8"));
  expect(manifest.entries).toEqual(["/assets/app.js"]);
  expect(manifest.files.map((file: { path: string }) => file.path)).toEqual(["/" + encodedPath, "/assets/core.wasm"]);
  const raw = manifest.files[1];
  expect(raw.parts.length).toBeGreaterThan(1);
  expect(existsSync(join(checkout, "assets/core.wasm"))).toBe(false);
  expect(new Uint8Array(gunzipSync(Buffer.concat(raw.parts.map((part: { path: string }) => readFileSync(join(checkout, part.path))))))).toEqual(module);
});

test("a damaged part refuses publication", async () => {
  const damaged = join(work, "damaged"), target = join(work, "damaged-checkout");
  await packStaticSite({ source: join(work, "dist"), out: damaged, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes });
  const part = JSON.parse(readFileSync(join(damaged, "semio-site.json"), "utf8")).files[0].parts[0].path;
  writeFileSync(join(damaged, part), "damaged");
  put(target, ".git/HEAD", "x");
  put(target, "CNAME", `${published.site.host}\n`);
  await expect(publishStaticSite({ source: damaged, target, site: published.site, image: new Uint8Array() })).rejects.toThrow("parts");
});

test("the boot screen speaks the browser's language and both when it knows neither", () => {
  for (const row of fixture.texts) expect(staticBootText(row.languages, row.key as keyof typeof boot.en)).toBe(row.text);
  expect(Object.keys(boot.de)).toEqual(Object.keys(boot.en));
});

describe.skipIf(!provisioned)("in a browser, served like GitHub Pages", () => {
  let browser: Browser, launching: Promise<Browser> | undefined, context: BrowserContext, server: Server, origin: string;
  const errors: string[] = [];
  const openTab = async (path = "/", initialize?: () => void): Promise<Page> => {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    if (initialize) await page.addInitScript(initialize);
    await page.goto(origin + path);
    await page.waitForFunction(() => "standIn" in window);
    return page;
  };
  const run = <T>(page: Page, expression: string): Promise<T> => page.evaluate(expression) as Promise<T>;

  beforeAll(async () => {
    ({ server, origin } = await serveStaticSite(checkout));
    const { chromium } = await import("playwright");
    launching = chromium.launch({ headless: true, channel: provisioned, timeout: SETUP_MS / 2 });
    browser = await launching;
    context = await browser.newContext({ locale: "de-CH" });
  }, SETUP_MS);
  afterAll(async () => {
    await (await launching?.catch(() => undefined))?.close();
    server?.closeAllConnections();
    server?.close();
  }, SETUP_MS);

  test("the split program starts, and documents and blobs survive a reload", async () => {
    const page = await openTab("/", () => {
      Object.defineProperty(globalThis, "caches", { get() { throw new DOMException("CacheStorage refused", "SecurityError"); } });
      Object.defineProperty(navigator.storage, "persist", { value: () => {
        Object.defineProperty(window, "semioPersistenceRequested", { value: true });
        return new Promise<boolean>(() => undefined);
      } });
    });
    expect(await run(page, "standIn.answer")).toBe(fixture.answer);
    expect(await run(page, '"semioPersistenceRequested" in window')).toBe(true);
    const encodedAnswer = await page.evaluate(async path => {
      const { body } = await fetch("/" + path);
      const response = new Response(body!.pipeThrough(new DecompressionStream("gzip")), { headers: { "content-type": "application/wasm" } });
      const { instance } = await WebAssembly.instantiateStreaming(response);
      return (instance.exports.answer as () => number)();
    }, encodedPath);
    expect(encodedAnswer).toBe(fixture.answer);
    expect(await page.locator("#semio-loader").count()).toBe(0);
    expect(await run(page, "standIn.load()")).toBeNull();
    expect(await run(page, "standIn.save('one')")).toBe(200);
    expect(await run(page, "standIn.putBlob('abc', 'pixels')")).toBe(200);
    await page.reload();
    await page.waitForFunction(() => "standIn" in window);
    expect(await run(page, "standIn.load()")).toBe("one");
    expect(await run(page, "standIn.inWorker()")).toBe("one");
    expect(await run(page, "standIn.getBlob('abc')")).toBe("pixels");
    await page.close();
  }, SETUP_MS);

  test("a real page can pause and resume its first program download", async () => {
    const isolated = await browser.newContext({ locale: "de-CH" });
    const requested = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    try {
      await isolated.route("**/semio-parts/**", async route => {
        requested.resolve();
        await finish.promise;
        await route.abort().catch(() => undefined);
      });
      const page = await isolated.newPage();
      await page.goto(origin);
      await requested.promise;
      await page.getByRole("button", { name: boot.de.pause }).click();
      const resume = page.getByRole("button", { name: boot.de.resume });
      await resume.waitFor();
      expect(await page.getByText(boot.de.paused).isVisible()).toBe(true);
      finish.resolve();
      await isolated.unrouteAll({ behavior: "wait" });
      await resume.click();
      await page.waitForFunction(() => "standIn" in window);
      expect(await run(page, "standIn.answer")).toBe(fixture.answer);
    } finally {
      finish.resolve();
      await isolated.close();
    }
  }, SETUP_MS);


  test("an upgrade reuses unchanged parts and keeps the open release readable", async () => {
    const source = join(work, "upgrade-dist"), target = join(work, "site");
    const versioned = { stableRoots: [] }, site = { ...published.site, versioned };
    const prepare = async (version: string, padding: number) => {
      put(source, "index.html", fixture.index);
      put(source, "assets/app.js", fixture.app);
      put(source, "assets/worker.js", fixture.worker);
      put(source, "assets/core.wasm", core(padding));
      put(source, encodedPath, gzipSync(module, { level: 0 }));
      const out = join(work, "upgrade-" + version);
      await packStaticSite({ source, out, versioned, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes });
      return out;
    };
    put(target, ".git/HEAD", "ref: refs/heads/main\n");
    put(target, "CNAME", site.host + "\n");
    const image = new Uint8Array();
    const first = await publishStaticSite({ source: await prepare("first", fixture.padding), target, site, image });
    const isolated = await browser.newContext();
    const hosted = await serveStaticSite(target);
    try {
      const open = async () => {
        const page = await isolated.newPage();
        await page.goto(hosted.origin);
        await page.waitForFunction(() => "standIn" in window);
        return page;
      };
      const previous = await open();
      const next = await publishStaticSite({ source: await prepare("next", fixture.padding + 17), target, site, image });
      expect(next.release).not.toBe(first.release);
      const manifests = JSON.parse(readFileSync(join(target, "semio-site.json"), "utf8"));
      const encoded = manifests.files.find((row: { path: string }) => row.path.endsWith(encodedPath));
      const forbidden = new Set(encoded.parts.map(({ path }: { path: string }) => path));
      const fetched: string[] = [];
      await isolated.route("**/semio-parts/**", route => {
        const path = new URL(route.request().url()).pathname;
        fetched.push(path);
        return path.startsWith(`/r/${first.release}/`) ? route.abort() : route.continue();
      });
      const current = await open();
      expect(await run(current, "standIn.answer")).toBe(fixture.answer);
      const previousAnswer = await previous.evaluate(async url => {
        const { instance } = await WebAssembly.instantiateStreaming(fetch(url));
        return (instance.exports.answer as () => number)();
      }, `/r/${first.release}/assets/core.wasm`);
      expect(previousAnswer).toBe(fixture.answer);
      expect(fetched.some(path => path.startsWith(`/r/${next.release}/`))).toBe(true);
      expect(fetched.filter(path => forbidden.has(path) || path.startsWith(`/r/${first.release}/`))).toEqual([]);
    } finally {
      await isolated.close();
      hosted.server.closeAllConnections();
      hosted.server.close();
    }
  }, SETUP_MS);

  test("a failed IndexedDB read settles without an unhandled rejection", async () => {
    const page = await openTab();
    const result = await page.evaluate(async (readFailure) => {
      const original = IDBObjectStore.prototype.get, errors: string[] = [];
      const observe = (event: PromiseRejectionEvent) => { errors.push(String(event.reason)); event.preventDefault(); };
      addEventListener("unhandledrejection", observe);
      IDBObjectStore.prototype.get = function (key) {
        original.call(this, key);
        this.transaction.abort();
        throw new Error(readFailure);
      };
      try {
        const response = await fetch("/semio-backbone?uri=failed-read");
        const body = await response.text();
        await new Promise(resolve => setTimeout(resolve, 50));
        return { status: response.status, body, errors };
      } finally {
        IDBObjectStore.prototype.get = original;
        removeEventListener("unhandledrejection", observe);
      }
    }, fixture.readFailure);
    expect(result.status).toBe(500);
    expect(result.body).toContain(fixture.readFailure);
    expect(result.errors).toEqual([]);
    await page.close();
  }, SETUP_MS);

  test("a second tab is announced and never overwrites what it has not seen", async () => {
    const first = await openTab(), second = await openTab();
    await second.locator("#semio-second-tab").waitFor();
    expect(await second.locator("#semio-second-tab").textContent()).toContain(boot.de.second);
    await run(first, "standIn.load()");
    await run(second, "standIn.load()");
    expect(await run(first, "standIn.save('first tab')")).toBe(200);
    expect(await run(second, "standIn.save('second tab, stale')")).toBe(409);
    expect(await run(first, "standIn.load()")).toBe("first tab");
    expect(await run(second, "standIn.load()")).toBe("first tab");
    expect(await run(second, "standIn.save('second tab, informed')")).toBe(200);
    expect(await run(first, "standIn.save('first tab, now stale')")).toBe(409);
    await first.close();
    await second.close();
  }, SETUP_MS);

  test("a deep link recovers and a failed part offers a retry", async () => {
    const deep = await openTab("/some/deep/link");
    expect(await run(deep, "location.pathname")).toBe("/some/deep/link");
    await deep.close();
    await context.close();
    context = await browser.newContext({ locale: "en-GB" });
    const manifest = JSON.parse(readFileSync(join(checkout, "semio-site.json"), "utf8")) as StaticSiteManifest;
    const part = manifest.files.find(file => file.path === "/assets/core.wasm")?.parts[0]?.path;
    if (!part) throw Error("The fixture must publish a split core");
    const corruption = Promise.withResolvers<void>();
    let attempts = 0;
    await context.route(url => url.pathname === part, async route => {
      attempts++;
      if (attempts === 1) return route.fulfill({ status: 503 });
      if (attempts === 2) {
        const response = await route.fetch(), bytes = await response.body();
        bytes[0] = bytes[0]! ^ 1;
        await route.fulfill({ response, body: bytes });
        corruption.resolve();
        return;
      }
      return route.continue();
    });
    const page = await context.newPage();
    await page.goto(origin);
    await page.getByRole("button", { name: boot.en.retry }).click();
    await corruption.promise;
    await page.getByRole("button", { name: boot.en.retry }).click();
    await page.waitForFunction(() => "standIn" in window);
    expect(attempts).toBeGreaterThanOrEqual(3);
    expect(await run(page, "standIn.answer")).toBe(fixture.answer);
    expect(errors).toEqual([]);
  }, SETUP_MS);
});
