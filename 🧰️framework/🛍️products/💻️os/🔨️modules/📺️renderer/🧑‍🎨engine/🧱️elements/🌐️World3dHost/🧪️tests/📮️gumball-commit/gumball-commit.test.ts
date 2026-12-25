/** 📮️ The hold of a finished drag ends once the document answers, whatever pose it answers with. */
import { describe, expect, it } from "vitest";
import { gumballCommitAnsweredV1, type WorldGumballLivePose } from "../../🧮️gumball-math/🟦️.ts";
import fixture from "./🔣️.json";

describe("the answer to a finished gumball drag", () => {
  for (const row of fixture.cases) {
    it(row.name, () => expect(gumballCommitAnsweredV1(fixture.start as unknown as WorldGumballLivePose, row.document as unknown as WorldGumballLivePose)).toBe(row.answered));
  }
});
