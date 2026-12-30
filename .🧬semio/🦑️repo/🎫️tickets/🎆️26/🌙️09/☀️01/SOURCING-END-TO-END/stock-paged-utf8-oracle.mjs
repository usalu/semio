import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { csvParseRows } from "d3-dsv";
const input = JSON.parse(readFileSync(new URL("./stock-paged-utf8-input.json", import.meta.url), "utf8"));
function decode(chunks) { const decoder = new TextDecoder("utf-8", { fatal: true }); return chunks.map((part) => decoder.decode(Uint8Array.from(part), { stream: true })).join("") + decoder.decode(); }
assert.deepEqual(csvParseRows(decode(input.valid.chunks)), input.valid.rows);
assert.throws(() => decode(input.invalid), TypeError);
assert.throws(() => decode(input.truncated), TypeError);
for (const row of input.admission) { const result = !row.current || row.bytes > row.maximum ? "refuse" : row.funded ? "admit" : "wait"; assert.equal(result, row.expected, row.name); }
console.log("d3-dsv and streaming TextDecoder: split, malformed and truncated cases passed");
