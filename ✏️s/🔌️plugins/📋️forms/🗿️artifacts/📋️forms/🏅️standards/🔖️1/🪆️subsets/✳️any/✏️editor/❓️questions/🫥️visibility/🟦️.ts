/** 🫥️ Condition rules a person can read and edit; the TypeScript twin of `🦀️.rs`, running the same fixtures. */
import {binary64} from "@semio-tech/framework/value/ieee754";
import type { DslValue, FormExpr, FormQuestion, FormStep } from "../../../🧬️schema/🧱️form-model/🟦️.ts";
import { formsValueEqual, formsValueNumber } from "../../../🧬️schema/🌱️value/🟦️.ts";

const MAX_RULE_DEPTH = 32;

/** 🎯️ Whose condition is read or edited: a question's own or a page's (branching). */
export type ConditionTarget = { question: string } | { step: string };

/** ⚖️ The operators a person picks, by wire name. */
export const OPERATORS = ["is", "isNot", "answered", "empty", "greater", "less", "contains", "notContains", "before", "after"] as const;
export type Operator = typeof OPERATORS[number];
export type ValueControl = "option" | "number" | "date" | "time" | "dateTime" | "boolean" | "text" | "color" | "none";

/** 🌳️ The editable reading of a condition. `custom` keeps an expression the editor cannot express. */
export type Rule =
  | { kind: "group"; any: boolean; items: Rule[] }
  | { kind: "clause"; question: string; operator: Operator; value?: DslValue }
  | { kind: "custom"; expr: FormExpr };

/** ⚠️ One broken rule: where it sits, what is wrong and which question it names. */
export interface ConditionIssue { path: string; code: "missing-question" | "later-question" | "operator-mismatch" | "value-mismatch" | "missing-option" | "unsupported"; question: string }

const VERBS: Record<Operator, [string, string]> = {
  is: ["is", "ist"], isNot: ["is not", "ist nicht"], answered: ["is answered", "ist beantwortet"], empty: ["is empty", "ist leer"],
  greater: ["is greater than", "ist größer als"], less: ["is less than", "ist kleiner als"], contains: ["contains", "enthält"],
  notContains: ["does not contain", "enthält nicht"], before: ["is before", "ist vor"], after: ["is after", "ist nach"],
};
/** 🗣️ The verb of the rule sentence and the label of the operator control. */
export const operatorVerb = (operator: Operator, german: boolean): string => VERBS[operator][german ? 1 : 0];
const takesValue = (operator: Operator) => operator !== "answered" && operator !== "empty";

const CONTROLS: Record<string, ValueControl> = { single: "option", multi: "option", number: "number", slider: "number", rating: "number", scale: "number", date: "date", time: "time", dateTime: "dateTime", boolean: "boolean", text: "text", longText: "text", email: "text", url: "text", phone: "text", color: "color" };
export const valueControl = (kind: string): ValueControl => Object.hasOwn(CONTROLS, kind) ? CONTROLS[kind]! : "none";

/** 🎛️ The operators that make sense for `kind`. */
export function operatorsFor(kind: string): Operator[] {
  if (kind === "multi") return ["contains", "notContains", "answered", "empty"];
  switch (valueControl(kind)) {
    case "option": case "color": case "boolean": return ["is", "isNot", "answered", "empty"];
    case "text": return ["is", "isNot", "contains", "notContains", "answered", "empty"];
    case "number": return ["is", "isNot", "greater", "less", "answered", "empty"];
    case "date": case "time": case "dateTime": return ["is", "isNot", "before", "after", "answered", "empty"];
    default: return ["answered", "empty"];
  }
}

const text = (value: string): DslValue => ({ kind: "text", value });
const number = (value: number): DslValue => Number.isSafeInteger(value) ? value < 0 ? { kind: "signed", value: BigInt(value) } : { kind: "unsigned", value: BigInt(value) } : { kind: "float", value: binary64(value) };
const blanks = (): DslValue[] => [{ kind: "null" }, text(""), { kind: "array", items: [] }];
const operand = (left: FormExpr, right: FormExpr) => left.kind === "var" && right.kind === "const" ? { question: left.name, value: right.value } : undefined;

function emptySubject(items: readonly FormExpr[]): string | undefined {
  const expected = blanks();
  if (items.length !== expected.length) return undefined;
  let subject: string | undefined;
  for (let index = 0; index < items.length; index++) {
    const item = items[index]!;
    const found = item.kind === "eq" ? operand(item.left, item.right) : undefined;
    if (!found || !formsValueEqual(found.value, expected[index]!) || subject !== undefined && subject !== found.question) return undefined;
    subject = found.question;
  }
  return subject;
}

