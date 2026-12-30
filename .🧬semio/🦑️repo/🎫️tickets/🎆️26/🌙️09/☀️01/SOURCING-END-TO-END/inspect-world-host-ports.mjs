import fs from "node:fs";
import path from "node:path";
import ts from "typescript";

const root = path.resolve(process.argv[2]);
const parse = file => ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
const host = parse(path.join(root, "🟦️.tsx"));
const loadFunction = (source, name) => {
  const match = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
  if (!match?.body) throw new Error(`Missing ${name} in ${source.fileName}`);
  return match.body;
};
const selectors = body => {
  const result = new Set();
  const visit = node => {
    if (ts.isVariableDeclaration(node) && ts.isObjectBindingPattern(node.name) && node.initializer?.getText() === "core") {
      for (const binding of node.name.elements) result.add((binding.propertyName ?? binding.name).getText());
    }
    if (ts.isPropertyAccessExpression(node) && node.expression.getText() === "core") result.add(node.name.text);
    ts.forEachChild(node, visit);
  };
  visit(body);
  return result;
};
const importFiles = new Map();
for (const node of host.statements) {
  if (!ts.isImportDeclaration(node) || !ts.isNamedImports(node.importClause?.namedBindings ?? node)) continue;
  const file = node.moduleSpecifier.text;
  if (!file.startsWith(".")) continue;
  for (const item of node.importClause.namedBindings.elements) importFiles.set(item.name.text, path.resolve(root, file));
}
const hostBody = loadFunction(host, "World3dHost");
const exposed = new Set();
const result = [];
const missing = [];
for (const statement of hostBody.statements) {
  if (!ts.isExpressionStatement(statement) || !ts.isCallExpression(statement.expression)) continue;
  const call = statement.expression;
  if (call.expression.getText() !== "Object.assign" || call.arguments[0]?.getText() !== "core") continue;
  const hook = call.arguments[1];
  if (!hook || !ts.isCallExpression(hook)) throw new Error("Unrecognized stage");
  const name = hook.expression.getText();
  const source = parse(importFiles.get(name));
  const body = loadFunction(source, name);
  for (const field of selectors(body)) if (!exposed.has(field)) missing.push({ stage: name, field });
  const reply = body.statements.find(ts.isReturnStatement)?.expression;
  if (!reply || !ts.isObjectLiteralExpression(reply)) throw new Error(`Unrecognized return in ${name}`);
  for (const field of reply.properties) {
    if (!field.name) throw new Error(`Unresolved spread in ${name}`);
    exposed.add(field.name.getText());
  }
  result.push(name);
}
for (const field of selectors(hostBody)) if (!exposed.has(field)) missing.push({ stage: "World3dHost", field });
console.log(JSON.stringify({ stages: result, exposed: exposed.size, missing }, null, 2));
process.exitCode = missing.length ? 1 : 0;
