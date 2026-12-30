/** 🖼️ A model file imported into a fresh visit: pictures and what is on screen (project name, progress bars, notices) after 3, 10, 30 and 90 s, and after a click in the 3D window. usage: BASE=url bun repro-import-view-1228.mjs <folder> <file> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, file] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6347/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), driver = createDriver(page, url, out, "en"), errors = []; page.setDefaultTimeout(30000);
page.on("console", (line) => ["error", "warning"].includes(line.type()) && !/TRIAGE/.test(line.text()) && errors.push(line.text().slice(0, 250)));
await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
await driver.chooseFile(file, async () => { await driver.command("importModel"); await page.waitForTimeout(800); const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first(); if (await execute.isVisible().catch(() => false)) await execute.click(); });
const started = Date.now();
const state = async (label) => {
  const seen = await page.evaluate(() => ({ progress: [...document.querySelectorAll('progress, [role="progressbar"]')].filter((e) => e.getClientRects().length).map((e) => `${e.getAttribute("aria-label") ?? e.closest("[data-surface-id]")?.getAttribute("data-surface-id") ?? ""} ${e.getAttribute("value") ?? e.getAttribute("aria-valuenow") ?? ""}`), notices: [...document.querySelectorAll('[role="alert"], [role="status"]')].map((e) => e.innerText.replace(/\n/g, " ").trim()).filter((t) => t && !/^No problems$/.test(t)).slice(0, 4), revision: document.querySelector('[data-surface-id="window:bim-edit-world"]')?.getAttribute("data-world-geometry-revision") }));
  await page.screenshot({ path: `${out}/view-${label}.png` });
  console.log(`${label} (${((Date.now() - started) / 1000).toFixed(0)} s): ${JSON.stringify(seen)}`);
};
for (const at of (process.env.AT ?? "3,10,30,90").split(",").map(Number)) { await page.waitForTimeout(Math.max(0, at * 1000 - (Date.now() - started))); await state(`t${at}`); }
const box = await page.locator('[data-surface-id="window:bim-edit-world"]').boundingBox();
await page.mouse.move(box.x + box.width / 2, box.y + box.height * 0.8, { steps: 4 }); await page.waitForTimeout(3000); await state("after-pointer");
console.log(`errors ${JSON.stringify([...new Set(errors)].slice(0, 6))}`);
await browser.close();
