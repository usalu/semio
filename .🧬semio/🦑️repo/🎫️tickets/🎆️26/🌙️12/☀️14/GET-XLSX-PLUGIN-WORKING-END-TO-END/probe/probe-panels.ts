/** 🔬️ Why a panel stays empty: every console message, the messages between page and guest worker that name the surface, and the DOM of the Source window and of
 * the filter panel. Usage: `bun probe-panels.ts` */
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const out = join(import.meta.dir, "../🗑️generated/pane/panels");
mkdirSync(out, { recursive: true });
const log = join(out, "console.log");
writeFileSync(log, "");
const note = (line: string) => appendFileSync(log, `${line}\n`);

await inBrowser(async (j) => {
  j.page.on("console", (message) => { const text = message.text(); if (!text.startsWith("[stallprobe]")) note(`${message.type()} ${text.slice(0, 1500)}`); });
  j.page.on("pageerror", (error) => note(`pageerror ${String(error.stack ?? error).slice(0, 2000)}`));
  j.page.on("response", (response) => { if (response.status() >= 400) note(`status ${response.status()} ${decodeURIComponent(response.url()).slice(0, 250)}`); });
  await j.open(workbook([{ name: "Sales", cells: rowCells([["name", "amount"], ["a", 40], ["b", 30], ["c", 20], ["d", 10]]) }]), "Sales.xlsx", "Sales", { A1: "name" });
  const stack = () => j.page.locator('[id^="mode-dock-tab-"][id*="snapshot-source"]').first().evaluate((element) => (element.closest('[data-slot="mode-dock-stack"]') as HTMLElement).outerHTML);
  note("=== CLICK SOURCE");
  await j.page.locator('[id^="mode-dock-tab-"][id*="snapshot-source"]').first().click({ timeout: 15_000 });
  await j.page.waitForTimeout(8_000);
  writeFileSync(join(out, "source.html"), await stack());
  await j.shot("source");
  note("=== FILTER");
  await j.select("Sales", "A1");
  await j.page.keyboard.press("ControlOrMeta+Shift+l");
  await j.page.waitForTimeout(4_000);
  await j.cell("Sales", "A1").locator("button").first().click({ timeout: 10_000 }).catch(async () => { await j.cell("Sales", "A1").click(); await j.page.keyboard.press("Alt+ArrowDown"); });
  await j.page.waitForTimeout(8_000);
  await j.shot("filter");
  writeFileSync(join(out, "page.html"), await j.page.content());
  console.log(`[probe] dialogs/popovers ${await j.page.locator('[role="dialog"], [data-slot="popover-content"]').count()}; Apply buttons ${await j.page.getByRole("button", { name: /^Apply$/u }).count()}`);
})("en", "panels", out).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
