import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./editor-scenario-report.json" with { type: "json" };
import { editorDraftRecoverySteps, verifyEditorScenarios } from "./editor-scenario-report.ts";

test("the full-editor gate requires exact passing reports", () => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`
      with wanted as (select value step from json_each(?1)),
           actual as (select json_extract(value, '$[0]') step, json_extract(value, '$[1]') state from json_each(?2))
      select ?3 = 'candidate' and ?4 = 0
         and (select count(*) from actual) = (select count(*) from wanted)
         and not exists (select step from wanted except select step from actual where state = 'passed') accepted
    `);
    for (const row of cases) {
      const { accepted } = oracle.get(JSON.stringify(row.steps), JSON.stringify(row.rows), row.target, Number(row.gpu)) as { accepted: number };
      expect(Boolean(accepted)).toBe(row.accepted);
      const results = row.rows.map(([step, state]) => ({ step, state, detail: row.name }));
      const verify = () => verifyEditorScenarios({ target: row.target, gpu: row.gpu, results }, "candidate", false, row.steps);
      if (row.accepted) expect(verify, row.name).not.toThrow();
      else expect(verify, row.name).toThrow();
    }
  } finally { db.close(); }
});

test("mounted editor acceptance requests both authored draft recovery scenarios", () => {
  const expected = cases.find(row => row.name === "both draft recovery scenarios passed");
  expect(expected).toBeDefined();
  expect(editorDraftRecoverySteps).toEqual(expected!.steps);
});
