import { describe, expect, test } from "bun:test";
import { sum } from "d3-array";
import { isEqual, sortBy, toLower, trim } from "lodash";
import fixture from "./🧫️fixtures/🔣️.json";
import { questionResults, score } from "../🟦️.ts";

const answersOf = (answers: Record<string, unknown>) => Object.entries(answers).map(([questionId, value]) => ({ questionId, value }));

describe("forms quiz scoring", () => {
  test("shared cases", () => {
    for (const item of fixture.cases) {
      expect(score(fixture.definition, answersOf(item.answers))).toEqual(item.expected);
      expect(questionResults(fixture.definition, answersOf(item.answers))).toEqual(item.results);
    }
    expect(score(fixture.definition, [])).toBeUndefined();
  });

  test("totals agree with lodash comparison and d3-array sums", () => {
    const normal = (value: unknown) => Array.isArray(value) ? sortBy(value) : typeof value === "string" ? toLower(trim(value)) : value;
    const questions = fixture.definition.steps[0]!.blocks.filter(question => "score" in question);
    for (const item of fixture.cases) {
      const answers = item.answers as Record<string, unknown>;
      const shown = questions.filter(question => question.id in answers);
      const result = score(fixture.definition, answersOf(answers))!;
      expect(result.maximum).toBe(sum(shown, question => question.score!.points));
      expect(result.points).toBe(sum(shown.filter(question => isEqual(normal(answers[question.id]), normal(question.score!.correct))), question => question.score!.points));
    }
  });
});
