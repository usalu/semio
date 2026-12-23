/** 👯️ Baseline before the store fix: two tabs on one document, 50 alternating edits in each (tab one in column N, tab two in column P), then what each tab, the stored document and a fresh tab hold. Counts losses, repairs nothing. */
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, target } from "../../xlsx-user-grid.ts";
import { rowCells, workbook } from "../../xlsx-user-workbook.ts";
const EDITS = 50, COLUMNS = { one: 13, two: 15 } as const;
const book = () => workbook([{ name: "Data", cells: rowCells(Array.from({ length: 60 }, (_, row) => Array.from({ length: 16 }, (_, column) => (row + column === 0 ? "Tabs" : row * 16 + column)))) }]);
export default async (j: any) => {
  const lines: string[] = [];
  const told = lines.push.bind(lines);
  lines.push = (...more: string[]) => { for (const line of more) appendFileSync("/Users/ueli/.l/3f08/xlsx-work/shell/out/two-tabs-progress.txt", `${line}\n`); return told(...more); };
  await j.s.boot(); await j.s.openViaPicker(book(), "Tabs.xlsx", 1, editorId); await j.page.waitForTimeout(4_000);
  const context = await j.s.browser.newContext({ storageState: await j.page.context().storageState(), viewport: { width: 1440, height: 900 }, locale: "en-US" });
  const grid = (page: any) => page.getByRole("grid", { name: "Data", exact: true }).first();
  const start = async (page: any, reference: string) => { const box = page.locator("[data-table-name-box]").first(); await box.fill(reference); await box.press("Enter"); await page.waitForTimeout(700); };
  const fresh = async () => { const page = await context.newPage(); await page.goto(target.url, { waitUntil: "commit" }); const shown = await grid(page).getByText("33", { exact: true }).first().waitFor({ timeout: 60_000 }).then(() => true, () => false); return { page, shown }; };
  const read = async (page: any, column: number) => {
    const found: Record<number, string> = {};
    await start(page, `${String.fromCharCode(65 + column)}1`);
    for (let part = 0; part < 14 && Object.keys(found).length < EDITS; part += 1) {
      Object.assign(found, await grid(page).evaluate((element: Element, { column, count }: { column: number; count: number }) => Object.fromEntries([...element.querySelectorAll("[data-table-row-index]")].flatMap((row) => { const at = Number(row.getAttribute("data-table-row-index")), cell = row.querySelector(`[role="gridcell"][data-table-column-index="${column}"]`); return cell && at < count ? [[at, cell.querySelector("input")?.value ?? (cell.textContent ?? "").trim()]] : []; })), { column, count: EDITS }));
      await grid(page).locator('[data-slot="table-window-scroll"]').evaluate((element: Element) => { element.scrollTop += element.clientHeight / 2; }); await page.waitForTimeout(350);
    }
    return found;
  };
  const missing = (found: Record<number, string>, tab: "one" | "two") => Array.from({ length: EDITS }, (_, at) => at).filter((at) => found[at] !== `${tab}-${at}`).map((at) => `${at + 1}:${found[at] ?? "unread"}`);
  const state = (page: any) => page.evaluate(() => { const event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); return `still unsaved ${event.defaultPrevented}; notices ${JSON.stringify(((window as any).__notices ?? []).slice(-4))}`; });
  const first = await fresh(); const second = await fresh(); lines.push(`tab one shows the document: ${first.shown}`); lines.push(`the second tab shows the same document: ${second.shown}`);
  if (!first.shown || !second.shown) return lines.join("\n");
  await start(first.page, "N1"); await start(second.page, "P1");
  const from = Date.now();
  for (let at = 0; at < EDITS; at += 1) await Promise.all(([["one", first.page], ["two", second.page]] as const).map(async ([tab, page]) => { await page.keyboard.type(`${tab}-${at}`); await page.keyboard.press("Enter"); }));
  lines.push(`typed in ${Date.now() - from} ms`); await first.page.waitForTimeout(15_000);
  for (const [name, page] of [["tab one", first.page], ["tab two", second.page]] as const) { for (const tab of ["one", "two"] as const) { const lost = missing(await read(page, COLUMNS[tab]), tab); lines.push(`${name}: edits of ${tab} missing ${lost.length} ${lost.slice(0, 6).join(" ")}`); } lines.push(`${name}: ${await state(page)}`); await page.screenshot({ path: join(j.out, `two-tabs-${name.replace(" ", "-")}.png`) }); }
  await second.page.close(); const third = await fresh(); lines.push(`a fresh tab shows it: ${third.shown}`);
  if (third.shown) for (const tab of ["one", "two"] as const) { const lost = missing(await read(third.page, COLUMNS[tab]), tab); lines.push(`stored: edits of ${tab} missing ${lost.length} ${lost.slice(0, 6).join(" ")}`); }
  await context.close(); return lines.join("\n");
};
