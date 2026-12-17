import { strict as assert } from "node:assert";
import { join } from "node:path";
import { root, session } from "./e2e-harness.ts";

const url = process.env.XLSX_PANE_URL ?? "http://127.0.0.1:6272/";
const { readXlsx } = await import(join(root, "🌎️hub/🧪️tests/🚪️io-matrix/🟦️.ts"));
const output = join(import.meta.dir, "🗑️generated", `standalone-${Date.now()}-${process.pid}`);
const { boot, browser, clickAction, download, faults, notices, openViaPicker, page, railHas, shot, verdicts, verifyOfficePublication } = await session("en", url, output);
try {
  await boot();
  assert.ok(verdicts.every(verdict => verdict.status === "pass"));
  const a1 = page.getByRole("textbox", { name: "A1", exact: true }).first();
  await a1.waitFor({ state: "visible", timeout: 30_000 });
  assert.equal(await a1.inputValue(), "");
  const editedText = "Native XLSX pane edit";
  await a1.fill(editedText);
  await a1.press("Enter");
  const waitForCell = (value: string) => page.waitForFunction((expected) => {
    const cell = document.querySelector<HTMLInputElement>('input[aria-label="A1"]');
    return cell?.value === expected && !cell.hasAttribute("data-draft-dirty");
  }, value, { timeout: 120_000 });
  const command = process.platform === "darwin" ? "Meta" : "Control";
  const history = async (direction: "undo" | "redo") => {
    await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
    await page.keyboard.press(direction === "undo" ? `${command}+z` : `${command}+Shift+z`);
  };
  assert.ok(await railHas("saveArtifactFile"), "the standalone pane offers Save");
  const verifySavedCell = async (stage: string, value: string | null) => {
    const path = join(output, `standalone-${stage}.xlsx`);
    const saved = await download(() => clickAction("saveArtifactFile"), path);
    assert.ok(saved.ok, `${stage} issued no download. Notices ${JSON.stringify(saved.notes)}`);
    assert.match(saved.name, /\.xlsx$/iu);
    const workbook = await readXlsx(page, await Bun.file(path).bytes(), "A1");
    assert.equal(workbook.valid, true);
    assert.deepEqual(workbook.sheetNames, ["Sheet1"]);
    assert.equal(workbook.text, value);
    console.log(`Standalone XLSX ${stage} saved and reopened`);
    return path;
  };
  await waitForCell(editedText);
  await verifySavedCell("edit", editedText);
  await history("undo");
  await waitForCell("");
  await verifySavedCell("undo", null);
  await history("redo");
  await waitForCell(editedText);
  const finalPath = await verifySavedCell("redo", editedText);
  await a1.fill("Unsaved standalone edit");
  await a1.press("Enter");
  await waitForCell("Unsaved standalone edit");
  const imported = await openViaPicker(await Bun.file(finalPath).bytes(), "standalone-redo.xlsx");
  assert.ok(imported.opened.length, JSON.stringify(imported.notes));
  await waitForCell(editedText);
  console.log("Standalone XLSX reimport restored the exported A1 value");
  assert.deepEqual(faults, []);
  console.log("Standalone XLSX editor saved the A1 edit, undo and redo as three readable workbooks");
  const officeDigest = await verifyOfficePublication();
  if (officeDigest) console.log(`Browser Office core SHA-256 ${officeDigest}`);
} catch (error) {
  await shot("standalone-failure");
  console.log(JSON.stringify({ notices: await notices(), faults }));
  throw error;
} finally {
  await browser.close();
}
