import { choicePageSize } from "../../✍️answering/🟦️.ts";
/** 🚶️ The read-only walk through a form: its screens, the chunks of long questions, the position and the conditions in words. Twin of `🦀️.rs`. */
import { formatFormula } from "../../🧬️schema/📝️definition/🧮️formula/🟦️.ts";
import type { DslValue, FormExpr, FormQuestion } from "../../🧬️schema/🧱️form-model/🟦️.ts";
import type { FormsDefinition } from "../../🧬️schema/📝️definition/🟦️.ts";

export type ViewerScreen = Readonly<{ kind: "welcome" } | { kind: "step"; index: number } | { kind: "thanks" }>;
export type ViewerRequest = Readonly<{ screen?: string; page?: string; value?: string }>;

const SHOWN_CHOICES = 30;
const SHOWN_ROWS = 16;
const LAST_PAGE = 0xffffffff;

export function viewerScreens(definition: FormsDefinition): ViewerScreen[] {
  if (definition.steps.length === 0) return [];
  return [...(definition.welcome ? [{ kind: "welcome" } as const] : []), ...definition.steps.map((_, index) => ({ kind: "step", index }) as const), { kind: "thanks" }];
}

/** 🪟️ The first shown choice or row of every chunk one question is split into. */
export type QuestionChunk = Readonly<{ kind: "control" | "columns"; offset: number }>;

export function questionChunks(question: FormQuestion): QuestionChunk[] {
  const [total, size] = question.kind === "single" || question.kind === "multi" ? [question.options?.length ?? 0, choicePageSize(question)]
    : question.kind === "ranking" ? [question.options?.length ?? 0, SHOWN_ROWS]
    : question.kind === "matrix" ? [question.rows?.length ?? 0, SHOWN_ROWS]
    : [0, 1];
  const chunks: QuestionChunk[] = Array.from({ length: Math.max(1, Math.ceil(total / size)) }, (_, index) => ({ kind: "control", offset: index * size }));
  const columns = question.options?.length ?? 0;
  if (question.kind === "matrix" && columns > SHOWN_CHOICES) for (let offset = 0; offset < columns; offset += SHOWN_CHOICES) chunks.push({ kind: "columns", offset });
  return chunks;
}

const count = (text: string | undefined): number | undefined => (text !== undefined && /^\d+$/.test(text) && Number(text) <= LAST_PAGE ? Number(text) : undefined);

export function moveViewer(at: readonly [number, number], request: ViewerRequest): [number, number] {
  const jump = count(request.value);
  if (jump !== undefined) return [jump, 0];
  const page = request.page === "last" ? LAST_PAGE : count(request.page);
  return [count(request.screen) ?? at[0], page ?? at[1]];
}

const find = (definition: FormsDefinition, id: string): FormQuestion | undefined => definition.steps.flatMap((step) => step.blocks).find((question) => question.id === id);

function operand(definition: FormsDefinition, expr: FormExpr, subject: FormQuestion | undefined, german: boolean): string {
  const quoted = (text: string) => (german ? `„${text}“` : `“${text}”`);
  if (expr.kind === "var") return quoted(find(definition, expr.name)?.label ?? expr.name);
  if (expr.kind !== "const") return `(${describeCondition(definition, expr, german)})`;
  const value: DslValue = expr.value;
  if (value.kind === "boolean") return value.value ? (german ? "Ja" : "Yes") : german ? "Nein" : "No";
  if (value.kind === "text") return subject?.options?.find((option) => option.value === value.value)?.label ?? quoted(value.value);
  if (value.kind === "signed" || value.kind === "unsigned" || value.kind === "float") return String(value.value);
  return german ? "leer" : "empty";
}

/** 🗣️ One condition as a clause; German is verb-final so it fits "Nur sichtbar, wenn …". */
export function describeCondition(definition: FormsDefinition, expr: FormExpr, german: boolean): string {
  const compare = (left: FormExpr, right: FormExpr, english: string, german_: (a: string, b: string) => string) => {
    const subject = left.kind === "var" ? find(definition, left.name) : undefined;
    const a = operand(definition, left, subject, german), b = operand(definition, right, subject, german);
    return german ? german_(a, b) : `${a} ${english} ${b}`;
  };
  const nested = (item: FormExpr) => (item.kind === "and" || item.kind === "or" ? `(${describeCondition(definition, item, german)})` : describeCondition(definition, item, german));
  const truth = (value: boolean) => (value ? (german ? "immer" : "always") : german ? "nie" : "never");
  const answered = (inner: FormExpr, negated: boolean) => {
    if (inner.kind !== "var") return negated ? `${german ? "nicht" : "not"} (${describeCondition(definition, inner, german)})` : describeCondition(definition, inner, german);
    const name = operand(definition, inner, undefined, german);
    return german ? `${name} ${negated ? "nicht " : ""}wahr ist` : `${name} is ${negated ? "not " : ""}true`;
  };
  switch (expr.kind) {
    case "const": return truth(expr.value.kind === "boolean" && expr.value.value);
    case "var": return answered(expr, false);
    case "truthy": return answered(expr.expr, false);
    case "eq": return compare(expr.left, expr.right, "is", (a, b) => `${a} ${b} ist`);
    case "greater": return compare(expr.left, expr.right, "is greater than", (a, b) => `${a} größer als ${b} ist`);
    case "less": return compare(expr.left, expr.right, "is less than", (a, b) => `${a} kleiner als ${b} ist`);
    case "contains": return compare(expr.left, expr.right, "contains", (a, b) => `${a} ${b} enthält`);
    case "and": return expr.items.length === 0 ? truth(true) : expr.items.map(nested).join(german ? " und " : " and ");
    case "or": return expr.items.length === 0 ? truth(false) : expr.items.map(nested).join(german ? " oder " : " or ");
    case "add": case "subtract": case "multiply": case "divide": case "concat": return formatFormula(expr) ?? "";
    case "not":
      if (expr.expr.kind === "eq") return compare(expr.expr.left, expr.expr.right, "is not", (a, b) => `${a} nicht ${b} ist`);
      if (expr.expr.kind === "truthy") return answered(expr.expr.expr, true);
      return `${german ? "nicht" : "not"} (${describeCondition(definition, expr.expr, german)})`;
  }
}
