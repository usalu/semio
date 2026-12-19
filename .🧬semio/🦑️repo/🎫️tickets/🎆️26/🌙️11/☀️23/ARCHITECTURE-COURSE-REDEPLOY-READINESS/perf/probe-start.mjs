/** 🔎️ Lists the start controls of the home cards and the answer controls of a quiz page, to keep interact.mjs on the current markup. Usage: node probe-start.mjs [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { origin: process.argv[2] ?? "http://127.0.0.1:6066", network: false, cpu: 1 });
const { page } = s;
await s.goto();
await page.waitForSelector("[data-layered-overview] [data-layered-card]", { timeout: 60000 });
await sleep(3000);
console.log(JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-layered-card] a, [data-layered-card] button")].slice(0, 14).map((e) => `${e.tagName} ${[...e.attributes].map((a) => a.name + "=" + a.value.slice(0, 30)).join(" ").slice(0, 150)} | ${(e.textContent ?? "").trim().slice(0, 30)}`)), null, 1));
await s.browser.close();
