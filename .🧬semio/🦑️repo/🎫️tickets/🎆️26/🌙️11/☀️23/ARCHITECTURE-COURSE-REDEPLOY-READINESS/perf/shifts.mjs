/** 🔎️ Lists each layout shift of a cold load with the previous and the current rectangle of every shifted node. Usage: node shifts.mjs <profile> <origin> */
import { open, sleep } from "./lib.mjs";
const [profile = "mobile", origin = "http://127.0.0.1:6066"] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: Number(process.env.PERF_CPU ?? 4) });
await s.page.addInitScript(() => {
  window.__shifts = [];
  new PerformanceObserver((list) => { for (const e of list.getEntries()) window.__shifts.push({ t: Math.round(e.startTime), v: +e.value.toFixed(4), sources: e.sources.map((x) => ({ node: x.node ? (x.node.tagName + "." + String(x.node.getAttribute?.("class") ?? "").slice(0, 40) + "[" + (x.node.getAttribute?.("data-slot") ?? "") + "]") : "?", from: [x.previousRect.x, x.previousRect.y, x.previousRect.width, x.previousRect.height].map(Math.round), to: [x.currentRect.x, x.currentRect.y, x.currentRect.width, x.currentRect.height].map(Math.round) })) }); }).observe({ type: "layout-shift", buffered: true });
});
await s.goto();
await sleep(7000);
for (const sh of await s.page.evaluate(() => window.__shifts)) console.log(JSON.stringify(sh));
await s.browser.close();
