import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import rows from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🧪️tests/launcher.json";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🧪️tests/launcher.schema.json";

test("SQLite independently checks preflight launcher vectors", () => {
  expect(new Ajv2020().validate(schema, rows)).toBe(true);
  const db = new Database(":memory:");
  const query = db.query(`WITH tokens AS (SELECT CAST(key AS INTEGER) AS n, value AS word FROM json_each(?1)),
    op AS (SELECT CASE WHEN json_extract(?1,'$[0]')='build' THEN 1 ELSE 0 END AS n)
    SELECT CASE WHEN (SELECT word FROM tokens WHERE n=(SELECT n FROM op)) IS NOT 'preflight' THEN NULL
      WHEN EXISTS (SELECT 1 FROM tokens WHERE n > (SELECT n FROM op) AND n=(SELECT max(n) FROM tokens)
        AND word IN ('--language','--workers','--graph-policy','--tool')) THEN NULL
      WHEN EXISTS (SELECT 1 FROM tokens t WHERE t.n > (SELECT n FROM op)
        AND (t.word='' OR substr(t.word,1,1)='-')
        AND COALESCE((SELECT p.word FROM tokens p WHERE p.n=t.n-1),'') NOT IN ('--language','--workers','--graph-policy','--tool')
        AND t.word NOT IN ('--language','--workers','--graph-policy','--tool')
        AND NOT (t.word LIKE '--language=%' OR t.word LIKE '--workers=%' OR t.word LIKE '--graph-policy=%' OR t.word LIKE '--tool=%')) THEN 1
      ELSE 0 END AS rejected`);
  for (const row of rows) {
    const result = (query.get(JSON.stringify(row.args)) as { rejected: number | null }).rejected;
    expect(result === null ? null : Boolean(result)).toBe(row.rejected);
  }
  db.close();
});
