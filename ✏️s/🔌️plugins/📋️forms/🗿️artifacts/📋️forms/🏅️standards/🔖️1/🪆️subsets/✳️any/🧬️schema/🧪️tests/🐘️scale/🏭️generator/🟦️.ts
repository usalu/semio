/** 🏭️ Deterministic large forms and response sets for work-bound laws; the Rust twin `🦀️.rs` builds the same ones from the same numbers. */
import type { DslValue, FormQuestion, FormStep } from "../../../🧱️form-model/🟦️.ts";
import type { FormsDefinition } from "../../../📝️definition/🟦️.ts";
import type { FormsResponse } from "../../../📨️response/🟦️.ts";

export interface LargeForm { pages: number; questionsPerPage: number; kinds: string[]; options: number; conditionalEvery: number }
export interface ManyResponses { count: number; kinds: string[]; options: number; firstSubmittedAt: number; spacing: number }

const options = (count: number) => Array.from({ length: count }, (_, index) => ({ value: `o${index}`, label: `Option ${index}` }));
const choice = (kind: string) => kind === "single" || kind === "multi";

function question(form: LargeForm, page: number, position: number): FormQuestion {
  const number = page * form.questionsPerPage + position, kind = form.kinds[number % form.kinds.length]!;
  return {
    id: `q-${page}-${position}`, label: `Question ${number}`, kind,
    ...(choice(kind) ? { options: options(form.options) } : {}),
    ...(position === form.conditionalEvery - 1 ? { condition: { kind: "truthy", expr: { kind: "var", name: `q-${page}-0` } } } : {}),
  };
}

export function largeForm(form: LargeForm): FormsDefinition {
  const steps: FormStep[] = Array.from({ length: form.pages }, (_, page) => ({ id: `page-${page}`, title: `Page ${page}`, blocks: Array.from({ length: form.questionsPerPage }, (_, position) => question(form, page, position)) }));
  return { steps };
}

const text = (value: string): DslValue => ({ kind: "text", value });

function answer(spec: ManyResponses, kind: string, index: number): DslValue {
  if (kind === "single") return text(`o${index % spec.options}`);
  if (kind === "multi") return { kind: "array", items: [text(`o${index % spec.options}`)] };
  if (kind === "rating") return { kind: "unsigned", value: BigInt((index % 5) + 1) };
  if (kind === "boolean") return { kind: "boolean", value: index % 2 === 0 };
  return text(`Answer ${index}`);
}

export function responseForm(spec: ManyResponses): FormsDefinition {
  return { steps: [{ id: "page-0", title: "Page 0", blocks: spec.kinds.map((kind, position) => ({ id: `q-${position}`, label: `Question ${position}`, kind, ...(choice(kind) ? { options: options(spec.options) } : {}) })) }] };
}

export function manyResponses(spec: ManyResponses): FormsResponse[] {
  return Array.from({ length: spec.count }, (_, index) => ({
    id: `response-${index}`, submittedAt: spec.firstSubmittedAt + index * spec.spacing, definitionVersion: "1",
    answers: spec.kinds.map((kind, position) => ({ questionId: `q-${position}`, label: `Question ${position}`, kind, value: answer(spec, kind, index) })),
  }));
}
