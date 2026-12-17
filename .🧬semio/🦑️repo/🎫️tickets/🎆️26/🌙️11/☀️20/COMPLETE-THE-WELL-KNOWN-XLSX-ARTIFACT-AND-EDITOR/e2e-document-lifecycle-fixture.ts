import assert from "node:assert/strict";
import cases from "./e2e-document-lifecycle-cases.json";
import {catalogAdmission, catalogDocument, fileTransferObservation, reopenedWindows, retainedCatalogDocument} from "./e2e-document-lifecycle.ts";

for (const item of cases.catalog) assert.deepEqual(catalogAdmission(item.before, item.after, cases.name), item.expected);
for (const item of cases.retention) assert.deepEqual(retainedCatalogDocument(item.rows, item.document), item.expected);
for (const item of cases.closed) assert.deepEqual(catalogDocument(item.rows, item.document), item.expected);
for (const item of cases.transfer) {
  assert.ok(item.transfer === "open" || item.transfer === "save");
  assert.equal(fileTransferObservation(item.events, item.transfer, "documentName" in item ? item.documentName : cases.name), item.expected);
}
for (const item of cases.reopen) assert.deepEqual(reopenedWindows(item.before, item.after, item.events, "documentName" in item ? item.documentName : cases.name), item.expected);
console.log("Passed " + [cases.catalog, cases.retention, cases.closed, cases.transfer, cases.reopen].reduce((count, group) => count + group.length, 0) + " document lifecycle cases");
