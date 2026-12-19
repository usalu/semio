/** 🔎️ Screenshots the first view of a fresh visit at fixed times and lists the LCP candidates and layout shifts. Usage: node firstview.mjs <profile> <origin> <label> [locale] */
import { open, sleep } from "./lib.mjs";
import { mkdirSync } from "node:fs";
const [profile = "mobile", origin = "http://127.0.0.1:6066", label = "fv", locale] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: Number(process.env.PERF_CPU ?? 4), ...(locale ? { locale } : {}) });
const out = decodeURIComponent(new URL("../🗑️generated/perf2/", import.meta.url).pathname);
mkdirSync(out, { recursive: true });
await s.goto();
for (const t of (process.env.TIMES ?? "1200,2400,4200,7000").split(",").map(Number)) { await sleep(t - (s.last ?? 0)); s.last = t; await s.page.screenshot({ path: `${out}${label}-${t}.png` }); }
console.log(JSON.stringify(await s.page.evaluate(() => ({ lcp: window.__perf.lcp, cls: window.__perf.cls, shifts: window.__perf.shifts, paints: window.__perf.paints })), null, 1));
await s.browser.close();
