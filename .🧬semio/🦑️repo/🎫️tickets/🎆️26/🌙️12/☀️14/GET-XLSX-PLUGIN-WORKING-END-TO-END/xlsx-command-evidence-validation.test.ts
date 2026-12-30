import assert from "node:assert/strict";
import { validateEvidence } from "./xlsx-command-evidence-validation.ts";
const ids = ["toggle-bold", "sort-ascending", "insert-chart", "add-worksheet"];
const rows = ids.map(id => ({ id, faults: [] })) as any[];
rows.push({ id: "save", checks: 4, savedFailed: [], savedPassed: ids, faults: [] });
assert.deepEqual(validateEvidence(rows, ids), []);
for (const patch of [
  (r: any[]) => r.pop(),
  (r: any[]) => { r[0].error = "failed"; },
  (r: any[]) => { r[0].wrong = "wrong"; },
  (r: any[]) => { r[0].check = "FAILED"; },
  (r: any[]) => { r[0].selectFailed = "failed"; },
  (r: any[]) => { r[0].faults = ["fault"]; },
  (r: any[]) => { r[4].savedFailed = ["bad"]; },
  (r: any[]) => { r[4].checks = 3; },
  (r: any[]) => { r[4].savedPassed = ids.slice(1); },
  (r: any[]) => { r.push({ id: "session", error: "failed" }); },
  (r: any[]) => { r.push({ id: ids[0], faults: [] }); }
]) {
  const copy = structuredClone(rows);
  patch(copy);
  assert.notDeepEqual(validateEvidence(copy, ids), []);
}
console.log("command evidence validation fixtures passed");
