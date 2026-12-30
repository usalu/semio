/** 🚪️ Over every state the header can show: leaving asks exactly where it does not say saved. */
import { describe, expect, it } from "vitest";
import { leaveAsksV1, saveStateNameV1 } from "../../🟦️.tsx";
import law from "./🔣️.json" with { type: "json" };

describe("the header and the leave guard", () => {
  for (const row of law.states) {
    it(`say "${row.name}" and ${row.asks ? "ask" : "do not ask"}`, () => {
      const name = saveStateNameV1(row.shown);
      expect([name, leaveAsksV1(name)]).toEqual([row.name, row.asks]);
    });
  }

  it("do not ask where no document is on screen", () => {
    expect(leaveAsksV1(null)).toBe(false);
  });
});
