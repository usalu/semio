import assert from "node:assert/strict";
import Decimal from "decimal.js";
import { readFile } from "node:fs/promises";

const path = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🧪️tests/table-reveal-cases.tsv";
const lines = (await readFile(path, "utf8")).trim().split("\n").filter(line => !line.startsWith("#"));
for (const line of lines) {
  const [top, size, viewport, offset, maximum, expected] = line.split("\t").map(value => new Decimal(value));
  const delta = top.lt(0) ? top : top.plus(size).gt(viewport) ? top.plus(size).minus(viewport) : new Decimal(0);
  assert.ok(Decimal.max(0, Decimal.min(maximum, offset.plus(delta))).eq(expected), line);
}
console.log(`Checked ${lines.length} reveal cases with decimal.js`);
