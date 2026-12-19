/** 📸️ Screenshots a returning visitor's first view at fixed times on a warm cache. Usage: node retshots.mjs <profile> <origin> <label> <ms,ms,...> [dark] */
import { open, sleep } from "./lib.mjs";
const [profile, origin, label, times, dark] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: Number(process.env.PERF_CPU ?? 4), colorScheme: dark ? "dark" : "light" });
await s.context.addInitScript(`localStorage.setItem("semio.course.architecture.introduced","true");localStorage.setItem("semio.course.architecture.preferences",JSON.stringify({locale:"en"}));`);
await s.cdp.send("Network.setCacheDisabled", { cacheDisabled: false });
await s.goto(); await sleep(6000); await s.page.reload({ waitUntil: "commit" });
const t0 = Date.now(); const out = decodeURIComponent(new URL("../🗑️generated/perf2/", import.meta.url).pathname);
for (const t of times.split(",").map(Number)) { await sleep(Math.max(0, t - (Date.now() - t0))); await s.page.screenshot({ path: `${out}${label}-${t}.png` }); }
await s.browser.close();
