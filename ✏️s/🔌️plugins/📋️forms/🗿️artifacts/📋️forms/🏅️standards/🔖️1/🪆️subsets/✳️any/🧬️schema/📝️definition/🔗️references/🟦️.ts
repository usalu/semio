/** 🔗️ Names in formulas, inserted answers and rules that will not work; the TypeScript twin of `🦀️.rs`. */
import type { FormExpr, FormStep } from "../../🧱️form-model/🟦️.ts";
import { placeholders } from "../../📨️response/📊️report/🪈️piping/🟦️.ts";

export type ReferenceTarget = { step: string } | { question: string };
export interface ReferenceIssue { source: "formula" | "text" | "condition"; name: string; code: "missing" | "later" | "hidden" }

/** 🔎️ The questions an expression reads, in the order it names them. */
export function expressionReferences(expr: FormExpr): string[] {
  const names: string[] = [], pending: FormExpr[] = [expr];
  while (pending.length) {
    const node = pending.pop()!;
    if (node.kind === "var") names.push(node.name);
    else if ("items" in node) pending.push(...[...node.items].reverse());
    else if ("expr" in node) pending.push(node.expr);
    else if ("left" in node) pending.push(node.right, node.left);
  }
  return names;
}

const same = (left: FormExpr | undefined, right: FormExpr | undefined) => left !== undefined && right !== undefined && JSON.stringify(left, plain) === JSON.stringify(right, plain);
const plain = (_: string, value: unknown) => typeof value === "bigint" ? `${value}n` : value;

/** 🔎️ The issues of one target, formula names first, then inserted names, then rule names; each name once per source. */
export function referenceIssues(steps: readonly FormStep[], target: ReferenceTarget): ReferenceIssue[] {
  const ordered = steps.flatMap(step => step.blocks.map(question => ({ step, question })));
  const at = "step" in target ? steps.findIndex(step => step.id === target.step) : ordered.findIndex(entry => entry.question.id === target.question);
  if (at < 0) return [];
  const step = "step" in target ? steps[at]! : ordered[at]!.step, question = "step" in target ? undefined : ordered[at]!.question;
  const earlier = new Set((question ? ordered.slice(0, at) : ordered.filter(entry => steps.indexOf(entry.step) < at)).map(entry => entry.question.id));
  const texts = question ? [question.label, question.description, question.text] : [step.title, step.description];
  const condition = question ? question.condition : step.condition;
  const sources = [
    ["formula", question?.expression ? expressionReferences(question.expression) : []],
    ["text", texts.flatMap(text => text ? placeholders(text) : []).filter(name => name)],
    ["condition", condition ? expressionReferences(condition) : []],
  ] as const;
  const guards = (rule: FormExpr | undefined) => rule !== undefined && !(question && same(rule, step.condition)) && !same(rule, question?.condition);
  return sources.flatMap(([source, names]) => [...new Set(names)].flatMap((name): ReferenceIssue[] => {
    const found = ordered.find(entry => entry.question.id === name);
    const code = !found ? "missing" : !earlier.has(name) ? "later" : guards(found.step.condition) || guards(found.question.condition) ? "hidden" : undefined;
    return code ? [{ source, name, code }] : [];
  }));
}
