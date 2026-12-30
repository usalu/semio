import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/", import.meta.url);
const { layoutWidth } = await import(new URL("formats/pages.ts", tender));
const cases = JSON.parse(await readFile(new URL("🧪️tests/native-layout-notice-flow.json", tender), "utf8"));
const db = new Database(":memory:");
db.exec("create table glyph(position integer primary key, character text, width real) strict");
const add = db.query("insert into glyph values (?, ?, ?)");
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
for (const law of cases) {
  const paragraphs = law.text.split(/\r\n|\r|\n/u);
  if (law.plainLines !== undefined) assert.equal(paragraphs.length, law.plainLines);
  let current = paragraphs.shift();
  for (const width of law.widths) {
    if (current === undefined) break;
    const glyphs = Array.from(current);
    if (glyphs.length && layoutWidth(glyphs[0]) > width) break;
    db.exec("delete from glyph");
    db.transaction(() => glyphs.forEach((glyph, i) => add.run(i, glyph, layoutWidth(glyph))))();
    const { position } = boundary.get({ $width: width });
    const tail = position === null ? "" : glyphs.slice(position).join("").replace(/^ +/u, "");
    current = tail || paragraphs.shift();
  }
  assert.equal(current === undefined, law.fits, JSON.stringify(law));
}
db.close();
console.log(cases.length + " retained notice-flow cases matched independent paragraph and SQLite line splitting");
