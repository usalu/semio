/** ⏱️ Observes one bounded noncanonical Layout boot without dispatching user actions. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { installBridgeDiagnostic } from "./react-bridge-diagnostic.mjs";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
const start = Date.now(), report = { canonical: false, samples: [], faults: [] };
const save = () => writeFileSync(join(ticket, "🗑️generated/react-bridge-extended-boot.json"), JSON.stringify(report, null, 2));
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  page.on("pageerror", error => report.faults.push({ ms: Date.now() - start, text: String(error) }));
  page.on("console", message => { if (message.type() === "error") report.faults.push({ ms: Date.now() - start, text: message.text().slice(0, 1000) }); });
  await installBridgeDiagnostic(page, report);
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded", timeout: 60000 });
  const end = Date.now() + 480000;
  while (Date.now() < end) {
    const state = await page.evaluate(() => ({ ready: document.documentElement.getAttribute("data-semio-os-ready"), error: document.documentElement.getAttribute("data-semio-os-error"), canvas: [...document.querySelectorAll('[data-surface-id="layout.play.blueprint"] canvas:not([aria-hidden="true"])')].some(e => e.getBoundingClientRect().width > 0 && e.getBoundingClientRect().height > 0), tabs: [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id]')].map(e => e.getAttribute("data-window-id")) }));
    const ms = Date.now() - start;
    if (state.ready && report.readyMs === undefined) report.readyMs = ms;
    if (state.canvas && report.canvasMs === undefined) report.canvasMs = ms;
    if (!report.samples.length || ms - report.samples.at(-1).ms >= 10000 || state.error || (state.ready && state.canvas)) { report.samples.push({ ms, ...state }); save(); }
    if (state.error || report.faults.length || (state.ready && state.canvas)) break;
    await page.waitForTimeout(1000);
  }
  report.complete = report.readyMs !== undefined && report.canvasMs !== undefined && report.faults.length === 0;
} catch (error) { report.failure = String(error?.stack ?? error); process.exitCode = 1; }
finally { save(); await browser.close(); }
