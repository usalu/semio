/** ⏱️ Times the way to the first 3D draw on the served norm site in headless Chrome: `bun site-3d-timing.mjs [url] [norm...]`. A visible page is needed, a hidden browser pane runs animation frames about once a second and inflates every number. */
import { createRequire } from "node:module";

const { chromium } = createRequire(`${process.cwd()}/package.json`)("playwright");
const [base = "http://127.0.0.1:8794/", ...norms] = process.argv.slice(2);

const probe = () => {
  const seen = (window.__timing = { draws: 0, firstDraw: null, lastDraw: null, long: [], marks: {} });
  for (const name of ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced"]) {
    const draw = WebGL2RenderingContext.prototype[name];
    WebGL2RenderingContext.prototype[name] = function (...args) {
      if (this.canvas?.closest?.("[data-surface-window-id$=viewport]")) {
        seen.draws++;
        seen.firstDraw ??= performance.now();
        seen.lastDraw = performance.now();
      }
      return draw.apply(this, args);
    };
  }
  new PerformanceObserver((list) => list.getEntries().forEach((entry) => seen.long.push([entry.startTime, entry.duration]))).observe({ entryTypes: ["longtask"] });
  const look = () => {
    const of = (suffix) => document.querySelector(`[data-surface-window-id^="norm-${location.hash.slice(1)}-"][data-surface-window-id$="${suffix}"]`);
    seen.marks.windows ??= of("-checks") ? performance.now() : undefined;
    seen.marks.checks ??= of("-checks")?.querySelector("[role=treeitem]") ? performance.now() : undefined;
    seen.marks.canvas ??= of("-viewport")?.querySelector("canvas") ? performance.now() : undefined;
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
};

const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-gpu"] });
for (const norm of norms.length ? norms : ["en1993", "din4108"]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
  await context.addInitScript(probe);
  const page = await context.newPage();
  for (const run of ["cold", "warm"]) {
    await page.goto(`${base}?run=${run}#${norm}`, { waitUntil: "commit" });
    await page.waitForFunction(() => window.__timing?.firstDraw !== null && performance.now() - window.__timing.lastDraw > 4000, null, { timeout: 120_000, polling: 250 });
    const result = await page.evaluate(() => {
      const t = window.__timing;
      const round = Math.round;
      const hops = {};
      for (const entry of performance.getEntriesByType("measure")) {
        if (!entry.name.startsWith("semio.hop.")) continue;
        const hop = (hops[entry.name.slice(10)] ??= { n: 0, sum: 0, max: 0, from: round(entry.startTime), to: 0 });
        hop.n++;
        hop.sum += round(entry.duration);
        hop.max = Math.max(hop.max, round(entry.duration));
        hop.to = Math.max(hop.to, round(entry.startTime + entry.duration));
      }
      return {
        marks: Object.fromEntries(Object.entries(t.marks).filter(([, at]) => at).map(([name, at]) => [name, round(at)])),
        firstDraw: round(t.firstDraw),
        lastDraw: round(t.lastDraw),
        draws: t.draws,
        long: t.long.filter(([, duration]) => duration > 100).map((entry) => entry.map(round)),
        wasm: performance.getEntriesByType("resource").filter((r) => r.name.includes("wasm")).map((r) => [round(r.startTime), round(r.duration), round(r.decodedBodySize / 1e5) / 10]),
        hops,
      };
    });
    console.log(JSON.stringify({ norm, run, ...result }));
  }
  await context.close();
}
await browser.close();
