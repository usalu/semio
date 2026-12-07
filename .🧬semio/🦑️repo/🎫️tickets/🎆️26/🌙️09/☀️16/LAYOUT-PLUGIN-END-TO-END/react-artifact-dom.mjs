/** 🌳 Observes the canonical Layout Artifact panel through the public tab. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
const report = { canonical: true, errors: [] }, started = Date.now();
try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 } });
  page.on("pageerror", error => report.errors.push(String(error)));
  page.on("console", message => { if (message.type() === "error") report.errors.push(message.text().slice(0, 1000)); });
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-ready") || document.documentElement.hasAttribute("data-semio-os-error"), null, { timeout: 240000 });
  const tab = page.locator('[data-tab-id="framework.panel.artifact"]:visible');
  await tab.first().waitFor({ state: "visible" }); if (await tab.count() !== 1) throw Error(`Artifact tab count ${await tab.count()}`);
  const panel = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  if (!await panel.count()) await tab.click();
  await panel.first().waitFor({ state: "visible" }); await page.waitForTimeout(5000);
  report.state = await page.evaluate(() => {
    const panel = document.querySelector('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]');
    const describe = e => ({ tag: e.tagName, id: e.id, nodeKey: e.getAttribute("data-ui-node-key"), nodeId: e.getAttribute("data-ui-node-id"), role: e.getAttribute("role"), label: e.getAttribute("aria-label"), slot: e.getAttribute("data-slot"), text: e.textContent?.trim().slice(0, 180) });
    return { ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), rows: [...(panel?.querySelectorAll('[role="treeitem"]') ?? [])].map(e => ({ ...describe(e), ancestors: [...function*(n) { for (let i=0;n && i<5;i++,n=n.parentElement) yield n; }(e.parentElement)].map(describe) })), panel: panel ? describe(panel) : null, canvases: [...document.querySelectorAll('canvas')].map(e => ({ ...describe(e), surface: e.closest('[data-surface-id]')?.getAttribute("data-surface-id") })), exampleControls: [...document.querySelectorAll('[role="combobox"],select')].filter(e => e.getClientRects().length).map(describe) };
  });
  report.ms = Date.now() - started;
  await page.screenshot({ path: join(ticket, "🗑️generated/react-artifact-dom.png") });
} catch (error) { report.failure = String(error?.stack ?? error); process.exitCode = 1; }
finally { writeFileSync(join(ticket, "🗑️generated/react-artifact-dom.json"), JSON.stringify(report, null, 2)); await browser.close(); }
