/** 🔁️ Measures a returning visitor (stored language, intro seen) on a warm cache: LCP candidates, CLS and the first-view state. Usage: node returning.mjs <profile> <origin> <label> [locale] [warm] */
import { open, sleep } from "./lib.mjs";
const [profile = "mobile", origin, label = "ret", locale = "en", warm = "1"] = process.argv.slice(2);
const s = await open(profile, { origin, network: true, cpu: Number(process.env.PERF_CPU ?? 4) });
await s.context.addInitScript(`localStorage.setItem("semio.course.architecture.introduced","true");localStorage.setItem("semio.course.architecture.preferences",JSON.stringify({locale:${JSON.stringify(locale)}}));`);
if (warm === "1") { await s.cdp.send("Network.setCacheDisabled", { cacheDisabled: false }); await s.goto(); await sleep(6000); await s.page.reload({ waitUntil: "commit" }); } else await s.goto();
await sleep(6000);
console.log(label, JSON.stringify(await s.page.evaluate(() => ({ lcp: window.__perf.lcp, cls: +window.__perf.cls.toFixed(4), fcp: window.__perf.paints["first-contentful-paint"], view: document.documentElement.dataset.firstView ?? null, returning: document.documentElement.hasAttribute("data-first-view-returning") }))));
await s.page.screenshot({ path: decodeURIComponent(new URL("../🗑️generated/perf2/", import.meta.url).pathname) + label + ".png" });
await s.browser.close();
