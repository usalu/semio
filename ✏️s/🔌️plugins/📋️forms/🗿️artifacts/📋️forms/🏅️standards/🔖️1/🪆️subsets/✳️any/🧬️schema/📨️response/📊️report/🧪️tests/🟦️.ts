import { describe, expect, test } from "bun:test";
import { bin, count, extent, mean, median, rollup } from "d3-array";
import fixture from "./🧫️fixtures/🔣️.json";
import { isoTimestamp, readableTimestamp, reportSteps, responseReport, type ReportResponse } from "../🟦️.ts";

const responses = fixture.responses as ReportResponse[];

describe("forms response report", () => {
  test("shared cases", () => {
    for (const item of fixture.cases) {
      const report = responseReport(fixture.definition, responses, item.query, item.words);
      expect(report.matched).toEqual(item.matched);
      for (const expected of item.questions) expect(report.questions.find(question => question.id === expected.id)).toMatchObject(expected);
    }
  });

  test("statistics agree with d3-array", () => {
    const report = responseReport(fixture.definition, responses, fixture.cases[0]!.query, fixture.cases[0]!.words);
    for (const id of ["score", "guests"]) {
      const values = responses.flatMap(response => response.answers.filter(answer => answer.questionId === id && typeof answer.value === "number").map(answer => answer.value as number));
      const summary = report.questions.find(question => question.id === id)!;
      expect(summary.answered).toBe(count(values));
      expect([summary.number!.average, summary.number!.median, summary.number!.min, summary.number!.max]).toEqual([mean(values)!, median(values)!, ...(extent(values) as [number, number])]);
    }
    const plans = rollup(responses.flatMap(response => response.answers.filter(answer => answer.questionId === "topics").flatMap(answer => answer.value as string[])), group => group.length, value => value);
    expect(report.questions.find(question => question.id === "topics")!.bars.map(bar => bar.count)).toEqual([plans.get("a")!, plans.get("b")!]);
  });

  test("the number histogram agrees with d3-array", () => {
    const definition = { steps: [{ blocks: [{ id: "n", label: "N", kind: "number" }] }] };
    const many = fixture.histogram.values.map((value, index) => ({ id: `h${index}`, submittedAt: index, answers: [{ questionId: "n", label: "N", kind: "number", value }] }));
    const bars = responseReport(definition, many, { search: "", sort: "", descending: false }, fixture.cases[0]!.words).questions[0]!.bars;
    expect(bars).toEqual(fixture.histogram.bars);
    const binned = bin().domain([0, 16]).thresholds([2, 4, 6, 8, 10, 12, 14])(fixture.histogram.values);
    expect(bars.map(bar => bar.count)).toEqual(binned.map(group => group.length));
  });

  test("steps report progress and stop on demand", () => {
    const steps = reportSteps(fixture.definition, responses, fixture.cases[0]!.query, fixture.cases[0]!.words);
    expect(steps.next().value).toBe(1);
    steps.return(undefined as never);
    expect(steps.next().done).toBe(true);
  });

  test("ten thousand responses fold one at a time", () => {
    const many = Array.from({ length: 10_000 }, (_, index) => ({ ...responses[index % responses.length]!, id: `n${index}`, submittedAt: index }));
    const report = responseReport(fixture.definition, many, { search: "", sort: "", descending: true }, fixture.cases[0]!.words);
    expect(report.matched.length).toBe(10_000);
    expect(report.matched[0]).toBe(9999);
  });

  test("timestamps", () => {
    for (const item of fixture.timestamps) {
      expect(isoTimestamp(item.milliseconds)).toBe(item.iso);
      expect(readableTimestamp(item.milliseconds, false)).toBe(item.en);
      expect(readableTimestamp(item.milliseconds, true)).toBe(item.de);
    }
  });
});
