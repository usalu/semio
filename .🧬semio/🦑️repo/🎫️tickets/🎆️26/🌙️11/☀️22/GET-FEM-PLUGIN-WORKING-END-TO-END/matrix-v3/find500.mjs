/** 🩺 Loads a served FEM app and prints every 5xx module with the server's error body. Usage: node find500.mjs <port> */
import { chromium } from "playwright";
const port = process.argv[2] ?? "6087", browser = await chromium.launch(), page = await browser.newPage(), seen = [];
page.on("response", r => { if (r.status() >= 500) seen.push(r); });
await page.goto(`http://127.0.0.1:${port}/`).catch(() => {});
await page.waitForTimeout(60000);
for (const r of seen) console.log(r.status(), decodeURI(r.url()), "\n", (await r.text().catch(() => "")).slice(0, 1500));
console.log("done", seen.length);
await browser.close();
