/** 📊️ Readable answers, column layout, timestamps and incrementally computed statistics over stored responses, on their JSON transport. */

import { FORM_BUILTIN_KINDS } from "../../🧱️form-model/🟦️.ts";
import { preview } from "./🪈️piping/🟦️.ts";
import { formsNumberText } from "../../🧮️condition/🟦️.ts";

export const LATEST_TEXTS = 5;
export const BAR_LIMIT = 64;
export const HISTOGRAM_BINS = 8;

export interface ReportWords { yes: string; no: string; signature: string; dayFirst: boolean }
export interface ReportColumn { id: string; label: string; kind: string; options: [string, string][]; rows: [string, string][]; minimum?: number; maximum?: number }
export interface ReportQuery { search: string; sort: string; descending: boolean }
export interface ReportResponse { id: string; submittedAt: number; answers: { questionId: string; label: string; kind: string; value: unknown }[] }
export interface ReportDefinition { steps: { id?: string; blocks: { id: string; label: string; kind: string; options?: { value: string; label: string }[]; rows?: { value: string; label: string }[]; min?: number; max?: number }[] }[] }
export interface QuestionSummary { id: string; label: string; kind: string; answered: number; bars: { label: string; count: number }[]; number: { average: number; median: number; min: number; max: number; minText: string; maxText: string } | null; latest: string[] }
export interface ResponseReport { total: number; matched: number[]; questions: QuestionSummary[] }

const NUMERIC = new Set(["number", "slider", "rating", "scale", "calculated"]);
const COUNTED = new Set(["single", "multi", "boolean", "ranking", "matrix", "rating", "scale", "number", "slider"]);

/** 🏛️ The answerable questions of the current definition in form order. */
export function definitionColumns(definition: ReportDefinition): ReportColumn[] {
  const questions = definition.steps.flatMap(step => step.blocks);
  let labels: Map<string, string> | undefined;
  if (questions.some(question => question.label.includes("{{"))) {
    labels = new Map();
    for (const question of questions) if (!labels.has(question.id)) labels.set(question.id, question.label);
  }
  return questions.filter(question => question.kind !== "note" && question.kind !== "image")
    .map(question => ({ ...questionColumn(question), label: preview(definition, question.label, labels) }));
}

/** 🏛️ One question as a column. */
export function questionColumn(question: ReportDefinition["steps"][number]["blocks"][number]): ReportColumn {
  const pairs = (list: { value: string; label: string }[] | undefined) => (list ?? []).map(option => [option.value, option.label] as [string, string]);
  return { id: question.id, label: question.label, kind: question.kind, options: pairs(question.options), rows: pairs(question.rows), minimum: question.min, maximum: question.max };
}

/** ➕️ Appends the questions a response answered that the current definition no longer has. */
export function extendColumns(columns: ReportColumn[], index: Map<string, number>, response: ReportResponse): void {
  for (const answer of response.answers) {
    if (index.has(answer.questionId)) continue;
    index.set(answer.questionId, columns.length);
    columns.push({ id: answer.questionId, label: answer.label, kind: answer.kind, options: [], rows: [] });
  }
}

function dateText(value: string, dayFirst: boolean): string {
  const [date = "", time] = value.split("T");
  const parts = date.split("-");
  const shown = dayFirst && parts.length === 3 && parts[0]!.length === 4 ? `${parts[2]}.${parts[1]}.${parts[0]}` : date;
  return time === undefined ? shown : `${shown} ${time}`;
}

const lookup = (pairs: [string, string][], value: string) => pairs.find(pair => pair[0] === value)?.[1] ?? value;

