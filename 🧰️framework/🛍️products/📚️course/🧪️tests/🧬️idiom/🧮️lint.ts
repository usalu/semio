/** 🧮️ The static lint of the Semio idiom: the declaration rules of `🧬️idiom.cases.json` read by our own parser (CSS and TSX), by third-party twins (postcss for the CSS tree, the TypeScript compiler for TSX, Stylelint for the declaration rules it can state) and the helpers that walk the scopes.
 *
 * @see ./🧬️idiom.cases.json
 * @see https://postcss.org/api/
 * @see https://stylelint.io/user-guide/rules/declaration-property-value-disallowed-list/
 */

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import postcss from "postcss";
import ts from "typescript";
import cases from "./🧬️idiom.cases.json";

export type Cases = typeof cases;
export type CssRule = Cases["cssRules"][number] & { readonly allowed?: string; readonly forbidden?: string; readonly selector?: string; readonly stylelint?: boolean };
export type TsxRule = Cases["tsxRules"][number] & { readonly classToken?: string; readonly styleProperty?: string; readonly styleAllowed?: string };
export interface Violation { readonly rule: string; readonly line: number }
interface Declaration { readonly selector: string; readonly property: string; readonly value: string; readonly line: number }

export const CASES: Cases = cases;
export const REPO = resolve(import.meta.dirname, "../../../../..");

