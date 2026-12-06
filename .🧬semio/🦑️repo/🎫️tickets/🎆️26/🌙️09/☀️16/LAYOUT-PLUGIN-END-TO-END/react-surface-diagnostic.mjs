/** 🔎 Inspects live React surface ownership without dispatching product actions. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 } });
  const errors = []; page.on("pageerror", e => errors.push(String(e))); page.on("console", e => { if (e.type() === "error") errors.push(e.text()); }); page.on("requestfailed", request => errors.push(`${request.method()} ${request.url()} ${request.failure()?.errorText}`)); page.on("response", response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-ready"), null, { timeout: 180000 });
  const state = () => page.evaluate(() => ({ ready: document.documentElement.getAttribute("data-semio-os-ready"), surfaces: [...document.querySelectorAll('[data-surface-id],canvas,.semio-canvas-2d-empty,[data-window-content-layout],[data-slot="panel"]')].map(e => ({ tag: e.tagName, id: e.id, surface: e.getAttribute("data-surface-id"), activeTab: e.getAttribute("data-active-tab-id"), visible: e.getAttribute("data-panel-visible"), hidden: e.getAttribute("aria-hidden"), slot: e.getAttribute("data-slot"), layout: e.getAttribute("data-window-content-layout"), text: e.textContent?.slice(0,100), rect: e.getBoundingClientRect().toJSON() })), tabs: [...document.querySelectorAll('[data-slot="mode-dock-tab"]')].map(e => ({ id: e.getAttribute("data-window-id"), active: e.getAttribute("data-active") })) }));
  const observations = [{ step: "initial", state: await state() }];
  for (const id of ["framework.panel.artifact", "framework.panel.catalogue"]) {
    const active = page.locator(`[data-slot="panel"][data-panel-visible="true"][data-active-tab-id=${JSON.stringify(id)}]:visible`);
    const tab = page.locator(`[data-tab-id=${JSON.stringify(id)}]:visible`);
    if (await tab.count() !== 1) throw Error(`Ambiguous ${id} tab: ${await tab.count()}`); await tab.click(); await page.waitForTimeout(1000);
    observations.push({ step: `close ${id}`, state: await state() });
  }
  await page.locator('[data-tab-id="framework.panel.catalogue"]:visible').click(); await page.waitForTimeout(1000);
  observations.push({ step: "close active Catalogue", state: await state() });
  const blueprint = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"]:visible');
  if (await blueprint.count() !== 1) throw Error(`Ambiguous Blueprint tab: ${await blueprint.count()}`);
  await blueprint.click(); await page.waitForTimeout(2000);
  observations.push({ step: "activate Blueprint", state: await state() });
  await page.screenshot({ path: join(ticket, "🗑️generated/react-surface-after-panels.png") });
  const blueprintHtml = await page.locator('[id="framework.window.layoutBlueprint"]').evaluate(element => element.outerHTML);
  writeFileSync(join(ticket, "🗑️generated/react-blueprint.html"), blueprintHtml);
  writeFileSync(join(ticket, "🗑️generated/react-surface-diagnostic-clicks.json"), JSON.stringify({ observations, errors }, null, 2));
  console.log(JSON.stringify({ observations, errors }));
} finally { await browser.close(); }
