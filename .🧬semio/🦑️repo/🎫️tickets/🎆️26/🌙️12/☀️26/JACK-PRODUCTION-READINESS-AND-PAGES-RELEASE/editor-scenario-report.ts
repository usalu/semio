import { strict as assert } from "node:assert";

export const editorDraftRecoverySteps = ["type.unsaved-offer", "type.unsaved-replay-crash"] as const;

type Scenario = { step: string; state: string; detail: string };
type Report = { target: string; gpu: boolean; results: Scenario[] };

/** 🧾️ Requires one passing result for every requested scenario on the expected browser route. */
export function verifyEditorScenarios(report: Report, site: string, gpu: boolean, steps: readonly string[]): void {
  assert.equal(report.target, site, "Editor scenario report is for a different site root");
  assert.equal(report.gpu, gpu, "Editor scenario report used a different GPU route");
  const actual = report.results.map(row => row.step).sort();
  assert.deepEqual(actual, [...steps].sort(), "Editor scenario report is missing, duplicates, or adds scenarios");
  const failures = report.results.filter(row => row.state !== "passed");
  assert.equal(failures.length, 0, failures.map(row => `${row.step}: ${row.state} (${row.detail})`).join("\n"));
}
