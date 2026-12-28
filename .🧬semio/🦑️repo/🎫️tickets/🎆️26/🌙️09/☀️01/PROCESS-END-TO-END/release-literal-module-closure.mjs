import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { dirname, extname, resolve } from "node:path";
import ts from "typescript";

const files = execFileSync("rg", [
  "--files", "--hidden", "--no-ignore", "-g", "*.{ts,tsx}", "-g", "!**/node_modules/**",
  "-g", "!**/.cache/**", "-g", "!**/🧪️tests/**", "-g", "!**/📖️stories/**", "-g", "!**/*.test.*",
  ...process.argv.slice(2),
], { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 }).trim().split("\n").filter(Boolean);
const presence = new Map();
const missing = [];
let edges = 0;

function isFile(path) {
  if (!presence.has(path)) presence.set(path, statSync(path, { throwIfNoEntry: false })?.isFile() ?? false);
  return presence.get(path);
}

function candidates(target) {
  const extension = extname(target);
  if (extension === ".js") return [target, target.slice(0, -3) + ".ts", target.slice(0, -3) + ".tsx"];
  if (extension === ".jsx") return [target, target.slice(0, -4) + ".tsx"];
  if (extension) return [target];
  return [target, target + ".ts", target + ".tsx", target + ".js", resolve(target, "index.ts"), resolve(target, "index.tsx")];
}

function literalModule(node) {
  if ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier) return node.moduleSpecifier;
  if (ts.isImportEqualsDeclaration(node) && ts.isExternalModuleReference(node.moduleReference)) return node.moduleReference.expression;
  if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) return node.arguments[0];
  return undefined;
}

for (const path of files) {
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest);
  function visit(node) {
    const argument = literalModule(node);
    if (argument && ts.isStringLiteralLike(argument)) {
      const specifier = argument.text;
      if (specifier.startsWith("./") || specifier.startsWith("../")) {
        const target = resolve(dirname(path), specifier.replace(/[?#].*$/, ""));
        edges++;
        if (!candidates(target).some(isFile)) {
          const line = source.getLineAndCharacterOfPosition(argument.getStart(source)).line + 1;
          missing.push({ path, line, specifier });
        }
      }
    }
    ts.forEachChild(node, visit);
  }
  visit(source);
}

console.log(JSON.stringify({ files: files.length, edges, missing }, null, 2));
process.exitCode = missing.length ? 1 : 0;
