/** ✍️ Answering a form: page flow, node paging, answer edits and error texts, shared with the Rust twin through fixtures. */
import type { DslValue, FormQuestion, FormStep } from "../🧬️schema/🧱️form-model/🟦️.ts";
import type { FormsDefinition } from "../🧬️schema/📝️definition/🟦️.ts";
import { isStepVisible, visibleQuestions } from "../🧬️schema/🧮️condition/🟦️.ts";

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
export type Values = Readonly<Record<string, DslValue>>;
export interface AnswerState { currentStepIndex?: number; currentPage?: number; started?: boolean; reviewing?: boolean; attempted?: boolean; submittedResponseId?: string }
export type Phase =
  | { phase: "submitted" | "sending" | "closed" | "limit" | "empty" | "welcome" | "review" }
  | { phase: "step"; stepIndex: number; position: number; total: number };

export const OTHER = "__other__";
export const MAX_ANSWER_BYTES = 900_000;

export const visibleSteps = (definition: FormsDefinition, values: Values) => definition.steps.flatMap((step: FormStep, index) => (isStepVisible(step, values) ? [index] : []));

export function phase(definition: FormsDefinition, state: AnswerState, values: Values, responses: number, submitted: boolean): Phase {
  if (submitted) return { phase: "submitted" };
  const settings = definition.settings ?? {};
  if (settings.closed) return { phase: "closed" };
  if (settings.responseLimit !== undefined && responses >= settings.responseLimit) return { phase: "limit" };
  if (state.submittedResponseId !== undefined) return { phase: "sending" };
  const steps = visibleSteps(definition, values);
  if (steps.length === 0) return { phase: "empty" };
  if (definition.welcome && !state.started) return { phase: "welcome" };
  if (state.reviewing && settings.review) return { phase: "review" };
  const current = state.currentStepIndex ?? 0;
  const stepIndex = steps.find((index) => index >= current) ?? steps[steps.length - 1]!;
  return { phase: "step", stepIndex, position: steps.indexOf(stepIndex) + 1, total: steps.length };
}

/** 📄️ Splits question node costs into pages of at most `budget` nodes; an oversized question gets its own page. */
export function pages(costs: number[], budget: number): [number, number][] {
  const result: [number, number][] = [];
  let start = 0, used = 0;
  costs.forEach((cost, index) => {
    if (index > start && used + cost > budget) { result.push([start, index]); start = index; used = 0; }
    used += cost;
  });
  result.push([start, costs.length]);
  return result;
}

export type Command = "next" | "previous" | "submit";
const clean = (state: AnswerState): AnswerState => Object.fromEntries(Object.entries(state).filter(([, value]) => value !== undefined && value !== false && value !== 0)) as AnswerState;

