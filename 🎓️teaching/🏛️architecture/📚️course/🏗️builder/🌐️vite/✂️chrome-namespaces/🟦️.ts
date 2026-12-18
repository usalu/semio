import { readFileSync } from "node:fs";
import ts from "typescript";
import namespaces from "./🔣️.json" with { type: "json" };
import type { OwnedBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";

/** ✂️ `source` with every property of its exported object literals removed that neither is a path of `keep` (a dotted path from the root of the literal, e.g. `window` or `timeTravel.exit`), nor lies below one, nor leads to one: a translation file keeps only those texts, every other statement unchanged. */
export function keepNamespaces(source: string, keep: readonly string[]): string {
  const file = ts.createSourceFile("chrome.ts", source, ts.ScriptTarget.Latest, true);
  const ranges: [number, number][] = [];
  const unwrap = (expression: ts.Expression | undefined): ts.ObjectLiteralExpression | undefined => {
    let inner = expression;
    while (inner && (ts.isSatisfiesExpression(inner) || ts.isAsExpression(inner) || ts.isParenthesizedExpression(inner))) inner = inner.expression;
    return inner && ts.isObjectLiteralExpression(inner) ? inner : undefined;
  };
  const prune = (literal: ts.ObjectLiteralExpression, path: string): void => {
    for (const property of literal.properties) {
      const name = property.name && (ts.isIdentifier(property.name) || ts.isStringLiteral(property.name)) ? property.name.text : undefined;
      if (name === undefined) continue;
      const at = path === "" ? name : `${path}.${name}`;
      if (keep.some((kept) => kept === at || at.startsWith(`${kept}.`))) continue;
      const inner = ts.isPropertyAssignment(property) && keep.some((kept) => kept.startsWith(`${at}.`)) ? unwrap(property.initializer) : undefined;
      if (inner) prune(inner, at);
      else ranges.push([property.getFullStart(), property.end + (source[property.end] === "," ? 1 : 0)]);
    }
  };
  for (const statement of file.statements) {
    if (!ts.isVariableStatement(statement) || !statement.modifiers?.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword)) continue;
    for (const declaration of statement.declarationList.declarations) {
      const literal = unwrap(declaration.initializer);
      if (literal) prune(literal, "");
    }
  }
  return ranges.reduceRight((text, [from, to]) => text.slice(0, from) + text.slice(to), source);
}

/** ✂️ Vite: serves the translation files of `./🔣️.json` (the namespaces of the shared UI chrome texts the course shows per file, and the ones cut: settings, plugins, sync, history, diagram hosts and the rest belong to shells the course does not have) with only the namespaces the course keeps. */
export function courseChromeNamespacesVitePlugin(): OwnedBuildPlugin {
  return {
    name: "architecture-course-chrome-namespaces",
    apply: "build",
    enforce: "pre",
    load(id) {
      const path = id.replaceAll("\\", "/").split("?")[0]!;
      const entry = namespaces.find(({ file }) => path.endsWith(file));
      return entry === undefined ? null : keepNamespaces(readFileSync(path, "utf8"), entry.keep);
    },
  };
}
