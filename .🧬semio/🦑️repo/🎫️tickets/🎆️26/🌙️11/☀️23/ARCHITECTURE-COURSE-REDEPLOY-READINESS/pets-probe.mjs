import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const b = await chromium.launch();
const c = await b.newContext({ viewport: { width: 1440, height: 900 } });
const p = await c.newPage();
p.on("console", m => m.type() === "error" && console.log("ERR", m.text()));
await p.goto("http://127.0.0.1:6063/");
await p.locator('[data-slot="introduction-close"]').click();
await p.locator('[data-layered-card="learner"] [data-overview-card-action="primary"]').click();
const form = p.locator('[data-course-screen="identity"], [data-screen="identity"]');
await p.locator('input[type="radio"][value="anonymous"]').locator("xpath=ancestor::label[1]").click();
await p.locator('[data-overview-card-action="primary"]').last().click();
for (const t of [1, 5, 15, 30]) { await p.waitForTimeout(t * 1000 - (t === 1 ? 0 : 0)); console.log(t, await p.evaluate(() => ({ power: document.documentElement.dataset.devicePower, pets: document.querySelectorAll(".pet-layer svg.pet").length, layer: document.querySelectorAll(".pet-layer").length, pref: Object.entries(localStorage).filter(([k]) => /pref|pet/i.test(k)).map(([k, v]) => k + "=" + v.slice(0, 200)) }))); }
await b.close();
