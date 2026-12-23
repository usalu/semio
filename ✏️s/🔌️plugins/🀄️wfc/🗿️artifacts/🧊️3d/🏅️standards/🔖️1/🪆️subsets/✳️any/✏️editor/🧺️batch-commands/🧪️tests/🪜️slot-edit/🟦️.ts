/** 🔮️ Independent model of how many steps a multi-slot pin takes and how many operations it leaves. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/🪜️slot-edit.json", import.meta.url), "utf8"));

describe("wfc3d multi-slot edit", () => {
  test("reads every named id and then every slot within the step budget", () => {
    for (const item of law.cases) {
      let left = 2 * item.slots;
      let steps = 0;
      while (left > 0) {
        left -= Math.min(left, law.budget);
        steps += 1;
      }
      expect(steps).toBe(item.steps);
    }
  });

  test("writes single-slot operations for a few changes and one packed operation per field beyond", () => {
    for (const item of law.cases) {
      const changes = item.slots * item.changesPerSlot;
      expect(changes <= law.leaves ? changes : item.changesPerSlot).toBe(item.mutations);
    }
  });
});
