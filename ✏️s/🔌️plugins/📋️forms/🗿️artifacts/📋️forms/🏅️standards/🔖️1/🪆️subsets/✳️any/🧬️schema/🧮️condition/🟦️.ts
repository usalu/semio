/** 🧮️ Condition evaluation and the visibility it decides for pages and questions; the TypeScript twin of the playbook kernel. */
import type { DslValue, FormExpr, FormQuestion, FormStep } from "../🧱️form-model/🟦️.ts";
import { formsValueEqual, formsValueNumber, formsIntrinsicNumber } from "../🌱️value/🟦️.ts";

const truth = (value: DslValue) => value.kind === "boolean" && value.value;
const temporal = (value: string) => /^(\d{4}-\d{2}-\d{2}|\d{2}:\d{2}|\d{4}-\d{2}-\d{2}T\d{2}:\d{2})$/.test(value);

/** ⚖️ Numbers order as numbers and ISO text as text; every other pairing has no order. */
function order(left: DslValue, right: DslValue): number | undefined {
  const a = formsValueNumber(left), b = formsValueNumber(right);
  if (a !== undefined && b !== undefined) return a > b ? 1 : a < b ? -1 : a === b ? 0 : undefined;
  if (left.kind === "text" && right.kind === "text" && temporal(left.value) && temporal(right.value)) return left.value > right.value ? 1 : left.value < right.value ? -1 : 0;
  return undefined;
}
const contains = (left: DslValue, right: DslValue) => left.kind === "array" ? left.items.some(item => formsValueEqual(item, right)) : left.kind === "text" && right.kind === "text" && left.value.includes(right.value);

/** 🔢️ Largest magnitude a calculation may reach. */
export const FORMS_NUMBER_LIMIT = 1e15;

/** ➗️ A missing or non-numeric operand, a division by zero and an overflow all give no value. */
function arithmetic(kind: "add" | "subtract" | "multiply" | "divide", left: DslValue, right: DslValue): DslValue {
  const a = formsValueNumber(left), b = formsValueNumber(right);
  if (a === undefined || b === undefined) return { kind: "null" };
  const result = kind === "add" ? a + b : kind === "subtract" ? a - b : kind === "multiply" ? a * b : a / b;
  return Number.isFinite(result) && Math.abs(result) < FORMS_NUMBER_LIMIT ? formsIntrinsicNumber(result === 0 ? 0 : result) : { kind: "null" };
}

/** 🔤️ A number as people read it: at most six decimals, no trailing zeros. */
export function formsNumberText(value: number): string {
  const text = value.toFixed(6).replace(/\.?0+$/, "");
  return text === "-0" ? "0" : text;
}

/** 🔤️ What one value contributes to joined text; a choice reads as its label, an unknown shape as nothing. */
function textOf(value: DslValue, options: readonly { value: string; label: string }[] = []): string {
  if (value.kind === "text") return options.find(option => option.value === value.value)?.label ?? value.value;
  const number = formsValueNumber(value);
  if (number !== undefined) return formsNumberText(number);
  if (value.kind === "array") return value.items.map(item => textOf(item, options)).filter(Boolean).join(", ");
  if (value.kind === "object") { const other = value.members.find(member => member.name === "other")?.value; return other?.kind === "text" ? other.value : ""; }
  return "";
}

const joined = (parts: string[]): DslValue => { const value = parts.join(""); return value ? { kind: "text", value } : { kind: "null" }; };

/** 🧮️ The value of one calculated question; joined answers of choice questions read as their labels. */
function calculation(steps: readonly FormStep[], target: string, expr: FormExpr, answers: Readonly<Record<string, DslValue>>): DslValue {
  const ordered = steps.flatMap(step => step.blocks.map(block => block.id)), values: Record<string, DslValue> = {};
  for (const id of ordered.slice(0, ordered.indexOf(target))) if (Object.hasOwn(answers, id)) values[id] = answers[id]!;
  if (expr.kind !== "concat") return evaluateCondition(expr, values);
  let answered = false;
  const parts = expr.items.map(item => {
    const options = item.kind === "var" ? steps.flatMap(step => step.blocks).find(block => block.id === item.name)?.options : undefined;
    const text = textOf(evaluateCondition(item, values), options);
    answered ||= text !== "" && item.kind !== "const";
    return text;
  });
  return answered || expr.items.every(item => item.kind === "const") ? joined(parts) : { kind: "null" };
}

