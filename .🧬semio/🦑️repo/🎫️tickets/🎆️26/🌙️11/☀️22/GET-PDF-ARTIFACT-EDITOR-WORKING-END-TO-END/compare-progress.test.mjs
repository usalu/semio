import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { DatabaseSync } from "node:sqlite";
import assert from "node:assert/strict";
import { test } from "node:test";
const cases = JSON.parse(await readFile(new URL("./compare-progress.cases.json", import.meta.url)));
const schema = JSON.parse(await readFile(new URL("./compare-progress.schema.json", import.meta.url)));
const Ajv = createRequire(import.meta.url)("ajv");
const validate = new Ajv({ allErrors: true }).compile(schema);
test("AJV accepts the neutral schema and fixture", () => assert.ok(validate(cases), JSON.stringify(validate.errors)));
test("AJV rejects missing explicit locale and invented locale", () => {
  for (const locale of [undefined, "fr"]) assert.equal(validate({ ...cases, cases: [{ ...cases.cases[0], locale }] }), false);
});
function project(row) {
  const active = row.owner && row.operations.some(op => op.tool === "compare-document" && op.actor === row.owner.actor && op.instance === row.owner.instance);
  return { status: active ? ({ en: "Comparing…", de: "Vergleich läuft…" })[row.locale] : null, report: row.report };
}
for (const row of cases.cases) test(row.name, () => {
  const db = new DatabaseSync(":memory:");
  db.exec("CREATE TABLE ops (tool TEXT, actor TEXT, instance TEXT)");
  const insert = db.prepare("INSERT INTO ops VALUES (?, ?, ?)");
  for (const op of row.operations) insert.run(op.tool, op.actor, op.instance);
  const result = db.prepare("SELECT CASE WHEN EXISTS (SELECT 1 FROM ops WHERE tool = 'compare-document' AND actor = ? AND instance = ?) THEN CASE ? WHEN 'en' THEN 'Comparing…' WHEN 'de' THEN 'Vergleich läuft…' END ELSE NULL END AS status, ? AS report").get(row.owner?.actor ?? null, row.owner?.instance ?? null, row.locale, row.report);
  assert.deepEqual({ ...result }, row.expect);
  assert.deepEqual(project(row), row.expect);
  db.close();
});
