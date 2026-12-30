/** 🖱️ Checks the actual shell's authored choice ordering against a neutral fixture and SQLite. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./raster-shell-choice.json" with { type: "json" };
import {
  noteAuthorUtilityIntentV1, noteAuthorUtilityV1, utilityAnswerIsOvertakenV1,
} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts";
import {
  nextCanvasInputOrderV1, toolChoiceForShellV1,
} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🟦️.ts";

const oracle = new Database(":memory:");
const decide = oracle.query<{ overtaken: number }, [number | null, number | null, number, number]>(`
  WITH event(answer_seq, release_order, choice_seq, choice_order) AS (VALUES (?, ?, ?, ?))
  SELECT CASE
    WHEN answer_seq IS NULL THEN 0
    WHEN release_order IS NOT NULL THEN release_order < choice_order
    ELSE answer_seq < choice_seq
  END AS overtaken FROM event
`);

for (const row of fixture) test(row.name, () => {
  const shell = {}, window = "raster";
  const before = row.release === "before" ? nextCanvasInputOrderV1() : null;
  const choice = noteAuthorUtilityIntentV1(shell, window);
  if (row.inputSequence !== null) noteAuthorUtilityV1(shell, window, row.inputSequence, choice);
  const release = row.release === "after" ? nextCanvasInputOrderV1() : before;
  if (release !== null && row.answerSequence !== null) toolChoiceForShellV1(shell).delivers(row.answerSequence, release);
  expect(Boolean(decide.get(row.answerSequence, release, row.inputSequence ?? -1, choice)?.overtaken)).toBe(row.overtaken);
  expect(utilityAnswerIsOvertakenV1(shell, window, row.answerSequence)).toBe(row.overtaken);
  expect(utilityAnswerIsOvertakenV1(shell, "unrelated-window", row.answerSequence)).toBe(false);
});
