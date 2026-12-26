/** 🔁️ Quick picks against the late answers of a busy program. */
import { describe, expect, test } from "vitest";
import { createSelectionReplyGuardV1 } from "../../🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json";

describe("selection replies", () => {
  for (const row of corpus.cases) {
    test(row.name, () => {
      let clock = 0;
      const guard = createSelectionReplyGuardV1(() => clock);
      for (const [kind, value, shown] of row.steps as [string, never, readonly string[] | null][]) {
        if (kind === "pick") guard.published(value);
        else if (kind === "wait") clock += value;
        else expect(guard.received(value)).toEqual(shown as never);
      }
    });
  }
});
