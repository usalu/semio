import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./proof-cases.json";
import componentProducts from "./editor-core-products.json";
import { verifiedCoreReceipts, type CoreReceipt } from "./browser-fingerprint.ts";
import { editorCoreNames } from "./core-receipts.mjs";

test("the browser witness selects exactly one editor component in managed and split products", () => {
  const db = new Database(":memory:");
  const oracle = db.query(`WITH prefixes(base) AS (VALUES ('semio_hub_stdio_pdf_component'), ('semio_hub_stdio_pdf_1_7_editors_component')),
    cores AS (SELECT value AS file, base FROM json_each(?1), prefixes
      WHERE substr(value, 1, length(base) + 5) = base || '.core' AND substr(value, -5) = '.wasm'
      AND length(value) >= length(base) + 10 AND substr(value, length(base) + 6, length(value) - length(base) - 10) NOT GLOB '*[^0-9]*')
    SELECT file FROM cores WHERE (SELECT COUNT(DISTINCT base) FROM cores) = 1 ORDER BY file`);
  for (const row of componentProducts) {
    const independentlySelected = (oracle.all(JSON.stringify(row.files)) as { file: string }[]).map(result => result.file);
    expect(independentlySelected, row.name).toEqual(row.cores);
    expect(editorCoreNames(Object.fromEntries(row.files.map(file => [file, "digest"]))), row.name).toEqual(independentlySelected);
  }
  db.close();
});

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
