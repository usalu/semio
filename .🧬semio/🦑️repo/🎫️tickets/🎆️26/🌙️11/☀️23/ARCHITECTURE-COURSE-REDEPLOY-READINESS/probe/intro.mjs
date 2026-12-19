import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const b = await chromium.launch();
const p = await (await b.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
await p.goto("http://127.0.0.1:6063/"); await p.waitForTimeout(2500);
console.log(await p.evaluate(() => { const d = document.querySelector('[role=dialog]'); return [d.outerHTML.length, [...d.querySelectorAll("[data-slot],[id]")].map(e => e.tagName + " " + (e.getAttribute("data-slot") ?? "") + " #" + (e.id ?? "") ).join("\n"), d.getAttribute("data-level"), d.closest("[data-slot]")?.getAttribute("data-slot")] }));
await b.close();
