/** ⚖️ The top bar says "saved" only for a document a library entry holds, with what is shown confirmed. */
import { describe, expect, it } from "vitest";
import { deriveSavedStateV1 } from "../../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { browserSaveTruthV1 } from "../../🟦️.tsx";
import law from "./🔣️.json" with { type: "json" };

describe("the save state of the document on screen", () => {
  for (const row of law.cases) {
    it(row.name, () => {
      const store = row.status === null ? "unknown" : deriveSavedStateV1(row.status as never).kind;
      expect(browserSaveTruthV1({ entry: row.entry, store, settled: row.settled ?? undefined })).toEqual(row.said);
    });
  }
});
