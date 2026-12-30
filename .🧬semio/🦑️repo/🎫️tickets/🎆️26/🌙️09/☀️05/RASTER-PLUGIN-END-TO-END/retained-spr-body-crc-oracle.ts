/** 🧮️ Checks the neutral body fixtures against crc-32's independent CRC-32C. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(import.meta.url);
const crc32c = require("crc-32/crc32c.js") as { buf(bytes: Uint8Array): number };
const fixture = JSON.parse(readFileSync(resolve("🧰️framework/🔨️modules/📡️replication/📐️format/🔎️verification/🧪️tests/🧫️fixtures/🔣️.json"), "utf8")).bodySlices;
for (const [index, length] of fixture.payloadLengths.entries()) {
  const body = Uint8Array.from({ length: length + 2 }, (_, offset) => offset === 0 ? 64 : offset === 1 ? 2 : ((offset - 2) * 73 + 29) & 255);
  const actual = (crc32c.buf(body) >>> 0).toString(16).padStart(8, "0");
  if (actual !== fixture.bodyCrc32c[index]) throw new Error(`CRC-32C mismatch at payload length ${length}: ${actual}`);
}
console.log(`Validated ${fixture.payloadLengths.length} independent CRC-32C fixture values.`);