/** 📖️ Reads an expression as rules. */
export function conditionRule(expr: FormExpr, depth = 0): Rule {
  const clause = (found: { question: string; value: DslValue } | undefined, operator: Operator): Rule | undefined => found && { kind: "clause", question: found.question, operator, value: found.value };
  const ordered = (left: FormExpr, right: FormExpr, numeric: Operator, temporal: Operator) => { const found = operand(left, right); return clause(found, found?.value.kind === "text" ? temporal : numeric); };
  const yes = (name: FormExpr): { question: string; value: DslValue } | undefined => name.kind === "var" ? { question: name.name, value: { kind: "boolean", value: true } } : undefined;
  let parsed: Rule | undefined;
  switch (expr.kind) {
    case "eq": parsed = clause(operand(expr.left, expr.right), "is"); break;
    case "truthy": parsed = clause(yes(expr.expr), "is"); break;
    case "greater": parsed = ordered(expr.left, expr.right, "greater", "after"); break;
    case "less": parsed = ordered(expr.left, expr.right, "less", "before"); break;
    case "contains": parsed = clause(operand(expr.left, expr.right), "contains"); break;
    case "not": {
      const inner = expr.expr;
      if (inner.kind === "eq") parsed = clause(operand(inner.left, inner.right), "isNot");
      else if (inner.kind === "truthy") parsed = clause(yes(inner.expr), "isNot");
      else if (inner.kind === "contains") parsed = clause(operand(inner.left, inner.right), "notContains");
      else if (inner.kind === "or") { const subject = emptySubject(inner.items); if (subject !== undefined) parsed = { kind: "clause", question: subject, operator: "answered" }; }
      break;
    }
    case "and": case "or": {
      const subject = expr.kind === "or" ? emptySubject(expr.items) : undefined;
      if (subject !== undefined) parsed = { kind: "clause", question: subject, operator: "empty" };
      else if (depth < MAX_RULE_DEPTH) parsed = { kind: "group", any: expr.kind === "or", items: expr.items.map(item => conditionRule(item, depth + 1)) };
      break;
    }
  }
  return parsed ?? { kind: "custom", expr };
}

/** ✍️ Writes rules back as an expression. */
export function ruleExpression(rule: Rule): FormExpr {
  if (rule.kind === "custom") return rule.expr;
  if (rule.kind === "group") return { kind: rule.any ? "or" : "and", items: rule.items.map(ruleExpression) };
  const variable = (): FormExpr => ({ kind: "var", name: rule.question });
  const constant = (value: DslValue): FormExpr => ({ kind: "const", value });
  const given = () => constant(rule.value ?? { kind: "null" });
  const empty = (): FormExpr => ({ kind: "or", items: blanks().map(blank => ({ kind: "eq", left: variable(), right: constant(blank) })) });
  const not = (expr: FormExpr): FormExpr => ({ kind: "not", expr });
  switch (rule.operator) {
    case "is": return { kind: "eq", left: variable(), right: given() };
    case "isNot": return not({ kind: "eq", left: variable(), right: given() });
    case "greater": case "after": return { kind: "greater", left: variable(), right: given() };
    case "less": case "before": return { kind: "less", left: variable(), right: given() };
    case "contains": return { kind: "contains", left: variable(), right: given() };
    case "notContains": return not({ kind: "contains", left: variable(), right: given() });
    case "empty": return empty();
    case "answered": return not(empty());
  }
}

const questions = (steps: readonly FormStep[]) => steps.flatMap(step => step.blocks);

/** ⬆️ The answerable questions that come before the target, in document order: the only ones a rule may read. */
export function conditionSources(steps: readonly FormStep[], target: ConditionTarget): FormQuestion[] {
  const earlier: FormQuestion[] = [];
  for (const step of steps) {
    if ("step" in target && target.step === step.id) return earlier;
    for (const question of step.blocks) {
      if ("question" in target && target.question === question.id) return earlier;
      if (question.kind !== "note" && question.kind !== "image") earlier.push(question);
    }
  }
  return [];
}

/** 🔎️ The stored condition of the target. */
export function targetCondition(steps: readonly FormStep[], target: ConditionTarget): FormExpr | undefined {
  return "step" in target ? steps.find(step => step.id === target.step)?.condition : questions(steps).find(question => question.id === target.question)?.condition;
}