/** 🔤️ One answer as a person reads it; empty when unanswered. */
export function answerText(column: ReportColumn, value: unknown, words: ReportWords): string {
  if (value === null || value === undefined) return "";
  if (typeof value === "boolean") return value ? words.yes : words.no;
  if (typeof value === "string") return column.kind === "date" || column.kind === "dateTime" ? dateText(value, words.dayFirst) : lookup(column.options, value);
  if (typeof value === "number") return column.kind === "calculated" ? formsNumberText(value) : String(value);
  if (typeof value === "bigint") return column.kind === "calculated" ? formsNumberText(Number(value)) : String(value);
  if (Array.isArray(value)) return value.map(item => answerText(column, item, words)).filter(Boolean).join(column.kind === "ranking" ? " > " : column.kind === "vector" ? ", " : "; ");
  const entry = value as Record<string, unknown>;
  const pairs = () => Object.entries(entry).map(([row, choice]) => `${lookup(column.rows, row)}: ${answerText(column, choice, words)}`).join("; ");
  if (column.kind === "matrix") return pairs();
  if (!(FORM_BUILTIN_KINDS as readonly string[]).includes(column.kind)) return Object.entries(entry).filter(([key]) => !key.startsWith("__")).map(([key, member]) => `${key}: ${answerText(column, member, words)}`).join("; ");
  if (typeof entry.other === "string") return entry.other;
  if ("strokes" in entry) return words.signature;
  if (typeof entry.name === "string") return typeof entry.size === "number" ? `${entry.name} (${entry.size} B)` : entry.name;
  return "";
}

/** 🕰️ ISO 8601 UTC with milliseconds. */
export const isoTimestamp = (milliseconds: number): string => new Date(milliseconds).toISOString();

/** 📅️ The same instant for reading. */
export function readableTimestamp(milliseconds: number, dayFirst: boolean): string {
  return `${dateText(isoTimestamp(milliseconds).slice(0, 16), dayFirst)} UTC`;
}

type Numeric = number | bigint;
interface Tally { answered: number; bars: { label: string; count: number }[]; numbers: Numeric[]; latest: [number, string][]; months: Map<string, number>; dayFirst: boolean }

const rounded = (value: number): number => Math.abs(value) > Number.MAX_VALUE / 100 ? value : Math.floor(value * 100 + 0.5) / 100;
const numberLabel = (value: number, precise: boolean): string => {
  const shown = precise ? value : rounded(value), magnitude = Math.abs(shown);
  return magnitude >= 1e21 || (precise && magnitude > 0 && magnitude < 0.01) ? shown.toExponential().replace("e+", "e") : String(shown);
};

/** 📶️ One bar per distinct number while there are few, else equal-width intervals; `sorted` is ascending. */
function histogram(sorted: readonly number[]): { label: string; count: number }[] {
  if (!sorted.length) return [];
  const low = sorted[0]!, high = sorted[sorted.length - 1]!, distinct = [...new Set(sorted)];
  if (distinct.length <= HISTOGRAM_BINS) {
    const precise = new Set(distinct.map(value => numberLabel(value, false))).size !== distinct.length;
    return distinct.map(value => ({ label: numberLabel(value, precise), count: sorted.filter(number => number === value).length }));
  }
  const scale = Number.isFinite(high - low) ? 1 : 2, start = low / scale, end = high / scale;
  const width = (end - start) / HISTOGRAM_BINS, counts = Array.from({ length: HISTOGRAM_BINS }, () => 0);
  for (const value of sorted) counts[Math.min(HISTOGRAM_BINS - 1, Math.floor((value / scale - start) / width))]!++;
  const boundary = (bin: number) => bin === 0 ? low : bin === HISTOGRAM_BINS ? high : scale === 1 ? low + width * bin : (start + width * bin) * scale;
  const boundaries = Array.from({ length: HISTOGRAM_BINS + 1 }, (_, bin) => boundary(bin));
  const precise = boundaries.some((value, bin) => bin > 0 && numberLabel(value, false) === numberLabel(boundaries[bin - 1]!, false));
  return counts.map((count, bin) => ({ label: `${numberLabel(boundaries[bin]!, precise)} – ${numberLabel(boundaries[bin + 1]!, precise)}`, count }));
}

