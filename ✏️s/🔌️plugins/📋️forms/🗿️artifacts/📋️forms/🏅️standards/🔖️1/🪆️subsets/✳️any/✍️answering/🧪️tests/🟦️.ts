/** 🧪️ Fixture cases of the answering core, with fast-json-patch as the independent oracle for answer edits. */
import { expect, test } from "bun:test";
import { applyPatch } from "fast-json-patch";
import interleaving from "../../✏️editor/🎮️commands/🎯️set-try-value/🧪️tests/🧫️fixtures/🔣️interleaving.json";
import fixture from "./🧫️fixtures/🔣️.json";
import type { FormQuestion } from "../../🧬️schema/🧱️form-model/🟦️.ts";
import availability from "../../🧪️tests/🧫️fixtures/✅️validation/🔣️availability.json";
import { stepErrors } from "../../🧬️schema/✅️validation/🟦️.ts";
import { parseFormsDefinition } from "../../🧬️schema/📝️definition/🟦️.ts";
import type { DslValue } from "../../🧬️schema/🧱️form-model/🟦️.ts";
import { applyAnswer, errorText, navigate, pages, phase, type AnswerState, type Change, type Json, type Values } from "../🟦️.ts";

/** 🌱️ Lifts the fixture's plain JSON into the tagged value domain the model evaluates; the fixtures use whole numbers only. */
const lift = (value: unknown): DslValue =>
  value === null ? { kind: "null" }
  : typeof value === "boolean" ? { kind: "boolean", value }
  : typeof value === "number" ? { kind: value < 0 ? "signed" : "unsigned", value: BigInt(value) }
  : typeof value === "string" ? { kind: "text", value }
  : Array.isArray(value) ? { kind: "array", items: value.map(lift) }
  : { kind: "object", members: Object.entries(value as object).map(([name, item]) => ({ name, value: lift(item) })) };
const definition = parseFormsDefinition(JSON.parse(JSON.stringify(fixture.definition), (_, node) => (node && typeof node === "object" && node.kind === "const" ? { kind: "const", value: lift(node.value) } : node)));
const answers = (values: object): Values => Object.fromEntries(Object.entries(values).map(([key, value]) => [key, lift(value)]));
const pageOf = (stepIndex: number): FormQuestion[][] => [definition.steps[stepIndex]!.blocks];

test("phases", () => {
  for (const entry of fixture.phases) {
    const settings = { ...definition.settings, ...("settings" in entry ? (entry.settings as object) : {}) };
    const state = entry.state as AnswerState;
    const result = phase({ ...definition, settings }, state, answers(entry.values), entry.responses, state.submittedResponseId !== undefined && !("committed" in entry));
    expect([entry.name, result]).toEqual([entry.name, entry.expect as never]);
  }
});

test("navigation", () => {
  for (const entry of fixture.navigation) {
    const result = navigate(definition, entry.state as AnswerState, answers(entry.values), entry.command as "next", new Set(entry.invalid), pageOf, "target" in entry ? (entry.target as { stepId: string }) : undefined);
    expect([entry.name, result]).toEqual([entry.name, entry.expect as never]);
  }
});

test("paging", () => {
  for (const entry of fixture.paging) expect(pages(entry.costs, entry.budget)).toEqual(entry.expect as never);
});

test("answer edits agree with a JSON patch of the expected value", () => {
  for (const entry of fixture.edits) {
    const result = applyAnswer(entry.question as never, entry.current as Json, entry.change as unknown as Change);
    const oracle = applyPatch({ answer: structuredClone(entry.current) as Json }, [{ op: "replace", path: "/answer", value: entry.expect as Json }]).newDocument;
    expect([entry.name, result]).toEqual([entry.name, { value: oracle.answer }]);
  }
});

test("interleaved edits end as their sequential application", () => {
  const questions = new Map(parseFormsDefinition(interleaving.definition).steps.flatMap((step) => step.blocks.map((question) => [question.id, question] as const)));
  for (const entry of interleaving.cases) {
    const values: Record<string, Json> = {}, chunks = new Map<string, string[]>();
    for (const event of entry.events) {
      const edit = "edit" in event ? (event.edit as { key: string; value?: string; option?: string; inputId?: string; index?: number; count?: number }) : undefined;
      if (!edit) continue;
      let source = edit.value;
      if (edit.inputId !== undefined) {
        const parts = chunks.get(edit.inputId) ?? [];
        parts[edit.index!] = edit.value!;
        chunks.set(edit.inputId, parts);
        if (parts.filter(Boolean).length !== edit.count) continue;
        source = parts.join("");
      }
      if (edit.option === undefined) values[edit.key] = JSON.parse(source!) as Json;
      else {
        const applied = applyAnswer(questions.get(edit.key)!, values[edit.key] ?? null, { option: edit.option } as Change);
        values[edit.key] = (applied as { value: Json }).value;
      }
    }
    expect([entry.name, values]).toEqual([entry.name, entry.expect as never]);
  }
});

test("size bounds are reported instead of stored", () => {
  expect(applyAnswer({ kind: "text" }, null, { value: "x".repeat(1_000_000) })).toEqual({ bound: "answerBytes" });
});

test("error texts name the bound in both languages", () => {
  for (const entry of fixture.messages) {
    const { code, kind } = entry, bound = "bound" in entry ? (entry.bound as string) : undefined, message = "message" in entry ? (entry.message as string) : undefined;
    expect([errorText("en", code, kind, bound, message), errorText("de", code, kind, bound, message)]).toEqual([entry.en, entry.de]);
  }
});


test("an extension the host cannot offer never blocks", () => {
  const [step] = parseFormsDefinition({ steps: availability.steps }).steps;
  for (const item of availability.cases) expect(stepErrors(step!, answers(item.values), item.offered).map(({ questionId, code }) => ({ questionId, code: String(code) }))).toEqual(item.errors);
});

import numericInput from "./🧫️fixtures/🔣️numeric-input.json";
import {formsValueJson,parseFormsJsonValue} from "../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

test("numeric input retains exact integers and refuses overflow",()=>{
 for(const row of numericInput){
  const result=applyAnswer({kind:"number"},null,{value:row.input});
  expect("value" in result && formsValueJson(parseFormsJsonValue(result.value)),row.input).toBe(row.expected);
 }
});
