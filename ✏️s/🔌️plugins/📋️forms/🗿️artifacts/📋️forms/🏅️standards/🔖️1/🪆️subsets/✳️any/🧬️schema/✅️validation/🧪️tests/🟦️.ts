import {parseFormsJsonCondition,parseFormsJsonDefinition,parseFormsJsonQuestion,parseFormsJsonValue,formsValueJsonProjection} from "../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
/** 🧪️ Shared answer, pattern and visibility contracts checked independently with Ajv, ajv-formats and the platform RegExp. */
import assert from "node:assert/strict";
import Ajv from "ajv";
import addFormats from "ajv-formats";
import Decimal from "decimal.js";
import fixture from "../../../🧪️tests/🧫️fixtures/✅️validation/🔣️answers.json";
import patterns from "../../../🧪️tests/🧫️fixtures/✅️validation/🔣️patterns.json";
import visibility from "../../../🧪️tests/🧫️fixtures/✅️validation/🔣️visibility.json";
import { answerError, initialAnswer, stepErrors } from "../🟦️.ts";
import { compilePattern, patternMatches } from "../🔤️pattern/🟦️.ts";
import { effectiveValues, evaluateCondition, visibleQuestions } from "../../🧮️condition/🟦️.ts";
import type { DslValue } from "../../🧱️form-model/🟦️.ts";

const answers = (values: object) => Object.fromEntries(Object.entries(values).map(([key, value]) => [key, parseFormsJsonValue(value)]));

export function testFormsValidation(): void {
  const ajv = new Ajv({ multipleOfPrecision: 10 });
  addFormats(ajv, { keywords: true });
  ajv.addFormat("hour-minute", { type: "string", validate: /^([01]\d|2[0-3]):[0-5]\d$/, compare: (left: string, right: string) => left.localeCompare(right) });
  for (const test of fixture.cases) {
    const actual = answerError(parseFormsJsonQuestion(test.question), parseFormsJsonValue(test.value));
    assert.equal(actual?.code ?? null, test.error, test.name);
    assert.equal(actual?.bound ?? null, (test as { bound?: number | string }).bound ?? null, test.name);
    if (!["required", "type"].includes(test.error ?? "")) assert.equal(actual === null, ajv.validate(test.oracle, test.value), test.name);
  }
  for (const { url, valid } of [...fixture.urlPortCases, ...fixture.urlHostCases]) {
    let oracle = true;
    try { new URL(url); } catch { oracle = false; }
    assert.equal(oracle, valid, url);
    assert.equal(answerError(parseFormsJsonQuestion({ id: "q", label: "Website", kind: "url" }), parseFormsJsonValue(url)) === null, valid, url);
  }
  const exact = Decimal.clone({ precision: 40 });
  for (const { name, value, min, max, step, error } of fixture.integerCases) {
    const decimal = new exact(value);
    const outside = (min !== undefined && decimal.lt(min)) || (max !== undefined && decimal.gt(max));
    const betweenSteps = step !== undefined && !decimal.minus(min ?? 0).mod(step).isZero();
    assert.equal(outside ? "range" : betweenSteps ? "step" : null, error, name);
    const answer: DslValue = { kind: value.startsWith("-") ? "signed" : "unsigned", value: BigInt(value) };
    for (const kind of ["number", "slider", "vector"]) {
      const question = parseFormsJsonQuestion({
        id: "q", label: "Question", kind,
        ...(kind === "vector" ? { fields: [{ key: "x" }] } : {}),
        ...(min === undefined ? {} : { min }), ...(max === undefined ? {} : { max }), ...(step === undefined ? {} : { step }),
      });
      assert.equal(answerError(question, kind === "vector" ? { kind: "array", items: [answer] } : answer)?.code ?? null, error, name);
    }
  }
  assert.deepEqual(initialAnswer(parseFormsJsonQuestion({ id: "q", label: "q", kind: "slider", min: 2 })), { kind: "null" });
  assert.deepEqual(initialAnswer(parseFormsJsonQuestion({ id: "q", label: "q", kind: "boolean", default: false })), { kind: "boolean", value: false });
}

export function testFormsPatterns(): void {
  for (const { pattern, inputs, expected } of patterns.matches) {
    const oracle = new RegExp(`^(?:${pattern})$`, "u"), compiled = compilePattern(pattern);
    assert.deepEqual(inputs.map(input => oracle.test(input)), expected, pattern);
    assert.deepEqual(inputs.map(input => patternMatches(compiled, input)), expected, pattern);
  }
  for (const pattern of [...patterns.refused, ...patterns.overBounds]) assert.throws(() => compilePattern(pattern), pattern);
}

export function testFormsVisibilityLaws(): void {
  for (const test of visibility.expressions) assert.deepEqual(evaluateCondition(parseFormsJsonCondition(test.expr), answers(test.values)), { kind: "boolean", value: test.result }, test.name);
  const { steps } = parseFormsJsonDefinition({ steps: visibility.steps });
  for (const scenario of visibility.scenarios) {
    const effective = effectiveValues(steps, answers(scenario.values));
    assert.deepEqual(Object.fromEntries(Object.entries(effective).map(([key, value]) => [key, formsValueJsonProjection(value as DslValue)])), scenario.effective, scenario.name);
    assert.deepEqual(Object.fromEntries(steps.map(step => [step.id, visibleQuestions(step, effective).map(question => question.id)])), scenario.shown, scenario.name);
    assert.deepEqual(steps.flatMap(step => stepErrors(step, effective)).map(error => error.questionId), scenario.errors, scenario.name);
  }
}
