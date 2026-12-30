import { parseSchemaRecord } from "@semio-tech/framework/schema/record";
import type { DslValue, FormQuestion } from "../🧱️form-model/🟦️.ts";
import { schedule, type FormsDefinition, type FormsSettings } from "../📝️definition/🟦️.ts";
import { isUnanswered, stepErrors, type FormsAnswerError } from "../✅️validation/🟦️.ts";
import { effectiveValues, visibleQuestions } from "../🧮️condition/🟦️.ts";
import{parseFormsValue,formsValueEqual}from"../🌱️value/🟦️.ts";

/** 📨️ Immutable answers preserve their original field presentation. */
export interface FormsAnswer { questionId: string; label: string; kind: string; value: DslValue }
export interface FormsResponse { id: string; submittedAt: number; definitionVersion: string; answers: FormsAnswer[] }

export function formsResponseEqual(left:FormsResponse,right:FormsResponse):boolean{return left.id===right.id&&left.submittedAt===right.submittedAt&&left.definitionVersion===right.definitionVersion&&left.answers.length===right.answers.length&&left.answers.every((a,i)=>{const b=right.answers[i]!;return a.questionId===b.questionId&&a.label===b.label&&a.kind===b.kind&&formsValueEqual(a.value,b.value);});}

/** ✅️ Captures the shown fields only after every shown page passes the same answer contract. */
export function prepareResponse(definition: FormsDefinition, values: Record<string, DslValue>, metadata: Omit<FormsResponse, "answers">): { response: FormsResponse | null; errors: FormsAnswerError[] } {
  const effective = effectiveValues(definition.steps, values);
  const errors = definition.steps.flatMap(step => stepErrors(step, effective));
  if (errors.length) return { response: null, errors };
  const answers = definition.steps.flatMap(step => visibleQuestions(step, effective)).filter(question => question.kind !== "note" && question.kind !== "image").map(question => ({ questionId: question.id, label: question.label, kind: question.kind, value: parseFormsValue(effective[question.id] ?? {kind:"null"}) }));
  return { response: { ...metadata, answers }, errors };
}

/** 🪪️ Decodes a submission without accepting ambiguous answer identities. */
export function parseFormsResponse(value: unknown): FormsResponse {
  const row = parseSchemaRecord(value, ["id", "submittedAt", "definitionVersion", "answers"]);
  if (typeof row.id !== "string" || !row.id || typeof row.submittedAt !== "number" || !Number.isSafeInteger(row.submittedAt) || row.submittedAt < 0 || typeof row.definitionVersion !== "string" || !row.definitionVersion || !Array.isArray(row.answers)) throw new Error("invalid response");
  const seen = new Set<string>();
  const answers = row.answers.map(value => {
    const answer = parseSchemaRecord(value, ["questionId", "label", "kind", "value"]);
    if (typeof answer.questionId !== "string" || !answer.questionId || seen.has(answer.questionId) || typeof answer.label !== "string" || typeof answer.kind !== "string" || !("value" in answer)) throw new Error("invalid response answer");
    seen.add(answer.questionId); return{questionId:answer.questionId,label:answer.label,kind:answer.kind,value:parseFormsValue(answer.value)};
  });
  return { id: row.id, submittedAt: row.submittedAt, definitionVersion: row.definitionVersion, answers };
}

export type FormsResponseEvent = { mutation: "commitResponse"; response: FormsResponse; index?: number | null; restore?: boolean | null } | { mutation: "discardResponse"; id: string };

/** 📨️ Applies semantic submission events with idempotent retries and explicit retraction. `before` holds admitted responses, so only the event's own response is parsed. */
export function applyResponseEvent(before: FormsResponse[], event: FormsResponseEvent, settings?: FormsSettings): FormsResponse[] {
  if (event.mutation === "commitResponse") {
    const response = parseFormsResponse(event.response);
    const existing = before.find(item => item.id === response.id);
    if (existing) {
      if (formsResponseEqual(existing, response)) return before;
      throw new Error("mutation.duplicate-id");
    }
    if (event.restore !== true) {
      if (settings?.closed === true) throw new Error("mutation.closed");
      if (settings?.responseLimit !== undefined && before.length >= settings.responseLimit) throw new Error("mutation.limit");
      const window = schedule(settings, response.submittedAt);
      if (window !== "open") throw new Error(window === "upcoming" ? "mutation.not-yet-open" : "mutation.ended");
    }
    const next = before.slice();
    next.splice(Math.min(Math.max(0, event.index ?? next.length), next.length), 0, response);
    return next;
  }
  if (!before.some(item => item.id === event.id)) throw new Error("mutation.target-missing");
  return before.filter(item => item.id !== event.id);
}

/** ↩️ Returns the exact event inverse, retaining original submission order. */
export function inverseResponseEvent(before: FormsResponse[], event: FormsResponseEvent): FormsResponseEvent[] {
  if (event.mutation === "commitResponse") return before.some(item => item.id === event.response.id) ? [] : [{ mutation: "discardResponse", id: event.response.id }];
  const index = before.findIndex(item => item.id === event.id);
  return index < 0 ? [] : [{ mutation: "commitResponse", response: parseFormsResponse(before[index]), index, restore: true }];
}

/** 🔀️ One way the form differs from the one the respondent filled in. */
export interface FormsAnswerDrift { questionId: string; label: string; change: "removed" | "changed" | "added" }

const ASKS = ["kind", "label", "required", "options", "rows", "rules", "allowOther", "min", "max", "step", "unit", "fields"] as const;
const asks = (question: FormQuestion) => JSON.stringify(ASKS.map(key => question[key] ?? null));
const answerable = (definition: FormsDefinition) => definition.steps.flatMap(step => step.blocks).filter(question => question.kind !== "note" && question.kind !== "image");

/** 🧭️ What to tell the respondent before submitting against `current` what was answered on `seen`: answers whose question
 * is gone or now hidden, answered questions that ask something else, and questions that are new. */
export function answerDrift(seen: FormsDefinition, current: FormsDefinition, values: Record<string, DslValue>): FormsAnswerDrift[] {
  const effective = effectiveValues(current.steps, values);
  const before = answerable(seen), after = answerable(current);
  const shown = new Set(current.steps.flatMap(step => visibleQuestions(step, effective)).map(question => question.id));
  const now = new Map(after.map(question => [question.id, question])), known = new Set(before.map(question => question.id));
  const answeredOn = effectiveValues(seen.steps, values);
  const wasShown = new Set(seen.steps.flatMap(step => visibleQuestions(step, answeredOn)).map(question => question.id));
  const drift = (question: FormQuestion, change: FormsAnswerDrift["change"]): FormsAnswerDrift => ({ questionId: question.id, label: question.label, change });
  const drifts = before.flatMap(question => {
    if (!Object.hasOwn(values, question.id) || isUnanswered(question, values[question.id]!)) return [];
    const next = now.get(question.id);
    if (next === undefined || (!shown.has(question.id) && wasShown.has(question.id))) return [drift(question, "removed")];
    if (!shown.has(question.id)) return [];
    return asks(question) === asks(next) ? [] : [drift(next, "changed")];
  });
  return [...drifts, ...after.filter(question => !known.has(question.id) && shown.has(question.id)).map(question => drift(question, "added"))];
}
