/** 🔎️ Lists served responses whose body contains argv[2]. */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { sleep } from "./lib.mjs";
const browser = await chromium.launch(); const page = await (await browser.newContext()).newPage();
const hits = [];
page.on("response", async r => { try { const ct = r.headers()["content-type"] ?? ""; if (!/javascript|typescript|text/.test(ct)) return; const b = await r.text(); if (b.includes(process.argv[2])) hits.push(decodeURIComponent(r.url()).slice(0, 220)); } catch {} });
await page.goto(APPS[process.argv[3] ?? "2d"].url).catch(() => {});
await sleep(Number(process.argv[4] ?? 20000));
console.log(hits.join("\n")); await browser.close();
