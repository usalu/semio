import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const root = "/Users/ueli/Documents/semio";
const ts: typeof import("typescript") = createRequire(join(root, "package.json"))("typescript");
const [cur, lost, ...rest] = process.argv.slice(2);
const write = rest.includes("--write");
const syms = rest.filter((a) => a !== "--write");
const sfOf = (t: string) => ts.createSourceFile("x.ts", t, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);

const declNames = (s: import("typescript").Statement): string[] => {
  const out: string[] = [];
  const b = (n: import("typescript").BindingName) => {
    if (ts.isIdentifier(n)) out.push(n.text);
    else for (const e of n.elements) if (!ts.isOmittedExpression(e)) b(e.name);
  };
  if (ts.isVariableStatement(s)) s.declarationList.declarations.forEach((d) => b(d.name));
  else if ((ts.isFunctionDeclaration(s) || ts.isClassDeclaration(s) || ts.isEnumDeclaration(s) || ts.isInterfaceDeclaration(s) || ts.isTypeAliasDeclaration(s)) && s.name) out.push(s.name.text);
  return out;
};
const importedNames = (sf: import("typescript").SourceFile) => {
  const m = new Set<string>();
  for (const s of sf.statements)
    if (ts.isImportDeclaration(s) && s.importClause) {
      if (s.importClause.name) m.add(s.importClause.name.text);
      const nb = s.importClause.namedBindings;
      if (nb && ts.isNamedImports(nb)) nb.elements.forEach((e) => m.add(e.name.text));
      if (nb && ts.isNamespaceImport(nb)) m.add(nb.name.text);
    }
  return m;
};
const idents = (n: import("typescript").Node, out = new Set<string>()) => {
  if (ts.isIdentifier(n)) out.add(n.text);
  n.forEachChild((c) => { idents(c, out); });
  return out;
};

const curText = readFileSync(cur, "utf8");
const lostText = readFileSync(lost, "utf8");
const curSf = sfOf(curText);
const lostSf = sfOf(lostText);
const curDecl = new Set<string>();
curSf.statements.forEach((s) => declNames(s).forEach((n) => curDecl.add(n)));
const curImp = importedNames(curSf);
const lostImp = importedNames(lostSf);
const byName = new Map<string, import("typescript").Statement>();
lostSf.statements.forEach((s) => declNames(s).forEach((n) => byName.set(n, s)));

const picked = new Map<import("typescript").Statement, string>();
const needImports = new Set<string>();
const visit = (name: string) => {
  const s = byName.get(name);
  if (!s) return;
  if (curDecl.has(name) || curImp.has(name)) return;
  if (picked.has(s)) return;
  picked.set(s, name);
  const own = new Set(declNames(s));
  for (const id of idents(s)) {
    if (own.has(id)) continue;
    if (byName.has(id) && !curDecl.has(id)) visit(id);
    else if (lostImp.has(id) && !curImp.has(id)) needImports.add(id);
  }
};
syms.forEach(visit);
const order = [...picked.keys()].sort((a, b) => a.pos - b.pos);
const text = order.map((s) => lostText.slice(s.getFullStart(), s.end).replace(/^\s*\n/, "").trimEnd()).join("\n\n");
console.log(`picked: ${[...picked.values()].join(", ")}`);
console.log(`missing imports needed: ${[...needImports].join(", ") || "none"}`);
console.log(`already-declared (kept current): ${syms.filter((n) => curDecl.has(n)).join(", ") || "none"}`);
if (write) {
  const fresh = readFileSync(cur, "utf8");
  const freshSf = sfOf(fresh);
  const have = new Set<string>();
  freshSf.statements.forEach((s) => declNames(s).forEach((n) => have.add(n)));
  if ([...picked.values()].some((n) => have.has(n))) throw new Error("file changed: a picked name now exists");
  writeFileSync(cur, fresh.replace(/\n*$/, "\n") + "\n" + text + "\n");
  console.log("written");
} else console.log("\n" + text);
