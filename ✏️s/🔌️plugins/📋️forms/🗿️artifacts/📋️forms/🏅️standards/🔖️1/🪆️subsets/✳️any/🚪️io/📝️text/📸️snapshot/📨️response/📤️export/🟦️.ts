import type { FormsDefinition } from "../../../../../🧬️schema/📝️definition/🟦️.ts";
import type { FormsResponse } from "../../../../../🧬️schema/📨️response/🟦️.ts";
import { answerText, definitionColumns, extendColumns, isoTimestamp, type ReportColumn, type ReportResponse, type ReportWords } from "../../../../../🧬️schema/📨️response/📊️report/🟦️.ts";
import { formsDefinitionJson, formsDefinitionReport, formsResponseReport, formsResponseJsonText } from "../../🔣️json/🟦️.ts";
import { score, type ScoreDefinition } from "../../../../../🧬️schema/📨️response/📊️report/💯️scoring/🟦️.ts";

export type FormsResponseExportFormat = "json" | "csv";
export const RESPONSE_COLUMNS = ["responseId", "submittedAt"] as const;
/** 💯️ Added after the fixed columns when the form scores a question. */
export const SCORE_COLUMNS = ["score", "maximumScore"] as const;
const scoring = (definition: FormsDefinition): ScoreDefinition | undefined => definition.steps.some(step => step.blocks.some(question => question.score)) ? formsDefinitionReport(definition) as ScoreDefinition : undefined;
const WORDS: ReportWords = { yes: "true", no: "false", signature: "signature", dayFirst: false };

/** 🛡️ Text that a spreadsheet would run as a formula is prefixed with an apostrophe. */
export const safeCell = (text: string): string => /^[=+\-@\t\r]/.test(text) ? "'" + text : text;

function displayValue(value: unknown): unknown {
  if (typeof value === "bigint") return String(value);
  if (Array.isArray(value)) return value.map(displayValue);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, displayValue(member)]));
  return value;
}

function cell(column: ReportColumn, value: unknown): string {
  if (typeof value === "bigint") return String(value);
  if (typeof value === "number") return answerText(column, value, WORDS);
  if (typeof value === "string" && ["date", "dateTime", "time"].includes(column.kind)) return safeCell(value);
  return safeCell(answerText(column, displayValue(value), WORDS));
}

/** 🧾️ The byte order mark that makes Excel read a CSV file as UTF-8. */
export const BYTE_ORDER_MARK = "\uFEFF";

type TablePart = { kind: "whole" } | { kind: "row"; value: string; label: string } | { kind: "field"; field: number; label: string };
interface ResponseTable { columns: ReportColumn[]; index: Map<string, number>; parts: TablePart[][]; rowKeys: Set<string>[]; scoring?: ScoreDefinition }

function responseTable(definition: FormsDefinition): ResponseTable {
  const columns = definitionColumns(formsDefinitionJson(definition) as Parameters<typeof definitionColumns>[0]);
  const questions = new Map(definition.steps.flatMap(step => step.blocks).map(question => [question.id, question]));
  const parts = columns.map((column): TablePart[] => {
    const fields = (questions.get(column.id)?.fields ?? []).map(field => field.label ?? field.key);
    if (column.kind === "matrix" && column.rows.length) return column.rows.map(([value, label]) => ({ kind: "row", value, label }));
    if (column.kind === "vector" && fields.length) return fields.map((label, field) => ({ kind: "field", field, label }));
    return [{ kind: "whole" }];
  });
  return { columns, index: new Map(columns.map((column, position) => [column.id, position])), parts, rowKeys: parts.map(items => new Set(items.flatMap(part => part.kind === "row" ? [part.value] : []))), scoring: scoring(definition) };
}

