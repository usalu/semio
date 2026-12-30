import { readFile } from "node:fs/promises";
import { test, expect } from "bun:test";
import Ajv from "ajv";
const cases = JSON.parse(await readFile(new URL("./scoped-page-frame.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("./scoped-page-frame.schema.json", import.meta.url), "utf8"));
test("independent DataView frame bounds agree with the neutral cases", () => {
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  for (const row of cases) {
    let bytes = new Uint8Array(56); bytes.set([83,80,66,49]);
    const view = new DataView(bytes.buffer); view.setUint32(8, 1);
    if (row.change === "magic") bytes[0] = 0;
    if (row.change === "index") view.setUint32(4, 1);
    if (row.change === "pages") view.setUint32(8, 2);
    if (row.change === "size") view.setBigUint64(12, 1n);
    if (row.change === "payload") view.setUint32(20, 1);
    if (row.change === "length") bytes = bytes.subarray(0, 55);
    const valid = bytes.length === 56 && new TextDecoder().decode(bytes.subarray(0,4)) === "SPB1" && view.getUint32(4) === 0 && view.getUint32(8) === 1 && view.getBigUint64(12) === 0n && view.getUint32(20) === 0;
    expect(valid).toBe(row.valid);
  }
});
