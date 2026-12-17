import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";

const [url, file] = process.argv.slice(2);
assert(url && file, "Provide the playground URL and saved workbook");
const bytes = new Uint8Array(readFileSync(file));
for (const locale of ["en", "de"] as const) {
  const out = join(import.meta.dir, "🗑️generated", `reopen-export-${locale}`);
  const s = await session(locale, url, out);
  const {draft, openSheet, sheetLabels, value} = workbook(s);
  try {
    await s.boot();
    const opened = await s.openViaPicker(bytes, "Budget Export.xlsx");
    assert(opened.opened.length, JSON.stringify(opened.notes));
    assert.deepEqual(await sheetLabels(), ["Data", "Memo", "Summary"]);
    assert(await openSheet("Summary"));
    assert.equal(await value("Summary", "A1"), "Overview");
    assert.equal(await draft("Summary", "B1"), "=SUM(Data!B2:B3)");
    assert(await openSheet("Memo"));
    assert.equal(await value("Memo", "A1"), "Keep receipts");
    assert(await openSheet("Data"));
    assert.equal(await draft("Data", "C3"), "true");
    assert.equal(await value("Data", "A6"), "007");
    assert.deepEqual(s.faults, []);
    console.log(`Reopened the exported workbook in ${locale} with its sheets, formulas and typed values.`);
  } finally {
    await s.browser.close();
  }
}
