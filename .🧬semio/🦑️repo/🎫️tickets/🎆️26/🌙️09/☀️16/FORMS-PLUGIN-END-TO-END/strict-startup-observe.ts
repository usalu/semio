/** 🧭️ Measures a named staged release; standalone diagnostic, not a release gate. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { stagedManifest, startupRequests } from "./startup-observation.ts";

const [address, expected, ...flags] = process.argv.slice(2);
if (!address || !expected || flags.some(flag => flag !== "--block-services")) throw Error("usage: strict-startup-observe.ts <origin> <expected-release> [--block-services]");
const origin = new URL(address).origin;
const root = resolve(import.meta.dir, "../../../../../../..");
const acceptance = resolve(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance");
const labels = (await Bun.file(resolve(acceptance, "🧫️fixtures/📋️forms/🗺️journeys/🔣️.json")).json()).labels;
const require = createRequire(resolve(acceptance, "📋️forms-journeys/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = require("@playwright/test") as typeof import("@playwright/test");
const digest = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
async function manifest() {
  const response = await fetch(new URL("/semio-site.json", origin), { cache: "no-store" });
  if (!response.ok) throw Error(`manifest HTTP ${response.status}`);
  const body = await response.text();
  return { hash: digest(body), metadata: stagedManifest(JSON.parse(body), expected) };
}
const before = await manifest();
const browser = await chromium.launch();
let result: Record<string, unknown> = { origin, expectedRelease: expected, manifest: before.metadata, beforeManifestSha256: before.hash, error: null };
let snapshot: (() => unknown) | undefined;
const errors: string[] = [];
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 }, serviceWorkers: flags.includes("--block-services") ? "block" : "allow" });
  const devtools = await page.context().newCDPSession(page);
  const tracker = startupRequests();
  snapshot = () => tracker.snapshot();
  const manifestIds: string[] = [];
  page.on("pageerror", error => errors.push(`page: ${error.message}`));
  page.on("console", message => { if (message.type() === "error") errors.push(`console: ${message.text()}`); });
  await devtools.send("Network.enable");
  await devtools.send("Network.setCacheDisabled", { cacheDisabled: true });
  await devtools.send("Network.emulateNetworkConditions", { offline: false, latency: 40, downloadThroughput: 20 * 125_000, uploadThroughput: 5 * 125_000 });
  const path = (url: string): string => { try { const parsed = new URL(url); return parsed.origin === origin ? parsed.pathname : `${parsed.protocol}//${parsed.host}${parsed.pathname}`; } catch { return "unparseable-url"; } };
  const header = (headers: Record<string, unknown>, key: string): string | null => { const name = Object.keys(headers).find(item => item.toLowerCase() === key); return name === undefined ? null : String(headers[name]); };
  let started = 0;
  devtools.on("Network.requestWillBeSent", event => {
    if (event.redirectResponse) tracker.record({ kind: "response", id: event.requestId, status: event.redirectResponse.status, serviceWorker: event.redirectResponse.fromServiceWorker, diskCache: event.redirectResponse.fromDiskCache, prefetchCache: event.redirectResponse.fromPrefetchCache, contentEncoding: header(event.redirectResponse.headers, "content-encoding"), contentLength: header(event.redirectResponse.headers, "content-length"), protocol: event.redirectResponse.protocol });
    const requestPath = path(event.request.url);
    tracker.record({ kind: "request", id: event.requestId, url: requestPath, at: Math.max(0, performance.now() - started), redirect: Boolean(event.redirectResponse) });
    if (requestPath === "/semio-site.json") manifestIds.push(event.requestId);
  });
  devtools.on("Network.responseReceived", event => tracker.record({ kind: "response", id: event.requestId, status: event.response.status, serviceWorker: event.response.fromServiceWorker, diskCache: event.response.fromDiskCache, prefetchCache: event.response.fromPrefetchCache, contentEncoding: header(event.response.headers, "content-encoding"), contentLength: header(event.response.headers, "content-length"), protocol: event.response.protocol }));
  devtools.on("Network.requestServedFromCache", event => tracker.record({ kind: "cache", id: event.requestId }));
  devtools.on("Network.loadingFinished", event => tracker.record({ kind: "complete", id: event.requestId, bytes: event.encodedDataLength }));
  devtools.on("Network.loadingFailed", event => tracker.record({ kind: "failed", id: event.requestId, failure: event.errorText }));
  await page.addInitScript(() => {
    const times: { name: string; startTime: number }[] = [];
    (window as unknown as { __startupPaints: typeof times }).__startupPaints = times;
    try { new PerformanceObserver(list => { for (const entry of list.getEntries()) times.push({ name: entry.name, startTime: entry.startTime }); }).observe({ type: "paint", buffered: true }); } catch {}
  });
  started = performance.now();
  await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 90_000 });
  const button = page.locator('[data-surface-id="window:forms-blueprint"]').getByRole("button", { name: labels.addStep.en, exact: true }).first();
  await button.click({ trial: true, timeout: 90_000 });
  const trialMs = performance.now() - started, atTrial = tracker.snapshot();
  result = { ...result, trialMs, atTrial };
  const timing = await page.evaluate(async () => {
    const nav = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
    const observed = (window as unknown as { __startupPaints?: { name: string; startTime: number }[] }).__startupPaints ?? [];
    const entries = [...performance.getEntriesByType("paint").map(entry => ({ name: entry.name, startTime: entry.startTime })), ...observed];
    const paint = (name: string) => entries.find(entry => entry.name === name)?.startTime ?? null;
    let cacheNames: string[] | null = null;
    try { cacheNames = await caches.keys(); } catch {}
    return { navigation: nav ? { startTime: nav.startTime, domContentLoadedMs: nav.domContentLoadedEventEnd, loadMs: nav.loadEventEnd, responseStartMs: nav.responseStart, type: nav.type } : null, firstPaintMs: paint("first-paint"), firstContentfulPaintMs: paint("first-contentful-paint"), serviceWorkerController: navigator.serviceWorker?.controller?.scriptURL ?? null, cacheNames };
  });
  result = { ...result, timing };
  const steps = page.locator('[data-surface-id="window:forms-blueprint"] [data-step-id]');
  const beforeIds = await steps.evaluateAll(elements => elements.map(element => element.getAttribute("data-step-id")));
  const actionStarted = performance.now();
  await button.click({ timeout: 90_000 });
  await expect(steps).toHaveCount(beforeIds.length + 1, { timeout: 90_000 });
  const afterIds = await steps.evaluateAll(elements => elements.map(element => element.getAttribute("data-step-id")));
  const added = afterIds.find(id => id !== null && !beforeIds.includes(id)) ?? null;
  if (added === null) throw Error("Add Step count changed without a new step identity");
  const actionMs = performance.now() - actionStarted, throughActionMs = performance.now() - started;
  result = { ...result, actionObservation: "new-step-dom", actionMs, throughActionMs, beforeStepCount: beforeIds.length, afterStepCount: afterIds.length, addedStepId: added };
  const idle = await page.waitForLoadState("networkidle", { timeout: 3_000 }).then(() => true, () => false);
  const finalRequests = tracker.snapshot();
  const browserManifestHashes: string[] = [];
  for (const requestId of manifestIds) {
    try { const body = await devtools.send("Network.getResponseBody", { requestId }); browserManifestHashes.push(digest(body.base64Encoded ? Buffer.from(body.body, "base64") : body.body)); } catch {}
  }
  const after = await manifest();
  const sameManifest = before.hash === after.hash && browserManifestHashes.every(hash => hash === before.hash);
  const parts = before.metadata.parts.map(part => ({ ...part, requests: finalRequests.requests.filter(request => request.url === part.path) }));
  const httpErrors = finalRequests.requests.filter(request => request.status !== null && request.status >= 400);
  result = { ...result, browserVersion: browser.version(), profile: { locale: "en-US", viewport: [1440, 900], serviceWorkers: flags.includes("--block-services") ? "blocked" : "allowed", cacheDisabled: true, latencyMs: 40, downloadMbps: 20, uploadMbps: 5, cpuThrottled: false }, timing, trialMs, actionMs, throughActionMs, beforeStepCount: beforeIds.length, afterStepCount: afterIds.length, addedStepId: added, idleWithin3Seconds: idle, atTrial, finalRequests, parts, httpErrors, errors, afterManifestSha256: after.hash, browserManifestHashes, manifestStable: sameManifest, browserManifestObserved: browserManifestHashes.length > 0 };
  if (!sameManifest || browserManifestHashes.length === 0 || errors.length) throw Error("release custody or browser errors require inspection");
} catch (error) {
  result.error = error instanceof Error ? error.message : String(error);
  result.errors = errors;
  result.requestsAtFailure = snapshot?.() ?? null;
  process.exitCode = 1;
} finally {
  console.log(JSON.stringify(result));
  await browser.close();
}
