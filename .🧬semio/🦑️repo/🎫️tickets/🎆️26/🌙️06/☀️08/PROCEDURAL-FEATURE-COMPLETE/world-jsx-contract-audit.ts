import ts from "typescript";
import { dirname, resolve } from "node:path";
const entry = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";
const sf = ts.createSourceFile(entry, await Bun.file(entry).text(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const imports = new Map(), calls = [];
function visit(n) {
  if (ts.isImportDeclaration(n) && ts.isStringLiteral(n.moduleSpecifier) && n.moduleSpecifier.text.startsWith(".")) {
    const named = n.importClause?.namedBindings;
    if (named && ts.isNamedImports(named)) for (const e of named.elements) imports.set(e.name.text, {path:resolve(dirname(entry),n.moduleSpecifier.text), name:(e.propertyName ?? e.name).text});
  }
  if (ts.isJsxSelfClosingElement(n) || ts.isJsxOpeningElement(n)) {
    const attrs = n.attributes.properties;
    if (ts.isIdentifier(n.tagName) && !attrs.some(ts.isJsxSpreadAttribute)) calls.push({name:n.tagName.text, attrs:new Set(attrs.map(a=>a.name?.text).filter(Boolean))});
  }
  ts.forEachChild(n,visit);
}
visit(sf);
let checked=0;
for (const call of calls) {
  const imp=imports.get(call.name); if (!imp || !(await Bun.file(imp.path).exists())) continue;
  const src=ts.createSourceFile(imp.path,await Bun.file(imp.path).text(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const fn=src.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text===imp.name);
  const p=fn?.parameters[0]; if (!p?.type || !ts.isTypeLiteralNode(p.type)) continue;
  const required=p.type.members.filter(ts.isPropertySignature).filter(x=>!x.questionToken && x.name && (ts.isIdentifier(x.name)||ts.isStringLiteral(x.name))).map(x=>x.name.text);
  const missing=required.filter(x=>!call.attrs.has(x) && x!=="children");
  checked++;
  if(missing.length) console.log(call.name,missing.join(","),imp.path);
}
console.log("checked direct local inline prop signatures",checked);
