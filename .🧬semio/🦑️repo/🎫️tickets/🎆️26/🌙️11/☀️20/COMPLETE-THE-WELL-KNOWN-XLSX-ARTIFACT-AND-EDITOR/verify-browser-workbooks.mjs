import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";

const [modules, ...inputs] = process.argv.slice(2);
const resolve = createRequire(join(modules, "resolve.cjs")).resolve;
const { FileBlob, SpreadsheetFile } = await import(pathToFileURL(resolve("@oai/artifact-tool")).href);
assert.ok(inputs.length > 0);

for (const path of inputs) {
  const workbook = await SpreadsheetFile.importXlsx(await FileBlob.load(path));
  const data = (sheet, ref) => workbook.worksheets.getItem(sheet).getRange(ref);
  const value = (sheet, ref) => data(sheet, ref).values[0][0];
  if (basename(path).startsWith("standalone-")) {
    assert.equal(workbook.worksheets.getItemAt(0).name, "Sheet1");
    const expected = basename(path) === "standalone-undo.xlsx" ? null : "Native XLSX pane edit";
    assert.equal(value("Sheet1", "A1") ?? null, expected);
  } else {
    workbook.recalculate();
    assert.equal(value("Data", "B3"), 400);
    assert.equal(data("Data", "B4").formulas[0][0], "=SUM(B2:B3)");
    assert.equal(value("Data", "B4"), 1600.5);
    assert.equal(value("Summary", "B1"), 1600.5);
    assert.equal(value("Memo", "A1"), "Keep receipts");
  }
  console.log(`${basename(path)} passed independent workbook checks`);
}
