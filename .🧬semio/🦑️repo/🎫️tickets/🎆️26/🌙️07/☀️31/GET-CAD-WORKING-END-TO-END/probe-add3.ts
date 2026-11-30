import { boot, c_windowButton, cad, chromium, noticesSeen, out, panelNames, recordNotices, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Add Object + construct entry probe: (1) runs the helper's Add Object (highlight read from aria-selected, Enter) and polls the stamped total, History panel text, notices and timestamped console lines for 60 s; (2) dumps the live DOM of the Building window's Actions menu, its action input candidates and the Catalogue rows, to fix the construct selectors.
 * Usage: `sh $T/browser-turn.sh timeout 600 bun $T/probe-add3.ts` from the repo root. Writes `🗑️generated/journey/probe-add3.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {}, t0 = Date.now(), at = () => Date.now() - t0;
const console_: [number, string][] = [];
page.on("console", message => { const text = message.text(); if (/refus|lost|persist|error|fail|selection|continuation|dispatch/iu.test(text)) console_.push([at(), `${message.type()}: ${text.slice(0, 2000)}`]); });
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact); await recordNotices(page);
report.base = await c.stableCount();
const sent = at();
await c.palette("Add Object");
const series: [number, number][] = [];
for (let i = 0; i < 60; i++) { await page.waitForTimeout(1000); series.push([at() - sent, await c.treeCount()]); }
report.totalSeries = series.filter((p, i) => i % 6 === 5 || (i > 0 && p[1] !== series[i - 1]![1]));
report.noticesAfterAdd = await noticesSeen(page);
await page.getByRole("button", { name: "History", exact: true }).click({ timeout: 8000 }).catch(() => undefined);
await page.waitForTimeout(1200);
report.history = (await page.evaluate(() => document.body.innerText)).split("\n").filter(line => /Add|Object|Objekt|Undo|Node|Import|Duplicate|Move|added|hinzu/iu.test(line)).slice(0, 30);
report.console = console_.slice(0, 40);
await page.keyboard.press("Escape");
const win = (i: number) => page.locator("button").filter({ hasText: /^\s*Actions\s*$/u }).nth(i);
await win(1).click({ timeout: 10_000 }).catch(error => { report.actionsClickError = String(error).slice(0, 160); });
await page.waitForTimeout(1000);
report.actionsMenu = await page.evaluate(() => [...document.querySelectorAll("[role='menu'] [role='menuitem'], [role='dialog'] [role='option'], [role='listbox'] [role='option'], [role='menu'] button")].map(e => `${e.getAttribute("role")}:${(e.textContent ?? "").trim().slice(0, 60)}:${e.getAttribute("data-command-item-id") ?? ""}`).slice(0, 80));
report.inputs = await page.evaluate(() => [...document.querySelectorAll("input, textarea, [contenteditable='true'], [role='textbox'], [role='combobox']")].map(e => ({ tag: e.tagName, role: e.getAttribute("role"), label: e.getAttribute("aria-label"), placeholder: e.getAttribute("placeholder"), id: e.id, visible: (e as HTMLElement).getBoundingClientRect().width > 0 })).filter(r => r.visible).slice(0, 30));
await page.keyboard.press("Escape");
await c.openPanel(panelNames.en.catalogue); await page.waitForTimeout(1200);
report.catalogue = (await page.evaluate(() => [...document.querySelectorAll("[role='treeitem']")].map(e => `${(e as HTMLElement).innerText.split("\n")[0]}|${e.getAttribute("aria-level")}|${e.getAttribute("data-tree-row-kind")}`))).slice(0, 80);
report.faults = s.faults.slice(0, 20);
await writeFile(join(out, "probe-add3.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-add3 done");
