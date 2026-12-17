// 📚️ Verifies bilingual planning-snapshot verdicts against the neutral cases.

import { expect, test } from "bun:test";
import { planningSnapshotTextV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("planning verdicts describe graph custody and live command execution", () => {
  for (const { key, fields, expected } of fixture.cases) {
    if (key !== "verdict.valid" && key !== "verdict.void") throw Error("Unknown snapshot verdict fixture");
    const values = Object.fromEntries(Object.entries(fields).filter(
      (entry): entry is [string, string | number] => typeof entry[1] === "string" || typeof entry[1] === "number",
    ));
    for (const language of ["en", "de"] as const) {
      expect(planningSnapshotTextV1(language, key, values)).toBe(expected[language]);
    }
  }
});
