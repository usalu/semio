import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { chromium } from "playwright";
import { assetKind, totals, type AssetKind } from "./🧪️pages-performance-model.ts";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const destination = process.env.SEMIO_BROWSER_METRICS;
assert.ok(destination, "Use the candidate wrapper to supply an external measurements path");
const editors = [
  { route: "block2d", label: /^Block 2D/, surfaces: ["window:block2d-board"] },
  { route: "block3d", label: /^Block 3D/, surfaces: ["window:block3d-world"] },
  { route: "block5d", label: /^Block 5D/, surfaces: ["window:block5d-board", "window:block5d-world"] },
];
const elapsed = (start: bigint) => Number(process.hrtime.bigint() - start) / 1e6;
const browser = await chromium.launch({ channel: process.argv[3] });
const measurements: object[] = [];
try {
  for (const editor of editors) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    try {
      const page = await context.newPage(), cdp = await context.newCDPSession(page);
      await cdp.send("Network.enable");
      let phase = "landing";
      const active = new Map<string, { kind: AssetKind; phase: string; path: string }>();
      const transfers: Array<{ kind: AssetKind; phase: string; path: string; bytes: number }> = [];
      cdp.on("Network.requestWillBeSent", event => {
        const kind = assetKind(origin.origin, event.request.url);
        if (kind) active.set(event.requestId, { kind, phase, path: new URL(event.request.url).pathname });
      });
      cdp.on("Network.loadingFinished", event => {
        const row = active.get(event.requestId);
        if (row) { transfers.push({ ...row, bytes: event.encodedDataLength }); active.delete(event.requestId); }
      });
      cdp.on("Network.loadingFailed", event => { active.delete(event.requestId); });
      await page.addInitScript(() => { addEventListener("pageshow", event => { (window as any).__semioPerformancePageShow = { persisted: event.persisted, at: performance.now() }; }); });
      const timing = async () => page.evaluate(() => {
        const navigation = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
        return { timeOrigin: performance.timeOrigin, navigation: navigation ? { type: navigation.type, duration: navigation.duration, responseStart: navigation.responseStart, domContentLoadedEventEnd: navigation.domContentLoadedEventEnd, loadEventEnd: navigation.loadEventEnd, transferSize: navigation.transferSize, encodedBodySize: navigation.encodedBodySize } : null, pageShow: (window as any).__semioPerformancePageShow ?? null };
      });
      const canvases = editor.surfaces.map(id => page.locator(`[data-surface-id="${id}"]:visible canvas`).first());
      const mounted = () => Promise.all(canvases.map(canvas => canvas.waitFor({ timeout: 45_000 })));
      const journeyStart = process.hrtime.bigint();
      let start = journeyStart;
      assert.ok((await page.goto(origin.href))?.ok());
      const link = page.getByRole("link", { name: editor.label }); await link.waitFor();
      const landingMs = elapsed(start);
      phase = "editor"; start = process.hrtime.bigint();
      await link.focus(); await page.keyboard.press("Enter");
      await page.waitForURL(new URL(`/${editor.route}/`, origin).href); await mounted();
      const firstMountMs = elapsed(start), landingToMountMs = elapsed(journeyStart), first = await timing();
      phase = "back"; start = process.hrtime.bigint(); await page.goBack(); await link.waitFor();
      const backMs = elapsed(start), back = await timing();
      phase = "forward"; start = process.hrtime.bigint(); await page.goForward(); await mounted();
      const forwardMountMs = elapsed(start), forward = await timing();
      phase = "reload"; start = process.hrtime.bigint(); await page.reload(); await mounted();
      const reloadMountMs = elapsed(start), reload = await timing();
      measurements.push({ route: editor.route, landingMs, firstMountMs, landingToMountMs, backMs, forwardMountMs, reloadMountMs, first, back, forward, reload, transfers: { total: totals(transfers), byPhase: Object.fromEntries(["landing", "editor", "back", "forward", "reload"].map(name => [name, totals(transfers.filter(row => row.phase === name))])), resources: transfers }, unfinishedTrackedRequests: active.size });
    } finally { await context.close(); }
  }
} finally { await browser.close(); }
await mkdir(dirname(destination), { recursive: true });
await writeFile(destination, JSON.stringify({ version: 1, measuredAt: new Date().toISOString(), channel: process.argv[3] ?? "bundled", viewport: { width: 1440, height: 900 }, locale: "en-US", measurements }, null, 2));
console.log(`Optional Pages measurements: ${destination}`);
