/** 🎞️ Long animation frames of a cold load with their script attribution (invoker, function, forced layout time), at 6x CPU on Slow 4G. Usage: node loaf.mjs [profile] [origin] [minMs] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6066" });
const { page } = s;
const min = Number(process.argv[4] ?? 120);
await page.addInitScript(() => {
  window.__loaf = [];
  new PerformanceObserver((list) => { for (const e of list.getEntries()) window.__loaf.push({ start: Math.round(e.startTime), dur: Math.round(e.duration), block: Math.round(e.blockingDuration), render: Math.round(e.renderStart ? e.renderStart - e.startTime : 0), style: Math.round(e.styleAndLayoutStart ? e.firstUIEventTimestamp : 0), scripts: e.scripts.map((x) => ({ inv: x.invoker, fn: x.sourceFunctionName, url: (x.sourceURL || "").split("/").pop(), dur: Math.round(x.duration), forced: Math.round(x.forcedStyleAndLayoutDuration), pause: Math.round(x.pauseDuration) })) }); }).observe({ type: "long-animation-frame", buffered: true });
});
await s.goto();
await page.waitForFunction(() => document.querySelector("[data-layered-overview] [data-layered-card]"), null, { timeout: 180000, polling: 500 });
await sleep(7000);
const l = await page.evaluate(() => window.__loaf);
for (const e of l.filter((e) => e.dur >= min)) console.log(JSON.stringify(e));
await s.browser.close();
