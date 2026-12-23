/** 🔁️ The reload laws in the real browser: the edit, the undo, a second file, the list, and a browser that was closed and opened again. Workbook sizes: 1 000 and 30 000 cells. */
import { appendFileSync, existsSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { editorId, target } from "../../xlsx-user-grid.ts";
import { rowCells, workbook } from "../../xlsx-user-workbook.ts";
const data = "/Users/ueli/.l/3f08/xlsx-work/shell/data/os/local-documents";
const book = (rows: number, columns: number, mark: string) => workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: columns }, (_, column) => (row + column === 0 ? mark : row * columns + column)))) }]);
const limited = async (j: any, name: string, seconds: number, run: () => Promise<string | void>) => { let timer: ReturnType<typeof setTimeout> | undefined; try { return await Promise.race([run(), new Promise<never>((_, refuse) => { timer = setTimeout(() => refuse(new Error(`took longer than ${seconds} s`)), seconds * 1000); })]); } finally { clearTimeout(timer); } };
export default async (j: any) => {
  const lines = { push: (line: string) => appendFileSync("/Users/ueli/.l/3f08/xlsx-work/shell/out/restore-progress.txt", `${new Date().toISOString().slice(11, 19)} ${line}\n`) };
  lines.push("== run");
  const law = async (name: string, run: () => Promise<string | void>) => { const from = Date.now(); try { lines.push(`PASS ${name} ${(await limited(j, name, 150, run)) ?? ""} [${Date.now() - from} ms]`); } catch (error) { lines.push(`FAIL ${name} ${String(error).slice(0, 400)}`); await j.shot(`FAIL-${name.replace(/\W+/gu, "-")}`); } };
  const must = (held: unknown, message: string) => { if (!held) throw new Error(message); };
  const until = async (ms: number, probe: () => Promise<unknown>) => { const end = Date.now() + ms; while (Date.now() < end) { if (await probe().catch(() => false)) return true; await j.page.waitForTimeout(250); } return false; };
  const shows = (cell: string, value: string, ms = 60_000) => until(ms, async () => (await j.shown("Data", cell)) === value);
  const documents = () => (existsSync(data) ? readdirSync(data).map((name) => `${name.slice(0, 8)}=${statSync(join(data, name, ".semio/events.semio")).size}`) : []);
  const edit = async (cell: string, value: string) => { await j.select("Data", cell); await j.page.waitForTimeout(500); await j.page.keyboard.type(value); await j.page.keyboard.press("Enter"); must(await shows(cell, value, 20_000), `${cell} never shows ${value}`); };
  const saved = () => until(20_000, async () => (await j.page.evaluate(() => { const event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); return event.defaultPrevented; })) === false);
  const whoAsks = () => j.page.evaluate(() => { const event = new Event("beforeunload", { cancelable: true }); let from = "nobody"; const native = event.preventDefault.bind(event); event.preventDefault = () => { from = String(new Error().stack).split("\n").slice(1, 5).map((line) => line.trim().slice(-140)).join(" < "); native(); }; window.dispatchEvent(event); return from; });
  let asked = 0; j.page.on("dialog", (dialog: any) => { asked += 1; void dialog.accept(); });
  for (const [name, rows, columns] of [["Small", 100, 10], ["Large", 3000, 10]] as const) {
    await law(`${name}: opens and takes an edit`, async () => { await j.s.boot(); const told = await j.s.openViaPicker(book(rows, columns, name), `${name}.xlsx`, 1, editorId); must(await shows("A1", name), JSON.stringify(told.notes)); await edit("B2", "4711"); await edit("B3", "4712"); });
    await law(`${name}: is stored`, async () => must(await saved(), "the page still asks after 20 s"));
    const before = documents();
    await law(`${name}: is back after a reload with its edits`, async () => { const asker = await whoAsks(); asked = 0; await j.page.reload(); must(await shows("A1", name, 60_000), "the grid shows another workbook"); must(await shows("B2", "4711", 5_000) && await shows("B3", "4712", 5_000), "an edit is missing"); return `asked ${asked}; before it ${asker}`; });
    await law(`${name}: undo works after the reload`, async () => { await j.cell("Data", "A5").click(); await j.page.keyboard.press("ControlOrMeta+z"); must(await shows("B3", String(2 * columns + 1), 15_000), `B3 shows ${await j.shown("Data", "B3")}`); must((await j.shown("Data", "B2")) === "4711", "undo took both"); await j.page.keyboard.press("ControlOrMeta+Shift+z"); must(await shows("B3", "4712", 15_000), "redo fails"); });
    await law(`${name}: the reload left no extra document`, async () => { const after = documents(); must(after.length === before.length, `${before.length} -> ${after.length}`); });
  }
  await law("an edit made right before the reload is not lost without a question", async () => { await edit("B4", "4713"); asked = 0; await j.page.reload(); must(await shows("A1", "Large", 60_000), "another workbook"); const kept = await shows("B4", "4713", 5_000); must(kept || asked > 0, "the edit is gone and nobody was asked"); return `kept ${kept}, asked ${asked}`; });
  await law("the first file is in the list and opens with its edits", async () => {
    await j.page.getByRole("menuitem", { name: "File", exact: true }).first().click({ timeout: 5_000 }); await j.page.waitForTimeout(500);
    await j.page.getByRole("menuitem", { name: /Files on this device/u }).click({ timeout: 5_000 }); await j.page.getByRole("dialog").waitFor({ timeout: 5_000 }); await j.shot("files");
    await j.page.getByRole("dialog").locator("[data-semio-local-document-id]", { hasText: "Small.xlsx" }).first().click(); must(await shows("A1", "Small"), "Small does not open"); must(await shows("B2", "4711", 5_000), "its edit is missing");
  });
  await law("a closed browser comes back to the same file", async () => {
    const state = await j.page.context().storageState(); must(await saved(), "not stored");
    const context = await j.s.browser.newContext({ storageState: state, viewport: { width: 1440, height: 900 }, locale: "en-US" }); const page = await context.newPage();
    try { await page.goto(target.url, { waitUntil: "commit" }); const found = await page.getByRole("grid", { name: "Data", exact: true }).first().getByText("4711", { exact: true }).first().waitFor({ timeout: 60_000 }).then(() => true, () => false); await page.screenshot({ path: join(j.out, "new-browser.png") }); must(found, "it shows another workbook"); } finally { await context.close(); }
  });
  return "see restore-progress.txt";
};
