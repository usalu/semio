import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const hashes = process.argv[3].split(",");
const [w, h] = (process.argv[4] ?? "1440x900").split("x").map(Number);
const b = await chromium.launch();
const p = await (await b.newContext({ viewport: { width: w, height: h }, locale: "en-GB", hasTouch: w < 800, isMobile: w < 800 })).newPage();
await p.goto("http://127.0.0.1:6063/"); await p.waitForTimeout(2500);
await p.getByRole("button", { name: /skip|überspringen/i }).click();
await p.locator('button[lang="en"]').click(); await p.waitForTimeout(500);
await p.getByRole("radio", { name: /^Anonym/ }).click();
await p.getByRole("button", { name: "Continue" }).click();
await p.getByRole("dialog").getByRole("button", { name: "Sign in" }).click(); await p.waitForTimeout(2000);
for (const hash of hashes) {
  await p.evaluate((x) => (window.location.hash = x), hash); await p.waitForTimeout(1500);
  console.log("=====", hash);
  console.log(await p.locator("main").ariaSnapshot().then(s => s.slice(0, 3500)));
  console.log(await p.evaluate(() => [...document.querySelectorAll("[data-layered-pane]")].filter(e => e.hasAttribute("data-opened")).map(e => e.getAttribute("data-layered-pane")).join(",")), await p.evaluate(() => [...document.querySelectorAll("[data-course-grid]")].map(e => e.getAttribute("data-course-grid") + (e.hasAttribute("data-grid-active") ? "*" : "")).join(" ")));
  await p.screenshot({ path: process.argv[5] + "-" + hash + ".png" });
}
await b.close();
