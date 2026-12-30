// 🧮️ Every field and add action a visitor meets in a norm, per mode tab, after clicking the rows named: node site-fields-census.mjs <url> <norm> [row text …]
import { mkdirSync } from "node:fs";
const { chromium } = await import("playwright");
const [url, norm, ...picks] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 5000 }, locale: "en-US" });
await page.goto(`${url}/#${norm}`);
await page.locator("[role=treeitem]").first().waitFor({ timeout: 90000 });
await page.waitForTimeout(6000);
const seen = new Set();
const dump = async label => {
  const found = await page.evaluate(() => [...document.querySelectorAll("[data-surface-window-id]:not([data-surface-window-id$=-checks])")].flatMap(window_ => [...window_.querySelectorAll("[role=treeitem]")].filter(row => row.querySelector(":scope > * input, :scope > * [role=combobox]") || /^\s*[＋+]|\bAdd\b/.test(row.textContent)).map(row => `${window_.dataset.surfaceWindowId.split(":").pop()} | ${row.id.split(/field\.|norm-inputs[.-]|window:/).pop().slice(-110)} | ${row.textContent.replace(/\s+/g, " ").slice(0, 60)} | ${row.querySelector("input")?.value ?? row.querySelector("[role=combobox]")?.textContent ?? ""}`)));
  const fresh = found.filter(line => !seen.has(line));
  fresh.forEach(line => seen.add(line));
  console.log(`## ${label}: ${fresh.length} new`);
  console.log(fresh.join("\n"));
};
const tabs = await page.evaluate(() => [...document.querySelectorAll("button")].filter(button => button.getBoundingClientRect().y < 30).map(button => button.textContent.trim()).filter(text => text && !/^(File|Edit|View|Actions|Window|Help|Editor|Viewer|Artifact|Catalogue|Inspection|Chat|Fullscreen|Overview|Ask)/.test(text)).slice(0, 8));
console.log("tabs", tabs.join(" · "));
await dump("opened");
for (const tab of tabs) {
  await page.locator("button").filter({ hasText: tab }).first().click({ force: true, timeout: 8000 }).catch(() => {});
  await page.waitForTimeout(5000);
  for (const pick of picks) {
    await page.locator("[data-surface-window-id] [role=treeitem] [data-slot=tree-label]").filter({ hasText: pick }).first().click({ timeout: 4000 }).catch(() => {});
    await page.waitForTimeout(3000);
  }
  await dump(`tab ${tab}`);
}
await browser.close();
