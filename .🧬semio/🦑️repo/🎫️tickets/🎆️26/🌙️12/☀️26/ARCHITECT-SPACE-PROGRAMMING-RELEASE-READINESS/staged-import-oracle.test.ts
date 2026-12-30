import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { csvParseRows } from "d3-dsv";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🧪️tests/🧫️fixtures/staged-import.json" with { type: "json" };
import { largeChecksCsv } from "./large-checks-fixture.ts";

import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🧪️tests/🧫️fixtures/staged-import.schema.json" with { type: "json" };

test("SQLite independently checks declared file bounds and route", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const check = db.query<{ admitted: number }, [string, string, number]>(`
    SELECT coalesce(json_extract(?1,'$.action') = 'importProgram' AND json_extract(?1,'$.readAs') = 'dataUrl'
      AND json_extract(?1,'$.effectMax') > 0 AND json_extract(?1,'$.bytes') <= json_extract(?1,'$.effectMax')
      AND json_extract(?1,'$.bytes') <= ?3 AND EXISTS (SELECT 1 FROM json_each(?2) WHERE lower(json_extract(?1,'$.name')) LIKE '%' || value), 0) AS admitted
  `);
  for (const row of fixture.cases) expect(Boolean(check.get(JSON.stringify(row), JSON.stringify(fixture.accept), fixture.maximumBytes)?.admitted), row.id).toBe(row.expected);
  const csv = largeChecksCsv();
  expect(csvParseRows(csv).length).toBe(2001);
  expect(Buffer.byteLength(csv)).toBe(150016);
  expect(Buffer.byteLength("data:text/csv;base64," + Buffer.from(csv).toString("base64"))).toBe(200045);
});
