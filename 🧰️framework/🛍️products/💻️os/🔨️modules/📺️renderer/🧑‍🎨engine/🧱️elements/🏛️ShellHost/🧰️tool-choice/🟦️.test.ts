import { expect, test } from "bun:test";
import { nextCanvasInputOrderV1, toolChoiceForShellV1 } from "./🟦️.ts";
import { noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../🎯️requested-utility/🙋️author-choice/🟦️.ts";

test("late release answers cannot undo a later choice", () => {
  const [shell, other] = [{}, {}];
  noteAuthorUtilityV1(shell, "a", 5);
  const release = nextCanvasInputOrderV1();
  noteAuthorUtilityV1(shell, "a", 6);
  toolChoiceForShellV1(shell).delivers(7, release);
  expect(utilityAnswerIsOvertakenV1(shell, "a", 7)).toBe(true);
  expect(utilityAnswerIsOvertakenV1(shell, "b", 7)).toBe(false);
  expect(utilityAnswerIsOvertakenV1(other, "a", 7)).toBe(false);
  toolChoiceForShellV1(shell).delivers(8, nextCanvasInputOrderV1());
  expect(utilityAnswerIsOvertakenV1(shell, "a", 8)).toBe(false);
});
