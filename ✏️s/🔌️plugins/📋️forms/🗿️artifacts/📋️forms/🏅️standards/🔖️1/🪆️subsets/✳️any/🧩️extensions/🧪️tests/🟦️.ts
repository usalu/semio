import {parseFormsJsonQuestion,parseFormsJsonValue,formsValueJsonProjection} from "../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import assert from "node:assert/strict";
import Ajv from "ajv";
import vectors from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import contributionVectors from "./🧫️fixtures/🔣️contribution.json";
import contributionSchema from "../🧬️schema/🔣️contribution.json";
import { questionKindLabel, questionKindRegistry } from "../🟦️.ts";
import registryVectors from "./🧫️fixtures/🔣️registry.json";
import { answerError } from "../../🧬️schema/✅️validation/🟦️.ts";
import { answerText, definitionColumns } from "../../🧬️schema/📨️response/📊️report/🟦️.ts";
import { extensionRenderPayload } from "../🟦️.ts";
import type { FormQuestion, DslValue } from "../../🧬️schema/🧱️form-model/🟦️.ts";

/** 🧩️ Extension inputs preserve authored routing and exact answers across render surfaces. */
export function testFormsExtensionInputs(): void {
  const validate = new Ajv().compile(schema);
  for (const item of vectors.cases) {
    const result = extensionRenderPayload(parseFormsJsonQuestion(item.question), Object.fromEntries(Object.entries(item.values).map(([key,value])=>[key,parseFormsJsonValue(value)])), "forms-play", item.target as Parameters<typeof extensionRenderPayload>[3], item.interactive);
    const transport={...result,params:formsValueJsonProjection(result.params),authoredParams:formsValueJsonProjection(result.authoredParams)};
    assert.equal(validate(transport), true, JSON.stringify(validate.errors));
    assert.deepEqual(transport, item.expected, item.name);
  }
  for (const item of vectors.invalid) assert.equal(validate(item.payload), false, item.name);
  const validateContribution = new Ajv().compile(contributionSchema);
  assert.equal(validateContribution(contributionVectors.payload), true, JSON.stringify(validateContribution.errors));
  for (const item of contributionVectors.cases) {
    assert.equal(questionKindLabel(contributionVectors.payload, item.terminology as "native" | "reuse", item.locale as "en" | "de"), item.expected);
  }
  for (const terminology of ["native", "reuse"]) for (const locale of ["en", "de"]) {
    const incomplete = structuredClone(contributionVectors.payload);
    delete (incomplete.label as Record<string, Record<string, string>>)[terminology]![locale];
    assert.equal(validateContribution(incomplete), false);
  }
  assert.equal(validateContribution({ ...contributionVectors.payload, label: "Building Component" }), false);
}

/** 🚨️ Contributions resolve by plugin id, and every refused one is named; Ajv decides independently which payloads are valid. */
export function testFormsQuestionKindRegistry(): void {
  const registry = questionKindRegistry(registryVectors.contributions);
  assert.deepEqual(registry.kinds.map(row => ({ pluginId: row.pluginId, questionKind: row.contribution.questionKind })), registryVectors.expected.kinds);
  assert.deepEqual(registry.problems, registryVectors.expected.problems);
  const validate = new Ajv().compile(contributionSchema);
  for (const entry of registryVectors.contributions.filter(row => row.topicContribution.topic === "forms.questionKind")) {
    const refused = registryVectors.expected.problems.some(problem => problem.code === "invalid" && problem.pluginId === entry.pluginId);
    const payload = entry.topicContribution.payload as { defaultValueJson?: string };
    const listDefault = typeof payload.defaultValueJson === "string" && Array.isArray(JSON.parse(payload.defaultValueJson));
    assert.equal(validate(payload) && !listDefault, !refused, `${entry.pluginId}: ${JSON.stringify(validate.errors)}`);
  }
}

/** ✅️ Extension answers are parameter objects, validated and shown as readable pairs. */
export function testFormsExtensionAnswers(): void {
  for (const item of registryVectors.answers) {
    const question = parseFormsJsonQuestion({ id: "q", label: "Q", kind: item.kind, required: item.required });
    assert.equal(answerError(question, parseFormsJsonValue(item.value))?.code ?? null, item.code, item.name);
  }
  for (const item of registryVectors.texts) {
    const [column] = definitionColumns({ steps: [{ blocks: [{ id: "q", label: "Q", kind: item.kind }] }] });
    assert.equal(answerText(column!, item.value, { yes: "Yes", no: "No", signature: "Signed", dayFirst: false }), item.expected, item.name);
  }
}
