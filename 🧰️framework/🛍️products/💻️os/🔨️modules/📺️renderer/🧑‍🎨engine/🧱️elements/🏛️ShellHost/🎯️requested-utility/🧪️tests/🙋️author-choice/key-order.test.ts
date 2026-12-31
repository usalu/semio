import { expect, it } from "vitest";
import { noteAuthorUtilityIntentV1, noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../🙋️author-choice/🟦️.ts";
import { toolChoiceForShellV1 } from "../../../🧰️tool-choice/🟦️.ts";
import cases from "./key-order.json" with { type: "json" };

it.each(cases)("orders a physical key choice against a queued release ($release)", row => {
  const shell = {}, other = {};
  const order = toolChoiceForShellV1(shell);
  const release = row.release === "before" ? order.released("plan") : undefined;
  const choice = noteAuthorUtilityIntentV1(shell, "plan");
  order.delivers(20, release ?? order.released("plan"));
  if (row.dispatched) noteAuthorUtilityV1(shell, "plan", 21, choice);
  expect(utilityAnswerIsOvertakenV1(shell, "plan", 20)).toBe(row.stale);
  expect(utilityAnswerIsOvertakenV1(other, "plan", 20)).toBe(false);
  expect(utilityAnswerIsOvertakenV1(shell, "elevation", 20)).toBe(false);
});
