import { parseFormsJsonDefinition, parseFormsJsonCondition, formsConditionJson, parseFormsJsonValue } from "../../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import assert from "node:assert/strict";
import Ajv from "ajv";
import { applyPatch, compare } from "fast-json-patch";
import fixtures from "../🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import { conditionIssues, conditionRule, conditionSentence, patchCondition, renamedOptionConditions, ruleExpression, type ConditionTarget } from "../../🟦️.ts";
import { evaluateCondition } from "../../../../../🧬️schema/🧮️condition/🟦️.ts";

type Json = Record<string, any>;
const clone = <T,>(value: T): T => structuredClone(value);

/** 📄️ The shared form with `condition` stored on the target. */
function form(conditions: Record<string, unknown>): Json[] {
  const steps = clone(fixtures.steps) as Json[];
  for (const step of steps) for (const node of [step, ...step.blocks]) if (conditions[node.id]) node.condition = clone(conditions[node.id]);
  return steps;
}
const targetId = (target: Json): string => target.question ?? target.step;
const parsed = (steps: Json[]) => parseFormsJsonDefinition({ steps }).steps;

/** 🧪️ Rule edits, diagnostics, sentences, meanings and option renames agree with the shared vectors and independent patch application. */
export function testFormsVisibility(): void {
  const validate = new Ajv({ strict: true }).compile(schema);
  for (const item of fixtures.edits as Json[]) {
    const conditions = item.before === null ? {} : { [targetId(item.target)]: item.before };
    const steps = parsed(form(conditions));
    const run = () => patchCondition(steps, item.target as ConditionTarget, item.path, item.action, item.value);
    if (item.error) { assert.throws(run, { message: item.error }, item.name); continue; }
    assert.equal(validate({ path: item.path, action: item.action, value: item.value }), true, item.name);
    const result = run(), actual = result === null ? null : formsConditionJson(result);
    assert.deepEqual(actual, item.after, item.name);
    const before = { condition: item.before }, after = { condition: item.after };
    assert.deepEqual({ condition: actual }, applyPatch(clone(before), compare(before, after)).newDocument, item.name);
    assert.deepEqual(parsed(form(conditions)), steps, `${item.name} leaves the form untouched`);
  }
  for (const item of fixtures.issues as Json[]) assert.deepEqual(conditionIssues(parsed(form({ [targetId(item.target)]: item.condition })), item.target as ConditionTarget), item.issues, item.name);
  const steps = parsed(form({}));
  for (const item of fixtures.sentences as Json[]) {
    const condition = item.condition === null ? undefined : parseFormsJsonCondition(item.condition);
    assert.equal(conditionSentence(steps, condition, false), item.en);
    assert.equal(conditionSentence(steps, condition, true), item.de);
    if (condition) assert.deepEqual(formsConditionJson(ruleExpression(conditionRule(condition))), item.condition, "reading and writing a rule changes nothing");
  }
  for (const item of fixtures.semantics as Json[]) {
    const values = Object.fromEntries(Object.entries(item.answers).map(([key, value]) => [key, parseFormsJsonValue(value)]));
    assert.deepEqual(evaluateCondition(parseFormsJsonCondition(item.expr), values), { kind: "boolean", value: item.shown }, JSON.stringify(item));
  }
  for (const item of fixtures.renames as Json[]) {
    const before = form(item.conditions);
    const changes = renamedOptionConditions(parsed(before), item.question, item.old, item.new);
    const changed = Object.fromEntries(changes.map(change => [targetId(change.target as Json), formsConditionJson(change.condition)]));
    assert.deepEqual(changed, item.changed, item.name);
    const expected = form({ ...item.conditions, ...item.changed });
    assert.deepEqual(form({ ...item.conditions, ...changed }), applyPatch(clone(before), compare(before, expected)).newDocument, item.name);
  }
}
