import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { color } from "d3-color";

const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
assert.equal(color(fixture.initial)?.formatHex(), fixture.initial);
for (const testCase of fixture.cases) {
  const parsed = color(testCase.input);
  assert.equal(parsed === null, testCase.invalidBefore, testCase.name);
  if (parsed) {
    assert.equal(parsed.formatHex(), testCase.input, testCase.name);
    assert.notEqual(parsed.formatHex(), fixture.initial, testCase.name);
  }
  console.log(testCase.name);
}
