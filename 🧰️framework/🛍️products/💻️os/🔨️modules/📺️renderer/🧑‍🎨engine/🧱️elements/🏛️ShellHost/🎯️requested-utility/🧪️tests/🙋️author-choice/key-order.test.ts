import { expect, it } from "vitest";
import { noteAuthorUtilityIntentV1, noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../🙋️author-choice/🟦️.ts";
import { nextCanvasInputOrderV1, noteCanvasReleaseV1 } from "../../../🧰️tool-choice/🟦️.ts";
import cases from "./key-order.json" with { type: "json" };

it.each(cases)("orders a physical key choice against a queued release ($release)", row => {
  const shell = {}, other = {};
  const release = row.release === "before" ? nextCanvasInputOrderV1() : 0;
  const choice = noteAuthorUtilityIntentV1(shell, "plan");
  noteCanvasReleaseV1(shell, 20, release || nextCanvasInputOrderV1());
  if (row.dispatched) noteAuthorUtilityV1(shell, "plan", 21, choice);
  expect(utilityAnswerIsOvertakenV1(shell, "plan", 20)).toBe(row.stale);
  expect(utilityAnswerIsOvertakenV1(other, "plan", 20)).toBe(false);
});
