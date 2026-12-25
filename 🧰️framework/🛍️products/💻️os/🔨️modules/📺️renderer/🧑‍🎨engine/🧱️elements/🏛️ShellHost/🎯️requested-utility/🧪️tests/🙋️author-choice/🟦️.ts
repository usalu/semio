/** 🙋️ The author's last choice of a utility outlives earlier answers, per window and per shell. */
import { expect, it } from "vitest";
import { noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../🙋️author-choice/🟦️.ts";

it("drops the answer to an Escape that came before the next tool key, and nothing else", () => {
  const [shell, other] = [{}, {}];
  expect(utilityAnswerIsOvertakenV1(shell, "plan", 10)).toBe(false);
  noteAuthorUtilityV1(shell, "plan", 12);
  noteAuthorUtilityV1(shell, "plan", 11);
  expect([10, 11, 12, 13, null].map((seq) => utilityAnswerIsOvertakenV1(shell, "plan", seq))).toEqual([true, true, false, false, false]);
  expect(utilityAnswerIsOvertakenV1(shell, "world", 10)).toBe(false);
  expect(utilityAnswerIsOvertakenV1(other, "plan", 10)).toBe(false);
});
