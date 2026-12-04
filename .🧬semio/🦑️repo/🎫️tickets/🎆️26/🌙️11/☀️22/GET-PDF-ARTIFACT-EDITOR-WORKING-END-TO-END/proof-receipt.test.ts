import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./proof-cases.json";
import { verifiedCoreReceipts, type CoreReceipt } from "./browser-fingerprint.ts";

test("verified core receipts require every successfully delivered expected digest", () => {
  for (const row of fixture.cases) expect(verifiedCoreReceipts(fixture.expected, Object.keys(fixture.expected), row.served as Record<string, CoreReceipt[]>), row.name).toBe(row.accepted);
});

test("neutral receipt cases agree with the SQLite delivery oracle", () => {
  const db = new Database(":memory:");
  const oracle = db.query(`SELECT EXISTS (SELECT 1 FROM json_each(?1))
    AND NOT EXISTS (SELECT 1 FROM json_each(?2) s WHERE NOT EXISTS (SELECT 1 FROM json_each(?1) e WHERE e.key = s.key))
    AND NOT EXISTS (SELECT 1 FROM json_each(?1) e WHERE
      NOT EXISTS (SELECT 1 FROM json_each(?2) s, json_each(s.value) r WHERE s.key = e.key AND (json_extract(r.value, '$.status') = 200 OR json_extract(r.value, '$.browserStatus') = 200))
      OR EXISTS (SELECT 1 FROM json_each(?2) s, json_each(s.value) r WHERE s.key = e.key AND (json_extract(r.value, '$.status') = 200 OR json_extract(r.value, '$.browserStatus') = 200) AND (json_extract(r.value, '$.status') IS NOT 200 OR json_extract(r.value, '$.browserStatus') IS NOT 200 OR json_type(r.value, '$.fulfilled') IS NOT 'true' OR COALESCE(json_extract(r.value, '$.error'), '') <> '' OR json_extract(r.value, '$.hash') IS NOT e.value))) AS accepted`);
  for (const row of fixture.cases) {
    const result = oracle.get(JSON.stringify(fixture.expected), JSON.stringify(row.served)) as { accepted: number };
    expect(Boolean(result.accepted), row.name).toBe(row.accepted);
    expect(verifiedCoreReceipts(fixture.expected, Object.keys(fixture.expected), row.served as Record<string, CoreReceipt[]>), row.name).toBe(Boolean(result.accepted));
  }
  db.close();
});