const wide = (value: Numeric) => typeof value === "bigint" && (value > BigInt(Number.MAX_SAFE_INTEGER) || value < -BigInt(Number.MAX_SAFE_INTEGER));
const exactLabel = (value: Numeric) => typeof value === "bigint" ? String(value) : numberLabel(value, true);
function eighths(value: bigint): string {
  const magnitude = value < 0n ? -value : value, sign = value < 0n ? "-" : "", integer = magnitude / 8n, remainder = magnitude % 8n;
  return remainder === 0n ? `${sign}${integer}` : `${sign}${integer}.${String(remainder * 125n).padStart(3, "0").replace(/0+$/, "")}`;
}
function wideHistogram(sorted: readonly Numeric[]): { label: string; count: number }[] | undefined {
  if (!sorted.some(wide)) return undefined;
  const groups: { value: Numeric; count: number }[] = [];
  for (const value of sorted) {
    const last = groups[groups.length - 1];
    if (last && !(last.value < value) && !(last.value > value)) last.count++;
    else groups.push({ value, count: 1 });
    if (groups.length > HISTOGRAM_BINS) break;
  }
  if (groups.length <= HISTOGRAM_BINS) return groups.map(({ value, count }) => ({ label: exactLabel(value), count }));
  if (!sorted.every(value => typeof value === "bigint" || Number.isInteger(value) && value >= -(2 ** 63) && value <= 2 ** 64)) return undefined;
  const values = sorted.map(BigInt), low = values[0]!, high = values[values.length - 1]!, range = high - low, counts = Array.from({ length: HISTOGRAM_BINS }, () => 0);
  for (const value of values) counts[Math.min(HISTOGRAM_BINS - 1, Number((value - low) * 8n / range))]!++;
  return counts.map((count, bin) => ({ label: `${eighths(low * 8n + range * BigInt(bin))} – ${eighths(low * 8n + range * BigInt(bin + 1))}`, count }));
}

function seeded(column: ReportColumn, words: ReportWords): Tally {
  let labels: string[] = [];
  if (column.kind === "single" || column.kind === "multi" || column.kind === "ranking") labels = column.options.map(pair => pair[1]);
  if (column.kind === "boolean") labels = [words.yes, words.no];
  if (column.kind === "rating") labels = Array.from({ length: Math.min(10, Math.max(1, column.maximum ?? 5)) }, (_, index) => String(index + 1));
  if (column.kind === "scale") {
    const low = column.minimum ?? 0;
    labels = Array.from({ length: Math.max(0, Math.min(BAR_LIMIT, (column.maximum ?? 10) - low + 1)) }, (_, index) => String(low + index));
  }
  return { answered: 0, bars: labels.slice(0, BAR_LIMIT).map(label => ({ label, count: 0 })), numbers: [], latest: [], months: new Map(), dayFirst: words.dayFirst };
}

function count(tally: Tally, label: string): void {
  if (!label) return;
  const bar = tally.bars.find(item => item.label === label);
  if (bar) bar.count++;
  else if (tally.bars.length < BAR_LIMIT) tally.bars.push({ label, count: 1 });
}

function add(tally: Tally, column: ReportColumn, value: unknown, text: string, submittedAt: number, words: ReportWords): void {
  if (!text) return;
  tally.answered++;
  if (NUMERIC.has(column.kind) && (typeof value === "number" || typeof value === "bigint")) tally.numbers.push(value);
  if ((column.kind === "date" || column.kind === "dateTime") && typeof value === "string" && value.length >= 7) tally.months.set(value.slice(0, 7), (tally.months.get(value.slice(0, 7)) ?? 0) + 1);
  const kind = column.kind;
  if (kind === "single" || kind === "boolean" || kind === "rating" || kind === "scale") count(tally, text);
  else if ((kind === "multi" || kind === "ranking") && Array.isArray(value)) for (const item of kind === "multi" ? value : value.slice(0, 1)) count(tally, answerText(column, item, words));
  else if (kind === "matrix" && value && typeof value === "object") for (const [row, choice] of Object.entries(value)) count(tally, `${lookup(column.rows, row)}: ${answerText(column, choice, words)}`);
  else if (!COUNTED.has(kind)) {
    let at = tally.latest.findIndex(([stamp]) => stamp < submittedAt);
    if (at < 0) at = tally.latest.length;
    if (at < LATEST_TEXTS) {
      tally.latest.splice(at, 0, [submittedAt, text]);
      tally.latest.length = Math.min(tally.latest.length, LATEST_TEXTS);
    }
  }
}

