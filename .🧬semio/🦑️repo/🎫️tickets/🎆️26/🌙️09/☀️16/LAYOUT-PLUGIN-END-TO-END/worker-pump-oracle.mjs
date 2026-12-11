import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/⏳️async/🧪️tests/🧫️fixtures/⏱️conditional-worker-pump.json", import.meta.url), "utf8"));

test("the Node timer queue agrees with the cooperative pump fixture", context => {
  context.mock.timers.enable({ apis: ["setTimeout"] });
  let time = 0;
  let reads = 0;
  let pending = 0;
  const delivered = [];
  function schedule(label, delay) {
    pending++;
    setTimeout(() => {
      pending--;
      delivered.push(label);
    }, delay);
  }
  for (const turn of fixture.pumps) {
    if (turn.job) schedule(turn.job, 1);
    if (turn.timer) schedule("timer", turn.timer - time);
    if (pending) {
      reads++;
      if (turn.now !== null) {
        context.mock.timers.tick(turn.now - time);
        time = turn.now;
      }
    }
    assert.equal(reads, turn.reads);
    assert.deepEqual(delivered, turn.delivered);
  }
});
