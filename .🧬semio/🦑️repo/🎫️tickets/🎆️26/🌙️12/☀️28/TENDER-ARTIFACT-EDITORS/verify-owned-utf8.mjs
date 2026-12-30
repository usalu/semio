import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { TextDecoder } from "node:util";

const fixture = new URL("../../../../../../../🧰️framework/🔨️modules/🌱️value/📝️text/🚶️utf8/🧪️tests/🧫️fixtures/🔤️bytes.json", import.meta.url);
const { cases } = JSON.parse(await readFile(fixture, "utf8"));
const decoder = new TextDecoder("utf-8", { fatal: true });
for (const { bytes, valid } of cases) {
  let accepted = false;
  try {
    const text = decoder.decode(Uint8Array.from(bytes));
    assert.deepEqual(Array.from(new TextEncoder().encode(text)), bytes);
    accepted = true;
  } catch (error) {
    if (!(error instanceof TypeError)) throw error;
  }
  assert.equal(accepted, valid);
}
console.log(cases.length + " owned UTF-8 inputs matched the independent decoder");