const PATTERNS: Partial<Record<ValueControl, RegExp>> = { date: /^\d{4}-\d{2}-\d{2}$/, time: /^\d{2}:\d{2}$/, dateTime: /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/ };

function fits(control: ValueControl, value: DslValue): boolean {
  if (control === "number") return formsValueNumber(value) !== undefined;
  if (control === "boolean") return value.kind === "boolean";
  if (control === "none" || value.kind !== "text") return false;
  return PATTERNS[control]?.test(value.value) ?? true;
}
const hasOption = (question: FormQuestion, value: string) => (question.options ?? []).some(option => option.value === value);
const valueFits = (question: FormQuestion, value: DslValue) => fits(valueControl(question.kind), value) && (valueControl(question.kind) !== "option" || value.kind === "text" && hasOption(question, value.value));

function defaultValue(question: FormQuestion): DslValue | undefined {
  const control = valueControl(question.kind);
  const temporal = (fallback: string) => { const earliest = question.rules?.earliest; return text(earliest !== undefined && PATTERNS[control]!.test(earliest) ? earliest : fallback); };
  switch (control) {
    case "option": return question.options?.length ? text(question.options[0]!.value) : undefined;
    case "number": return number(question.min ?? (question.kind === "rating" ? 1 : 0));
    case "boolean": return { kind: "boolean", value: true };
    case "text": return text("");
    case "color": return text("#000000");
    case "date": return temporal("2000-01-01");
    case "time": return temporal("12:00");
    case "dateTime": return temporal("2000-01-01T12:00");
    default: return undefined;
  }
}

/** 🌱️ The clause a new rule or a changed operator starts from, keeping a value that still fits. */
function seeded(question: FormQuestion, operator?: Operator, value?: DslValue): Rule & { kind: "clause" } {
  const operators = operatorsFor(question.kind), control = valueControl(question.kind);
  const fallback: Operator = (control === "option" || control === "boolean") && defaultValue(question) !== undefined ? operators[0]! : "answered";
  const chosen = operator !== undefined && operators.includes(operator) ? operator : fallback;
  const kept = takesValue(chosen) ? value !== undefined && valueFits(question, value) ? value : defaultValue(question) : undefined;
  return { kind: "clause", question: question.id, operator: chosen, ...(kept === undefined ? {} : { value: kept }) };
}

function clauseIssue(steps: readonly FormStep[], earlier: readonly FormQuestion[], rule: Rule & { kind: "clause" }): ConditionIssue["code"] | undefined {
  const source = questions(steps).find(question => question.id === rule.question);
  if (!source) return "missing-question";
  if (!earlier.some(question => question.id === rule.question)) return source.kind === "note" || source.kind === "image" ? "operator-mismatch" : "later-question";
  if (!operatorsFor(source.kind).includes(rule.operator)) return "operator-mismatch";
  if (!takesValue(rule.operator)) return undefined;
  if (rule.value === undefined || !fits(valueControl(source.kind), rule.value)) return "value-mismatch";
  return valueFits(source, rule.value) ? undefined : "missing-option";
}

const joinPath = (path: string, index: number) => path ? `${path}/${index}` : `${index}`;

/** 🩺️ Every rule of the target's condition that no longer means what it says. */
export function conditionIssues(steps: readonly FormStep[], target: ConditionTarget): ConditionIssue[] {
  const condition = targetCondition(steps, target), earlier = conditionSources(steps, target), issues: ConditionIssue[] = [];
  const visit = (rule: Rule, path: string): void => {
    if (rule.kind === "group") rule.items.forEach((item, index) => visit(item, joinPath(path, index)));
    else if (rule.kind === "custom") issues.push({ path, code: "unsupported", question: "" });
    else { const code = clauseIssue(steps, earlier, rule); if (code) issues.push({ path, code, question: rule.question }); }
  };
  if (condition) visit(conditionRule(condition), "");
  return issues;
}

function indices(path: string): number[] {
  if (!/^(\d+(\/\d+)*)?$/.test(path)) throw Error("invalid-path");
  const parts = path ? path.split("/").map(Number) : [];
  if (parts.length > MAX_RULE_DEPTH) throw Error("invalid-path");
  return parts;
}

function node(rule: Rule, path: readonly number[]): Rule {
  let current = rule;
  for (const index of path) {
    if (current.kind !== "group" || !current.items[index]) throw Error("invalid-path");
    current = current.items[index]!;
  }
  return current;
}

