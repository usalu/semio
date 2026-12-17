import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";

const fixture = JSON.parse(readFileSync(new URL("./raster-paste-action-wire.fixture.json", import.meta.url), "utf8"));
for (const row of fixture.cases) {
  const value = row.generator ? Buffer.from(Array.from({ length: row.generator.length }, (_, i) => (i * row.generator.multiplier) & 255)).toString("base64") : (row.base64 ?? row.value);
  const decoded = typeof value === "string" ? Buffer.from(value, "base64") : undefined;
  const accepted = decoded !== undefined && decoded.toString("base64") === value && decoded.length >= 8 && decoded.length <= fixture.maximumDecodedBytes;
  assert.equal(accepted, row.accepted, row.id);
}
console.log(`Independent base64 oracle: ${fixture.cases.length} cases passed`);
