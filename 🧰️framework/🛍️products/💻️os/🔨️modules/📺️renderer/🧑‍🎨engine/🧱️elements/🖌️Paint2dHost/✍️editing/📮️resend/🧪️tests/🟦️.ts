/** 📮️ A refused stroke is kept, sent once more or told, never dropped in silence. */
import { expect, test } from "vitest";
import { Resends } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

for (const row of law.cases) test(row.name, () => {
  const resends = new Resends(), verdicts: string[] = [];
  resends.sent({ action: "paintStroke", args: { press: "p", xs: [1], ys: [1] } }, "s");
  for (const outcome of row.outcomes) {
    if (typeof outcome === "string") {
      for (const edit of resends.take()) resends.sent(edit, "s");
      continue;
    }
    verdicts.push(resends.refused("p", outcome, () => "s"));
  }
  expect(verdicts).toEqual(row.verdicts);
  expect(resends.take()).toHaveLength(row.queued);
});
