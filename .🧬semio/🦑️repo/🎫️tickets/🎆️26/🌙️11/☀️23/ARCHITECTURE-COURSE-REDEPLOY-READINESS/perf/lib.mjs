/** ⚡️ Shared helpers of the course site performance probes: a throttled Chromium page with Web Vitals observers, and a CDP network tally. */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const workspace = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../..");
const executablePath = resolve(workspace, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright/chromium-1248/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing");
export const generated = resolve(dirname(fileURLToPath(import.meta.url)), "../🗑️generated/perf");
mkdirSync(generated, { recursive: true });

export const profiles = {
  mobile: { viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, cpu: 6 },
  desktop: { viewport: { width: 1366, height: 768 }, isMobile: false, hasTouch: false, deviceScaleFactor: 1, cpu: 4 },
};
export const slow4g = { offline: false, latency: 150, downloadThroughput: (1.6 * 1024 * 1024) / 8, uploadThroughput: (750 * 1024) / 8 };

const observers = `(() => {
  const w = (window.__perf = { lcp: [], cls: 0, shifts: [], longtasks: [], paints: {}, events: [] });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) w.lcp.push({ t: e.startTime, size: e.size, el: e.element ? e.element.tagName + (e.element.className ? "." + String(e.element.className).slice(0, 40) : "") : "", url: e.url }); }).observe({ type: "largest-contentful-paint", buffered: true });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) { if (!e.hadRecentInput) { w.cls += e.value; w.shifts.push({ t: e.startTime, v: e.value, nodes: (e.sources || []).map((s) => s.node && s.node.nodeName + (s.node.className ? "." + String(s.node.className).slice(0, 30) : "")) }); } } }).observe({ type: "layout-shift", buffered: true });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) w.longtasks.push({ t: e.startTime, d: e.duration }); }).observe({ type: "longtask", buffered: true });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) w.paints[e.name] = e.startTime; }).observe({ type: "paint", buffered: true });
  new PerformanceObserver((l) => { for (const e of l.getEntries()) w.events.push({ n: e.name, t: e.startTime, d: e.duration, p: e.processingEnd - e.processingStart }); }).observe({ type: "event", durationThreshold: 16, buffered: true });
})();`;

/** 🧭️ Opens a throttled page; `network` false keeps the network unthrottled. The proctor origin is refused so the site runs its away path deterministically. */
export async function open(profileName, { network = true, cpu, origin = process.env.PERF_ORIGIN ?? "http://127.0.0.1:6062", url = "/", gzipOnly = true, colorScheme = "light", reducedMotion = "no-preference" } = {}) {
  const profile = profiles[profileName];
  const browser = await chromium.launch({ executablePath, args: ["--enable-precise-memory-info", "--js-flags=--expose-gc"] });
  const context = await browser.newContext({ bypassCSP: !!process.env.PERF_CSS, viewport: profile.viewport, isMobile: profile.isMobile, hasTouch: profile.hasTouch, deviceScaleFactor: profile.deviceScaleFactor, colorScheme, reducedMotion, serviceWorkers: "block", bypassCSP: process.argv.some((a) => a.startsWith("--css=")) });
  await context.route(/semio\.iek\.uni-hannover\.de/u, (route) => route.abort());
  if (process.env.PERF_CSS !== undefined) await context.route((u) => u.pathname === "/", async (route) => { const r = await route.fetch(); const body = (await r.text()).replace(/<meta http-equiv="Content-Security-Policy"[^>]*>/u, ""); await route.fulfill({ response: r, body }); });
  await context.addInitScript(observers);
  await context.addInitScript(frameMeter);
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send("Network.enable");
  await cdp.send("Performance.enable");
  await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
  if (gzipOnly) await cdp.send("Network.setExtraHTTPHeaders", { headers: { "accept-encoding": "gzip" } });
  const resources = new Map();
  cdp.on("Network.requestWillBeSent", (e) => resources.set(e.requestId, { url: e.request.url, t0: e.timestamp, wall: e.wallTime, type: e.type, priority: e.request.initialPriority }));
  cdp.on("Network.responseReceived", (e) => { const r = resources.get(e.requestId); if (r) { r.status = e.response.status; r.mime = e.response.mimeType; r.type = e.type; } });
  cdp.on("Network.loadingFinished", (e) => { const r = resources.get(e.requestId); if (r) { r.bytes = e.encodedDataLength; r.t1 = e.timestamp; } });
  if (network) await cdp.send("Network.emulateNetworkConditions", slow4g);
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: cpu ?? (process.env.PERF_CPU ? Number(process.env.PERF_CPU) : profile.cpu) });
  return { browser, context, page, cdp, resources, profile, goto: () => page.goto(origin + url, { waitUntil: "commit" }) };
}