/** 🧭️ Applies one navigation command; `invalid` names the questions that currently fail validation. */
export function navigate(definition: FormsDefinition, state: AnswerState, values: Values, command: Command, invalid: ReadonlySet<string>, pageOf: (stepIndex: number) => FormQuestion[][], target?: { stepId: string }, responses = 0): AnswerState | "commit" {
  const here = phase(definition, state, values, responses, false);
  const steps = visibleSteps(definition, values);
  const failingPages = (stepIndex: number): boolean[] => {
    const shown = new Set(visibleQuestions(definition.steps[stepIndex]!, values).map((question) => question.id));
    return pageOf(stepIndex).map((page) => page.some((question) => shown.has(question.id) && invalid.has(question.id)));
  };
  if (command === "submit") {
    if (here.phase !== "step" && here.phase !== "review") return state;
    for (const stepIndex of steps) {
      const page = failingPages(stepIndex).indexOf(true);
      if (page >= 0) return clean({ ...state, started: true, reviewing: false, attempted: true, currentStepIndex: stepIndex, currentPage: page });
    }
    return "commit";
  }
  if (target) {
    const stepIndex = definition.steps.findIndex((step) => step.id === target.stepId);
    return stepIndex < 0 ? state : clean({ ...state, started: true, reviewing: false, attempted: false, currentStepIndex: stepIndex, currentPage: 0 });
  }
  if (command === "next") {
    if (here.phase === "review") return clean({ ...state, currentPage: (state.currentPage ?? 0) + 1 });
    if (here.phase === "welcome") return clean({ ...state, started: true });
    if (here.phase !== "step") return state;
    const failed = failingPages(here.stepIndex), page = Math.min(state.currentPage ?? 0, failed.length - 1);
    if (failed[page]) return clean({ ...state, currentStepIndex: here.stepIndex, currentPage: page, attempted: true });
    if (page + 1 < failed.length) return clean({ ...state, currentStepIndex: here.stepIndex, currentPage: page + 1, attempted: false });
    const missed = failed.indexOf(true);
    if (missed >= 0) return clean({ ...state, currentStepIndex: here.stepIndex, currentPage: missed, attempted: true });
    const following = steps[here.position];
    if (following !== undefined) return clean({ ...state, currentStepIndex: following, currentPage: 0, attempted: false });
    return definition.settings?.review ? clean({ ...state, currentStepIndex: here.stepIndex, currentPage: 0, reviewing: true, attempted: false }) : state;
  }
  if (here.phase === "review") {
    if ((state.currentPage ?? 0) > 0) return clean({ ...state, currentPage: state.currentPage! - 1 });
    const last = steps[steps.length - 1]!;
    return clean({ ...state, reviewing: false, currentStepIndex: last, currentPage: pageOf(last).length - 1 });
  }
  if (here.phase !== "step") return state;
  const page = Math.min(state.currentPage ?? 0, pageOf(here.stepIndex).length - 1);
  if (page > 0) return clean({ ...state, currentStepIndex: here.stepIndex, currentPage: page - 1, attempted: false });
  const preceding = steps[here.position - 2];
  if (preceding !== undefined) return clean({ ...state, currentStepIndex: preceding, currentPage: pageOf(preceding).length - 1, attempted: false });
  return definition.welcome ? clean({ ...state, started: false, attempted: false }) : state;
}

export interface Change { value?: Json; option?: string; paramKey?: string; operation?: "other" | "clear" | "choose" | "rankUp" | "rankDown" }
export type Edit = { value: Json } | { bound: "answerBytes" };

const isOther = (value: Json): value is { other: string } => !!value && typeof value === "object" && !Array.isArray(value) && typeof value.other === "string";
const numeric = new Set(["number", "slider", "rating", "scale"]);

function edited(question: Pick<FormQuestion, "kind" | "allowOther" | "options">, current: Json, change: Change): Edit {
  if (change.operation === "clear") return { value: null };
  if (change.operation === "choose") return { value: change.option !== OTHER ? (change.option ?? "") : isOther(current) ? current : { other: "" } };
  if (change.operation === "rankUp" || change.operation === "rankDown") {
    const all = (question.options ?? []).map((option) => option.value);
    const ranked = Array.isArray(current) && current.length === all.length ? [...(current as string[])] : all;
    const at = ranked.indexOf(change.option ?? ""), to = change.operation === "rankUp" ? at - 1 : at + 1;
    if (at >= 0 && to >= 0 && to < ranked.length) [ranked[at], ranked[to]] = [ranked[to]!, ranked[at]!];
    return { value: ranked };
  }
  if (change.operation === "other") {
    const other = { other: String(change.value ?? "") };
    return { value: question.kind === "multi" ? [...(Array.isArray(current) ? current.filter((item) => !isOther(item)) : []), other] : other };
  }
  if (change.option !== undefined) {
    const items = Array.isArray(current) ? current : [];
    const matches = (item: Json) => (change.option === OTHER ? isOther(item) : item === change.option);
    return { value: items.some(matches) ? items.filter((item) => !matches(item)) : [...items, change.option === OTHER ? { other: "" } : change.option] };
  }
  if (change.paramKey !== undefined) return { value: { ...(current && typeof current === "object" && !Array.isArray(current) ? current : {}), [change.paramKey]: change.value ?? null } };
  const value = change.value ?? null;
  if (question.kind === "single" && question.allowOther && value === OTHER) return { value: isOther(current) ? current : { other: "" } };
  if (value === "" && (numeric.has(question.kind) || question.kind === "boolean" || question.kind === "single")) return { value: null };
  if (numeric.has(question.kind) && typeof value === "string" && value.trim() !== "" && Number.isFinite(Number(value))) return { value: Number(value) };
  if (question.kind === "boolean" && (value === "true" || value === "false")) return { value: value === "true" };
  return { value };
}

