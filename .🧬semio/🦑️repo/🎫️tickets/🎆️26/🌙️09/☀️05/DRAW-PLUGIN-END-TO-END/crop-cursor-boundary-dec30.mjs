import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
const cases = JSON.parse(await readFile(new URL("./crop-cursor-boundary-dec30.json", import.meta.url), "utf8"));
for (const { degrees, reflection, cursor } of cases) {
  const t = degrees * Math.PI / 180;
  const x = -reflection * Math.cos(t) + Math.sin(t);
  const y = -reflection * Math.sin(t) - Math.cos(t);
  const ax = Math.abs(x), ay = Math.abs(y), boundary = Math.SQRT2 - 1;
  const actual = ay < ax * boundary ? "ew-resize" : ax < ay * boundary ? "ns-resize" : x * y > 0 ? "nwse-resize" : "nesw-resize";
  assert.equal(actual, cursor);
}
console.log(`${cases.length} independent vector-boundary cases passed`);
