/** 🧪️ Fixture cases of the answering core, with fast-json-patch as the independent oracle for answer edits. */
import { expect, test } from "bun:test";
import { applyPatch } from "fast-json-patch";
import fixture from "./🧫️fixtures/🔣️.json";
import type { FormQuestion } from "../../🧬️schema/🧱️form-model/🟦️.ts";
import { parseFormsDefinition } from "../../🧬️schema/📝️definition/🟦️.ts";
import type { DslValue } from "../../🧬️schema/🧱️form-model/🟦️.ts";
import { acknowledged, applyAnswer, draftChanges, draftsFrom, errorText, navigate, pages, phase, type Draft, type AnswerState, type Change, type Json, type Values } from "../🟦️.ts";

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

test("size bounds are reported instead of stored", () => {
  expect(applyAnswer({ kind: "text" }, null, { value: "x".repeat(1_000_000) })).toEqual({ bound: "answerBytes" });
});

test("error texts name the bound in both languages", () => {
  for (const entry of fixture.messages) {
    const { code, kind } = entry, bound = "bound" in entry ? (entry.bound as string) : undefined, message = "message" in entry ? (entry.message as string) : undefined;
    expect([errorText("en", code, kind, bound, message), errorText("de", code, kind, bound, message)]).toEqual([entry.en, entry.de]);
  }
});

test("drafts keep what the respondent saw and report what changed since", () => {
  for (const entry of fixture.drafts) {
    const drafts = draftsFrom(definition, entry.before as Draft[], entry.values as unknown as Record<string, Json>);
    expect([entry.name, drafts]).toEqual([entry.name, entry.expect as never]);
    expect([entry.name, draftChanges(definition, drafts)]).toEqual([entry.name, entry.changes as never]);
    expect(draftChanges(definition, acknowledged(definition, drafts))).toEqual([]);
  }
});

test("a file draft never carries the file's content", () => {
  const { definition: raw, values, expect: expected } = fixture.fileDraft;
  expect(draftsFrom(parseFormsDefinition(raw), [], values as unknown as Record<string, Json>)).toEqual(expected as never);
});