export function tally(resources, until = Infinity, origin0 = 0) {
  const out = { total: 0, js: 0, css: 0, font: 0, image: 0, html: 0, other: 0, count: 0, files: [] };
  for (const r of resources.values()) {
    if (r.bytes === undefined || !r.url.startsWith("http://127.0.0.1")) continue;
    if (r.t1 - origin0 > until) continue;
    const kind = r.type === "Script" ? "js" : r.type === "Stylesheet" ? "css" : r.type === "Font" ? "font" : r.type === "Image" ? "image" : r.type === "Document" ? "html" : "other";
    out[kind] += r.bytes; out.total += r.bytes; out.count++;
    out.files.push({ url: decodeURIComponent(new URL(r.url).pathname), bytes: r.bytes, kind, priority: r.priority, start: r.t0 - origin0, end: r.t1 - origin0 });
  }
  out.files.sort((a, b) => a.start - b.start);
  return out;
}

export const sleep = (ms) => new Promise((accept) => setTimeout(accept, ms));
export async function metrics(cdp) { const { metrics: list } = await cdp.send("Performance.getMetrics"); return Object.fromEntries(list.map((m) => [m.name, m.value])); }
export async function gc(cdp) { await cdp.send("HeapProfiler.collectGarbage"); await cdp.send("HeapProfiler.collectGarbage"); }
export function save(name, data) { writeFileSync(resolve(generated, name), JSON.stringify(data, null, 1)); }
export const readPerf = (page) => page.evaluate(() => JSON.parse(JSON.stringify(window.__perf)));
export function tbt(longtasks, from, to) { return longtasks.filter((l) => l.t + l.d > from && l.t < to).reduce((sum, l) => sum + Math.max(0, l.d - 50), 0); }

export const frameMeter = `(() => { window.__frames = { on: false, t: [] }; const loop = (t) => { if (window.__frames.on) window.__frames.t.push(t); requestAnimationFrame(loop); }; requestAnimationFrame(loop); })();`;
export async function startFrames(page) { await page.evaluate(() => { window.__frames.t = []; window.__frames.on = true; window.__mark = performance.now(); }); }
export async function stopFrames(page) {
  return page.evaluate(() => {
    window.__frames.on = false;
    const t = window.__frames.t, d = t.slice(1).map((x, i) => x - t[i]);
    const span = t.length > 1 ? t.at(-1) - t[0] : 0;
    const sorted = [...d].sort((a, b) => a - b);
    return { frames: t.length, spanMs: Math.round(span), fps: span ? +(((t.length - 1) * 1000) / span).toFixed(1) : 0, p50: sorted[Math.floor(sorted.length / 2)] ?? 0, p95: sorted[Math.floor(sorted.length * 0.95)] ?? 0, worst: sorted.at(-1) ?? 0, over50: d.filter((x) => x > 50).length, over100: d.filter((x) => x > 100).length };
  });
}
export const longtasksSince = async (page, mark) => page.evaluate((m) => window.__perf.longtasks.filter((l) => l.t >= m), mark);
