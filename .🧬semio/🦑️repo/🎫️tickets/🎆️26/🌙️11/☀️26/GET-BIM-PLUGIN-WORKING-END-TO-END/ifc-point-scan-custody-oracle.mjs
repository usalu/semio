import fs from "node:fs";
import assert from "node:assert/strict";
const input = JSON.parse(fs.readFileSync(new URL("./ifc-point-scan-custody-vectors.json", import.meta.url), "utf8"));
function compareStep(state, left, right, grant) {
  let spent = 0;
  while (state.index < left.length && spent < grant) {
    if (left[state.index] !== right[state.index]) state.equal = false;
    state.index++; spent++;
  }
  assert.ok(spent <= 64);
  return spent;
}
const source = Array.from(input.matching), expected = Array.from(input.matching);
const unsafe = { index: 0, equal: true };
assert.equal(compareStep(unsafe, source, expected, input.budget), 64);
source[0] = "X";
compareStep(unsafe, source, expected, input.budget);
assert.equal(unsafe.equal, true);
assert.notDeepEqual(source, expected);
const retained = Array.from(input.changed), safe = { index: 0, equal: true };
while (safe.index < retained.length) compareStep(safe, retained, expected, input.budget);
assert.equal(safe.equal, false);
const accepted = Array.from(input.matching), frozen = Object.freeze([...accepted]);
accepted[0] = "X";
const stable = { index: 0, equal: true };
while (stable.index < frozen.length) compareStep(stable, frozen, expected, input.budget);
assert.equal(stable.equal, true);
assert.notDeepEqual(accepted, frozen);
console.log(JSON.stringify({ grant: input.budget, mixedTurnFalsePositive: unsafe.equal, changedOwnedPayloadMatches: safe.equal, frozenAcceptedPayloadMatches: stable.equal }));