export function applyAnswer(question: Pick<FormQuestion, "kind" | "allowOther" | "options">, current: Json, change: Change): Edit {
  const result = edited(question, current, change);
  return "value" in result && new TextEncoder().encode(JSON.stringify(result.value)).length > MAX_ANSWER_BYTES ? { bound: "answerBytes" } : result;
}

export type Locale = "en" | "de";
const TEXTS: Record<string, [Record<Locale, string>, Record<Locale, string>?]> = {
  required: [{ en: "An answer is required.", de: "Eine Antwort ist erforderlich." }],
  type: [{ en: "Enter a value of the expected type.", de: "Geben Sie einen Wert des erwarteten Typs ein." }],
  range: [{ en: "Enter a value within the allowed range.", de: "Geben Sie einen Wert im erlaubten Bereich ein." }, { en: "The value is outside the allowed range (limit {bound}).", de: "Der Wert liegt außerhalb des erlaubten Bereichs (Grenze {bound})." }],
  step: [{ en: "Use the configured increment.", de: "Verwenden Sie die festgelegte Schrittweite." }, { en: "Use steps of {bound}.", de: "Verwenden Sie Schritte von {bound}." }],
  option: [{ en: "Choose from the available options.", de: "Wählen Sie aus den verfügbaren Optionen." }],
  date: [{ en: "Enter a valid date.", de: "Geben Sie ein gültiges Datum ein." }],
  color: [{ en: "Enter a color as #RRGGBB.", de: "Geben Sie eine Farbe als #RRGGBB ein." }],
  vector: [{ en: "Enter a number for every vector component.", de: "Geben Sie für jede Vektorkomponente eine Zahl ein." }],
  format: [{ en: "Enter a value in the expected format.", de: "Geben Sie einen Wert im erwarteten Format ein." }],
  "format.email": [{ en: "Enter a valid email address.", de: "Geben Sie eine gültige E-Mail-Adresse ein." }],
  "format.url": [{ en: "Enter a valid web address.", de: "Geben Sie eine gültige Webadresse ein." }],
  "format.phone": [{ en: "Enter a valid phone number.", de: "Geben Sie eine gültige Telefonnummer ein." }],
  "format.time": [{ en: "Enter a time as HH:MM.", de: "Geben Sie eine Uhrzeit als HH:MM ein." }],
  "format.dateTime": [{ en: "Enter a date and time.", de: "Geben Sie Datum und Uhrzeit ein." }],
  tooShort: [{ en: "The text is too short.", de: "Der Text ist zu kurz." }, { en: "Enter at least {bound} characters.", de: "Geben Sie mindestens {bound} Zeichen ein." }],
  tooLong: [{ en: "The text is too long.", de: "Der Text ist zu lang." }, { en: "Enter at most {bound} characters.", de: "Geben Sie höchstens {bound} Zeichen ein." }],
  pattern: [{ en: "The text does not match the required pattern.", de: "Der Text entspricht nicht dem verlangten Muster." }],
  tooFew: [{ en: "Choose more options.", de: "Wählen Sie mehr Optionen." }, { en: "Choose at least {bound}.", de: "Wählen Sie mindestens {bound}." }],
  tooMany: [{ en: "Choose fewer options.", de: "Wählen Sie weniger Optionen." }, { en: "Choose at most {bound}.", de: "Wählen Sie höchstens {bound}." }],
  tooEarly: [{ en: "The value is too early.", de: "Der Wert ist zu früh." }, { en: "Choose {bound} or later.", de: "Wählen Sie {bound} oder später." }],
  tooLate: [{ en: "The value is too late.", de: "Der Wert ist zu spät." }, { en: "Choose {bound} or earlier.", de: "Wählen Sie {bound} oder früher." }],
  ranking: [{ en: "Rank every option.", de: "Ordnen Sie jede Option ein." }],
  matrix: [{ en: "Answer every row.", de: "Beantworten Sie jede Zeile." }],
  signature: [{ en: "Sign in the box.", de: "Unterschreiben Sie im Feld." }],
  file: [{ en: "Choose a valid file.", de: "Wählen Sie eine gültige Datei." }, { en: "Choose a file of at most {bound} bytes.", de: "Wählen Sie eine Datei von höchstens {bound} Bytes." }],
  totalBytes: [{ en: "All answers together are too large.", de: "Alle Antworten zusammen sind zu groß." }, { en: "All answers together are too large (limit {bound} bytes). Remove a file or shorten a text.", de: "Alle Antworten zusammen sind zu groß (Grenze {bound} Bytes). Entfernen Sie eine Datei oder kürzen Sie einen Text." }],
  answerBytes: [{ en: "This answer is too large.", de: "Diese Antwort ist zu groß." }, { en: "This answer is too large (limit {bound} bytes).", de: "Diese Antwort ist zu groß (Grenze {bound} Bytes)." }],
};

