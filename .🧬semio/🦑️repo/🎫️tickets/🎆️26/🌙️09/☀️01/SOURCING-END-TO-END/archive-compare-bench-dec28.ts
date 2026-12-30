import assert from "node:assert/strict";
import { equalDocumentArchives } from "@semio-tech/framework/wire-contracts";

const length = 8 * 1024 * 1024;
const left = new Uint8Array(length + 4).subarray(1, length + 1);
const right = new Uint8Array(length + 6).subarray(3, length + 3);
left.fill(173);
right.fill(173);
const archive = (parent_pack: Uint8Array) => ({ parent_pack, parent_spr: [], members: [] });
const a = archive(left), b = archive(right);
for (let run = 0; run < 7; run++) assert.equal(equalDocumentArchives(a, b), true);
const durations = [];
for (let run = 0; run < 21; run++) {
  const start = performance.now();
  assert.equal(equalDocumentArchives(a, b), true);
  durations.push(performance.now() - start);
}
right[length - 1] = 174;
assert.equal(equalDocumentArchives(a, b), false);
durations.sort((x, y) => x - y);
console.log({ bytesPerArchive: length, comparisons: durations.length, elapsedMedianMs: durations[10], elapsedP95Ms: durations[19] });
