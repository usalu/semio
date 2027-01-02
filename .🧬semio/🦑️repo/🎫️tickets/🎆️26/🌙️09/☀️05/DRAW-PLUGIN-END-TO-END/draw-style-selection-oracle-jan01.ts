import assert from "node:assert/strict";
import { Database } from "bun:sqlite";

const root = process.cwd() + "/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️style-transfer";
const { styleChanges, styleOf } = await import(root + "/🟦️.ts");
const fixture = await Bun.file(root + "/🧪️tests/🧫️fixtures/🔣️.json").json();
using db = new Database(":memory:");
const compare = db.query(`
  with recursive tree(path, node, locked) as (
    select printf('%010d', key), value, value ->> '$.locked' from json_each(?1)
    union all
    select tree.path || '.' || printf('%010d', child.key), child.value,
           tree.locked or child.value ->> '$.locked'
      from tree, json_each(tree.node, '$.children') as child
  )
  select node ->> '$.id' as id, locked,
    json_extract(node, '$.fill') is not json_extract(?3, '$.fill') as fill,
    json_extract(node, '$.stroke') is not json_extract(?3, '$.stroke') as stroke,
    ?4 and node ->> '$.opacity' is not ?3 ->> '$.opacity' as opacity,
    ?4 and node ->> '$.blendMode' is not ?3 ->> '$.blendMode' as blendMode
  from tree where node ->> '$.id' in (select value from json_each(?2))
  order by path
`);

for (const row of fixture.cases) {
  const source = fixture.layers.find((layer: { id: string }) => layer.id === row.from);
  const rows = compare.all(JSON.stringify(fixture.layers), JSON.stringify(row.selection), JSON.stringify(source), Number(row.parts === "all")) as Record<string, string | number>[];
  const eligible = rows.filter(result => !result.locked);
  if (rows.length && !eligible.length) {
    assert.equal(row.changes, null, row.name);
    assert.throws(() => styleChanges(fixture.layers, row.selection, styleOf(source, row.parts)), /locked/u);
  } else {
    const changes = eligible.flatMap(result => ["fill", "stroke", "opacity", "blendMode"].filter(member => result[member]).map(member => `${member}:${result.id}`));
    assert.deepEqual(changes, row.changes, row.name);
    assert.deepEqual(styleChanges(fixture.layers, row.selection, styleOf(source, row.parts)), changes, row.name);
  }
  console.log(row.name);
}
