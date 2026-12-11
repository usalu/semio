import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./clock-effect-oracle.json", import.meta.url), "utf8"));
assert.equal(fixture.schema, "original-effect-clock-oracle/v1");
for (const row of fixture.cases) {
  let last = null, work = 0, bytes = 0, stopped = false;
  const admitted = row.effects.map((effect, index) => {
    const now = row.clock[index];
    const deadline = effect.scope === "inner" ? Math.min(row.deadline, row.innerDeadline) : row.deadline;
    const valid = !stopped && !effect.cancelled && Number.isSafeInteger(now) && (last === null || now >= last) && now < deadline && work < row.fuel && bytes + effect.bytes <= row.capacity;
    if (!valid) { stopped = true; return false; }
    last = now;
    work += 1;
    bytes += effect.bytes;
    return true;
  });
  assert.deepEqual({ admitted, work, bytes }, row.expected, row.id);
}
console.log(`clock oracle: ${fixture.cases.length} cases passed`);
