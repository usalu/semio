import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { numeric } from "./browser-projection-cases.json";
import { publishedNumberAt } from "./browser-projection.mjs";

const { owner, field, cases } = numeric;

test("reads only a unique visible numeric field from the published owner", () => {
  const database = new Database(":memory:");
  try {
    const query = database.query(`
      WITH surfaces AS (
        SELECT value FROM json_each($windows) WHERE json_extract(value, '$.windowId') = $owner
      ), controls AS (
        SELECT node.value FROM surfaces, json_each(surfaces.value, '$.nodes') AS node
        WHERE json_extract(node.value, '$.key') = $field AND json_type(node.value, '$.hidden') IS NOT 'true'
      )
      SELECT CASE WHEN (SELECT count(*) FROM surfaces) = 1 AND count(*) = 1
        AND json_type(value, '$.valueNow') IN ('integer', 'real')
        THEN json_extract(value, '$.valueNow') END AS number FROM controls
    `);
    for (const { name, windows, expected } of cases) {
      expect(query.get({ $windows: JSON.stringify(windows), $owner: owner, $field: field }), name).toEqual({ number: expected });
      expect(publishedNumberAt({ windows }, owner, field), name).toBe(expected);
    }
  } finally {
    database.close();
  }
});
