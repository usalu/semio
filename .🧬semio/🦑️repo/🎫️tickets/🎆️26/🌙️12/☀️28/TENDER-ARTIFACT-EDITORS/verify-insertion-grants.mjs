import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { TextDecoder, TextEncoder } from "node:util";

const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-insertion-grants.tsv", import.meta.url);
const decoder = new TextDecoder("utf-8", { fatal: true });
const encoder = new TextEncoder();
const cases = (await readFile(fixture, "utf8")).trimEnd().split("\n").slice(1);
for (const line of cases) {
  const [next, grant, firstCopy, inspections] = line.split("\t");
  const source = encoder.encode(next);
  let stop = Math.min(Number(grant), source.length);
  let visited = 0;
  while (stop) {
    visited += 1;
    try {
      decoder.decode(source.subarray(0, stop));
      break;
    } catch (error) {
      if (!(error instanceof TypeError)) throw error;
      stop -= 1;
    }
  }
  assert.equal(stop, Number(firstCopy));
  assert.equal(visited, Number(inspections));
  assert.equal(decoder.decode(source.subarray(0, stop)) + decoder.decode(source.subarray(stop)), next);
}
console.log(cases.length + " exact UTF-8 insertion grant cases passed the independent decoder");
