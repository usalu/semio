import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import chunk from "lodash/chunk.js";

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
const pages = chunk(Array.from(new TextEncoder().encode(law.contents)), law.pageItems);
const decoder = new TextDecoder();
for (const { offset, suffix } of law.cases) {
  const page = pages[Math.floor(offset / law.pageItems)];
  const tail = page?.slice(offset % law.pageItems);
  assert.equal(tail?.length ? decoder.decode(Uint8Array.from(tail)) : null, suffix);
}
console.log(law.cases.length + " original page spans matched Lodash and the Web encoding codec");
