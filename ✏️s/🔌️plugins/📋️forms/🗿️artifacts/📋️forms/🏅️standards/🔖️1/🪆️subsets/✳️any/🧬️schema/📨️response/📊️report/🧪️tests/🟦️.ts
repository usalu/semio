import { describe, expect, test } from "bun:test";
import { ascending, bin, count, descending, extent, mean, median, rollup } from "d3-array";
import { countBy, find } from "lodash";
import fixture from "./🧫️fixtures/🔣️.json";
import resultsFixture from "../../../../✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🧫️fixtures/🔣️.json";
import { definitionColumns, isoTimestamp, readableTimestamp, reportSteps, responseReport, type ReportResponse } from "../🟦️.ts";

const responses = fixture.responses as ReportResponse[];

describe("forms response report", () => {
  test("piped column labels use the first matching question", () => {
    expect(definitionColumns(fixture.previewColumns.definition).map(({ id, label }) => ({ id, label }))).toEqual(fixture.previewColumns.expected);
  });

  test("large piped forms inspect the question list once", () => {
    const size = 1024;
    const blocks = Array.from({ length: size }, (_, index) => ({ id: `q${index}`, kind: "text", label: `Question ${index} {{q${size - 1}}}` }));
    const reference = find(blocks, question => question.id === `q${size - 1}`)!;
    const expected = blocks.map(question => question.label.replace(`{{q${size - 1}}}`, `[${reference.label}]`));
    let reads = 0;
    const definition = { steps: [{ get blocks() { reads++; return blocks; } }] };
    const columns = definitionColumns(definition);
    expect(columns.map(column => column.label)).toEqual(expected);
    expect(reads).toBe(1);
  });
  test("wide integer ranges and histogram bins retain exact values", () => {
    const definition = { steps: [{ blocks: [{ id: "n", label: "N", kind: "number" }] }] };
    for (const item of fixture.wideIntegers) {
      const values = item.values.map((value, index) => item.firstFloat && index === 0 ? Number(value) : BigInt(value));
      const responses = values.map((value, index) => ({ id: `${index}`, submittedAt: index, answers: [{ questionId: "n", label: "N", kind: "number", value }] }));
      const summary = responseReport(definition, responses, { search: "", sort: "", descending: false }, fixture.cases[0]!.words).questions[0]!;
      expect([summary.number!.minText, summary.number!.maxText]).toEqual([item.minText, item.maxText]);
      expect(summary.bars).toEqual(item.bars);
      expect(JSON.parse(JSON.stringify(summary)).number.minText).toBe(item.minText);
      const low = BigInt(item.values[0]!), high = BigInt(item.values[item.values.length - 1]!);
      const counts = countBy(values, value => item.bars.length < 8 ? value.toString() : String(BigInt(value) === high ? 7n : (BigInt(value) - low) * 8n / (high - low)));
      expect(summary.bars.map((bar, index) => counts[item.bars.length < 8 ? bar.label : String(index)] ?? 0)).toEqual(item.bars.map(bar => bar.count));
    }
  });
  test("exact integer ordering fixture agrees with JavaScript mixed numeric comparisons", () => {
    const item = fixture.exactAnswerOrder;
    const values = item.values.map(value => value.kind === "float" ? Number(value.value) : BigInt(value.value));
    const compare = ascending as unknown as (left: number | bigint, right: number | bigint) => number;
    for (const [direction, expected] of [[1, item.ascending], [-1, item.descending]] as const) {
      const positions = values.map((_, index) => index).sort((a, b) => direction * compare(values[a]!, values[b]!) || a - b);
      expect(positions).toEqual(expected);
    }
  });
  test("each ordered prefix agrees with d3 and the shared vectors", () => {
    const item = fixture.orderedPrefixes;
    for (const [compare, expected] of [[ascending, item.ascending], [descending, item.descending]] as const) {
      for (let end = 1; end <= item.timestamps.length; end++) {
        const positions = item.timestamps.slice(0, end).map((_, index) => index)
          .sort((left, right) => compare(item.timestamps[left]!, item.timestamps[right]!) || left - right);
        expect(positions).toEqual(expected[end - 1]!);
      }
    }
  });
  test("out-of-order submissions follow timestamp with stable ties", () => {
    const item = resultsFixture.timestampOrder;
    const responses = item.timestamps.map((submittedAt, index) => ({ id: `${index}`, submittedAt, answers: [] }));
    const definition = { steps: [] };
    for (const [reverse, expected, compare] of [[false, item.ascending, ascending], [true, item.descending, descending]] as const) {
      const report = responseReport(definition, responses, { search: "", sort: "", descending: reverse }, fixture.cases[0]!.words);
      expect(report.matched).toEqual(expected);
      expect(report.matched).toEqual(responses.map((_, index) => index).sort((a, b) => compare(responses[a]!.submittedAt, responses[b]!.submittedAt) || a - b));
    }
  });
  test("finite extremes stay finite and count every response", () => {
    const definition = { steps: [{ blocks: [{ id: "n", label: "N", kind: "number" }] }] };
    for (const item of fixture.extremeNumbers) {
      const responses = item.values.map((value, index) => ({ id: `${index}`, submittedAt: index, answers: [{ questionId: "n", label: "N", kind: "number", value }] }));
      const summary = responseReport(definition, responses, { search: "", sort: "", descending: false }, fixture.cases[0]!.words).questions[0]!;
      expect(summary.number!.average).toBe(item.average);
      expect(summary.number!.median).toBe(item.median);
      expect(summary.bars.map(bar => bar.count)).toEqual(item.counts);
      expect(summary.bars.every(bar => !/Infinity|NaN/.test(bar.label))).toBe(true);
      expect(summary.bars.every(bar => bar.label.length < 80)).toBe(true);
      expect(new Set(summary.bars.map(bar => bar.label)).size).toBe(summary.bars.length);
      if (item.labels) expect(summary.bars.map(bar => bar.label)).toEqual(item.labels);
    }
  });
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
