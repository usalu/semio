import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const source = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📊️table-model/heading-frame.tsv";
const track = 192;
const rows = readFileSync(source, "utf8").trim().split("\n").slice(1);
for (const row of rows) {
  const [direction, ...columns] = row.split("\t");
  const [left, width, gutter, content, scroll, fixed, index, expected, clipStart, clipEnd, gutterStart] = columns.map(Number);
  const rtl = direction === "rtl";
  const paneWidth = Math.max(0, width - gutter);
  const inner = rtl ? left : left + gutter;
  const fixedWidth = Math.min(paneWidth, fixed * track);
  const side = index < fixed;
  const containerWidth = side ? paneWidth : content - gutter;
  const containerLeft = side ? inner : rtl ? left - scroll : left + gutter - scroll;
  const tracks = Array(index + 1).fill(track);
  const offset = tracks.slice(0, index).reduce((sum, size) => sum + size, 0);
  const physical = rtl ? containerLeft + containerWidth - offset - track : containerLeft + offset;
  const [from, to] = rtl
    ? side ? [inner + paneWidth - fixedWidth, inner + paneWidth] : [inner, inner + paneWidth - fixedWidth]
    : side ? [inner, inner + fixedWidth] : [inner + fixedWidth, inner + paneWidth];
  assert.deepEqual([physical, from, to, rtl ? left + width - gutter : left], [expected, clipStart, clipEnd, gutterStart], row);
}
console.log(rows.length, "independent inline-track cases passed");
