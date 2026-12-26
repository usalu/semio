/** 🏃️ Registers the question-edit and inspection vectors with the test runner and checks each new kind's starting question. */
import { expect, test } from "bun:test";
import { testFormsQuestionPatches } from "../🔬️patches/🟦️.ts";
import { testFormsInspectionAuthoring } from "../../../📌️panels/🔍️inspection/🧪️tests/🔬️authoring/🟦️.ts";
import { defaultQuestionForKind } from "../../🟦️.ts";
import { testFormsConfig } from "../../../../🎚️config/🧪️tests/🟦️.ts";
import { FORM_BUILTIN_KINDS, answerError, initialAnswer } from "../../../../../../../../🟦️.ts";

test("question and choice edits match the shared vectors", testFormsQuestionPatches);
test("inspection fields match the shared vectors", testFormsInspectionAuthoring);
test("the config vectors match the schema and parser", testFormsConfig);
test("no new question arrives answered", () => {
  for (const kind of FORM_BUILTIN_KINDS) {
    const question = defaultQuestionForKind(kind, "q");
    expect(question.default).toBeUndefined();
    if (kind !== "note" && kind !== "image" && kind !== "vector") expect(answerError(question, initialAnswer(question))).toBeNull();
  }
});

import numericDefault from "../🧫️fixtures/🔣️numeric-default.json";
import {patchQuestion} from "../../🟦️.ts";
import {parseFormsJsonValue,formsValueJson} from "../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

test("numeric default text is preserved through authoring",()=>{
 const question=defaultQuestionForKind("number","q");
 for(const row of numericDefault){
  const patch=()=>patchQuestion(question,"default",parseFormsJsonValue(row.input));
  if(row.error){expect(patch,row.input).toThrow(row.error);continue;}
  if(row.expected===undefined)throw new Error("missing expected default");
  const result=patch();expect(result.default===undefined?"null":formsValueJson(result.default),row.input).toBe(row.expected);
 }
});