/** ➕️ Adds the columns one response needs beyond the current definition: retired questions, matrix rows and vector parts. */
function scanResponse(table: ResponseTable, response: ReportResponse): void {
  extendColumns(table.columns, table.index, response);
  while (table.parts.length < table.columns.length) { table.parts.push([{ kind: "whole" }]); table.rowKeys.push(new Set()); }
  for (const answer of response.answers) {
    const position = table.index.get(answer.questionId)!, parts = table.parts[position]!, rowKeys = table.rowKeys[position]!, value = answer.value;
    if (Array.isArray(value) && parts.every(part => part.kind === "field")) {
      for (let field = parts.length; field < value.length; field++) parts.push({ kind: "field", field, label: String(field + 1) });
    } else if (value && typeof value === "object" && !Array.isArray(value) && parts.every(part => part.kind === "row")) {
      for (const row of Object.keys(value)) if (!rowKeys.has(row)) { rowKeys.add(row); parts.push({ kind: "row", value: row, label: row }); }
    }
  }
}

/** 🏷️ Question labels as headers; a repeated label is told apart by its question id, a part follows in brackets. */
function headerRow(table: ResponseTable): string[] {
  const fixed: string[] = [...RESPONSE_COLUMNS, ...(table.scoring ? SCORE_COLUMNS : [])];
  const uses = new Map<string, number>(fixed.map(name => [name, 1]));
  for (const column of table.columns) uses.set(column.label, (uses.get(column.label) ?? 0) + 1);
  return [...fixed, ...table.parts.flatMap((parts, position) => {
    const column = table.columns[position]!, name = uses.get(column.label)! > 1 ? `${column.label} (${column.id})` : column.label;
    return parts.map(part => safeCell(part.kind === "whole" ? name : `${name} [${part.label}]`));
  })];
}

function responseRow(table: ResponseTable, response: ReportResponse): string[] {
  const values = new Map(response.answers.map(answer => [table.index.get(answer.questionId)!, answer.value]));
  const reached = table.scoring && score(table.scoring, response.answers);
  return [safeCell(response.id), isoTimestamp(response.submittedAt), ...(table.scoring ? [reached ? String(reached.points) : "", reached ? String(reached.maximum) : ""] : []), ...table.parts.flatMap((parts, position) => parts.map(part => {
    let value = values.get(position);
    if (part.kind === "field") value = Array.isArray(value) ? value[part.field] : undefined;
    if (part.kind === "row") value = value && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>)[part.value] : undefined;
    return value === undefined ? "" : cell(table.columns[position]!, value);
  }))];
}

function csvRecord(row: readonly string[]): string {
  return row.map(value => /[",\r\n]/.test(value) ? '"' + value.replaceAll('"', '""') + '"' : value).join(",") + "\r\n";
}

function prepared(definition: FormsDefinition, responses: readonly FormsResponse[]) {
  const table = responseTable(definition);
  const plain = responses.map(response => formsResponseReport(response) as ReportResponse);
  for (const response of plain) scanResponse(table, response);
  return { table, plain };
}

/** 📊️ The whole response table, header first. */
export function responseRows(definition: FormsDefinition, responses: readonly FormsResponse[]): string[][] {
  const { table, plain } = prepared(definition, responses);
  return [headerRow(table), ...plain.map(response => responseRow(table, response))];
}

/** 🧵️ Consumers may yield, report progress, or cancel between responses. */
export function* exportResponseChunks(definition: FormsDefinition, responses: readonly FormsResponse[], format: FormsResponseExportFormat): Generator<string, void, unknown> {
  if (format === "json") {
    yield "[";
    const scored = scoring(definition);
    for (let index = 0; index < responses.length; index++) {
      const response = responses[index]!, record = formsResponseReport(response) as ReportResponse, reached = scored && score(scored, record.answers);
      yield (index ? "," : "") + formsResponseJsonText(response, reached);
    }
    yield "]";
    return;
  }
  const { table, plain } = prepared(definition, responses);
  yield BYTE_ORDER_MARK + csvRecord(headerRow(table));
  for (const response of plain) yield csvRecord(responseRow(table, response));
}

/** 📤️ JSON retains whole submissions; CSV carries one readable column per question. */
export function exportResponses(definition: FormsDefinition, responses: readonly FormsResponse[], format: FormsResponseExportFormat): string {
  return [...exportResponseChunks(definition, responses, format)].join("");
}
