/** 🧪️ Fixture cases of the viewer walkthrough, with fast-json-patch and Ajv as independent oracles for the position change. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { applyPatch } from "fast-json-patch";
import everyKind from "../🧫️fixtures/🧱️every-kind.json";
import fixture from "../🧫️fixtures/🚶️walkthrough.json";
import schema from "../../../🎚️config/🧬️schema/🔣️.json";
import { parseFormsConfig } from "../../../🎚️config/🧬️schema/🟦️.ts";
import { parseFormsDefinition } from "../../../🧬️schema/📝️definition/🟦️.ts";
import type { DslValue, FormExpr, FormQuestion } from "../../../🧬️schema/🧱️form-model/🟦️.ts";
import { describeCondition, moveViewer, questionOffsets, viewerScreens } from "../../🚶️walkthrough/🟦️.ts";

const lift = (value: unknown): DslValue =>
  value === null ? { kind: "null" }
  : typeof value === "boolean" ? { kind: "boolean", value }
  : typeof value === "number" ? { kind: value < 0 ? "signed" : "unsigned", value: BigInt(value) }
  : typeof value === "string" ? { kind: "text", value }
  : Array.isArray(value) ? { kind: "array", items: value.map(lift) }
  : { kind: "object", members: Object.entries(value as object).map(([name, item]) => ({ name, value: lift(item) })) };
const lifted = <T>(value: unknown): T => JSON.parse(JSON.stringify(value), (_, node) => (node && typeof node === "object" && node.kind === "const" ? { kind: "const", value: lift(node.value) } : node)) as T;
const definition = parseFormsDefinition(fixture.definition);
const options = (count: number) => Array.from({ length: count }, (_, index) => ({ value: `v${index}`, label: `L${index}` }));

test("screens", () => {
  expect(viewerScreens(definition).map((screen) => (screen.kind === "step" ? `step:${definition.steps[screen.index]!.id}` : screen.kind))).toEqual(fixture.screens);
  expect(viewerScreens({ ...definition, steps: [] })).toEqual([]);
});

test("conditions in words", () => {
  for (const entry of fixture.conditions) {
    const expr = lifted<FormExpr>(entry.expr);
    expect([describeCondition(definition, expr, false), describeCondition(definition, expr, true)]).toEqual([entry.en, entry.de]);
  }
});

test("long choice lists and row lists are shown in chunks", () => {
  for (const entry of fixture.units) {
    const question = { ...entry.question, ...("options" in entry ? { options: options(entry.options!) } : {}), ...("rows" in entry ? { rows: options(entry.rows!) } : {}) } as FormQuestion;
    expect(questionOffsets(question)).toEqual(entry.expect);
  }
});

test("position changes", () => {
  const validate = new Ajv().addKeyword("x-semio-state").compile(schema);
  for (const entry of fixture.positions) {
    const before = { contributionsJson: "[]", viewerScreen: entry.before[0]!, viewerPage: entry.before[1]! };
    const [screen, page] = moveViewer([before.viewerScreen, before.viewerPage], entry.request);
    expect([entry.name, screen, page]).toEqual([entry.name, ...entry.after]);
    const oracle = applyPatch(structuredClone(before), [{ op: "replace", path: "/viewerScreen", value: entry.after[0] }, { op: "replace", path: "/viewerPage", value: entry.after[1] }]).newDocument;
    expect({ contributionsJson: "[]", viewerScreen: screen, viewerPage: page }).toEqual(oracle);
    expect(validate(oracle)).toBe(true);
    expect(parseFormsConfig(oracle)).toEqual(oracle);
  }
});

test("the every-kind form of the viewer is a valid definition", () => {
  const parsed = parseFormsDefinition(JSON.parse(JSON.stringify(everyKind), function (key, node) {
    if (key === "default" || key === "params" || (key === "value" && (this as { kind?: string }).kind === "const")) return lift(node);
    return node;
  }));
  expect(new Set(parsed.steps.flatMap((step) => step.blocks.map((block) => block.kind))).size).toBe(24);
});
