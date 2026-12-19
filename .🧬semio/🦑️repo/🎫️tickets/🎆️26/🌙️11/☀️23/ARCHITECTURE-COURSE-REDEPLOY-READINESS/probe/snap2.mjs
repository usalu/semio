import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const [w, h] = (process.argv[3] ?? "1440x900").split("x").map(Number);
const hash = process.argv[4];
const b = await chromium.launch();
const p = await (await b.newContext({ viewport: { width: w, height: h }, locale: "en-GB" })).newPage();
await p.goto("http://127.0.0.1:6063/"); await p.waitForTimeout(2500);
await p.getByRole("button", { name: /skip|überspringen/i }).click().catch(() => {}); await p.waitForTimeout(500);
await p.locator("button[lang=en]").click(); await p.waitForTimeout(400);
await p.getByRole("radio", { name: /^Anonym/ }).click();
await p.getByRole("button", { name: "Continue" }).click();
await p.getByRole("dialog").getByRole("button", { name: "Sign in" }).click(); await p.waitForTimeout(2000);
await p.evaluate((x) => (window.location.hash = x), hash); await p.waitForTimeout(1800);
await p.evaluate(() => (window.location.hash = "prefs")); 
for (let t = 0; t < 8; t++) { await p.waitForTimeout(4000); console.log(t * 4, "PLAY", await p.locator("[data-pets-play]").count(), await p.locator("[data-pets-player]").count(), await p.locator(".pet-layer svg.pet").count(), await p.locator(".course-app").getAttribute("data-pets")); }
console.log(await p.locator('[data-layered-pane="prefs"]').getByRole("group").evaluateAll(es => es.map(e => e.getAttribute("aria-label") ?? e.getAttribute("aria-labelledby") ?? "?")));
await b.close();