/** 💬️ The text for one error code; an authored message replaces every text except `required` and the local size bounds. */
export function errorText(locale: Locale, code: string, kind: string, bound?: string, message?: string): string {
  if (message && code !== "required" && code !== "answerBytes" && code !== "totalBytes") return message;
  const [plain, bounded] = TEXTS[`${code}.${kind}`] ?? TEXTS[code] ?? TEXTS.type!;
  return bound !== undefined && bounded ? bounded[locale].replace("{bound}", bound) : plain[locale];
}

/** 🗒️ One persisted unfinished answer with the question as the respondent saw it. */
export interface Draft { questionId: string; label: string; kind: string; value: Json }
export interface DraftChange { questionId: string; label: string; reason: "removed" | "changed" }

const questionsOf = (definition: FormsDefinition) => new Map(definition.steps.flatMap((step: FormStep) => step.blocks.map((question) => [question.id, question] as const)));
const byQuestion = (left: { questionId: string }, right: { questionId: string }) => (left.questionId < right.questionId ? -1 : left.questionId > right.questionId ? 1 : 0);

/** 💾️ Merges the current answers into the drafts; file contents are never kept. */
export function draftsFrom(definition: FormsDefinition, before: Draft[], values: Record<string, Json>): Draft[] {
  const questions = questionsOf(definition), drafts = new Map(before.map((draft) => [draft.questionId, draft]));
  for (const [key, value] of Object.entries(values)) {
    const question = questions.get(key), seen = drafts.get(key);
    if (!question) continue;
    const kept = question.kind === "file" && value && typeof value === "object" && !Array.isArray(value) ? Object.fromEntries(Object.entries(value).filter(([name]) => name !== "content")) : value;
    drafts.set(key, { questionId: key, label: seen?.label ?? question.label, kind: seen?.kind ?? question.kind, value: kept });
  }
  return [...drafts.values()].sort(byQuestion);
}

/** 🔔️ The answered questions that were deleted or reworded since the respondent saw them. */
export function draftChanges(definition: FormsDefinition, drafts: Draft[]): DraftChange[] {
  const questions = questionsOf(definition);
  return drafts.flatMap(({ questionId, label, kind }) => {
    const question = questions.get(questionId);
    if (!question) return [{ questionId, label, reason: "removed" as const }];
    return question.label !== label || question.kind !== kind ? [{ questionId, label, reason: "changed" as const }] : [];
  });
}

/** 👌️ Forgets removed answers and takes the current wording as seen. */
export function acknowledged(definition: FormsDefinition, drafts: Draft[]): Draft[] {
  const questions = questionsOf(definition);
  return drafts.flatMap((draft) => {
    const question = questions.get(draft.questionId);
    return question ? [{ ...draft, label: question.label, kind: question.kind }] : [];
  });
}