const flat = (text: string): string => text.replaceAll(/\s+/gu, " ").trim();
const value = (text: string): string => flat(text).replace(/\s*!important$/iu, "").toLowerCase();
const blank = (text: string): string => text.replaceAll(/\/\*[\s\S]*?\*\//gu, (hit) => hit.replaceAll(/[^\n]/gu, " "));
const key = (found: Violation): string => `${found.rule}@${found.line}`;
export const sorted = (found: readonly Violation[]): string[] => found.map(key).sort();

/** 🧮️ A declaration violates a rule when its property matches, its rule's selector (if any) matches, and its value is not `allowed` or is `forbidden`. */
function violates(rule: CssRule, declaration: Declaration): boolean {
  if (!new RegExp(rule.property, "iu").test(declaration.property)) return false;
  if (rule.selector && !new RegExp(rule.selector, "iu").test(declaration.selector)) return false;
  const text = value(declaration.value);
  if (rule.allowed !== undefined) return !new RegExp(`^(?:${rule.allowed})$`, "iu").test(text);
  return new RegExp(rule.forbidden!, "iu").test(text);
}

function judge(declarations: readonly Declaration[], rules: readonly CssRule[]): Violation[] {
  return declarations.flatMap((declaration) => rules.filter((rule) => violates(rule, declaration)).map((rule) => ({ rule: rule.id, line: declaration.line })));
}

/** 🧮️ Our parser: braces, semicolons and parentheses, quotes and comments of a stylesheet, one `Declaration` per property with the nearest style rule's selector. */
export function declarationsOf(css: string): Declaration[] {
  const text = blank(css);
  const found: Declaration[] = [];
  const heads: string[] = [];
  let start = 0, depth = 0, quote = "";
  const line = (at: number): number => text.slice(0, at).split("\n").length;
  const flush = (end: number): void => {
    const raw = text.slice(start, end);
    const colon = raw.indexOf(":");
    const property = raw.slice(0, colon).trim();
    if (colon > 0 && /^-{0,2}[a-z][\w-]*$/iu.test(property)) found.push({ selector: flat(heads.filter((head) => !head.startsWith("@")).join(" ")), property: property.toLowerCase(), value: raw.slice(colon + 1), line: line(start + (raw.length - raw.trimStart().length)) });
  };
  for (let at = 0; at < text.length; at += 1) {
    const char = text[at]!;
    if (quote) { if (char === "\\") at += 1; else if (char === quote) quote = ""; continue; }
    if (char === "\"" || char === "'") quote = char;
    else if (char === "(") depth += 1;
    else if (char === ")") depth = Math.max(0, depth - 1);
    else if (depth === 0 && char === "{") { heads.push(flat(text.slice(start, at))); start = at + 1; }
    else if (depth === 0 && char === "}") { flush(at); heads.pop(); start = at + 1; }
    else if (depth === 0 && char === ";") { flush(at); start = at + 1; }
  }
  return found;
}

export const lintCss = (css: string, rules: readonly CssRule[]): Violation[] => judge(declarationsOf(css), rules);

/** 🔁️ The twin: postcss parses the same stylesheet and the same rules judge its declarations. */
export function lintCssPostcss(css: string, rules: readonly CssRule[]): Violation[] {
  const found: Declaration[] = [];
  postcss.parse(css).walkDecls((declaration) => {
    const heads: string[] = [];
    for (let parent = declaration.parent; parent && parent.type !== "root"; parent = parent.parent) if (parent.type === "rule") heads.unshift((parent as postcss.Rule).selector);
    found.push({ selector: flat(heads.join(" ")), property: declaration.prop.toLowerCase(), value: declaration.value, line: declaration.source!.start!.line });
  });
  return judge(found, rules);
}

/** 🔁️ The twin of the rules Stylelint can state (no selector context): `declaration-property-value-disallowed-list` built from the same regular expressions; the lines it warns on, once per line. */
export async function lintCssStylelint(css: string, rules: readonly CssRule[]): Promise<number[]> {
  const module = "stylelint";
  const { default: stylelint } = await import(module).catch(() => { throw new Error("stylelint is a dev dependency of the root package.json: run `repo dependencies sync`"); });
  const config: Record<string, string[]> = {};
  for (const rule of rules.filter((one) => one.stylelint)) config[`/${rule.property}/i`] = [...(config[`/${rule.property}/i`] ?? []), rule.allowed !== undefined ? `/^(?!(?:${rule.allowed})$)/i` : `/${rule.forbidden}/i`];
  const result = await stylelint.lint({ code: css, config: { rules: { "declaration-property-value-disallowed-list": [config, { message: "idiom" }] } } });
  const warnings: { rule: string; line: number }[] = result.results[0]?.warnings ?? [];
  return [...new Set(warnings.filter((warning) => warning.rule === "declaration-property-value-disallowed-list").map((warning) => warning.line))].sort((one, other) => one - other);
}

/** 🧮️ The lines on which our lint finds a violation of a rule Stylelint can state. */
export const statedLines = (found: readonly Violation[], rules: readonly CssRule[]): number[] => {
  const stated = new Set(rules.filter((rule) => rule.stylelint).map((rule) => rule.id));
  return [...new Set(found.filter((one) => stated.has(one.rule)).map((one) => one.line))].sort((one, other) => one - other);
};

const CLASS_SPLIT = /[\s"'`${}?]+/u;
const STRING = /"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`/gu;

function judgeText(text: string, line: number, rules: readonly TsxRule[]): Violation[] {
  return rules.flatMap((rule) => rule.classToken ? text.split(CLASS_SPLIT).filter((token) => new RegExp(rule.classToken!, "u").test(token)).map(() => ({ rule: rule.id, line })) : []);
}

function judgeStyle(property: string, text: string, line: number, rules: readonly TsxRule[]): Violation[] {
  return rules.filter((rule) => rule.styleProperty && new RegExp(rule.styleProperty, "u").test(property) && !new RegExp(`^(?:${rule.styleAllowed})$`, "u").test(flat(text))).map((rule) => ({ rule: rule.id, line }));
}

/** 🧮️ Our TSX lint: string literals are read as class lists, `name: value` pairs as inline styles; comments are blanked first. */
export function lintTsx(source: string, rules: readonly TsxRule[]): Violation[] {
  const text = blank(source).replaceAll(/(^|[^:\\])\/\/[^\n]*/gu, (hit, lead: string) => lead + " ".repeat(hit.length - lead.length));
  const line = (at: number): number => text.slice(0, at).split("\n").length;
  const found: Violation[] = [];
  for (const hit of text.matchAll(STRING)) found.push(...judgeText(hit[0].slice(1, -1), line(hit.index), rules));
  const styled = rules.filter((rule) => rule.styleProperty);
  for (const hit of text.matchAll(/(?<![\w$.])(\w+)\s*:\s*("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|[^,}\n)]+)/gu)) found.push(...judgeStyle(hit[1]!, hit[2]!, line(hit.index), styled));
  return found;
}

/** 🔁️ The twin: the TypeScript compiler's syntax tree gives the literals and the property assignments. */
export function lintTsxAst(source: string, rules: readonly TsxRule[]): Violation[] {
  const file = ts.createSourceFile("idiom.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const line = (node: ts.Node): number => file.getLineAndCharacterOfPosition(node.getStart(file)).line + 1;
  const found: Violation[] = [];
  const styled = rules.filter((rule) => rule.styleProperty);
  const visit = (node: ts.Node): void => {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) found.push(...judgeText(node.text, line(node), rules));
    else if (ts.isTemplateHead(node) || ts.isTemplateMiddle(node) || ts.isTemplateTail(node)) found.push(...judgeText(node.text, line(node), rules));
    if (ts.isPropertyAssignment(node) && (ts.isIdentifier(node.name) || ts.isStringLiteral(node.name))) found.push(...judgeStyle(node.name.text, node.initializer.getText(file), line(node), styled));
    ts.forEachChild(node, visit);
  };
  visit(file);
  return found;
}

function globToRegExp(pattern: string): RegExp {
  const source = pattern.split("/").map((part) => part === "**" ? "(?:.+/)?" : `${part.replaceAll(/[.+^${}()|[\]\\]/gu, "\\$&").replaceAll("*", "[^/]*")}/`).join("").replace(/\/$/u, "");
  return new RegExp(`^${source}$`, "u");
}

/** 📂️ The files of a scope, as paths relative to the repository root: the patterns of `🧬️idiom.cases.json` with `*` and `**`, tests and stories left out. */
export function filesOf(scope: keyof Cases["scopes"]): string[] {
  const found = new Set<string>();
  const walk = (directory: string, patterns: readonly RegExp[]): void => {
    for (const name of readdirSync(directory)) {
      if (name === "node_modules" || name.startsWith("🧪")) continue;
      const path = join(directory, name);
      if (statSync(path).isDirectory()) walk(path, patterns);
      else if (patterns.some((pattern) => pattern.test(relative(REPO, path))) && !/\.(?:test|stories)\./u.test(name)) found.add(relative(REPO, path));
    }
  };
  for (const pattern of CASES.scopes[scope]) {
    if (!pattern.includes("*")) { if (existsSync(join(REPO, pattern))) found.add(pattern); continue; }
    const parts = pattern.split("/");
    walk(join(REPO, ...parts.slice(0, parts.findIndex((part) => part.includes("*")))), [globToRegExp(pattern)]);
  }
  return [...found].sort();
}

export const read = (path: string): string => readFileSync(join(REPO, path), "utf8");
export const cssRulesOf = (scope: keyof Cases["scopes"]): CssRule[] => (CASES.cssRules as CssRule[]).filter((rule) => (rule.scopes as readonly string[]).includes(scope));

/** 📋️ Our violations per file of a scope: `[path, violations]` for every file that has any. */
export function lintScope(scope: keyof Cases["scopes"]): [string, Violation[]][] {
  const rules = cssRulesOf(scope);
  return filesOf(scope).map((path): [string, Violation[]] => [path, scope === "course-tsx" ? lintTsx(read(path), CASES.tsxRules as TsxRule[]) : lintCss(read(path), rules)]).filter(([, found]) => found.length > 0);
}
