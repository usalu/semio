/** 🙋️ The author's last choice of a utility outlives earlier answers, per window and per shell. */
import { expect, it } from "vitest";
import { noteAuthorUtilityIntentV1, noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../🙋️author-choice/🟦️.ts";

import { nextCanvasInputOrderV1, toolChoiceForShellV1 } from "../../../🧰️tool-choice/🟦️.ts";
import releaseCases from "./release.json" with { type: "json" };

it("drops the answer to an Escape that came before the next tool key, and nothing else", () => {
  const [shell, other] = [{}, {}];
  expect(utilityAnswerIsOvertakenV1(shell, "plan", 10)).toBe(false);
  noteAuthorUtilityV1(shell, "plan", 12);
  noteAuthorUtilityV1(shell, "plan", 11);
  expect([10, 11, 12, 13, null].map((seq) => utilityAnswerIsOvertakenV1(shell, "plan", seq))).toEqual([true, true, false, false, false]);
  expect(utilityAnswerIsOvertakenV1(shell, "world", 10)).toBe(false);
  expect(utilityAnswerIsOvertakenV1(other, "plan", 10)).toBe(false);
});

it.each(releaseCases)("orders a queued canvas release against the addressed author choice ($answer)", row => {
  const shell = {}, target = row.sameShell ? shell : {};
  const initial = nextCanvasInputOrderV1();
  noteAuthorUtilityV1(shell, row.owner, 10);
  toolChoiceForShellV1(target).delivers(11, row.before ? initial : nextCanvasInputOrderV1());
  expect(utilityAnswerIsOvertakenV1(target, row.answer, 11)).toBe(row.stale);
});

it.each(releaseCases)("protects a queued choice before and after dispatch ($answer)", row => {
  const shell = {}, target = row.sameShell ? shell : {};
  const initial = nextCanvasInputOrderV1();
  const mark = noteAuthorUtilityIntentV1(shell, row.owner);
  toolChoiceForShellV1(target).delivers(11, row.before ? initial : nextCanvasInputOrderV1());
  expect(utilityAnswerIsOvertakenV1(target, row.answer, 11)).toBe(row.stale);
  noteAuthorUtilityV1(shell, row.owner, 10, mark);
  expect(utilityAnswerIsOvertakenV1(target, row.answer, 11)).toBe(row.stale);
});