/** 🌳️ Evaluates one expression against the answers without recursion. */
export function evaluateCondition(expr: FormExpr, values: Readonly<Record<string, DslValue>>): DslValue {
  const pending: { node: FormExpr; close?: boolean }[] = [{ node: expr }], active = new Set<FormExpr>(), results = new Map<FormExpr, DslValue>();
  const boolean = (node: FormExpr, value: boolean) => results.set(node, { kind: "boolean", value });
  while (pending.length) {
    const { node, close } = pending.pop()!;
    if (!close) {
      if (active.has(node)) throw Error("cyclic condition");
      active.add(node);
      pending.push({ node, close: true });
      switch (node.kind) {
        case "eq": case "greater": case "less": case "contains": case "add": case "subtract": case "multiply": case "divide": pending.push({ node: node.right }, { node: node.left }); break;
        case "truthy": case "not": pending.push({ node: node.expr }); break;
        case "and": case "or": case "concat": for (let index = node.items.length - 1; index >= 0; index--) pending.push({ node: node.items[index]! }); break;
      }
      continue;
    }
    active.delete(node);
    switch (node.kind) {
      case "const": results.set(node, node.value); break;
      case "var": results.set(node, Object.hasOwn(values, node.name) ? values[node.name]! : { kind: "null" }); break;
      case "eq": boolean(node, formsValueEqual(results.get(node.left)!, results.get(node.right)!)); break;
      case "greater": boolean(node, order(results.get(node.left)!, results.get(node.right)!) === 1); break;
      case "less": boolean(node, order(results.get(node.left)!, results.get(node.right)!) === -1); break;
      case "contains": boolean(node, contains(results.get(node.left)!, results.get(node.right)!)); break;
      case "truthy": boolean(node, truth(results.get(node.expr)!)); break;
      case "not": boolean(node, !truth(results.get(node.expr)!)); break;
      case "and": boolean(node, node.items.every(item => truth(results.get(item)!))); break;
      case "or": boolean(node, node.items.some(item => truth(results.get(item)!))); break;
      case "add": case "subtract": case "multiply": case "divide": results.set(node, arithmetic(node.kind, results.get(node.left)!, results.get(node.right)!)); break;
      case "concat": results.set(node, joined(node.items.map(item => textOf(results.get(item)!)))); break;
    }
  }
  return results.get(expr)!;
}

const holds = (condition: FormExpr | undefined, values: Readonly<Record<string, DslValue>>) => condition === undefined || truth(evaluateCondition(condition, values));
/** 📄️ Whether the page is shown. */
export function isStepVisible(step: FormStep, values: Readonly<Record<string, DslValue>>): boolean { return holds(step.condition, values); }
/** ❓️ The questions of `step` that are shown; none on a hidden page. */
export function visibleQuestions(step: FormStep, values: Readonly<Record<string, DslValue>>): FormQuestion[] {
  return isStepVisible(step, values) ? step.blocks.filter(question => holds(question.condition, values)) : [];
}
/** 🫥️ The answers that count: in document order, the answer of every hidden question is dropped before later conditions read it,
 * and every shown calculated question named by `needed` gets its value. */
export function effectiveValues(steps: readonly FormStep[], values: Readonly<Record<string, DslValue>>, needed: (id: string) => boolean = () => true): Record<string, DslValue> {
  const effective: Record<string, DslValue> = { ...values };
  for (const step of steps) {
    const shown = isStepVisible(step, effective);
    for (const question of step.blocks) {
      const visible = shown && holds(question.condition, effective), calculated = question.kind === "calculated";
      if (!visible || calculated) delete effective[question.id];
      if (!visible || !calculated || !question.expression || !needed(question.id)) continue;
      const value = calculation(steps, question.id, question.expression, effective);
      if (value.kind !== "null") effective[question.id] = value;
    }
  }
  return effective;
}
