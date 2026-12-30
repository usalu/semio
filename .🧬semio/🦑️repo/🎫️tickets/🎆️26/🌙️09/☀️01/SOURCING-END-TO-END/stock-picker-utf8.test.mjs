import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const cases = JSON.parse(readFileSync(new URL("./stock-picker-utf8.json", import.meta.url), "utf8")).cases;
for (const row of cases) test(row.name, () => {
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const decode = () => {
    let value = "", count = 0, bytes = 0;
    for (const chunk of row.chunks) {
      if (count === row.cancelAfter) { assert.equal(bytes, row.readBytes); return value; }
      bytes += chunk.length; value += decoder.decode(Uint8Array.from(chunk), { stream: true }); count++;
    }
    assert.equal(bytes, row.readBytes); return value + decoder.decode();
  };
  if (row.invalid) assert.throws(decode, TypeError);
  else assert.equal(decode(), row.text);
});