/** ➖️ Removes the node at `path`; a group left without rules goes with it. */
function remove(rule: Rule, path: readonly number[]): Rule | null {
  if (!path.length) return null;
  const [index, ...rest] = path as [number, ...number[]];
  if (rule.kind !== "group" || !rule.items[index]) throw Error("invalid-path");
  const items = [...rule.items], child = remove(items[index]!, rest);
  if (child) items[index] = child; else items.splice(index, 1);
  return items.length ? { kind: "group", any: rule.any, items } : null;
}

function replace(root: Rule, path: readonly number[], next: Rule): Rule {
  if (!path.length) return next;
  const parent = node(root, path.slice(0, -1)) as Rule & { kind: "group" };
  parent.items[path[path.length - 1]!] = next;
  return root;
}

function coerce(question: FormQuestion, value: unknown): DslValue {
  let parsed: DslValue | undefined;
  switch (valueControl(question.kind)) {
    case "number": { const read = typeof value === "number" ? value : typeof value === "string" && value.trim() ? Number(value) : NaN; if (Number.isFinite(read)) parsed = number(read); break; }
    case "boolean": if (value === true || value === false || value === "true" || value === "false") parsed = { kind: "boolean", value: value === true || value === "true" }; break;
    case "none": break;
    default: if (typeof value === "string") parsed = text(value);
  }
  if (!parsed || !valueFits(question, parsed)) throw Error("invalid-value");
  return parsed;
}

/** 🧭️ Applies one rule edit to the target's condition; `null` means always shown. */
export function patchCondition(steps: readonly FormStep[], target: ConditionTarget, path: string, action: string, value: unknown): FormExpr | null {
  const at = indices(path), current = targetCondition(steps, target);
  if (action === "clear") return null;
  const earlier = conditionSources(steps, target);
  const source = (id: unknown): FormQuestion => { const found = earlier.find(question => question.id === id); if (!found) throw Error("unknown-question"); return found; };
  const fresh = (): Rule => { const last = earlier[earlier.length - 1]; if (!last) throw Error("no-earlier-question"); return seeded(last); };
  const word = (): string => { if (typeof value !== "string") throw Error("invalid-value"); return value; };
  if (!current) {
    if ((action === "add" || action === "addGroup") && !at.length) return ruleExpression(fresh());
    throw Error("invalid-path");
  }
  let root: Rule = conditionRule(current), next: Rule | null = root;
  switch (action) {
    case "remove": next = remove(root, at); break;
    case "add": case "addGroup": {
      const rule = fresh(), slot = node(root, at);
      const added: Rule = action === "add" ? rule : { kind: "group", any: !(slot.kind === "group" && slot.any), items: [rule] };
      if (slot.kind === "group") slot.items.push(added);
      else if (!at.length) next = { kind: "group", any: false, items: [slot, added] };
      else throw Error("invalid-path");
      break;
    }
    case "mode": {
      const mode = word();
      if (mode !== "all" && mode !== "any") throw Error("invalid-value");
      const slot = node(root, at);
      if (slot.kind !== "group") throw Error("invalid-condition-edit");
      slot.any = mode === "any";
      break;
    }
    case "question": case "operator": case "value": {
      const slot = node(root, at);
      if (slot.kind !== "clause") throw Error("invalid-condition-edit");
      let edited: Rule;
      if (action === "question") edited = seeded(source(word()), slot.operator, slot.value);
      else if (action === "operator") {
        const chosen = word() as Operator;
        if (!(OPERATORS as readonly string[]).includes(chosen)) throw Error("invalid-value");
        const question = source(slot.question);
        if (!operatorsFor(question.kind).includes(chosen)) throw Error("invalid-value");
        edited = seeded(question, chosen, slot.value);
      } else {
        if (!takesValue(slot.operator)) throw Error("invalid-condition-edit");
        edited = { ...slot, value: coerce(source(slot.question), value) };
      }
      next = replace(root, at, edited);
      break;
    }
    case "repair": {
      const slot = node(root, at);
      const code = slot.kind === "custom" ? "unsupported" : slot.kind === "clause" ? clauseIssue(steps, earlier, slot) : undefined;
      if (!code) break;
      if (slot.kind === "clause" && (code === "operator-mismatch" || code === "value-mismatch" || code === "missing-option") && earlier.some(question => question.id === slot.question)) {
        const repaired = seeded(source(slot.question), slot.operator);
        next = takesValue(repaired.operator) && repaired.value === undefined ? remove(root, at) : replace(root, at, repaired);
      } else next = remove(root, at);
      break;
    }
    default: throw Error("invalid-condition-edit");
  }
  return next ? ruleExpression(next) : null;
}

