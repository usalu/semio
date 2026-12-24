/** 📏️ Which ruler strip a point of the canvas lies on, below the window chrome. */
import { expect, test } from "vitest";
import { canvasRulerAtV1 } from "../../📏️guides/🟦️.ts";
import fixture from "./🔣️.json";

test("a point names the guide axis of the ruler strip under it", () => {
  for (const row of fixture.cases) expect(canvasRulerAtV1(row.at[0]!, row.at[1]!, fixture.insets)).toBe(row.ruler);
});
