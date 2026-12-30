import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/", import.meta.url);
const { layoutWidth } = await import(new URL("formats/pages.ts", tender));
const cases = JSON.parse(await readFile(new URL("🧪️tests/native-layout-line-boundaries.json", tender), "utf8"));
const db = new Database(":memory:");
db.exec("create table glyph(position integer primary key, character text, width real) strict");
const insert = db.query("insert into glyph values (?, ?, ?)");
const boundary = db.query(`
  with cumulative as (
    select position, sum(width) over (order by position) as advance from glyph
  ), overflow as (
    select min(position) as position from cumulative where position > 0 and advance > $width
  )
  select coalesce((select max(g.position) from glyph g, overflow o
                   where g.character = ' ' and g.position > 0 and g.position < o.position),
                  (select position from overflow)) as position
`);
for (const { text, width, tail } of cases) {
  const glyphs = Array.from(text);
  db.exec("delete from glyph");
  db.transaction(() => glyphs.forEach((glyph, i) => insert.run(i, glyph, layoutWidth(glyph))))();
  const { position } = boundary.get({ $width: width });
  const result = position === null ? "" : glyphs.slice(position).join("").replace(/^ +/u, "");
  assert.equal(result, tail);
}
db.close();
console.log(cases.length + " Layout line boundaries matched the SQLite window oracle");
