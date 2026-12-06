/** 🧾️ Reopens the persisted long XLSX edit in a fresh browser and verifies its natural-file save. */
import assert from "node:assert/strict";
import { join } from "node:path";
import { session } from "./e2e-harness.ts";
import { oracle, workbook } from "./e2e-workbook.ts";

const [serve, documentId] = process.argv.slice(2);
assert(serve && documentId, "Provide the S host URL and the persisted XLSX document ID.");
const out = join(import.meta.dir, "🗑️generated", "retained-workbook");
const run = await session("en", serve, out);
try {
  await run.boot();
  const noticesBefore = (await run.notices()).length;
  const catalogEntry = run.page.locator(`[data-semio-local-document-id=${JSON.stringify(documentId)}]`).first();
  await catalogEntry.click({ timeout: 60_000 });
  assert(await run.waitFor(300_000, async () => (await run.notices()).slice(noticesBefore).some(note => note.startsWith("shell.documentTransfer.file-opened|"))), "The retained workbook did not reopen.");
  const { openSheet, value } = workbook(run);
  assert(await openSheet("Data") && await run.waitFor(40_000, async () => await value("Data", "B3") === "400"), "The reopened workbook lost its edited amount.");
  const saved = await run.download(() => run.clickAction("saveArtifactFile"), join(out, "retained.xlsx"), 330_000);
  if (!saved.ok) throw new Error(JSON.stringify({ notices: saved.notes, stalls: saved.stalls, faults: run.faults }));
  const output = oracle(saved.path);
  assert.deepEqual(output.sheetNames, ["Data", "Memo", "Summary"]);
  assert.equal(Number(output.recalculated["DATA!B4"]), 1600.5);
  assert.equal(Number(output.recalculated["SUMMARY!B1"]), 1600.5);
  assert.equal(output.sheets.Memo?.cells.A1?.value, "Keep receipts");
  console.log("The retained workbook reopened, downloaded and recalculated with all three sheets intact.");
} catch (error) {
  console.error(JSON.stringify({ notices: await run.notices().catch(() => []), faults: run.faults }));
  await run.shot("failure");
  throw error;
} finally {
  await run.browser.close();
}
