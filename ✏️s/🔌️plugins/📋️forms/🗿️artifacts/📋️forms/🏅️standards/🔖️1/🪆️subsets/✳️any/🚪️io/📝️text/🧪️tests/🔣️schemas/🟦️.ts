/** 🔣️ The Forms JSON Schemas, GraphQL, proto and fixtures agree with the TypeScript types, with Ajv and graphql as independent oracles. */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "bun:test";
import Ajv from "ajv";
import { parse as parseGraphql } from "graphql";
import { artifactReferenceSchema, artifactChildSchema } from "@semio-tech/framework/schema/artifact-reference";
import { declaredChildDialectSchema } from "@semio-tech/framework/schema/oracles/document";
import { ioSchema } from "@semio-tech/framework/io/schema";
import { mutationInputDefs } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🟦️.ts";
import { testFormsDocumentContractOracle, testFormsDesignImport, testFormsMutationSchemas } from "../../../../🧬️schema/🧪️tests/🪪️document/🟦️.ts";
import { testFormsValidation, testFormsPatterns, testFormsVisibilityLaws } from "../../../../🧬️schema/✅️validation/🧪️tests/🟦️.ts";
import { testFormsAnswerDrift, testFormsResponses, testFormsSubmission } from "../../../../🧬️schema/📨️response/🧪️tests/🔬️events/🟦️.ts";
import { testFormsFormFieldEvents } from "../../../../🧬️schema/🧬️mutations/🧪️tests/🔧form-fields/🟦️.ts";
import "../../../../🧬️schema/🧪️tests/🧪️change-block-field/🟦️.ts";
import definitionSchema from "../../../../🧬️schema/📝️definition/🔣️.json";
import responseSchema from "../../../../🧬️schema/📨️response/🔣️.json";
import validationSchema from "../../../../🧬️schema/✅️validation/🔣️.json";
import artifactSchema from "../../../../🧬️schema/🔣️.json";
import diffSchema from "../../../../🧬️schema/🔺️diff/🔣️.json";
import mutationsSchema from "../../../../🧬️schema/🧬️mutations/🔣️.json";
import fixture from "../../../../🧪️tests/🧫️fixtures/🔬️contract/🔤️text/🔣️.json";
import answers from "../../../../🧪️tests/🧫️fixtures/✅️validation/🔣️answers.json";
import { FORM_BUILTIN_KINDS } from "../../../../🧬️schema/🧱️form-model/🟦️.ts";
import * as validation from "../../../../🧬️schema/✅️validation/🟦️.ts";
import { parseFormsJsonArtifact, formsArtifactJson, formsDiffJson } from "../../📸️snapshot/🔣️json/🟦️.ts";
import { parseFormsJsonDiff } from "../../🔺️diff/🔣️json/🟦️.ts";
import { parseFormsJsonChangeBlockField } from "../../🧬️mutations/🎛️change-block-field/🔣️json/🟦️.ts";
import { formsChangeStepConditionJson, parseFormsJsonChangeFormSetting, parseFormsJsonChangeStepCondition } from "../../🧬️mutations/🔣️json/🟦️.ts";

type Json = Record<string, any>;
const root = fileURLToPath(new URL("../../../..", import.meta.url));
const read = (path: string) => readFileSync(`${root}/${path}`, "utf8");
const leaves = (): Json[] => readdirSync(`${root}/🧬️schema/🧬️mutations`, { withFileTypes: true }).flatMap(entry => {
  if (!entry.isDirectory()) return [];
  try { return [JSON.parse(read(`🧬️schema/🧬️mutations/${entry.name}/🧬️schema/🔣️.json`))]; } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return []; throw error; }
});
const childSchema = declaredChildDialectSchema("https://json.schemas.assets.semio-tech.com/s/stdio/semio/v1/base/child.json", artifactChildSchema.$id, { value: { artifactKind: "s.stdio.semio", standard: "v1", subset: "value" }, table: { artifactKind: "s.stdio.semio", standard: "v1", subset: "table" } });
function oracle(): Ajv {
  const ajv = new Ajv({ strict: false, allErrors: true });
  for (const schema of [artifactReferenceSchema, ioSchema, artifactChildSchema, childSchema, definitionSchema, responseSchema, ...leaves()]) ajv.addSchema(schema);
  return ajv;
}
const valid = (ajv: Ajv, schema: object | string, value: unknown) => {
  const validate = typeof schema === "string" ? ajv.getSchema(schema)! : ajv.compile(schema);
  assert.equal(validate(value), true, JSON.stringify(validate.errors));
};
const sorted = (values: Iterable<string>) => [...new Set(values)].sort();
const definitions = definitionSchema.$defs as Json;
const blocks = fixture.document.definition.steps.flatMap(step => step.blocks) as Json[];
const expressions = (value: unknown): string[] => !value || typeof value !== "object" ? [] : [...("kind" in value && !("id" in value) ? [(value as Json).kind as string] : []), ...Object.entries(value).filter(([key]) => !("kind" in value && (value as Json).kind === "const" && key === "value")).flatMap(([, member]) => expressions(member))];

