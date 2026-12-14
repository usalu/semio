import ts from "typescript";
import { posix } from "node:path";

const id = n => n && ts.isIdentifier(n) ? n.text : undefined;
const string = n => n && ts.isStringLiteral(n) ? n.text : undefined;
const parse = (path, text) => {
  const file = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true, /\.[cm]?tsx?$/u.test(path) ? ts.ScriptKind.TS : ts.ScriptKind.JS);
  if (file.parseDiagnostics.length) throw Error(`Invalid source: ${path}`);
  return file;
};
const branches = (node, take) => ts.isConditionalExpression(node) ? [take(node), ...branches(node.whenFalse, take)].filter(Boolean) : [];
const compared = (node, matches) => ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsEqualsEqualsToken ? matches(node.left) ? node.right : matches(node.right) ? node.left : undefined : undefined;
const argument = n => ts.isElementAccessExpression(n) && id(n.expression) === "args" && n.argumentExpression?.getText() === "0";
const handler = n => ts.isIdentifier(n) ? n.text : ts.isArrowFunction(n) && ts.isCallExpression(n.body) ? id(n.body.expression) : undefined;

export function undispatchedWorkerRoles(files, entry) {
  if (!files.has(entry)) return [];
  const roles = [];
  for (const [path, text] of files) {
    if (!/\.[cm]?[jt]sx?$/u.test(path)) continue;
    for (const s of parse(path, text).statements) if (ts.isVariableStatement(s) && s.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword) && (s.declarationList.flags & ts.NodeFlags.Const)) for (const d of s.declarationList.declarations) {
      const name = id(d.name), value = string(d.initializer);
      if (name && value && /^[A-Z][A-Z0-9_]*_ROLE_V1$/u.test(name) && /^--semio-role=[a-z0-9-]+$/u.test(value)) roles.push({ path, name, value });
    }
  }
  const file = parse(entry, files.get(entry)), imports = new Map();
  for (const s of file.statements) if (ts.isImportDeclaration(s) && ts.isStringLiteral(s.moduleSpecifier) && s.importClause?.namedBindings && ts.isNamedImports(s.importClause.namedBindings)) for (const e of s.importClause.namedBindings.elements) if (!e.isTypeOnly) imports.set(e.name.text, { path: posix.normalize(posix.join(posix.dirname(entry), s.moduleSpecifier.text)), name: (e.propertyName ?? e.name).text });
  const classifier = file.statements.find(s => ts.isFunctionDeclaration(s) && id(s.name) === "capturedAuxiliaryRoleV1");
  const runner = file.statements.find(s => ts.isFunctionDeclaration(s) && id(s.name) === "runCapturedRepositoryKernelV1");
  if (!classifier?.body || !runner?.body) return roles.map(r => r.value);
  const returns = classifier.body.statements.filter(ts.isReturnStatement);
  if (returns.length !== 1 || !returns[0].expression) return roles.map(r => r.value);
  const labels = branches(returns[0].expression, c => { const name = id(compared(c.condition, argument)), label = string(c.whenTrue); return name && label && { name, label }; });
  const declarations = runner.body.statements.flatMap(s => ts.isVariableStatement(s) ? [...s.declarationList.declarations] : []);
  const role = declarations.find(d => d.initializer && ts.isCallExpression(d.initializer) && id(d.initializer.expression) === "capturedAuxiliaryRoleV1" && d.initializer.arguments.length === 1 && id(d.initializer.arguments[0]) === "args");
  const variable = id(role?.name), returned = runner.body.statements.find(ts.isReturnStatement)?.expression;
  if (!variable || !returned || !ts.isCallExpression(returned) || id(returned.expression) !== "runCapturedCommandKernelV1") return roles.map(r => r.value);
  const dispatch = returned.arguments.flatMap(a => branches(a, c => { const label = string(compared(c.condition, n => id(n) === variable)), name = handler(c.whenTrue); return label && name && { label, name }; }));
  return roles.filter(r => !labels.some(l => { const x = imports.get(l.name); return x?.path === r.path && x.name === r.name && dispatch.some(d => { const y = imports.get(d.name); return d.label === l.label && y?.path === r.path && y.name !== r.name; }); })).map(r => r.value);
}
