import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { parseRange } from "./range.mjs";
const parse = createRequire(process.cwd() + "/package.json")("range-parser");
const vectors = JSON.parse(await readFile(new URL("./range-vectors.json", import.meta.url)));
for (const { header, length } of vectors) {
  const actual = parseRange(header, length), oracle = parse(length, header);
  if (header === "bytes=-99") { assert.equal(oracle, -1); assert.deepEqual(actual, { start: 0, end: 9 }); continue; }
  if (actual.unsatisfiable) assert.equal(oracle, -1, header);
  else assert.deepEqual({ start: oracle[0].start, end: oracle[0].end }, actual, header);
}
console.log("PASS: byte range vectors agree with range-parser except the overlong suffix clamped by the gate");
