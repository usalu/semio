/** 🔭️ Lists what the menus and the command search of the published editor offer, per language. `command-audit-discover.ts <en|de> <out>` */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { inBrowser, target } from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-user-grid.ts";
import { auditWorkbook, auditFirst } from "./command-audit-book.ts";

const [locale, out] = process.argv.slice(2) as ["en" | "de", string];
target.url = "http://127.0.0.1:6292/";
await inBrowser(async (j) => {
  const { page } = j;
  await j.open(auditWorkbook(), "Audit.xlsx", "Orders", auditFirst);
  const texts = (selector: string) => page.evaluate((s) => [...document.querySelectorAll<HTMLElement>(s)].map((e) => [e.getAttribute("data-command-item-id") || e.id || "", (e.innerText || "").replace(/\s+/g, " ").trim()]), selector);
  const found: Record<string, unknown> = {};
  const menus: Record<string, unknown> = {};
  const bar = await page.evaluate(() => [...document.querySelectorAll('[id^="ui.menuBar."]')].map((e) => e.id));
  console.log(`BAR ${JSON.stringify(bar)}`);
  for (const id of bar) {
    await page.locator(`[id="${id}"]`).click({ timeout: 3_000 }).catch(() => undefined);
    await page.waitForTimeout(500);
    menus[id] = await texts('[role="menu"] [role^="menuitem"]');
    console.log(`MENU ${id} ${JSON.stringify(menus[id])}`);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(150);
  }
  found.menus = menus;
  writeFileSync(join(out, `discover-${locale}.json`), JSON.stringify(found, null, 1));
  await j.select("Orders", "A2");
  const started = performance.now();
  await page.keyboard.press("Alt+q");
  const input = page.locator("[role='dialog'] [data-slot='command-input']").first();
  const opened = await input.waitFor({ state: "visible", timeout: 5_000 }).then(() => true, () => false);
  console.log(`SEARCH opened=${opened} ms=${Math.round(performance.now() - started)}`);
  await page.waitForTimeout(800);
  found.search = await texts('[data-slot="command-item"]');
  console.log(`SEARCH ${JSON.stringify(found.search)}`);
  await j.shot("search");
  for (const query of locale === "en" ? ["Bold", "Delete", "Sort A to Z"] : ["Fett", "Zeilen löschen"]) {
    await input.fill(query);
    await page.waitForTimeout(600);
    console.log(`QUERY ${query} ${JSON.stringify((await texts('[data-slot="command-item"]')).slice(0, 6))}`);
  }
  await input.fill(locale === "en" ? "Bold" : "Fett");
  await page.waitForTimeout(400);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(3_000);
  await j.shot("after-bold");
  writeFileSync(join(out, `discover-${locale}.json`), JSON.stringify(found, null, 1));
  console.log(`FAULTS ${JSON.stringify(j.s.faults.slice(0, 10))} NOTICES ${JSON.stringify((await j.s.notices()).slice(-3))}`);
})(locale, "discover", out).then(() => console.log("DONE"), (error) => console.log(`FAILED ${String(error).slice(0, 1500)}`));
process.exit(0);
