/** 🧪️ The selected manifest declarations agree with an independent SQLite set comparison. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { requireNormsRefreshDeclaredInputsV1 } from "./🟦️.ts";
import cases from "./🧫️.json";
import schema from "./🧬️schema.json";

test("selected inputs exactly name the authored manifests", () => {
  expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
  using db = new Database(":memory:");
  const oracle = db.query(`WITH expected(value) AS (SELECT value FROM json_each(?3) UNION ALL SELECT '{workspaceRoot}/'||value FROM json_each(?1)), actual(value) AS (SELECT value FROM json_each(?2)) SELECT json_array_length(?1)>0 AND (SELECT count(*) FROM expected)=(SELECT count(DISTINCT value) FROM expected) AND (SELECT count(*) FROM actual)=(SELECT count(DISTINCT value) FROM actual) AND NOT EXISTS(SELECT value FROM expected EXCEPT SELECT value FROM actual) AND NOT EXISTS(SELECT value FROM actual EXCEPT SELECT value FROM expected) AS ok`);
  const fixed = ["sharedGlobals", "{projectRoot}/📋️project.json", "{projectRoot}/📇️catalog/🔣️.json", "{projectRoot}/📇️catalog/🟦️.ts", "{projectRoot}/📇️catalog/📸️source/🟦️.ts", "{projectRoot}/📇️catalog/🔧️producer/📋️plan.ts", "{projectRoot}/📇️catalog/✍️refresh/📜️script.ts", "{projectRoot}/📇️catalog/✍️refresh/🟦️.ts", "{projectRoot}/📇️catalog/✍️refresh/📋️plan.ts", "{projectRoot}/📇️catalog/✍️refresh/🧬️schema/🔣️.json", "{projectRoot}/📇️catalog/✍️refresh/🔏️inputs/🟦️.ts"];
  for (const row of cases.cases) {
    const inputs = row.inputs.flatMap(input => input === "<fixed>" ? fixed : [input]);
    const expected = Boolean((oracle.get(JSON.stringify(row.manifests), JSON.stringify(inputs), JSON.stringify(fixed)) as { ok: number }).ok);
    expect(expected, row.name).toBe(row.accepted);
    const target = { cache: false, inputs, metadata: { semio: { sourceInputObservation: "freshness" } } };
    if (row.accepted) expect(() => requireNormsRefreshDeclaredInputsV1(target, row.manifests)).not.toThrow();
    else expect(() => requireNormsRefreshDeclaredInputsV1(target, row.manifests)).toThrow();
  }
  const baseline = cases.cases[0]!.inputs.flatMap(input => input === "<fixed>" ? fixed : [input]);
  expect(() => requireNormsRefreshDeclaredInputsV1({ cache: true, inputs: baseline, metadata: { semio: { sourceInputObservation: "freshness" } } }, cases.cases[0]!.manifests)).toThrow();
  expect(() => requireNormsRefreshDeclaredInputsV1({ cache: false, inputs: baseline, metadata: { semio: {} } }, cases.cases[0]!.manifests)).toThrow();
});
