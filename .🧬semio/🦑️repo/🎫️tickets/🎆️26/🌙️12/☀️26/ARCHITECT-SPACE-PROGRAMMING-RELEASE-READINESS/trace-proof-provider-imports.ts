/** 🧭 Traces the provider's source-only imports to the consumers named by graph admission. */
import { readFileSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import ts from "typescript";

const root = realpathSync(process.cwd());
const label = (path: string) => relative(root, path);
const [entry, ...ends] = process.argv.slice(2);
const start = resolve(root, entry);
const queue = [start];
const ancestors = new Map<string, string>([[start, ""]]);
const matches = new Set<string>();
const designation = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🔣️.json");
const providers: Record<string, string> = JSON.parse(readFileSync(designation, "utf8")).providers;
const connect = (path: string, from: string) => {
  const local = label(path);
  if (!local || isAbsolute(local) || local.startsWith("..") || local.includes("node_modules") || ancestors.has(path)) return;
  ancestors.set(path, from);
  queue.push(path);
};
const portsIn = (text: string) => {
  const ports = new Set<string>();
  if (!text.includes("defineScriptProviderV1")) return ports;
  const source = ts.createSourceFile("provider.ts", text, ts.ScriptTarget.Latest, true);
  function visit(node: ts.Node) {
    if (ts.isIdentifier(node) && node.text === "defineScriptProviderV1") {
      const parent = node.parent;
      if (ts.isImportSpecifier(parent) || ts.isExportSpecifier(parent) ||
          ((ts.isFunctionDeclaration(parent) || ts.isFunctionExpression(parent)) && parent.name === node)) return;
      const reference = ts.isPropertyAccessExpression(parent) && parent.name === node ? parent : node;
      const call = reference.parent;
      const argument = ts.isCallExpression(call) && call.expression === reference ? call.arguments[0] : undefined;
      ports.add(argument && ts.isStringLiteral(argument) ? argument.text : "*");
    }
    ts.forEachChild(node, visit);
  }
  visit(source);
  return ports.has("*") ? Object.keys(providers) : ports;
};
for (let index = 0; index < queue.length; index += 1) {
  const file = queue[index];
  if (!file) continue;
  if (ends.some(suffix => file.endsWith(suffix))) matches.add(file);
  if (!/\.(?:m?[tj]s|tsx)$/u.test(file)) continue;
  const text = readFileSync(file, "utf8");
  for (const imported of ts.preProcessFile(text, true, true).importedFiles) {
    const word = imported.fileName;
    if (!word.startsWith(".") && !word.startsWith("@semio-tech/")) continue;
    let dependency: string;
    try {
      dependency = realpathSync(Bun.resolveSync(word, dirname(file)));
    } catch { continue; }
    connect(dependency, file);
  }
  for (const port of portsIn(text)) {
    if (providers[port]) connect(resolve(dirname(designation), providers[port]), file);
  }
}
for (const match of matches) {
  const chain = [];
  for (let file = match; file; file = ancestors.get(file) ?? "") chain.push(label(file));
  console.log(chain.reverse().join("\n→ "));
}
console.log("Visited source files", queue.length, "hits", matches.size);
