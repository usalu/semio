/** 🔎️ Observes the existing hosted Draw startup boundaries on an exact core URL. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import publication from "./diagnostic-draw-cores.json" with { type: "json" };

const [origin, locale, attempt, expectedCoreUrl] = process.argv.slice(2);
assert(origin && locale && attempt && expectedCoreUrl, "usage: probe-startup-phases.ts ORIGIN LOCALE ATTEMPT EXACT_CORE_URL");
assert(/^[a-zA-Z0-9_-]+$/.test(attempt), "attempt must be a simple filename component");
const root = process.cwd();
const tests = resolve(root, "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(tests, "🟦️.mjs"));
const { repoCacheDirectory } = require(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(root, "tools", "ms-playwright");
const { chromium } = require("playwright") as typeof import("playwright");
const journey = await Bun.file(join(tests, "🔣️.json")).json();
assert(journey.locales.includes(locale), "unsupported locale");
const target = new URL(origin);
target.searchParams.set("plugin", "draw");
const expected = new URL(expectedCoreUrl);
const expectedCore = publication.cores.find(core => expected.pathname.endsWith("/" + core.name));
assert(expectedCore && expected.origin === target.origin, "The probe needs a recorded Draw core on the pinned origin");
const output = join(import.meta.dir, "🗑️generated", "performance-dec10", `startup-${attempt}-${locale}`);
await mkdir(output, { recursive: false });
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true });
const page = await context.newPage();
const requests: unknown[] = [];
const errors: string[] = [];
const started = Date.now();
const matchesCore = (value: string) => {
  const url = new URL(value);
  return url.origin === expected.origin && url.pathname === expected.pathname && (!expected.search || url.search === expected.search);
};
page.on("request", request => {
  if (matchesCore(request.url())) requests.push({ event: "request", epochMs: Date.now(), url: request.url() });
});
page.on("response", response => {
  if (matchesCore(response.url())) requests.push({ event: "response", epochMs: Date.now(), url: response.url(), status: response.status() });
});
page.on("pageerror", error => errors.push(String(error)));
await page.routeWebSocket(address => address.host === target.host && address.searchParams.has("token"), () => undefined);
await page.addInitScript(() => {
  const events: unknown[] = [];
  Object.assign(window, { drawStartupProbe: events });
  const record = (event: unknown) => { if (events.length < 5000) events.push(event); };
  const now = () => performance.timeOrigin + performance.now();
  const OriginalWorker = Worker;
  window.Worker = new Proxy(OriginalWorker, {
    construct(constructor, args, newTarget) {
      const worker = Reflect.construct(constructor, args, newTarget) as Worker;
      const workerUrl = String(args[0]);
      record({ kind: "worker-created", epochMs: now(), workerUrl });
      worker.addEventListener("message", event => {
        const message = event.data;
        if (message?.kind === "heartbeat" && ["module-fetch", "module-ready", "actor-ready"].includes(message.phase))
          record({ kind: "heartbeat", epochMs: now(), workerUrl, phase: message.phase, turnSeq: message.turnSeq });
        if (message?.kind === "core-module")
          record({ kind: "core-module", epochMs: now(), workerUrl, url: message.url, actorId: String(message.actorId), activationGeneration: String(message.activationGeneration) });
      });
      return worker;
    },
  });
  new PerformanceObserver(list => {
    for (const entry of list.getEntries()) if (entry.name.startsWith("semio.")) record({ kind: entry.entryType, name: entry.name, epochMs: performance.timeOrigin + entry.startTime, durationMs: entry.duration });
  }).observe({ entryTypes: ["mark", "measure"] });
});
let failure: string | null = null;
let observation: unknown = null;
let verifiedCore: {url:string;bytes:number;sha256:string} | null = null;
try {
  await page.goto(target.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), journey.ready);
  await page.locator("canvas").first().waitFor({ state: "visible", timeout: 90000 });
  await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
  const measured = await page.evaluate(() => ({
    observedEpochMs: performance.timeOrigin + performance.now(),
    navigation: performance.getEntriesByType("navigation").map(entry => entry.toJSON()),
    paint: performance.getEntriesByType("paint").map(entry => entry.toJSON()),
    ready: document.documentElement.dataset.semioOsReady,
    events: (window as unknown as { drawStartupProbe: {kind:string;url?:string}[] }).drawStartupProbe,
  }));
  observation = measured;
  const coreUrls = new Set(measured.events.filter(event => event.kind === "core-module" && event.url && matchesCore(event.url)).map(event => event.url!));
  assert.equal(coreUrls.size, 1, "The worker must report one exact Draw core URL");
  const [url] = coreUrls;
  const response = await fetch(url, {cache:"no-store",signal:AbortSignal.timeout(15000)});
  assert(response.ok && response.body, "The observed core URL must resolve");
  let bytes = 0;
  const hash = new Bun.CryptoHasher("sha256");
  for await (const chunk of response.body) {
    bytes += chunk.byteLength;
    hash.update(chunk);
  }
  verifiedCore = {url, bytes, sha256:hash.digest("hex")};
  assert.deepEqual([verifiedCore.bytes,verifiedCore.sha256],[expectedCore.bytes,expectedCore.sha256],"The observed core must match the pinned bytes");
} catch (error) {
  failure = String(error);
  observation ??= await page.evaluate(() => ({ events: (window as unknown as { drawStartupProbe?: unknown[] }).drawStartupProbe ?? [] })).catch(() => null);
} finally {
  await writeFile(join(output, "startup.json"), JSON.stringify({ expectedCoreUrl: expected.href, locale, startedEpochMs: started, requests, errors, failure, observation, verifiedCore }, null, 2));
  await browser.close();
}
if (failure) throw new Error(failure);
