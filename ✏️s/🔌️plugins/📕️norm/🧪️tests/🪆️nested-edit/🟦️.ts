/** 🪆️ Checks the closed, renderer-neutral mutation-boundary corpus with the independent schema oracle. */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, runLaws, test } from "../🧰️law-harness/🟦️.ts";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../🧫️fixtures/🪆️nested-edit/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🪆️nested-edit/🧫️cases/🔣️.json" with { type: "json" };

test("nested edit cases have one unambiguous expected mutation or refusal", () => {
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(new Set(fixture.cases.map(row => row.name)).size).toBe(fixture.cases.length);
  expect(fixture.cases.some(row => "expected" in row)).toBe(true);
  expect(fixture.cases.some(row => "error" in row)).toBe(true);
  expect(validate({ ...fixture, cases: [{ ...fixture.cases[0], error: "ambiguous" }] })).toBe(false);
  expect(validate({ ...fixture, cases: [{ ...fixture.cases[0], rules: "unknown" }] })).toBe(false);
  expect(validate({ ...fixture, cases: [{ name: "missing expectation", rules: "parent", path: "configuration.a", value: 3 }] })).toBe(false);
});

test("typed admission accepts the original carrier without UI numeric rounding", () => {
  const integer = semioSchemaAjvV1({ strict: true, allErrors: true }).compile({ type: "integer", minimum: 0 });
  for (const row of fixture.typedAdmission) {
    expect(integer(row.value), row.name).toBe(row.accept);
    if ("count" in row) expect(row.count).toBe(row.value);
  }
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(schema);
  expect(validate({ ...fixture, typedAdmission: [{ name: "contradictory", value: 1, accept: false, count: 1 }] })).toBe(false);
});

/** 🔤️ The value a clean JSON text denotes, `undefined` for a text JSON refuses or pads. */
const read = (text: string): unknown => {
  try {
    return text.trim() === text ? JSON.parse(text) : undefined;
  } catch {
    return undefined;
  }
};

test("picked text cases agree with the schema oracle on the typed value or the refusal", () => {
  const ajv = semioSchemaAjvV1({ strict: false, allErrors: true });
  for (const row of fixture.pickedText as readonly { name: string; schema: Record<string, any>; path: string; text: string; value?: unknown }[]) {
    const leaf = row.path.split(/[.[\]]+/).filter(Boolean).reduce((node, key) => (/^\d+$/.test(key) ? node.items : node.properties[key]), row.schema);
    const accepts = ajv.compile(leaf);
    const parsed = read(row.text);
    const whole = [leaf.type].flat().includes("integer") && !/^-?\d+$/.test(row.text);
    const typed = [leaf.type].flat().includes("string") ? row.text : parsed;
    expect(typed !== undefined && !whole && accepts(typed), row.name).toBe("value" in row);
    if ("value" in row) expect(typed, row.name).toBe(row.value as never);
  }
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "child-input-uses-the-nearest-value-boundary": { subject: () => runLaws(["nested edit cases", "picked text cases"]) },
    "several-child-inputs-change-in-one-interaction": { subject: () => runLaws(["typed admission"]) },
  },
});
