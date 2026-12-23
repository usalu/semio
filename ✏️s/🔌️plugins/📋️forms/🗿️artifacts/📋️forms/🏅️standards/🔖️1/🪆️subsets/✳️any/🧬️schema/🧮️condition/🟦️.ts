/** 🧮️ Condition evaluation and the visibility it decides for pages and questions; the TypeScript twin of the playbook kernel. */
import type { DslValue, FormExpr, FormQuestion, FormStep } from "../🧱️form-model/🟦️.ts";
import { formsValueEqual, formsValueNumber } from "../🌱️value/🟦️.ts";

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
        case "eq": case "greater": case "less": case "contains": pending.push({ node: node.right }, { node: node.left }); break;
        case "truthy": case "not": pending.push({ node: node.expr }); break;
        case "and": case "or": for (let index = node.items.length - 1; index >= 0; index--) pending.push({ node: node.items[index]! }); break;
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
/** 🫥️ The answers that count: in document order, the answer of every hidden question is dropped before later conditions read it. */
export function effectiveValues(steps: readonly FormStep[], values: Readonly<Record<string, DslValue>>): Record<string, DslValue> {
  const effective: Record<string, DslValue> = { ...values };
  for (const step of steps) {
    const shown = isStepVisible(step, effective);
    for (const question of step.blocks) if (!shown || !holds(question.condition, effective)) delete effective[question.id];
  }
  return effective;
}
