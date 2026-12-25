/** 🧪️ Every template validates, round-trips and can be answered and submitted in both languages; Ajv checks the definitions independently. */
import { describe, expect, test } from "bun:test";
import { formsDefinitionJson, parseFormsJsonDefinition, parseFormsJsonValue } from "../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import { FORM_BUILTIN_KINDS } from "../../../🧬️schema/🧱️form-model/🟦️.ts";
import { prepareResponse } from "../../../🧬️schema/📨️response/🟦️.ts";
import definitionSchema from "../../../🧬️schema/📝️definition/🔣️.json";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { formsTemplate, localizeTemplate, TEMPLATE_IDS, TEMPLATE_SOURCES, type TemplateLanguage } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const LANGUAGES: TemplateLanguage[] = ["en", "de"];
const EXTENSION_KINDS = ["flow", "procedural3d"];
const texts = (value: unknown): { en: unknown; de: unknown }[] => Array.isArray(value) ? value.flatMap(texts) : value && typeof value === "object" ? "en" in value ? [value as { en: unknown; de: unknown }] : Object.values(value).flatMap(texts) : [];
const oracle = semioSchemaAjvV1().compile(definitionSchema);
const answers = (values: object) => Object.fromEntries(Object.entries(values).map(([key, value]) => [key, parseFormsJsonValue(value)]));
const submit = (id: string, language: TemplateLanguage, values: object) => prepareResponse(parseFormsJsonDefinition(formsTemplate(id, language).definition), answers(values), { id: "response", submittedAt: 1, definitionVersion: "1" });

describe("forms templates", () => {
  test("the recognisable templates cover every built-in kind and both embedded kinds", () => {
    expect(TEMPLATE_IDS).toEqual(["contact", "event-registration", "customer-feedback", "job-application", "quiz", "consent", "custom-box", "workshop"]);
    const kinds = new Set(TEMPLATE_IDS.flatMap(id => formsTemplate(id, "en").definition.steps.flatMap(step => step.blocks.map(block => block.kind))));
    expect([...kinds].sort()).toEqual([...FORM_BUILTIN_KINDS, ...EXTENSION_KINDS].sort());
  });

  test("every text exists in natural English and German", () => {
    for (const source of TEMPLATE_SOURCES) for (const text of texts(source)) expect([typeof text.en, typeof text.de, String(text.en).trim() === "", String(text.de).trim() === ""]).toEqual(["string", "string", false, false]);
    expect(JSON.stringify(TEMPLATE_SOURCES)).not.toMatch(/fixture|building.?component/i);
  });

  test("the definitions pass the model and the schema oracle, and round-trip", () => {
    for (const id of TEMPLATE_IDS) for (const language of LANGUAGES) {
      const template = formsTemplate(id, language), definition = parseFormsJsonDefinition(template.definition);
      expect(formsDefinitionJson(definition)).toEqual(template.definition);
      expect({ id, language, valid: oracle(template.definition), errors: oracle.errors }).toEqual({ id, language, valid: true, errors: null });
      expect(template.title.length).toBeGreaterThan(0);
    }
  });

  test("sensible answers complete and submit each template", () => {
    expect([...new Set(fixture.cases.map(entry => entry.template))]).toEqual(TEMPLATE_IDS);
    for (const entry of fixture.cases) for (const language of LANGUAGES) {
      const result = submit(entry.template, language, localizeTemplate(entry.answers, language) as object);
      expect({ name: entry.name, errors: result.errors }).toEqual({ name: entry.name, errors: [] });
      expect(result.response!.answers.map(answer => answer.questionId)).toEqual(entry.submitted);
    }
  });

  test("an empty submission names the missing answers", () => {
    for (const entry of fixture.cases) for (const language of LANGUAGES) {
      const result = submit(entry.template, language, {});
      expect(result.response).toBeNull();
      expect(result.errors.map(error => [error.questionId, error.code])).toEqual(entry.missing.map(id => [id, "required"]));
    }
  });

  test("unknown templates are refused", () => {
    expect(() => formsTemplate("nope", "en")).toThrow("forms.template.unknown");
    expect(localizeTemplate([{ en: "a", de: "b" }], "de")).toEqual(["b"]);
  });
});
