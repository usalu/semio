import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync(new URL("./draw-mount-transient-contract-dec30.json", import.meta.url), "utf8"));
function demand(test) {
  let tier = fixture.baseline;
  for (const pane of test.roster) {
    if (pane.kind !== "canvas") continue;
    const part = test.partitions.find(value => value.id === pane.id && value.kind === pane.kind && value.owner === "canvas" && value.generation === test.generation);
    if (part && (part.tier === fixture.baseline || part.tier === fixture.detail)) tier = Math.max(tier, part.tier);
  }
  return tier;
}
for (const test of fixture.cases) assert.equal(demand(test), test.expected, test.name);
function wake(events) {
  const required = ["report", "publication-receipt", "ui-progress", "refresh-prepare", "candidate-spawn", "candidate-complete", "terminal-refresh"];
  let index = 0;
  for (const event of events) if (event === required[index]) index++;
  return index === required.length ? "settled" : "pending";
}
assert.equal(fixture.wake.noFurtherInput, true);
assert.equal(wake(fixture.wake.events), fixture.wake.requiredResult);
assert.equal(wake(fixture.wake.events.filter(event => event !== "ui-progress")), fixture.wake.withoutUiProgressResult);
console.log(`neutral contract passed: ${fixture.cases.length} pane cases, wake and missing-wake control`);
