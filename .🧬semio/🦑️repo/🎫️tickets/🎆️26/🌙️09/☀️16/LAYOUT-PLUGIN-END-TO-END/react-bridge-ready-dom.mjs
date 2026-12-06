/** 🔎 Inspects the actual window and canvas DOM once a diagnostic Layout boot is ready. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { installBridgeDiagnostic } from "./react-bridge-diagnostic.mjs";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
const report = { canonical: false, observations: [], errors: [] }, started = Date.now();
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  page.on("pageerror", error => report.errors.push(String(error)));
  page.on("console", message => { if (message.type() === "error") report.errors.push(message.text().slice(0, 1000)); });
  await installBridgeDiagnostic(page, report);
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-ready") || document.documentElement.hasAttribute("data-semio-os-error"), null, { timeout: 450000 });
  const observe = () => page.evaluate(() => {
    const describe = e => ({ tag: e.tagName, id: e.id, role: e.getAttribute("role"), slot: e.getAttribute("data-slot"), surface: e.getAttribute("data-surface-id"), hidden: e.getAttribute("aria-hidden"), active: e.getAttribute("data-active"), windowId: e.getAttribute("data-window-id"), rect: e.getBoundingClientRect().toJSON() });
    const body = document.getElementById("framework.window.layoutBlueprint");
    return { ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), docks: [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id]')].filter(e => e.getClientRects().length).map(describe), surfaces: [...document.querySelectorAll('[data-surface-id]')].map(describe), canvases: [...document.querySelectorAll('canvas')].map(e => ({ node: describe(e), parent: e.parentElement ? describe(e.parentElement) : null, host: e.closest('[data-surface-id]') ? describe(e.closest('[data-surface-id]')) : null })), blueprint: body ? { node: describe(body), firstIds: [...body.querySelectorAll('[id]')].slice(0, 40).map(e => ({ id: e.id, role: e.getAttribute("role"), slot: e.getAttribute("data-slot") })), text: body.textContent?.slice(0, 250) } : null };
  });
  const initial = await observe(); report.observations.push({ ms: Date.now() - started, step: "ready", state: initial });
  const blueprint = initial.docks.find(e => e.windowId === "layout-blueprint");
  if (initial.ready === "layout" && blueprint && blueprint.active !== "true") {
    const tab = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"]:visible');
    if (await tab.count() !== 1) throw Error("Blueprint tab is not unique");
    await tab.click(); await page.waitForTimeout(5000);
    report.observations.push({ ms: Date.now() - started, step: "activate-blueprint", state: await observe() });
  }
  await page.screenshot({ path: join(ticket, "🗑️generated/react-bridge-ready-dom.png") });
} catch (error) { report.failure = String(error?.stack ?? error); process.exitCode = 1; }
finally { writeFileSync(join(ticket, "🗑️generated/react-bridge-ready-dom.json"), JSON.stringify(report, null, 2)); await browser.close(); }
