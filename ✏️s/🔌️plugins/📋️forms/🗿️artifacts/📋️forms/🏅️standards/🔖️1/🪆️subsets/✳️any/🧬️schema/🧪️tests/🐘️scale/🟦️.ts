/** 🐘️ Work-bound laws on large forms and response sets: they count what is opened, never how long it takes. fast-json-patch and d3-array are the independent oracles. */
import { describe, expect, test } from "bun:test";
import { rollup } from "d3-array";
import { applyPatch } from "fast-json-patch";
import fixture from "./🧫️fixtures/🔣️.json";
import { largeForm, manyResponses, responseForm } from "./🏭️generator/🟦️.ts";
import type { FormsDefinition } from "../../📝️definition/🟦️.ts";
import { applyResponseEvent, inverseResponseEvent, type FormsResponse } from "../../📨️response/🟦️.ts";
import { reportSteps, type ReportResponse } from "../../📨️response/📊️report/🟦️.ts";
import { stepErrors } from "../../✅️validation/🟦️.ts";
import { navigate, type AnswerState } from "../../../✍️answering/🟦️.ts";

/** 🔎️ A definition that records which pages had their questions read. */
function watched(definition: FormsDefinition): { definition: FormsDefinition; read: Set<number> } {
  const read = new Set<number>();
  const steps = definition.steps.map((step, index) => Object.defineProperty({ ...step }, "blocks", { enumerable: true, get: () => (read.add(index), step.blocks) }));
  return { definition: { ...definition, steps }, read };
}

/** 🔎️ Responses that record which of them were opened beyond their identity. */
function sealed(responses: FormsResponse[]): { responses: FormsResponse[]; opened: Set<number> } {
  const opened = new Set<number>();
  return { opened, responses: responses.map((response, index) => new Proxy(response, { get: (target, key) => (key !== "id" && opened.add(index), Reflect.get(target, key)) })) };
}

const plain = (value: unknown) => JSON.parse(JSON.stringify(value, (_, item) => (typeof item === "bigint" ? Number(item) : item)));
const words = { yes: "Yes", no: "No", signature: "Signature", dayFirst: false };

describe("forms work bounds", () => {
  test("the generators build the shared large form and response set", () => {
    const expected = fixture.expect.form, form = largeForm(fixture.form), questions = form.steps.flatMap(step => step.blocks);
    expect([form.steps.length, questions.length, form.steps.at(-1)!.id, questions.at(-1)!.id]).toEqual([expected.pages, expected.questions, expected.lastPageId, expected.lastQuestionId]);
    expect(Object.fromEntries(rollup(questions, group => group.length, question => question.kind))).toEqual(expected.kindCounts);
    const conditional = questions.filter(question => question.condition);
    expect([conditional.length, conditional[3]!.id, plain(conditional[3]!.condition).expr.name]).toEqual([expected.conditionalQuestions, expected.conditionalSample.id, expected.conditionalSample.reads]);
    const responses = manyResponses(fixture.responses), last = responses.at(-1)!;
    expect([responses.length, last.id, last.submittedAt]).toEqual([fixture.expect.responses.count, fixture.expect.responses.lastId, fixture.expect.responses.lastSubmittedAt]);
  });

  test("a step change reads only the pages it moves between, however long the form is", () => {
    for (const pages of [10, fixture.form.pages]) {
      for (const [command, expected] of [["next", [5]], ["previous", [4, 5]]] as const) {
        const { definition, read } = watched(largeForm({ ...fixture.form, pages }));
        const state: AnswerState = { started: true, currentStepIndex: 5 };
        const moved = navigate(definition, state, {}, command, new Set(), index => [definition.steps[index]!.blocks]);
        expect(moved).toMatchObject({ currentStepIndex: command === "next" ? 6 : 4 });
        expect([...read].sort()).toEqual([...expected]);
      }
    }
  });

  test("validating a keystroke asks only for the answers of its page", () => {
    const form = largeForm(fixture.form), step = form.steps[50]!, asked = new Set<string>();
    const values = new Proxy({}, { get: (_, key) => (asked.add(String(key)), undefined), getOwnPropertyDescriptor: (_, key) => (asked.add(String(key)), undefined) });
    stepErrors(step, values);
    const own = new Set(step.blocks.map(question => question.id));
    expect([...asked].filter(id => !own.has(id))).toEqual([]);
  });

  test("committing one response opens no stored response", () => {
    const stored = sealed(manyResponses(fixture.responses)), added = { ...manyResponses({ ...fixture.responses, count: 1 })[0]!, id: "added" };
    const after = applyResponseEvent(stored.responses, { mutation: "commitResponse", response: added });
    expect(stored.opened.size).toBe(0);
    const oracle = applyPatch({ ids: stored.responses.map(response => response.id) }, [{ op: "add", path: "/ids/-", value: "added" }]).newDocument;
    expect(after.map(response => response.id)).toEqual(oracle.ids);
    expect(applyResponseEvent(after, { mutation: "discardResponse", id: "added" }).length).toBe(stored.responses.length);
    expect(stored.opened.size).toBe(0);
  });

  test("a repeated or retracted response opens only itself", () => {
    const responses = manyResponses(fixture.responses), stored = sealed(responses), target = 5_000;
    expect(applyResponseEvent(stored.responses, { mutation: "commitResponse", response: responses[target]! })).toBe(stored.responses);
    expect([...stored.opened]).toEqual([target]);
    expect(inverseResponseEvent(stored.responses, { mutation: "discardResponse", id: responses[target]!.id })).toEqual([{ mutation: "commitResponse", response: responses[target]!, index: target, restore: true }]);
    expect([...stored.opened]).toEqual([target]);
  });

  test("statistics open one response per step and stop on demand", () => {
    const responses = manyResponses(fixture.responses).map(response => plain(response) as FormsResponse);
    const reads = sealed(responses.map(response => ({ ...response, answers: response.answers.map(answer => ({ ...answer, value: (answer.value as never as { value?: unknown; items?: { value: unknown }[] }).items?.map(item => item.value) ?? (answer.value as never as { value: unknown }).value })) })) as never);
    const steps = reportSteps(responseForm(fixture.responses), reads.responses as never as ReportResponse[], { search: "", sort: "", descending: false }, words);
    for (let done = 1; done <= 3; done++) expect([steps.next().value, reads.opened.size]).toEqual([done, done]);
    let step = steps.next();
    while (!step.done) step = steps.next();
    const expected = fixture.expect.responses;
    expect(step.value.matched.length).toBe(expected.count);
    expect(step.value.questions[0]!.bars.map(bar => bar.count)).toEqual(expected.firstChoiceCounts);
    expect(step.value.questions[1]!.bars.map(bar => bar.count)).toEqual(expected.ratingCounts);
    expect(step.value.questions[3]!.bars[0]!.count).toBe(expected.yes);
  });
});
