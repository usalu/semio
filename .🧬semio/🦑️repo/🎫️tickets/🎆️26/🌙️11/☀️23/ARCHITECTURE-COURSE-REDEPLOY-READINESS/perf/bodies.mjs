/** 🔎️ Lists the JSON chunks the page fetched at start, after a quiz page opens, and after the language switch. Usage: node bodies.mjs <origin> [quiz hash] */
import { open, sleep } from "./lib.mjs";
const [origin = "http://127.0.0.1:6066", hash = "physics"] = process.argv.slice(2);
const s = await open("desktop", { origin, network: false, cpu: 1 });
const seen = new Set();
const entries = () => s.page.evaluate(() => performance.getEntriesByType('resource').map((e) => decodeURIComponent(e.name).split('/').pop() + ' ' + e.transferSize));
const jsons = () => [...s.resources.values()].filter((r) => /json/u.test(decodeURIComponent(r.url)) && !seen.has(r.url)).map((r) => { seen.add(r.url); return `${decodeURIComponent(new URL(r.url).pathname).split("/").pop()} ${r.bytes ?? "?"}B`; });
await s.goto();
await s.page.waitForSelector("[data-layered-overview] [data-layered-card]", { timeout: 60000 });
await sleep(3000);
console.log("start", [...s.resources.values()].map((r) => decodeURIComponent(r.url).split("/").pop()).filter((u) => /json|pieces|🟦️/u.test(u)).length, "chunks;", jsons());
await s.page.evaluate((h) => { location.hash = h; }, hash);
await sleep(3000);
console.log("quiz page", jsons());
await s.page.locator("button", { hasText: /^EN$/u }).first().click({ timeout: 5000 }).catch((e) => console.log("no EN button", String(e).slice(0, 80)));
await sleep(3000);
console.log((await entries()).slice(-8));
console.log("after language switch", jsons(), await s.page.evaluate(() => document.documentElement.lang));
await s.browser.close();
