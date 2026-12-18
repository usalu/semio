/** ⏱️ Times every requestAnimationFrame callback of a cold load by function name (count, total and longest milliseconds) at 6x CPU on Slow 4G. Usage: node commits.mjs [profile] [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6062" });
const { page } = s;
await page.addInitScript(() => {
  window.__raf = new Map();
  const orig = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (fn) => orig((t) => { const a = performance.now(); try { return fn(t); } finally { const d = performance.now() - a; const k = fn.name || "(anon)"; const e = window.__raf.get(k) ?? { n: 0, total: 0, max: 0 }; e.n++; e.total += d; e.max = Math.max(e.max, d); window.__raf.set(k, e); } });
});
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(8000);
console.log(JSON.stringify(await page.evaluate(() => [...window.__raf].sort((a, b) => b[1].total - a[1].total).slice(0, 10).map(([k, v]) => ({ k, n: v.n, total: Math.round(v.total), max: Math.round(v.max) }))), null, 1));
await s.browser.close();
