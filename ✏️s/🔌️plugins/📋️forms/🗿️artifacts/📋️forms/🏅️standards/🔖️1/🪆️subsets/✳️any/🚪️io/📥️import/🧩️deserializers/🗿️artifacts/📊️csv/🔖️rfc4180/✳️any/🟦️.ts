import { FORM_BUILTIN_KINDS } from "../../../../../../../🧬️schema/🧱️form-model/🟦️.ts";

/** 📥️ A question table read back into questions; the refusal names its spreadsheet row and column. */
export interface CsvQuestion { stepId: string; question: { id: string; label: string; kind: string; required?: boolean; options?: CsvOption[]; rows?: CsvOption[] } }
export interface CsvOption { value: string; label: string }
export class CsvQuestionError extends Error {
  readonly code: string; readonly line: number; readonly column: string;
  constructor(code: string, line: number, column: string) { super(`${code} at row ${line}, column ${column}`); this.code = code; this.line = line; this.column = column; }
}

/** ✂️ RFC 4180 records; bare line feeds end a record too. */
export function parseCsvRecords(text: string): string[][] {
  const records: string[][] = [];
  let record: string[] = [], field = "", quoted = false, started = false;
  const end = () => { record.push(field); field = ""; };
  for (let index = 0; index < text.length; index++) {
    const character = text[index]!;
    if (quoted) {
      if (character !== '"') field += character;
      else if (text[index + 1] === '"') { field += '"'; index++; }
      else quoted = false;
      continue;
    }
    if (character === '"') { quoted = true; started = true; }
    else if (character === ",") { end(); started = true; }
    else if (character === "\r" || character === "\n") {
      if (character === "\r" && text[index + 1] === "\n") index++;
      end(); records.push(record); record = []; started = false;
    } else { field += character; started = true; }
  }
  if (started || field || record.length) { end(); records.push(record); }
  return records;
}

function splitEscaped(text: string, separator: string): string[] {
  const parts = [""];
  let escaped = false;
  for (const character of text) {
    if (!escaped && character === separator) { parts.push(""); continue; }
    escaped = !escaped && character === "\\";
    parts[parts.length - 1] += character;
  }
  return parts;
}

const unescapeText = (text: string): string => text.trim().replace(/\\(.)/gsu, "$1");

function optionList(cell: string): CsvOption[] | undefined {
  if (!cell) return [];
  const options: CsvOption[] = [];
  for (const item of splitEscaped(cell, "|")) {
    const pieces = splitEscaped(item, "="), value = unescapeText(pieces[0]!);
    const label = pieces.length > 1 ? unescapeText(pieces.slice(1).join("=")) : value;
    if (!value || options.some(option => option.value === value)) return undefined;
    options.push({ value, label });
  }
  return options;
}

/** 📋️ The questions of a question table, each with the step id its row names. */
export function questionsFromCsv(text: string): CsvQuestion[] {
  const records = parseCsvRecords(text.replace(/^\uFEFF/u, ""));
  const header = (records[0] ?? []).map(name => name.trim().toLowerCase());
  if (!header.includes("label")) throw new CsvQuestionError("csvHeader", 1, "label");
  const questions: CsvQuestion[] = [], ids = new Set<string>();
  for (let index = 1; index < records.length; index++) {
    const record = records[index]!, line = index + 1;
    if (record.every(field => !field.trim())) continue;
    const cell = (name: string) => (record[header.indexOf(name)] ?? "").replace(/^'(?=[=+\-@\t\r])/u, "").trim();
    const refuse = (code: string, column: string) => new CsvQuestionError(code, line, column);
    const label = cell("label");
    if (!label) throw refuse("csvLabel", "label");
    const named = (cell("kind") || "text").toLowerCase(), kind = FORM_BUILTIN_KINDS.find(known => known.toLowerCase() === named);
    if (!kind) throw refuse("csvKind", "kind");
    const flag = cell("required").toLowerCase();
    if (!["", "true", "yes", "ja", "1", "x", "false", "no", "nein", "0"].includes(flag)) throw refuse("csvRequired", "required");
    const options = optionList(cell("options"));
    if (!options) throw refuse("csvOptions", "options");
    const rows = optionList(cell("rows"));
    if (!rows) throw refuse("csvRows", "rows");
    if (!options.length && ["single", "multi", "ranking", "matrix"].includes(kind)) throw refuse("csvOptions", "options");
    if (!rows.length && kind === "matrix") throw refuse("csvRows", "rows");
    const id = cell("id") || `question-${line}`;
    if (ids.has(id)) throw refuse("csvId", "id");
    ids.add(id);
    questions.push({ stepId: cell("stepid"), question: { id, label, kind, ...(flag ? { required: ["true", "yes", "ja", "1", "x"].includes(flag) } : {}), ...(options.length ? { options } : {}), ...(rows.length ? { rows } : {}) } });
  }
  if (!questions.length) throw new CsvQuestionError("csvEmpty", 2, "label");
  return questions;
}