/** 🔢️ A compared value as a person reads it. */
function valueText(source: FormQuestion | undefined, value: DslValue, german: boolean): string {
  const quoted = (content: string) => german ? `„${content}“` : `“${content}”`;
  if (value.kind === "boolean") return value.value ? german ? "Ja" : "Yes" : german ? "Nein" : "No";
  const numeric = formsValueNumber(value);
  if (numeric !== undefined) return String(numeric);
  if (value.kind !== "text") return german ? "leer" : "empty";
  const control = source && valueControl(source.kind);
  if (control === "option") return quoted(source!.options?.find(option => option.value === value.value)?.label ?? value.value);
  return control === "date" || control === "time" || control === "dateTime" ? value.value : quoted(value.value);
}

/** 🗣️ One rule without the leading "Shown when"; nested groups are parenthesised. */
export function rulePhrase(steps: readonly FormStep[], rule: Rule, german: boolean): string {
  if (rule.kind === "custom") return german ? "eine nicht darstellbare Regel gilt" : "a rule that cannot be shown holds";
  if (rule.kind === "group") {
    if (!rule.items.length) return rule.any ? german ? "nie" : "never" : german ? "immer" : "always";
    const join = rule.any ? german ? " oder " : " or " : german ? " und " : " and ";
    return rule.items.map(item => { const phrase = rulePhrase(steps, item, german); return item.kind === "group" && item.items.length > 1 ? `(${phrase})` : phrase; }).join(join);
  }
  const source = questions(steps).find(question => question.id === rule.question);
  const subject = source ? german ? `„${source.label}“` : `“${source.label}”` : german ? "eine gelöschte Frage" : "a deleted question";
  const value = rule.value !== undefined && takesValue(rule.operator) ? ` ${valueText(source, rule.value, german)}` : "";
  return `${subject} ${operatorVerb(rule.operator, german)}${value}`;
}

/** 📜️ The whole condition as one sentence. */
export function conditionSentence(steps: readonly FormStep[], condition: FormExpr | undefined, german: boolean): string {
  if (!condition) return german ? "Wird immer angezeigt." : "Always shown.";
  const phrase = rulePhrase(steps, conditionRule(condition), german);
  return german ? `Angezeigt, wenn ${phrase}.` : `Shown when ${phrase}.`;
}

function renamed(expr: FormExpr, question: string, old: string, next: string): FormExpr {
  const walk = (child: FormExpr) => renamed(child, question, old, next);
  switch (expr.kind) {
    case "eq": case "contains": {
      const found = operand(expr.left, expr.right);
      if (found && found.question === question && found.value.kind === "text" && found.value.value === old) return { ...expr, right: { kind: "const", value: text(next) } };
      const reversed = expr.kind === "eq" ? operand(expr.right, expr.left) : undefined;
      if (reversed && reversed.question === question && reversed.value.kind === "text" && reversed.value.value === old) return { ...expr, left: { kind: "const", value: text(next) } };
    }
    // falls through
    case "greater": case "less": case "add": case "subtract": case "multiply": case "divide": { const left = walk(expr.left), right = walk(expr.right); return left === expr.left && right === expr.right ? expr : { ...expr, left, right }; }
    case "and": case "or": case "concat": { const items = expr.items.map(walk); return items.every((item, index) => item === expr.items[index]) ? expr : { ...expr, items }; }
    case "truthy": case "not": { const child = walk(expr.expr); return child === expr.expr ? expr : { ...expr, expr: child }; }
    default: return expr;
  }
}

/** 🔁️ The conditions that compare `question` with the option `old`, rewritten to `next`. */
export function renamedOptionConditions(steps: readonly FormStep[], question: string, old: string, next: string): { target: ConditionTarget; condition: FormExpr }[] {
  const targets = steps.flatMap(step => [{ target: { step: step.id } as ConditionTarget, condition: step.condition }, ...step.blocks.map(block => ({ target: { question: block.id } as ConditionTarget, condition: block.condition }))]);
  return targets.flatMap(({ target, condition }) => {
    if (!condition) return [];
    const rewritten = renamed(condition, question, old, next);
    return rewritten === condition ? [] : [{ target, condition: rewritten }];
  });
}
