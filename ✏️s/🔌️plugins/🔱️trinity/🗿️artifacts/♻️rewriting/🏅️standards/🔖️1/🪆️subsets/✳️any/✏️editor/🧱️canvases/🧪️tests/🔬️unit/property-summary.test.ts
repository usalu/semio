import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🧫️.json";
import schema from "./📐️.json";

test("property summary fixture matches its schema and SQLite oracle", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  const query = db.query(`WITH endpoints AS (
    SELECT ep.key, COALESCE((
      SELECT NULLIF(json_extract(node.value, '$.label'), '')
      FROM json_each(?3) node
      WHERE json_extract(node.value, '$.target') = 'node' AND json_extract(node.value, '$.id') = ep.value
      LIMIT 1
    ), ep.value) AS label
    FROM json_each(?1, '$.endpoints') ep
  ), edge_label AS (
    SELECT group_concat(part, ' → ' ORDER BY key) AS label
    FROM (SELECT key, substr(label, 1, 28) || CASE WHEN length(label) > 28 THEN '…' ELSE '' END AS part FROM endpoints)
  )
  SELECT
    CASE WHEN json_extract(?1, '$.target') = 'node' THEN CASE WHEN ?2 = 'en' THEN 'Node ' ELSE 'Knoten ' END
      ELSE CASE WHEN ?2 = 'en' THEN 'Edge ' ELSE 'Kante ' END END ||
    COALESCE(NULLIF(json_extract(?1, '$.label'), ''), (SELECT label FROM edge_label), json_extract(?1, '$.id')) ||
    CASE WHEN ?2 = 'en' THEN ' · property ' ELSE ' · Eigenschaft ' END || json_extract(?1, '$.property') ||
    CASE WHEN json_type(?1, '$.value') IS NULL THEN CASE WHEN ?2 = 'en' THEN ': removed' ELSE ': entfernt' END
      WHEN json_type(?1, '$.value') = 'text' THEN ' = "' || json_extract(?1, '$.value') || '"'
      WHEN json_type(?1, '$.value') = 'array' THEN CASE WHEN ?2 = 'en' THEN ' = array (' ELSE ' = Liste (' END || json_array_length(?1, '$.value') || CASE WHEN json_array_length(?1, '$.value') = 1 THEN CASE WHEN ?2 = 'en' THEN ' item)' ELSE ' Eintrag)' END ELSE CASE WHEN ?2 = 'en' THEN ' items)' ELSE ' Einträge)' END END
      WHEN json_type(?1, '$.value') = 'object' THEN CASE WHEN ?2 = 'en' THEN ' = object (' ELSE ' = Objekt (' END || (SELECT count(*) FROM json_each(?1, '$.value')) || CASE WHEN (SELECT count(*) FROM json_each(?1, '$.value')) = 1 THEN CASE WHEN ?2 = 'en' THEN ' entry)' ELSE ' Eintrag)' END ELSE CASE WHEN ?2 = 'en' THEN ' entries)' ELSE ' Einträge)' END END
      ELSE ' = ' || (?1 -> '$.value') END AS result`);
  for (const row of cases) for (const locale of ["en", "de"] as const) {
    expect((query.get(JSON.stringify(row), locale, JSON.stringify(cases)) as { result: string }).result).toBe(row[locale]);
  }
  db.close();
});
