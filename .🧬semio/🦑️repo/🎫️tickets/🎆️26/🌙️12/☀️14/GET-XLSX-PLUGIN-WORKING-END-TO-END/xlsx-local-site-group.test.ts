/** 📦 Checks selected local-site browser artifact ownership against the neutral catalog roster. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { selectLocalSiteBrowserRowsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import cases from "./xlsx-local-site-group.json";

const sqlite = new Database(":memory:");
const query = sqlite.query(`
  WITH catalog AS (SELECT value AS id FROM json_each($catalog)),
       selected AS (SELECT key AS ordinal, value AS id FROM json_each($selected))
  SELECT id FROM selected
  WHERE EXISTS (SELECT 1 FROM selected)
    AND (SELECT count(*) FROM catalog) = (SELECT count(DISTINCT id) FROM catalog)
    AND (SELECT count(*) FROM selected) = (SELECT count(DISTINCT id) FROM selected)
    AND NOT EXISTS (SELECT id FROM selected EXCEPT SELECT id FROM catalog)
  ORDER BY ordinal
`);
try {
  for (const row of cases) {
    const oracle = query.all({ $catalog: JSON.stringify(row.catalog), $selected: JSON.stringify(row.selected) }) as { id: string }[];
    assert.deepEqual(oracle.length ? oracle.map(item => item.id) : null, row.expected);
    const members = row.catalog.map(pluginId => ({ pluginId }));
    const select = () => selectLocalSiteBrowserRowsV1(members, row.selected).map(member => member.pluginId);
    if (row.expected === null) assert.throws(select);
    else assert.deepEqual(select(), row.expected);
  }
  console.log("The local-site group admits only the selected unique catalog owners");
} finally {
  sqlite.close();
}
