/** 🌳️ Family House with the outliner open: which tree rows are there, how many blank bands does the tree show, and is a wall picked in 3D revealed? usage: BASE=url bun probe-outliner-1228.mjs <folder> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const out = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), driver = createDriver(page, url, out, "en"); page.setDefaultTimeout(10000);
await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
await page.getByRole("combobox").filter({ hasText: /Demo House/u }).first().click(); await page.getByRole("option", { name: "Family House", exact: true }).first().click(); await page.waitForTimeout(15000);
const state = async (name) => {
  const rows = await page.evaluate(() => [...document.querySelectorAll("[role=treeitem]")].filter((r) => r.getBoundingClientRect().left < 250 && r.getClientRects().length).map((r) => ({ text: r.innerText.split("\n")[0], top: Math.round(r.getBoundingClientRect().top), height: Math.round(r.getBoundingClientRect().height), selected: r.getAttribute("aria-selected"), own: r.querySelector(":scope > *")?.getBoundingClientRect().height })));
  console.log(`${name}: ${rows.length} rows ${JSON.stringify(rows.slice(0, 16).map((r) => `${r.text}@${r.top}${r.selected === "true" ? "*" : ""}`))}`);
  await page.screenshot({ path: `${out}/${name}.png` });
};
await driver.panel("Outliner", "Artifact"); await page.waitForTimeout(8000); await state("opened");
await page.waitForTimeout(10000); await state("ten-seconds-later");
await driver.show("world"); await page.mouse.click(...(await driver.within("world", 0.6, 0.6))); await page.waitForTimeout(6000); await state("after-pick-in-3d");
await page.mouse.move(120, 500); for (let turn = 0; turn < 12; turn += 1) { await page.mouse.wheel(0, 600); await page.waitForTimeout(150); } await page.waitForTimeout(5000); await state("wheeled-down");
for (let turn = 0; turn < 30; turn += 1) { await page.mouse.wheel(0, -600); await page.waitForTimeout(150); } await page.waitForTimeout(5000); await state("wheeled-back-up");
await browser.close();
