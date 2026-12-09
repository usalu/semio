/** 🩺 Opens an app and prints console errors and page errors for a few seconds. Usage: node cam-err.mjs <app> [seconds] */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
const [key, secs = "20"] = process.argv.slice(2), browser = await chromium.launch({ headless: true }), page = await browser.newPage();
page.on("console", m => { if (/error|warn/.test(m.type())) console.log(m.type(), m.text().slice(0, 400)); });
page.on("pageerror", e => console.log("pageerror", String(e.message ?? e).slice(0, 600)));
page.on("response", r => { if (r.status() >= 400) { console.log("http", r.status(), decodeURIComponent(r.url()).slice(-160)); r.text().then(t => console.log(t.slice(0, 700))); }; });
await page.goto(APPS[key].url); await page.waitForTimeout(Number(secs) * 1000); console.log("body", (await page.locator("body").innerText()).length); await browser.close();
