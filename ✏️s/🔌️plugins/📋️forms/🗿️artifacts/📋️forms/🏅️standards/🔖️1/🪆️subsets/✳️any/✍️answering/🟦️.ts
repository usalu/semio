import uiBudget from "../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json";
import {formsJsonNumber,formsValueJson,parseFormsJsonValue} from "../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
/** ✍️ Answering a form: page flow, node paging, answer edits and error texts, shared with the Rust twin through fixtures. */
import type { DslValue, FormQuestion, FormStep } from "../🧬️schema/🧱️form-model/🟦️.ts";
import { schedule, type FormsDefinition } from "../🧬️schema/📝️definition/🟦️.ts";
import { isStepVisible, visibleQuestions } from "../🧬️schema/🧮️condition/🟦️.ts";

export type Json = null | boolean | number | bigint | string | Json[] | { [key: string]: Json };
export type Values = Readonly<Record<string, DslValue>>;
export type Delivery = "unsent" | "inFlight" | "arrived" | "delivered";

/** 📬️ Where one window's submission stands: whether a response identity is kept, was seen in the form before, or is in it now. */
export const delivery = (sent: boolean, delivered: boolean, visible: boolean): Delivery => (!sent ? "unsent" : delivered ? "delivered" : visible ? "arrived" : "inFlight");

export interface AnswerState { currentStepIndex?: number; currentPage?: number; started?: boolean; reviewing?: boolean; attempted?: boolean; submittedResponseId?: string }
export type Phase =
  | { phase: "submitted" | "sending" | "closed" | "upcoming" | "ended" | "limit" | "empty" | "welcome" | "review" }
  | { phase: "step"; stepIndex: number; position: number; total: number };

export const OTHER = "__other__";
export const MAX_ANSWER_BYTES = 900_000;

export const CHOICE_PAGE_NODES = 82;
const SHOWN_CHOICES = 30;
function imageCarrierNodes(source: string): number {
  if (!source.trim()) return 0;
  const uri = source.startsWith("data:") || source.startsWith("http") || source.startsWith("/") || source.endsWith(".svg");
  let bytes = uri ? 0 : "data:image/png;base64,".length;
  if (/[^\x00-\x7f]/u.test(source)) {
    for (const scalar of source) {
      const code = scalar.codePointAt(0)!;
      bytes += code <= 0x7f ? 1 : code <= 0x7ff ? 2 : code <= 0xffff ? 3 : 4;
    }
  } else {
    bytes += source.length;
  }
  const { textMaxBytes, fixedListItems, documentNodes } = uiBudget.const;
  if (bytes <= textMaxBytes) return 0;
  let pages = Math.max(1, Math.ceil(bytes / ((textMaxBytes - 3) * (1 + fixedListItems))));
  let nodes = 1 + pages;
  while (pages > documentNodes) { pages = Math.ceil(pages / documentNodes); nodes += pages; }
  return nodes;
}

/** 🖼️ Maximum choice page that fits the Try question budget, including an off-page single selection. */
export function choicePageSize(question: FormQuestion): number {
  if (question.appearance !== "images") return SHOWN_CHOICES;
  const largest = Array<number>(SHOWN_CHOICES + 1).fill(0);
  for (const option of question.options ?? []) { const cost = option.src ? imageCarrierNodes(option.src) : 0; if (cost > largest[0]!) { largest[0] = cost; largest.sort((a, b) => a - b); } }
  const costs = largest.reverse();
  if (!costs[0]) return SHOWN_CHOICES;
  const total = question.options?.length ?? 0;
  if (total <= SHOWN_CHOICES && 7 + (total + 1) * 3 + costs.slice(0, total).reduce((sum, cost) => sum + cost, 0) <= CHOICE_PAGE_NODES) return SHOWN_CHOICES;
  const pin = question.kind === "single" ? 3 + costs[0] : 0;
  let used = 14 + pin, size = 0;
  for (let index = 0; index < SHOWN_CHOICES; index++) {
    used += 3 + (costs[index + (question.kind === "single" ? 1 : 0)] ?? 0);
    if (used > CHOICE_PAGE_NODES) break;
    size++;
  }
  return Math.max(1, size);
}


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

/** 🗓️ `shown` as the form's schedule allows it at `nowMillis`: a sent or closed form stays so, otherwise the schedule wins. */
export function scheduled(definition: FormsDefinition, shown: Phase, nowMillis: number): Phase {
  if (shown.phase === "submitted" || shown.phase === "closed") return shown;
  const window = schedule(definition.settings, nowMillis);
  return window === "open" ? shown : { phase: window };
}

/** 📣️ What a respondent reads outside the schedule; `time` is the authored `YYYY-MM-DDTHH:MM`. */
export function scheduleNotice(upcoming: boolean, time: string, german: boolean): string {
  const date = time.slice(0, 10), clock = time.slice(11);
  const [year, month, dayOfMonth] = date.split("-");
  const day = german ? `${dayOfMonth}.${month}.${year}` : date;
  if (upcoming) return german ? `Dieses Formular öffnet am ${day} um ${clock} Uhr UTC.` : `This form opens on ${day} at ${clock} UTC.`;
  return german ? `Dieses Formular ist seit dem ${day} um ${clock} Uhr UTC geschlossen.` : `This form closed on ${day} at ${clock} UTC.`;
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

export interface Change { value?: Json; option?: string; paramKey?: string; operation?: "other" | "clear" | "choose" | "rankUp" | "rankDown" | "clearRow" }
export type Edit = { value: Json } | { bound: "answerBytes" };

const isOther = (value: Json): value is { other: string } => !!value && typeof value === "object" && !Array.isArray(value) && typeof value.other === "string";
const numeric = new Set(["number", "slider", "rating", "scale"]);

function parsedNumber(text:string):number|bigint|undefined {
 const trimmed=text.trim();
 if(/^[+-]?\d+$/.test(trimmed)){
  const negative=trimmed.startsWith("-"),digits=trimmed.replace(/^[+-]?0*/,"")||"0";
  if(digits.length>20)return;const exact=BigInt((negative?"-":"")+digits);
  if(exact< -9223372036854775808n||exact>18446744073709551615n)return;
  return formsJsonNumber(String(exact));
 }
 if(!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(trimmed))return;
 const value=Number(trimmed);return Number.isFinite(value)?value:undefined;
}

function edited(question: Pick<FormQuestion, "kind" | "allowOther" | "options">, current: Json, change: Change): Edit {
  if (change.operation === "clear") return { value: null };
  if (change.operation === "clearRow" && question.kind === "matrix" && change.paramKey !== undefined) {
    const cells = current && typeof current === "object" && !Array.isArray(current) ? { ...current } : {};
    delete cells[change.paramKey];
    return { value: cells };
  }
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
  if (numeric.has(question.kind) && typeof value === "string") { const number=parsedNumber(value); if(number!==undefined)return { value:number }; }
  if (question.kind === "boolean" && (value === "true" || value === "false")) return { value: value === "true" };
  return { value };
}

export function applyAnswer(question: Pick<FormQuestion, "kind" | "allowOther" | "options">, current: Json, change: Change): Edit {
  if (question.kind === "calculated") return { value: null };
  const result = edited(question, current, change);
  return "value" in result && new TextEncoder().encode(formsValueJson(parseFormsJsonValue(result.value))).length > MAX_ANSWER_BYTES ? { bound: "answerBytes" } : result;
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

