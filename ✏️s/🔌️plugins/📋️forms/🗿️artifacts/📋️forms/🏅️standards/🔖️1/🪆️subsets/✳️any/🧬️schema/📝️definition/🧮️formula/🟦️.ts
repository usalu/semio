/** 🧮️ The formula text of a calculated question; the TypeScript twin of `🦀️.rs`. */
import type { FormExpr } from "../../🧱️form-model/🟦️.ts";
import { formsValueNumber, formsIntrinsicNumber } from "../../🌱️value/🟦️.ts";

export const FORMULA_MAX_CHARS = 512;
export const FORMULA_MAX_DEPTH = 32;


/** 📖️ The expression `text` writes, or `undefined` when it is no formula. */
export function parseFormula(text: string): FormExpr | undefined {
  if (Array.from(text).length > FORMULA_MAX_CHARS) return undefined;
  let at = 0;
  const peek = () => { while (at < text.length && /\s/u.test(text[at]!)) at++; return text[at]; };
  const eat = (symbol: string) => { const found = peek() === symbol; if (found) at++; return found; };
  const fail = (): never => { throw new SyntaxError("formula"); };
  const chain = (depth: number, symbols: Record<string, "add" | "subtract" | "multiply" | "divide">, next: (depth: number) => FormExpr): FormExpr => {
    let left = next(depth);
    for (;;) {
      const symbol = peek();
      if (symbol === undefined || !Object.hasOwn(symbols, symbol)) return left;
      at++;
      left = { kind: symbols[symbol]!, left, right: next(depth) };
    }
  };
  const joined = (depth: number): FormExpr => {
    const items = [sum(depth)];
    while (eat("&")) items.push(sum(depth));
    return items.length === 1 ? items[0]! : { kind: "concat", items };
  };
  const sum = (depth: number) => chain(depth, { "+": "add", "-": "subtract" }, product);
  const product = (depth: number) => chain(depth, { "*": "multiply", "/": "divide" }, factor);
  const number = (negative: boolean): FormExpr => {
    const digits = /^[0-9.]+/.exec(text.slice(at))![0];
    if (digits.endsWith(".") || digits.split(".").length > 2 || !Number.isFinite(Number(digits))) fail();
    at += digits.length;
    return { kind: "const", value: formsIntrinsicNumber((negative ? -Number(digits) : Number(digits)) + 0) };
  };
  const factor = (depth: number): FormExpr => {
    if (depth > FORMULA_MAX_DEPTH) fail();
    const next = peek();
    if (next === "(") { at++; const inner = joined(depth + 1); if (!eat(")")) fail(); return inner; }
    if (next === "-") {
      at++;
      if (/[0-9]/.test(peek() ?? "")) return number(true);
      return { kind: "subtract", left: { kind: "const", value: formsIntrinsicNumber(0) }, right: factor(depth + 1) };
    }
    if (next === "{") {
      const match = /^\{([^{}]*)\}/.exec(text.slice(at));
      const name = match?.[1]!.trim();
      if (!match || !name) fail();
      at += match![0].length;
      return { kind: "var", name: name! };
    }
    if (next === '"') {
      const match = /^"((?:\\[\s\S]|[^"\\])*)"/.exec(text.slice(at));
      if (!match) fail();
      at += match![0].length;
      return { kind: "const", value: { kind: "text", value: match![1]!.replace(/\\([\s\S])/g, "$1") } };
    }
    return next !== undefined && /[0-9]/.test(next) ? number(false) : fail();
  };
  try {
    const expr = joined(0);
    return peek() === undefined ? expr : undefined;
  } catch (error) {
    if (error instanceof SyntaxError) return undefined;
    throw error;
  }
}

const precedence = (expr: FormExpr) => expr.kind === "concat" ? 1 : expr.kind === "add" || expr.kind === "subtract" ? 2 : expr.kind === "multiply" || expr.kind === "divide" ? 3 : 4;
const SYMBOLS = { add: "+", subtract: "-", multiply: "*", divide: "/" } as const;

/** ✍️ The formula that reads back as `expr`; `undefined` for an expression no formula writes. */
export function formatFormula(expr: FormExpr): string | undefined {
  const wrapped = (inner: FormExpr, minimum: number) => { const text = formatFormula(inner); return text === undefined ? undefined : precedence(inner) < minimum ? `(${text})` : text; };
  switch (expr.kind) {
    case "const": {
      if (expr.value.kind === "text") return `"${expr.value.value.replace(/\\/g, "\\\\").replace(/"/g, '\\"')}"`;
      const value = formsValueNumber(expr.value);
      return value === undefined ? undefined : String(value);
    }
    case "var": return `{${expr.name}}`;
    case "add": case "subtract": case "multiply": case "divide": {
      const left = wrapped(expr.left, precedence(expr)), right = wrapped(expr.right, precedence(expr) + 1);
      return left === undefined || right === undefined ? undefined : `${left} ${SYMBOLS[expr.kind]} ${right}`;
    }
    case "concat": {
      const items = expr.items.map(item => wrapped(item, 2));
      return items.includes(undefined) ? undefined : items.join(" & ");
    }
    default: return undefined;
  }
}