test("the shared document with every field passes Ajv and round-trips through the TypeScript types", () => {
  const ajv = oracle();
  valid(ajv, artifactSchema, fixture.document);
  assert.deepEqual(formsArtifactJson(parseFormsJsonArtifact(fixture.document)), fixture.document);
});

test("the shared document uses every declared field, kind, expression and setting", () => {
  assert.deepEqual(sorted(blocks.map(block => block.kind)), sorted(FORM_BUILTIN_KINDS));
  assert.deepEqual(sorted(blocks.flatMap(Object.keys)), sorted(Object.keys(definitions.Question.properties)));
  assert.deepEqual(sorted(blocks.flatMap(block => Object.keys(block.rules ?? {}))), sorted(Object.keys(definitions.Question.properties.rules.properties)));
  assert.deepEqual(sorted(expressions(fixture.document.definition)), sorted(definitions.Expression.oneOf.map((variant: Json) => variant.properties.kind.const)));
  assert.deepEqual(sorted(Object.keys(fixture.document.definition.settings)), sorted(Object.keys(definitionSchema.properties.settings.properties)));
});

test("every answer shape of the shared response matches its declared shape and its bounds match the types", () => {
  const ajv = oracle(), shapes: Record<string, string> = { single: "SingleAnswer", multi: "MultiAnswer", ranking: "RankingAnswer", matrix: "MatrixAnswer", rating: "RatingAnswer", scale: "ScaleAnswer", time: "TimeAnswer", dateTime: "DateTimeAnswer", signature: "SignatureAnswer", file: "FileAnswer" };
  for (const answer of fixture.document.responses[0]!.answers) if (shapes[answer.kind]) valid(ajv, `${responseSchema.$id}#/$defs/${shapes[answer.kind]}`, answer.value);
  const shape = responseSchema.$defs;
  assert.equal(shape.SignatureAnswer.properties.width.maximum, validation.FORMS_SIGNATURE_MAX_EXTENT);
  assert.equal(shape.SignatureAnswer.properties.strokes.maxItems, validation.FORMS_SIGNATURE_MAX_STROKES);
  assert.equal(shape.FileAnswer.properties.size.maximum, validation.FORMS_FILE_MAX_BYTES);
  assert.equal(shape.FileAnswer.properties.name.maxLength, validation.FORMS_FILE_NAME_MAX_LENGTH);
  assert.equal(shape.OtherAnswer.properties.other.maxLength, validation.FORMS_TEXT_MAX_LENGTH);
  assert.equal(shape.RatingAnswer.maximum, validation.FORMS_RATING_MAX);
});

test("every answer error of the shared cases matches the declared error", () => {
  const validate = oracle().compile(validationSchema);
  const source = read("🧬️schema/✅️validation/🟦️.ts").match(/type AnswerErrorCode = ([^;]+);/)![1]!;
  assert.deepEqual(validationSchema.properties.code.enum, [...source.matchAll(/"(\w+)"/g)].map(match => match[1]));
  for (const item of answers.cases) if (item.error) assert.equal(validate({ questionId: item.question.id, code: item.error }), true, item.name);
});

test("every mutation passes the union schema and every declared tag and setting is covered", () => {
  const ajv = oracle(), union = ajv.compile(mutationsSchema);
  for (const mutation of fixture.mutations as Json[]) assert.equal(union(mutation), true, `${JSON.stringify(mutation)} ${JSON.stringify(union.errors)}`);
  const tags = mutationsSchema.oneOf.map(entry => leaves().find(leaf => leaf.$id === entry.$ref)!).map(leaf => (leaf.properties ?? leaf.oneOf[0].properties).mutation.const as string);
  assert.deepEqual(sorted(fixture.mutations.map(mutation => mutation.mutation)), sorted(tags));
  const settings = leaves().find(leaf => leaf.title === "ChangeFormSetting")!.oneOf.map((variant: Json) => variant.properties.setting.const);
  assert.deepEqual(sorted((fixture.mutations as Json[]).flatMap(mutation => mutation.setting ?? [])), sorted(settings));
  for (const mutation of fixture.mutations as Json[]) {
    if (mutation.mutation === "changeFormSetting") assert.deepEqual({ mutation: mutation.mutation, ...parseFormsJsonChangeFormSetting(mutation) }, mutation);
    if (mutation.mutation === "changeStepCondition") assert.deepEqual(formsChangeStepConditionJson(parseFormsJsonChangeStepCondition(mutation)), mutation);
    if (mutation.mutation === "changeBlockField") parseFormsJsonChangeBlockField(mutation);
  }
});

