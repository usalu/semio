import { unzipSync, strFromU8 } from "fflate";
import { SaxesParser } from "saxes";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures";
const expected: Record<string, number[]> = { pie: [1, 1, 2], doughnut: [1, 2, 1], area: [-3, 2, 6, -1], scatter: [-10, 2, 100, 9, -3, 3] };
for (const [name, values] of Object.entries(expected)) {
  const zip = unzipSync(readFileSync(`${root}/${name}-chart.xlsx`));
  assert(zip["[Content_Types].xml"] && zip["xl/_rels/workbook.xml.rels"] && zip["xl/drawings/_rels/drawing1.xml.rels"]);
  for (const [path, data] of Object.entries(zip)) {
    if (!path.endsWith(".xml") && !path.endsWith(".rels")) continue;
    new SaxesParser({ xmlns: true }).write(strFromU8(data)).close();
  }
  const chart = strFromU8(zip["xl/charts/chart1.xml"]);
  assert(chart.includes(`<${name}Chart>`));
  assert.deepEqual([...chart.matchAll(/<pt idx="\d+"><v>(-?\d+)<\/v><\/pt>/g)].map((match) => Number(match[1])), values);
  assert(strFromU8(zip["xl/drawings/drawing1.xml"]).includes("<row>2</row>"));
}
console.log("fflate and Saxes chart workbook checks passed");
