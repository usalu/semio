import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const db = new Database(":memory:");
const query = db.query(`
  WITH bucket AS (
    SELECT sum(value = 's.tender.tendering') AS tender_count,
      min(CASE WHEN value = 's.tender.tendering' THEN key END) AS tender_key,
      sum(value = 's.tender.layout.locale') AS locale_count,
      min(CASE WHEN value = 's.tender.layout.locale' THEN key END) AS locale_key,
      sum(CASE WHEN type = 'text' AND value IN (
        's.tender.tendering','s.tender.layout.locale','s.tender.layout.unpriced',
        's.tender.layout.simplified','s.tender.layout.original'
      ) THEN 0 ELSE 1 END) AS extensions FROM json_each(?1)
  )
  SELECT CASE WHEN tender_count = 1 THEN tender_key END AS embedded,
    CASE WHEN locale_count = 1 THEN locale_key END AS locale, coalesce(extensions > 0, 0) AS extensions FROM bucket
`);
const cases = JSON.parse(readFileSync("✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-fields.json","utf8"));
for (const [name, ids, embedded, locale, extensions] of cases) {
  assert.deepEqual(query.get(JSON.stringify(ids)), { embedded, locale, extensions: Number(extensions) }, name);
}
console.log(`${cases.length} field indexes matched SQLite on the shared fixtures`);
db.close();
