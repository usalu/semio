import { describe, expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";
import { expressionReferences, referenceIssues, type ReferenceTarget } from "../🟦️.ts";
import { parseFormsJsonDefinition } from "../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

const { steps } = parseFormsJsonDefinition({ steps: fixture.steps });

describe("forms references", () => {
  test("shared cases", () => {
    for (const item of fixture.cases) expect(referenceIssues(steps, item.target as ReferenceTarget)).toEqual(item.issues as never);
  });

  test("the named questions agree with the platform RegExp over the JSON text", () => {
    for (const [at, step] of fixture.steps.entries()) for (const [position, question] of step.blocks.entries()) {
      const expression = steps[at]!.blocks[position]!.expression;
      if (expression) expect(expressionReferences(expression)).toEqual(Array.from(JSON.stringify((question as { expression?: unknown }).expression).matchAll(/"kind":"var","name":"([^"]+)"/g), match => match[1]!));
    }
  });
});
