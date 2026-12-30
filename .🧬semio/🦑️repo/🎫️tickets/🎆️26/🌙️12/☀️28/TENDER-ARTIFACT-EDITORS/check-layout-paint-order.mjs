import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-bindings.json", import.meta.url);
const cases = JSON.parse(readFileSync(fixture, "utf8"));
const db = new DatabaseSync(":memory:");
const agrees = db.prepare(`
  WITH layers AS (
    SELECT value ->> '$[0]' AS id, value ->> '$[1]' AS visible, value -> '$[2]' AS members
    FROM json_each(?)
  ), frames AS (
    SELECT key AS paint, value ->> '$[0]' AS id, value ->> '$[1]' AS layer, value ->> '$[2]' AS visible
    FROM json_each(?)
  )
  SELECT count(*) = count(DISTINCT id)
    AND NOT EXISTS (
      SELECT 1 FROM frames
      WHERE visible <> 1 OR NOT EXISTS (SELECT 1 FROM layers WHERE id = frames.layer AND visible = 1)
    )
    AND NOT EXISTS (
      SELECT 1 FROM layers
      WHERE members <> (
        SELECT json_group_array(id ORDER BY paint) FROM frames WHERE layer = layers.id
      )
    ) AS valid
  FROM layers
`);
for (const [name, accepted, layers, frames] of cases) {
  assert.equal(agrees.get(JSON.stringify(layers), JSON.stringify(frames)).valid, +accepted, name);
}

console.log(`${cases.length} Layout layer projections match SQLite`);

const admission = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-admission.json", import.meta.url);
const admissions = JSON.parse(readFileSync(admission, "utf8"));
const matchDocument = db.prepare(`
  WITH input(doc) AS (VALUES(json(?))),
  pages AS (
    SELECT value AS page, value ->> '$.id' AS id, value ->> '$.spreadId' AS spread
    FROM input, json_each(doc, '$.pages')
  ), spreads AS (
    SELECT value AS subject, value ->> '$.id' AS id FROM input, json_each(doc, '$.spreads')
  ), listing AS (
    SELECT spreads.id AS spread, entry.value AS page FROM spreads, json_each(spreads.subject, '$.pageIds') AS entry
  )
  SELECT NOT EXISTS (
    SELECT 1 FROM pages
    WHERE (SELECT COUNT(*) FROM listing WHERE listing.page = pages.id AND listing.spread = pages.spread) <> 1
       OR (SELECT COUNT(*) FROM listing WHERE listing.page = pages.id) <> 1
       OR (page -> '$.layerIds') <> (SELECT json_group_array(value ->> '$.id' ORDER BY key) FROM json_each(page, '$.layers'))
       OR EXISTS (
         SELECT 1 FROM json_each(page, '$.frames')
         WHERE coalesce(json_type(value, '$.visible'), 'null') NOT IN ('null', 'true')
       )
  ) AND NOT EXISTS (
    SELECT 1 FROM listing WHERE NOT EXISTS (SELECT 1 FROM pages WHERE pages.id = listing.page)
  ) AS valid
`);
const base = {
  pages: [{ id: "page-1", spreadId: "spread-1", layerIds: ["layer-1"], layers: [{ id: "layer-1" }], frames: [{ visible: true }] }],
  spreads: [{ id: "spread-1", pageIds: ["page-1"] }],
};
for (const [name, accepted, pointer, ...replacement] of admissions) {
  const document = structuredClone(base);
  const fields = pointer.slice(1).split("/");
  const key = fields.pop();
  const parent = fields.reduce((value, field) => value[field], document);
  if (replacement.length) parent[key] = replacement[0];
  else delete parent[key];
  assert.equal(matchDocument.get(JSON.stringify(document)).valid, +accepted, name);
}
console.log(`${admissions.length} Layout admission checks match SQLite`);
db.close();
