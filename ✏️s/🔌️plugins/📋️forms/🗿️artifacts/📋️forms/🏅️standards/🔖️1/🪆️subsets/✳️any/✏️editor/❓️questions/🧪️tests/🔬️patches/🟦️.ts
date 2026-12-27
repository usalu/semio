import {parseFormsJsonQuestion,formsQuestionJson,parseFormsJsonValue,parseFormsJsonCondition} from "../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import assert from "node:assert/strict";
import { applyPatch, compare } from "fast-json-patch";
import fixture from "../🧫️fixtures/🔣️patches.json";
import choices from "../🧫️fixtures/🔣️choices.json";
import seeds from "../🧫️fixtures/🔣️seeds.json";
import choiceSchema from "../../🧬️schema/🔣️choice-edit.json";
import Ajv from "ajv";
import { defaultQuestionForKind, localizedSeed, localizeSeedQuestion, patchChoice, patchQuestion } from "../../🟦️.ts";
import type { FormQuestion, DslValue } from "../../../../🧬️schema/🧱️form-model/🟦️.ts";

/** 🧪️ Validated field edits match shared vectors and independent JSON Patch application. */
export function testFormsQuestionPatches(): void {
  for (const [english, german] of Object.entries(seeds.german)) assert.deepEqual([localizedSeed(english, true), localizedSeed(english, false)], [german, english]);
  for (const kind of ["text", "single", "matrix", "scale", "note"]) {
    const question = defaultQuestionForKind(kind, "q");
    assert.equal(localizeSeedQuestion(question, true).label, (seeds.german as Record<string, string>)[question.label]);
    assert.deepEqual(localizeSeedQuestion(question, false), question);
  }
  for (const item of fixture.cases) {
    const before = parseFormsJsonQuestion(item.before);
    if ("error" in item) {
      assert.throws(() => patchQuestion(before, item.field, ((item.field==="default"||item.field==="params")&&item.value!==null?parseFormsJsonValue(item.value):item.field==="condition"&&item.value!==null?parseFormsJsonCondition(item.value):item.value)), { message: item.error }, item.name);
    } else {
      const actual = patchQuestion(before, item.field, ((item.field==="default"||item.field==="params")&&item.value!==null?parseFormsJsonValue(item.value):item.field==="condition"&&item.value!==null?parseFormsJsonCondition(item.value):item.value));
      assert.deepEqual(formsQuestionJson(actual), item.after, item.name);
      assert.deepEqual(formsQuestionJson(actual), applyPatch(structuredClone(item.before), compare(item.before, item.after)).newDocument, item.name);
    }
    assert.deepEqual(formsQuestionJson(before), item.before, "patch leaves the input untouched");
  }
  const validate = new Ajv().compile(choiceSchema);
  for (const item of choices.cases) {
    const original = structuredClone(item.before);
    const before = parseFormsJsonQuestion(item.before);
    const edit = { option: item.option, field: item.field, value: item.value };
    assert.equal(validate(edit), true, JSON.stringify(validate.errors));
    if ("error" in item) assert.throws(() => patchChoice(before, edit), { message: item.error }, item.name);
    else {
      const actual = patchChoice(before, edit);
      assert.deepEqual(formsQuestionJson(actual), item.after, item.name);
      assert.deepEqual(formsQuestionJson(actual), applyPatch(structuredClone(item.before), compare(item.before, item.after)).newDocument, item.name);
    }
    assert.deepEqual(formsQuestionJson(before), original, "choice edit leaves the parsed input untouched");
    assert.deepEqual(item.before, original, "choice edit leaves the JSON input untouched");
  }
}