function summary(tally: Tally, column: ReportColumn): QuestionSummary {
  const exact = tally.numbers.sort((left, right) => left < right ? -1 : left > right ? 1 : 0), numbers = exact.map(Number), size = numbers.length;
  const hasWide = exact.some(wide);
  const sum = numbers.reduce((sum, value) => sum + value, 0);
  const middleLow = numbers[Math.floor((size - 1) / 2)]!, middleHigh = numbers[Math.floor(size / 2)]!;
  const scale = size ? Math.max(Math.abs(numbers[0]!), Math.abs(numbers[size - 1]!)) : 0;
  let scaledMean = 0;
  if (!Number.isFinite(sum)) for (let i = 0; i < Math.floor(size / 2); i++) scaledMean += (numbers[i]! / scale + numbers[size - 1 - i]! / scale) / size;
  if (!Number.isFinite(sum) && size % 2) scaledMean += middleHigh / scale / size;
  const number = size ? { average: Number.isFinite(sum) ? sum / size : Math.max(-1, Math.min(1, scaledMean)) * scale, median: Number.isFinite(middleLow + middleHigh) ? (middleLow + middleHigh) / 2 : middleLow / 2 + middleHigh / 2, min: numbers[0]!, max: numbers[size - 1]!, minText: hasWide && Math.abs(numbers[0]!) > Number.MAX_SAFE_INTEGER ? exactLabel(exact[0]!) : "", maxText: hasWide && Math.abs(numbers[size - 1]!) > Number.MAX_SAFE_INTEGER ? exactLabel(exact[size - 1]!) : "" } : null;
  let bars = column.kind === "number" || column.kind === "slider" ? wideHistogram(exact) ?? histogram(numbers) : tally.bars;
  if (tally.months.size) bars = [...tally.months].sort(([left], [right]) => (left < right ? -1 : 1)).slice(-BAR_LIMIT).map(([month, count]) => ({ label: tally.dayFirst ? month.split("-").reverse().join(".") : month, count }));
  return { id: column.id, label: column.label, kind: column.kind, answered: tally.answered, bars, number, latest: tally.latest.map(item => item[1]) };
}

type SortKey = number | bigint | string | undefined;

function compareKeys(left: SortKey, right: SortKey, descending: boolean): number {
  if (left === undefined || right === undefined) return left === right ? 0 : left === undefined ? 1 : -1;
  const leftNumeric = typeof left !== "string", rightNumeric = typeof right !== "string";
  const ordered = leftNumeric !== rightNumeric ? (leftNumeric ? -1 : 1) : left < right ? -1 : left > right ? 1 : 0;
  return descending ? -ordered : ordered;
}

/** 🧵️ Yields the number of folded responses after each one and returns the finished report; a caller may stop between any two. */
export function* reportSteps(definition: ReportDefinition, responses: readonly ReportResponse[], query: ReportQuery, words: ReportWords): Generator<number, ResponseReport, unknown> {
  const columns = definitionColumns(definition), index = new Map(columns.map((column, position) => [column.id, position]));
  const tallies = columns.map(column => seeded(column, words)), order: [SortKey, number][] = [], search = query.search.toLowerCase();
  for (let cursor = 0; cursor < responses.length; cursor++) {
    const response = responses[cursor]!, known = columns.length;
    extendColumns(columns, index, response);
    for (const column of columns.slice(known)) tallies.push(seeded(column, words));
    const texts = response.answers.map(answer => { const position = index.get(answer.questionId)!; return { position, value: answer.value, text: answerText(columns[position]!, answer.value, words) }; });
    if (!search || response.id.toLowerCase().includes(search) || texts.some(item => item.text.toLowerCase().includes(search))) {
      let key: SortKey = response.submittedAt;
      if (query.sort) {
        const found = texts.find(item => columns[item.position]!.id === query.sort && item.text);
        const kind = found && columns[found.position]!.kind;
        key = !found ? undefined : typeof found.value === "number" || typeof found.value === "bigint" ? found.value : (kind === "date" || kind === "dateTime") && typeof found.value === "string" ? found.value : found.text.toLowerCase();
      }
      order.push([key, cursor]);
      for (const item of texts) add(tallies[item.position]!, columns[item.position]!, item.value, item.text, response.submittedAt, words);
    }
    yield cursor + 1;
  }
  order.sort((left, right) => compareKeys(left[0], right[0], query.descending) || left[1] - right[1]);
  return { total: responses.length, matched: order.map(item => item[1]), questions: tallies.map((tally, position) => summary(tally, columns[position]!)) };
}

/** 📊️ The whole report at once. */
export function responseReport(definition: ReportDefinition, responses: readonly ReportResponse[], query: ReportQuery, words: ReportWords): ResponseReport {
  const steps = reportSteps(definition, responses, query, words);
  for (;;) { const step = steps.next(); if (step.done) return step.value; }
}
