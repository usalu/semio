/** 🔁️ What the repairs of the reload promise: an untouched start document never asks and never enters the list, text typed while a file comes back is kept or asked for, a removed file stays away, and the page preview keeps its buttons in sight. */
import { appendFileSync } from "node:fs";
import { editorId } from "../../xlsx-user-grid.ts";
import { rowCells, workbook } from "../../xlsx-user-workbook.ts";
const book = (mark: string) => workbook([{ name: "Data", cells: rowCells(Array.from({ length: 100 }, (_, row) => Array.from({ length: 10 }, (_, column) => (row + column === 0 ? mark : row * 10 + column)))) }]);
export default async (j: any) => {
  const lines: string[] = [];
  const tell = (line: string) => { lines.push(line); appendFileSync("/Users/ueli/.l/3f08/xlsx-work/shell/out/second-restore-progress.txt", `${new Date().toISOString().slice(11, 19)} ${line}\n`); };
  const law = async (name: string, run: () => Promise<string | void>) => { const from = Date.now(); let timer: ReturnType<typeof setTimeout> | undefined; try { const told = await Promise.race([run(), new Promise<never>((_, refuse) => { timer = setTimeout(() => refuse(new Error("took longer than 90 s")), 90_000); })]); tell(`PASS ${name} ${told ?? ""} [${Date.now() - from} ms]`); } catch (error) { tell(`FAIL ${name} ${String(error).slice(0, 400)}`); await j.shot(`FAIL-${name.replace(/\W+/gu, "-")}`); } finally { clearTimeout(timer); } };
  const must = (held: unknown, message: string) => { if (!held) throw new Error(message); };
  const until = async (ms: number, probe: () => Promise<unknown>) => { const end = Date.now() + ms; while (Date.now() < end) { if (await probe().catch(() => false)) return true; await j.page.waitForTimeout(200); } return false; };
  const shows = (cell: string, value: string, ms = 60_000) => until(ms, async () => (await j.shown("Data", cell)) === value);
  const asks = () => j.page.evaluate(() => { const event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); return event.defaultPrevented; });
  const files = async () => {
    await j.page.getByRole("menuitem", { name: "File", exact: true }).first().click({ timeout: 5_000 }); await j.page.waitForTimeout(400);
    await j.page.getByRole("menuitem", { name: /Files on this device/u }).click({ timeout: 5_000 }); await j.page.getByRole("dialog").waitFor({ timeout: 5_000 }); await j.page.waitForTimeout(600);
    return j.page.getByRole("dialog").locator("[data-semio-local-document-id]").evaluateAll((all: Element[]) => all.map((row) => row.textContent!.replace(/\s+/gu, " ").trim().slice(0, 60)));
  };
  const close = async () => { await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(400); };
  let asked = 0; const accept = (dialog: any) => { asked += 1; void dialog.accept(); }; j.page.on("dialog", accept);
  await law("an untouched start document asks nothing and is not listed after three reloads", async () => {
    await j.s.boot(); const before = await files(); await close(); asked = 0;
    for (let time = 0; time < 3; time += 1) { await j.page.reload(); await j.page.getByRole("grid").first().waitFor({ timeout: 60_000 }); await j.page.waitForTimeout(1_500); }
    const after = await files(); await j.shot("list-after-reloads"); await close();
    must(asked === 0, `asked ${asked} times`); must(after.length === before.length, `${before.length} -> ${after.length}: ${after.join(" | ")}`); return `${after.length} files`;
  });
  await law("text typed in an open cell right before a reload is kept or asked for", async () => {
    await j.s.openViaPicker(book("Typed"), "Typed.xlsx", 1, editorId); must(await shows("A1", "Typed"), "does not open"); await until(20_000, async () => !(await asks()));
    await j.select("Data", "B2"); await j.page.waitForTimeout(400); await j.page.keyboard.type("half"); const would = await asks(); asked = 0; await j.page.reload();
    must(await shows("A1", "Typed"), "another workbook is in front"); const kept = await shows("B2", "half", 4_000); must(kept || asked > 0, `lost silently, ${would}`); return `kept ${kept}, asked ${asked}`;
  });
  await law("text typed while another file opens from the list is kept or asked for", async () => {
    await j.s.openViaPicker(book("Other"), "Other.xlsx", 1, editorId); must(await shows("A1", "Other"), "does not open"); await until(20_000, async () => !(await asks()));
    await j.select("Data", "B3"); await j.page.waitForTimeout(400); await j.page.keyboard.type("rest"); await files(); asked = 0;
    await j.page.getByRole("dialog").locator("[data-semio-local-document-id]", { hasText: "Typed.xlsx" }).first().click(); const came = await shows("A1", "Typed", 20_000); await j.shot("typed-then-list");
    if (!came) return `asked in the page: ${JSON.stringify(await j.page.getByRole("dialog").allTextContents()).slice(0, 200)}`;
    await files(); await j.page.getByRole("dialog").locator("[data-semio-local-document-id]", { hasText: "Other.xlsx" }).first().click(); must(await shows("A1", "Other", 30_000), "Other does not open"); must(await shows("B3", "rest", 5_000), "the typed text is gone"); return "kept";
  });
  await law("a removed file asks first, leaves the list and stays away after a reload", async () => {
    const row = (await files(), j.page.getByRole("dialog").locator("[data-semio-local-document-id]", { hasText: "Typed.xlsx" }).first()); await row.locator("[data-semio-local-remove]").or(j.page.getByRole("dialog").getByRole("button", { name: /Remove.*Typed\.xlsx/u })).first().click();
    const confirm = j.page.locator("[data-semio-local-confirm-remove]").first(); await confirm.waitFor({ timeout: 5_000 }); await j.shot("remove-question"); await confirm.click(); await j.page.waitForTimeout(1_500);
    const now = await j.page.getByRole("dialog").locator("[data-semio-local-document-id]").allTextContents(); must(!now.some((text: string) => text.includes("Typed.xlsx")), "still listed"); await close(); await j.page.reload(); must(await shows("A1", "Other"), "the file in front did not come back"); must(!(await files()).some((text: string) => text.includes("Typed.xlsx")), "listed again"); await close();
  });
  await law("the page preview shows its page and its buttons above the grid", async () => {
    await j.select("Data", "B4"); await j.page.keyboard.press("ControlOrMeta+p"); const shut = j.page.getByRole("button", { name: "Close preview" }).first(); await shut.waitFor({ timeout: 15_000 }); await j.page.waitForTimeout(800); await j.shot("preview");
    const seen = await shut.evaluate((element: Element) => { const box = element.getBoundingClientRect(), hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2); return element.contains(hit); });
    const grid = await j.page.getByRole("grid", { name: "Data", exact: true }).first().boundingBox(); must(seen, "Close preview is out of sight"); await shut.click(); return `grid ${Math.round(grid.height)} px`;
  });
  j.page.off("dialog", accept);
  return lines.join("\n");
};
