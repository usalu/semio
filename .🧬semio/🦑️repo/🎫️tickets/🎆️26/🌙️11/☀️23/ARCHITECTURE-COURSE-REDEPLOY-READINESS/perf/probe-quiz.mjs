/** 🔎️ Opens the first quiz by its address and lists the buttons and the radios found, to keep interact.mjs on the current markup. Usage: node probe-quiz.mjs [origin] [hash] */
import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { origin: process.argv[2] ?? "http://127.0.0.1:6066", network: false, cpu: 1 });
const { page } = s;
await s.goto();
await page.waitForSelector("[data-layered-overview] [data-layered-card]", { timeout: 60000 });
await sleep(2500);
await page.evaluate((h) => { location.hash = h; }, process.argv[3] ?? "energy");
await sleep(2500);
await page.getByRole("button", { name: /Starten/u }).first().click();
await sleep(2000);
for (let i = 0; i < 4; i++) { const b = page.locator("[role=dialog] button").last(); if (await b.count()) { console.log("dialog button", (await b.textContent())?.trim()); await b.click().catch(() => {}); await sleep(1500); } }
console.log(JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("main button, main select, main [role=button], main [draggable=true], main [role=radio], main [role=option], main input, main [data-slot=card]")].slice(0, 60).map((e) => `${e.tagName}${e.getAttribute("role") ? "[" + e.getAttribute("role") + "]" : ""}${e.className && typeof e.className === "string" ? "." + e.className.split(" ").slice(0, 2).join(".") : ""} ${(e.getAttribute("aria-label") ?? e.textContent ?? "").trim().slice(0, 40)}`)), null, 1));
await s.browser.close();
