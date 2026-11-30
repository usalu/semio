import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🖱️ Palette click probe: real mouse move/down/up on a palette row with pointer, click and [DEBUG] select logging, then polls the tree count.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {}, logs: string[] = [];
page.on("console", m => { if (m.text().includes("[DEBUG]")) logs.push(`${Date.now() % 1e6} ${m.text()}`); });
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
const mode = process.env.MODE ?? "slow";
for (const [q, id] of (process.env.CL ?? "Add Object=x").split("|").map(x => x.split("="))) {
  const from = await c.treeCount();
  await page.evaluate(() => {
    (window as any).__ev = [];
    for (const t of ["pointerdown", "pointerup", "mousedown", "mouseup", "click", "pointermove"]) document.addEventListener(t, e => { if (t === "pointermove" && (window as any).__ev.length > 40) return; (window as any).__ev.push(`${Math.round(performance.now())} ${t} ${(e.target as HTMLElement).closest?.("[data-command-item-id]")?.getAttribute("data-command-item-id") ?? (e.target as HTMLElement).tagName}`); }, true);
    (document.activeElement as HTMLElement)?.blur(); document.body.focus();
  });
  await page.keyboard.press("Meta+p");
  await page.locator("[role='dialog'] [data-slot='command-input']").first().waitFor({ state: "visible", timeout: 15000 });
  await page.keyboard.type(q); await s.settle(1200);
  const item = page.getByRole("option").filter({ hasText: new RegExp(`^\\s*${q}`, "u") }).first();
  const box = await item.boundingBox(); report[q + ":count"] = await item.count(); if (!box) { report[q] = "no box"; continue; }
  const x = box.x + box.width / 2, y = box.y + box.height / 2, t0 = Date.now();
  if (mode === "enter") { for (let k = 0; k < 12; k++) { if (/^\s*Add Object/.test(await page.locator("[role=option][aria-selected=true]").first().innerText().catch(() => ""))) break; await page.keyboard.press("ArrowDown"); } await page.keyboard.press("Enter"); }
  else if (mode === "pane") await item.click();
  else { await page.mouse.move(x - 40, y - 10, { steps: 5 }); await page.mouse.move(x, y, { steps: 8 }); if (mode === "slow") await page.waitForTimeout(400); await page.mouse.down(); if (mode === "slow") await page.waitForTimeout(120); await page.mouse.up(); }
  const series: [number, number][] = [];
  for (let i = 0; i < 80; i++) { const n = await c.treeCount(); series.push([Date.now() - t0, n]); if (n !== from) break; await page.waitForTimeout(500); }
  report[q] = { mode, from, series: series.slice(-2), changed: series.at(-1)![1] !== from, dialog: await page.getByRole("dialog").count(), events: await page.evaluate(() => (window as any).__ev) };
  await page.keyboard.press("Escape"); await s.settle(800);
}
report.logs = logs; report.faults = s.faults;
await writeFile(join(out, `probe-palette-click-${mode}.json`), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-palette-click done", mode);
