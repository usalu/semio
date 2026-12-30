/** 💾️ Which programs keep their document when another one takes their place. */
import { expect, it } from "vitest";
import fixture from "./🔣️.json" with { type: "json" };
import { programRetirementKeepsDocumentV1 } from "../🟦️.ts";

it.each(fixture.cases)("$name", ({ dataDir, documentId, touched, kept }) => {
  expect(programRetirementKeepsDocumentV1(dataDir ?? undefined, documentId, touched)).toBe(kept);
});
