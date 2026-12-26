import { describe, expect, test } from "bun:test";
import { ascending, sum } from "d3-array";
import { groupBy, isEqual, sortBy, toLower, trim } from "lodash";
import fixture from "./🧫️fixtures/🔣️.json";
import { exportResponses } from "../../../../../🚪️io/📝️text/📸️snapshot/📨️response/📤️export/🟦️.ts";
import { parseFormsJsonDefinition, parseFormsJsonResponse } from "../../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import { isCorrect, questionResults, score } from "../🟦️.ts";

const answersOf = (answers: Record<string, unknown>) => Object.entries(answers).map(([questionId, value]) => ({ questionId, value }));

describe("forms quiz scoring", () => {
  test("the first answer for a question is authoritative", () => {
    for (const item of fixture.duplicateAnswers) {
      expect(score(fixture.unkeyed.definition, item.answers) ?? null, item.name).toEqual(item.expected);
      expect(questionResults(fixture.unkeyed.definition, item.answers), item.name).toEqual(item.results);
    }
  });

  test("large quizzes read answer ids linearly and agree with lodash and d3", () => {
    const size = 1024;
    const blocks = Array.from({ length: size }, (_, index) => ({ id: `q${index}`, kind: "number", score: { points: index % 3 + 1, correct: index } }));
    const plain = blocks.map((question, index) => ({ questionId: question.id, value: index % 2 ? index : -1 })).reverse();
    const first = groupBy(plain, answer => answer.questionId);
    const expected = blocks.map(question => ({ questionId: question.id, correct: isEqual(first[question.id]![0]!.value, question.score.correct) }));
    const points = sum(blocks.filter((_, index) => expected[index]!.correct), question => question.score.points);
    const maximum = sum(blocks, question => question.score.points);
    let reads = 0;
    const answers = plain.map(answer => ({ get questionId() { reads++; return answer.questionId; }, value: answer.value }));
    const definition = { steps: [{ blocks }] };
    expect(score(definition, answers)).toEqual({ points, maximum });
    expect(reads).toBe(size);
    reads = 0;
    expect(questionResults(definition, answers)).toEqual(expected);
    expect(reads).toBe(size);
  });
  test("exact numeric cases agree with the independent mixed-number oracle", () => {
    const compare = ascending as unknown as (left: number | bigint, right: number | bigint) => number;
    const value = (item: { kind: string; value: string }) => item.kind === "float" ? Number(item.value) : BigInt(item.value);
    for (const item of fixture.exactNumbers) {
      const left = value(item.left), right = value(item.right);
      expect(compare(left, right) === 0).toBe(item.correct);
      if (item.left.kind !== "float" && item.right.kind !== "float") expect(isCorrect("number", left, right)).toBe(item.correct);
      if (typeof left === "bigint" && typeof right === "number" && Number.isSafeInteger(Number(left))) expect(isCorrect("number", Number(left), right)).toBe(item.correct);
    }
  });
  test("shared cases", () => {
    for (const item of fixture.cases) {
      expect(score(fixture.definition, answersOf(item.answers))).toEqual(item.expected);
      expect(questionResults(fixture.definition, answersOf(item.answers))).toEqual(item.results);
    }
    expect(score(fixture.definition, [])).toBeUndefined();
  });

  test("unkeyed questions do not penalize responses",()=>{
    for(const item of fixture.unkeyed.cases){
      const answers=answersOf(item.answers), result=score(fixture.unkeyed.definition,answers);
      expect(result ?? null,item.name).toEqual(item.expected);
      expect(questionResults(fixture.unkeyed.definition,answers),item.name).toEqual(item.results);
      if(result)expect(result.maximum).toBe(sum(fixture.unkeyed.definition.steps[0]!.blocks.filter(question=>question.score.correct!==null && question.id in item.answers),question=>question.score.points));
    }
  });

  test("exports show no score for an unkeyed-only response",()=>{
    const definition=parseFormsJsonDefinition(fixture.unkeyed.definition);
    const responses=fixture.unkeyed.cases.map((row,index)=>parseFormsJsonResponse({id:String(index),submittedAt:0,definitionVersion:"1",answers:Object.entries(row.answers).map(([questionId,value])=>({questionId,label:questionId,kind:"text",value}))}));
    const json=JSON.parse(exportResponses(definition,responses,"json"));
    expect(json.map((item:{score?:unknown})=>item.score ?? null)).toEqual(fixture.unkeyed.cases.map(row=>row.expected));
    const csv=exportResponses(definition,responses,"csv");
    expect(csv).toContain("0,1970-01-01T00:00:00.000Z,,,");
    expect(csv).toContain("1,1970-01-01T00:00:00.000Z,2,2,");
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
