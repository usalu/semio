/** 🔮️ Independent oracle of the crossing fixture: certifies from the dimensions alone which final states are saved and longer than the ceiling, and which exceed the checkpoint limit. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🚶️walk/🔣️.json";

//#region 🔮️Oracle
const header = 8 + 24 * 8 + 8;
const bounds = ({ width, height, patterns }: { width: number; height: number; patterns: number }) => {
  const cells = width * height;
  const least = header + cells * (Math.ceil(patterns / 64) + 2) * 8 + cells * (patterns - 1) * 8;
  return { least, most: least + cells * 48 + cells * 8 };
};
//#endregion 🔮️Oracle

//#region 🧪️Cases
describe("wfc engine crossing fixture", () => {
  for (const entry of fixture.cases) {
    test(entry.id, () => {
      const { least, most } = bounds(entry.problem);
      if (entry.finalState === "paged") {
        expect(least).toBeGreaterThan(fixture.maximumCrossings * fixture.pageBytes);
        expect(most).toBeLessThanOrEqual(fixture.checkpointBytes);
      } else {
        expect(least).toBeGreaterThan(fixture.checkpointBytes);
      }
    });
  }
});
//#endregion 🧪️Cases