test("the delta of page and form fields passes Ajv and the TypeScript parser", () => {
  valid(oracle(), diffSchema, fixture.diff);
  assert.deepEqual(formsDiffJson(parseFormsJsonDiff(fixture.diff)), fixture.diff);
});

test("every mutation input of the new events has a widget and English and German labels", () => {
  const byId = new Map<string, object>([[definitionSchema.$id, definitionSchema], [responseSchema.$id, responseSchema]]);
  for (const leaf of leaves().filter(leaf => ["ChangeStepCondition", "ChangeFormSetting", "ChangeBlockField"].includes(leaf.title))) assert.ok(mutationInputDefs(leaf, id => byId.get(id)).length > 0, leaf.title);
});

test("every definition field has a role, both labels, a group and an order", () => {
  const unlabelled: string[] = [];
  const walk = (node: unknown, at: string) => {
    if (!node || typeof node !== "object") return;
    for (const [name, property] of Object.entries((node as Json).properties ?? {}) as [string, Json][]) {
      const ui = property["x-semio-ui"];
      if (name !== "steps" && (!ui?.role || !ui.label?.en || !ui.label?.de || ui.role !== "discriminator" && (!ui.group || ui.order === undefined))) unlabelled.push(`${at}/${name}`);
    }
    for (const [key, member] of Object.entries(node)) if (key !== "x-semio-ui") walk(member, `${at}/${key}`);
  };
  walk(definitionSchema, "");
  assert.deepEqual(unlabelled, []);
});

test("GraphQL and proto declare the same fields as the JSON Schema", () => {
  const graphql = new Map<string, string[]>();
  for (const path of ["🧬️schema/📝️definition/🔗️.graphql", "🧬️schema/🧬️mutations/🔗️.graphql", "🧬️schema/🔺️diff/🔗️.graphql"]) for (const node of parseGraphql(read(path)).definitions) if (node.kind === "ObjectTypeDefinition") graphql.set(node.name.value, node.fields!.map(field => field.name.value));
  const proto = new Map<string, string[]>();
  for (const path of ["🧬️schema/📝️definition/🛰️.proto", "🧬️schema/🧬️mutations/🛰️.proto", "🧬️schema/🔺️diff/🛰️.proto"]) for (const [, name, body] of read(path).matchAll(/^message (\w+) \{([^}]*)\}/gm)) proto.set(name!, [...body!.matchAll(/(\w+) = \d+;/g)].map(match => match[1]!.replace(/_(\w)/g, (_, letter: string) => letter.toUpperCase())));
  const question = definitions.Question.properties;
  const shapes: Record<string, Json> = { FormQuestion: question, FormQuestionRules: question.rules.properties, FormQuestionOption: question.options.items.properties, FormStep: definitions.Step.properties, FormsDefinition: definitionSchema.properties, FormsWelcome: definitionSchema.properties.welcome.properties, FormsThanks: definitionSchema.properties.thanks.properties, FormsSettings: definitionSchema.properties.settings.properties, FormsDiff: diffSchema.properties, FormsStepPatch: diffSchema.$defs.FormsStepPatch.properties };
  for (const leaf of leaves()) {
    const variants = (leaf.oneOf ?? [leaf]) as Json[];
    shapes[leaf.title] = Object.fromEntries(variants.flatMap(variant => Object.entries(variant.properties ?? {})).filter(([key]) => key !== "mutation"));
  }
  for (const [name, properties] of Object.entries(shapes)) {
    const expected = sorted(Object.keys(properties));
    assert.deepEqual(sorted(graphql.get(name) ?? []), expected, `graphql ${name}`);
    assert.deepEqual(sorted(proto.get(name) ?? []), expected, `proto ${name}`);
  }
  const expression = read("🧬️schema/📝️definition/🔗️.graphql").match(/union FormExpr = (.+)/)![1]!.split("|").map(name => name.trim().slice("FormExpr".length).toLowerCase());
  assert.deepEqual(sorted(expression), sorted(definitions.Expression.oneOf.map((variant: Json) => variant.properties.kind.const)));
  for (const name of ["ChangeStepCondition", "ChangeFormSetting"]) assert.ok(graphql.has(name) && proto.has(name), name);
});

test("testFormsDocumentContractOracle", testFormsDocumentContractOracle);
test("testFormsDesignImport", testFormsDesignImport);
test("testFormsMutationSchemas", testFormsMutationSchemas);
test("testFormsValidation", testFormsValidation);
test("testFormsPatterns", testFormsPatterns);
test("testFormsVisibilityLaws", testFormsVisibilityLaws);
test("testFormsFormFieldEvents", testFormsFormFieldEvents);
test("testFormsAnswerDrift", testFormsAnswerDrift);
test("testFormsResponses", testFormsResponses);
test("testFormsSubmission", testFormsSubmission);
