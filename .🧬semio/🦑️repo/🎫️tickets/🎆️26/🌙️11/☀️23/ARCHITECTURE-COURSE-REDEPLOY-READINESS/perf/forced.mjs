/** ⏱️ Times the layout-reading DOM APIs during a cold load and sums the time per API and calling frame, at 6x CPU on Slow 4G. Usage: node forced.mjs [profile] [origin] [top] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6066" });
const { page } = s;
await page.addInitScript(() => {
  const t = (window.__f = new Map());
  const note = (api, ms) => { if (ms < 0.5) return; const st = new Error().stack.split("\n").slice(3, 5).map((l) => l.trim().replace(/https?:\/\/[^/]+\/assets\//, "").replace(/^at /, "")).join(" < "); const k = `${api} ${st}`; const e = t.get(k) ?? { n: 0, ms: 0 }; e.n++; e.ms += ms; t.set(k, e); };
  const wrapMethod = (proto, name) => { const o = proto[name]; proto[name] = function (...a) { const b = performance.now(); try { return o.apply(this, a); } finally { note(name, performance.now() - b); } }; };
  const wrapGetter = (proto, name) => { const d = Object.getOwnPropertyDescriptor(proto, name); if (!d?.get) return; Object.defineProperty(proto, name, { ...d, get() { const b = performance.now(); try { return d.get.call(this); } finally { note(name, performance.now() - b); } } }); };
  wrapMethod(Element.prototype, "getBoundingClientRect"); wrapMethod(window, "getComputedStyle"); wrapMethod(window, "matchMedia"); wrapMethod(Element.prototype, "getClientRects");
  for (const n of ["offsetWidth", "offsetHeight", "offsetTop", "offsetLeft", "clientWidth", "clientHeight", "scrollWidth", "scrollHeight"]) wrapGetter(HTMLElement.prototype, n) || wrapGetter(Element.prototype, n);
  wrapMethod(Element.prototype, "closest"); wrapMethod(Element.prototype, "matches");
});
await s.goto();
await page.waitForFunction(() => document.querySelector("[data-layered-overview] [data-layered-card]"), null, { timeout: 180000, polling: 500 });
await sleep(7000);
const r = await page.evaluate(() => [...window.__f].map(([k, v]) => [k, v.n, Math.round(v.ms)]).sort((a, b) => b[2] - a[2]));
let total = 0; for (const [, , ms] of r) total += ms;
console.log("total ms", total);
for (const [k, n, ms] of r.slice(0, Number(process.argv[4] ?? 14))) console.log(ms, n, k.slice(0, 200));
await s.browser.close();
