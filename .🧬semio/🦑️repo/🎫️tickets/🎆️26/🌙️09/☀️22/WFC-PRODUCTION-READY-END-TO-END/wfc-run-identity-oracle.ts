import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
const cases = JSON.parse(readFileSync(new URL("./wfc-run-identity-cases.json", import.meta.url), "utf8"));
const owner = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs";
const source = readFileSync(owner, "utf8");
assert.match(source, /run:\s*self\.identity\.id\.run as u32/);
for (const row of cases) {
  const a = BigInt(row.runA), b = BigInt(row.runB);
  assert.notEqual(a, b);
  if (row.runB === "4294967297") {
    assert.throws(() => assert.notEqual(BigInt.asUintN(32, a), BigInt.asUintN(32, b)));
  } else {
    assert.throws(() => assert.notEqual(Number(a), Number(b)));
  }
}
console.log("Verified source narrowing and two distinct-identity collision controls");
