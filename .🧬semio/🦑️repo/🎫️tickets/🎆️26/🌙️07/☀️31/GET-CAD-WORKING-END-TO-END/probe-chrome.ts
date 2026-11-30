import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Chrome probe: lists the window-chrome buttons (Utilities, Actions, Window Options, Projection) with their window and visibility before and after opening the Artifact, Inspection and Catalogue panels, and what Utilities > opens, to see why the buttons vanished from the accessibility tree.
 * Usage: through `browser-turn.sh`. Writes `🗑️generated/journey/probe-chrome.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded();
const chrome = () => page.evaluate(() => (["Utilities", "Actions", "Window Options", "Projection", "Search"] as const).map(name => { const all = [...document.querySelectorAll("button")].filter(b => (b.getAttribute("aria-label") ?? b.textContent ?? "").trim() === name); return { name, count: all.length, visible: all.filter(b => { const r = b.getBoundingClientRect(); return r.width > 0 && r.height > 0; }).length, hiddenAncestors: all.filter(b => b.closest("[aria-hidden='true'], [inert]")).length }; }));
report.boot = await chrome();
await c.openPanel(panelNames.en.artifact); report.afterArtifact = await chrome();
await c.objectItems().first().click(); await page.waitForTimeout(1000);
await c.openPanel("Inspection"); await page.waitForTimeout(800); report.afterInspection = await chrome();
report.accessibleUtilities = await page.getByRole("button", { name: "Utilities", exact: true }).count();
await page.getByRole("button", { name: "Utilities" }).first().click({ timeout: 8000 }).catch(error => { report.utilitiesError = String(error).slice(0, 160); });
await page.waitForTimeout(800);
report.menu = await page.evaluate(() => [...document.querySelectorAll("[role='menu'] *, [role='dialog'] *, [role='listbox'] *")].filter(e => e.children.length === 0 && (e.textContent ?? "").trim()).map(e => `${e.getAttribute("role") ?? e.tagName}:${(e.textContent ?? "").trim().slice(0, 40)}`).slice(0, 40));
report.faults = s.faults;
await writeFile(join(out, "probe-chrome.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-chrome done");
