import ts from "typescript";
import { dirname, resolve } from "node:path";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";
const sf=ts.createSourceFile(file,await Bun.file(file).text(),99,true,ts.ScriptKind.TSX);
const imports=new Map(), hooks=[], demanded=new Set();
function visit(n) {
  if(ts.isImportDeclaration(n)&&ts.isStringLiteral(n.moduleSpecifier)&&n.moduleSpecifier.text.startsWith(".")) {
    const b=n.importClause?.namedBindings;
    if(b&&ts.isNamedImports(b)) for(const e of b.elements) imports.set(e.name.text,resolve(dirname(file),n.moduleSpecifier.text));
  }
  if(ts.isCallExpression(n)&&n.expression.getText(sf)==="Object.assign"&&n.arguments[0]?.getText(sf)==="core"&&ts.isCallExpression(n.arguments[1])&&ts.isIdentifier(n.arguments[1].expression)) hooks.push(n.arguments[1].expression.text);
  if(ts.isVariableDeclaration(n)&&n.initializer?.getText(sf)==="core"&&ts.isObjectBindingPattern(n.name)) for(const e of n.name.elements) demanded.add((e.propertyName??e.name).getText(sf));
  ts.forEachChild(n,visit);
}
visit(sf);
const produced=new Set();
for(const hook of hooks){
 const path=imports.get(hook); if(!path) throw Error(hook);
 const part=ts.createSourceFile(path,await Bun.file(path).text(),99,true,ts.ScriptKind.TS);
 const fn=part.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text===hook);
 const needed=new Set();
 function needs(n){
  if(ts.isPropertyAccessExpression(n)&&n.expression.getText(part)==="core")needed.add(n.name.text);
  if(ts.isVariableDeclaration(n)&&n.initializer?.getText(part)==="core"&&ts.isObjectBindingPattern(n.name)) for(const e of n.name.elements)needed.add((e.propertyName??e.name).getText(part));
  ts.forEachChild(n,needs);
 }
 if(fn)needs(fn);
 const absent=[...needed].filter(x=>!produced.has(x));
 if(absent.length)console.log("lane",hook,"missing predecessor",JSON.stringify(absent));
 const ret=fn?.body?.statements.findLast(x=>ts.isReturnStatement(x));
 if(!ret?.expression||!ts.isObjectLiteralExpression(ret.expression)) throw Error("opaque "+hook);
 for(const p of ret.expression.properties) if((ts.isShorthandPropertyAssignment(p)||ts.isPropertyAssignment(p))&&p.name) produced.add(p.name.getText(part));
}
console.log("hooks",hooks.length,"demanded",demanded.size,"produced",produced.size);
console.log("unprovided",JSON.stringify([...demanded].filter(x=>!produced.has(x))));
