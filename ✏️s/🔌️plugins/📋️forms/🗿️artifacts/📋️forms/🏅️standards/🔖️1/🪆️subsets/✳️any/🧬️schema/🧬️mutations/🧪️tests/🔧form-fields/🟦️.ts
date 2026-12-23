/** 🔧️ Page-condition and form-setting events against the shared definitions, checked independently with fast-json-patch and Ajv. */
import assert from "node:assert/strict";
import Ajv from "ajv";
import { applyPatch, type Operation } from "fast-json-patch";
import fixture from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔧form-fields/🔣️.json";
import conditionSchema from "../../🚦change-step-condition/🧬️schema/🔣️.json";
import settingSchema from "../../🔧change-form-setting/🧬️schema/🔣️.json";
import { applyChangeStepCondition, inverseChangeStepCondition } from "../../🚦change-step-condition/🦠️mutation/🟦️.ts";
import { applyChangeFormSetting, inverseChangeFormSetting } from "../../🔧change-form-setting/🦠️mutation/🟦️.ts";
import { parseFormsJsonDefinition, formsDefinitionJson, parseFormsJsonCondition, formsConditionJson } from "../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

export function testFormsFormFieldEvents(): void {
  const ajv = new Ajv({ strict: false });
  const schemas = { changeStepCondition: ajv.compile(conditionSchema), changeFormSetting: ajv.compile(settingSchema) };
  for (const test of fixture.cases) {
    const before = parseFormsJsonDefinition(fixture.definition);
    for (const event of [test.mutation, ...(test.inverse ? [test.inverse] : [])]) assert.ok(schemas[event.mutation as keyof typeof schemas](event), test.name);
    const oracle = applyPatch(structuredClone(fixture.definition), test.patch as Operation[], true, false).newDocument;
    assert.deepEqual(oracle, test.after, test.name);
    const { mutation, ...payload } = test.mutation as { mutation: string } & Record<string, unknown>;
    const condition = (value: unknown) => value === null ? null : parseFormsJsonCondition(value);
    if (mutation === "changeStepCondition") {
      const expected = payload.expected as { value: unknown } | undefined;
      const change = { id: payload.id as string, newCondition: condition(payload.newCondition), ...(expected ? { expected: { value: condition(expected.value) } } : {}) };
      if (test.outcome === "mutation.target-mismatch") { assert.throws(() => applyChangeStepCondition(before, change), { message: test.outcome }, test.name); continue; }
      assert.deepEqual(formsDefinitionJson(applyChangeStepCondition(before, change)), formsDefinitionJson(parseFormsJsonDefinition(test.after)), test.name);
      const json = (value: ReturnType<typeof condition>) => value === null ? null : formsConditionJson(value);
      assert.deepEqual(inverseChangeStepCondition(before, change).map(entry => ({ mutation, id: entry.id, newCondition: json(entry.newCondition), expected: { value: json(entry.expected!.value) } })), [test.inverse], test.name);
    } else {
      const change = payload as unknown as Parameters<typeof applyChangeFormSetting>[1];
      if (test.outcome === "mutation.target-mismatch") { assert.throws(() => applyChangeFormSetting(before, change), { message: test.outcome }, test.name); continue; }
      assert.deepEqual(formsDefinitionJson(applyChangeFormSetting(before, change)), formsDefinitionJson(parseFormsJsonDefinition(test.after)), test.name);
      assert.deepEqual(inverseChangeFormSetting(before, change).map(entry => ({ mutation, ...entry })), [test.inverse], test.name);
    }
  }
}
