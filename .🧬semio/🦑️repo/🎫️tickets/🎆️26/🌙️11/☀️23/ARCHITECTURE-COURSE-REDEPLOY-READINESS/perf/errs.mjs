/** 🩺️ Loads the page once without throttling and prints console errors, page errors, failed requests and whether the overview rendered. Usage: node errs.mjs [origin] */
import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { origin: process.argv[2] ?? "http://127.0.0.1:6066", network: false, cpu: 1 });
const { page } = s;
page.on("console", (m) => { if (m.type() === "error" || m.type() === "warning") console.log("console", m.type(), m.text().slice(0, 300)); });
page.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 400)));
page.on("requestfailed", (r) => console.log("failed", r.url()));
await s.goto();
await sleep(5000);
console.log("cards", await page.evaluate(() => document.querySelectorAll("[data-layered-card]").length), "body", (await page.evaluate(() => document.body.innerText)).slice(0, 200).replace(/\n/g, " | "));
await s.browser.close();
