import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-notice-geometry.json", import.meta.url);
const cases = JSON.parse(await readFile(fixture, "utf8"));
const db = new Database(":memory:");
const measure = db.query(`
  with clipped as (
    select (min($w, $ix + $iw) - max(0, $ix) - ($columns - 1) * $gutter) * 1.0 / $columns as width,
           min($h, $iy + $ih) - max(0, $iy) as height
    where $x >= 0 and $y >= 0 and $w > 0 and $h > 0
      and $x + $w <= $pw and $y + $h <= $ph and $columns > 0 and $gutter >= 0
  )
  select width, case when width > 0 then max(0, cast(height / 20.0 as integer)) * $columns else 0 end as lines from clipped
`);
for (const law of cases) {
  const [$x, $y, $w, $h] = law.bounds;
  const [$pw, $ph] = law.page;
  const [$ix, $iy, $iw, $ih] = law.inset;
  const result = measure.get({ $x, $y, $w, $h, $pw, $ph, $ix, $iy, $iw, $ih, $columns: law.columns, $gutter: law.gutter });
  assert.deepEqual(result ?? null, law.width === null ? null : { width: law.width, lines: law.lines });
}
db.close();
console.log(cases.length + " retained notice geometry cases matched SQLite");
