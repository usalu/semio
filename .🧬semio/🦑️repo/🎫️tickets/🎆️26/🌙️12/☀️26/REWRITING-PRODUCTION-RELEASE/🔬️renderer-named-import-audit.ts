import ts from "typescript";
import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
const root="";
const names=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️surface-controls/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️surface-controls/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏯️tool-run-trace/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/⏯️tool-run-trace/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/⏯️tool-run-trace/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🟦️.ts"];
names.push('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🎯️targets/⚛️react/🟦️.tsx');
names.push(...["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🖥️board-ink-and-feed-hosts/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🌍️scene-and-world-hosts/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🔗️hub-connection-and-spaces/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🗣️interpreter-and-shell/🟦️.ts"]);
let pairs=0; const unresolved=[] as string[]; const absent=[] as string[];
function exportsOf(file:string,seen=new Set<string>()):Set<string>{
 if(seen.has(file))return new Set(); seen.add(file);
 const source=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);const out=new Set<string>();
 for(const n of source.statements){
  if(ts.isExportDeclaration(n)){if(n.exportClause&&ts.isNamedExports(n.exportClause)){for(const e of n.exportClause.elements)if(!e.isTypeOnly)out.add(e.name.text)}else if(!n.exportClause&&n.moduleSpecifier&&ts.isStringLiteral(n.moduleSpecifier)){const child=resolve(dirname(file),n.moduleSpecifier.text);if(existsSync(child))for(const x of exportsOf(child,seen))out.add(x)}}
  if(ts.canHaveModifiers(n)&&ts.getModifiers(n)?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)){
   if((ts.isFunctionDeclaration(n)||ts.isClassDeclaration(n)||ts.isEnumDeclaration(n))&&n.name)out.add(n.name.text);
   if(ts.isVariableStatement(n))for(const d of n.declarationList.declarations)if(ts.isIdentifier(d.name))out.add(d.name.text);
  }
 }
 return out;
}
function verify(source:string,from:string,nodes:readonly ts.BindingElement[]){if(!from.startsWith("."))return;const file=resolve(dirname(source),from);for(const n of nodes){if(n.isTypeOnly)continue;const name=(n.propertyName??n.name).getText().replaceAll("\"","");pairs++;if(!existsSync(file)){absent.push(`${source} -> ${from}: ${name}`);continue}if(!exportsOf(file).has(name))unresolved.push(`${source} -> ${from}: ${name}`)}}
function pairsFor(source:string,n:ts.Node){
 if(ts.isExportDeclaration(n)&&!n.isTypeOnly&&n.exportClause&&ts.isNamedExports(n.exportClause)&&n.moduleSpecifier&&ts.isStringLiteral(n.moduleSpecifier))verify(source,n.moduleSpecifier.text,n.exportClause.elements as any);
 if(ts.isImportDeclaration(n)&&!n.importClause?.isTypeOnly&&n.importClause?.namedBindings&&ts.isNamedImports(n.importClause.namedBindings)&&ts.isStringLiteral(n.moduleSpecifier))verify(source,n.moduleSpecifier.text,n.importClause.namedBindings.elements as any);
 if(ts.isVariableDeclaration(n)&&n.initializer){
  const bind=(name:ts.BindingName,expr:ts.Expression)=>{if(ts.isObjectBindingPattern(name)&&ts.isCallExpression(expr)&&expr.expression.kind===ts.SyntaxKind.ImportKeyword&&expr.arguments[0]&&ts.isStringLiteral(expr.arguments[0]))verify(source,expr.arguments[0].text,name.elements)};
  if(ts.isAwaitExpression(n.initializer)){const e=n.initializer.expression;bind(n.name,e);if(ts.isArrayBindingPattern(n.name)&&ts.isCallExpression(e)&&ts.isPropertyAccessExpression(e.expression)&&e.expression.getText()==="Promise.all"&&e.arguments[0]&&ts.isArrayLiteralExpression(e.arguments[0]))for(let i=0;i<n.name.elements.length;i++){const b=n.name.elements[i],a=e.arguments[0].elements[i];if(ts.isBindingElement(b)&&a&&ts.isExpression(a))bind(b.name,a)}}
 }
 ts.forEachChild(n,c=>pairsFor(source,c));
}
for(const name of names){const file=resolve(root,name);if(!existsSync(file)){console.log("MISSING ENTRY",file);continue};const source=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);pairsFor(file,source);
 const modules=new Map<string,string>();
 const take=(binding:ts.BindingName,expr:ts.Expression)=>{if(ts.isIdentifier(binding)&&ts.isCallExpression(expr)&&expr.expression.kind===ts.SyntaxKind.ImportKeyword&&expr.arguments[0]&&ts.isStringLiteral(expr.arguments[0]))modules.set(binding.text,expr.arguments[0].text)};
 const scan=(n:ts.Node)=>{if(ts.isVariableDeclaration(n)&&n.initializer&&ts.isAwaitExpression(n.initializer)){const e=n.initializer.expression;take(n.name,e);if(ts.isArrayBindingPattern(n.name)&&ts.isCallExpression(e)&&ts.isPropertyAccessExpression(e.expression)&&e.expression.getText()==="Promise.all"&&e.arguments[0]&&ts.isArrayLiteralExpression(e.arguments[0]))for(let i=0;i<n.name.elements.length;i++){const b=n.name.elements[i],a=e.arguments[0].elements[i];if(ts.isBindingElement(b)&&a&&ts.isExpression(a))take(b.name,a)}}ts.forEachChild(n,scan)};scan(source);
 const member=(n:ts.Node)=>{if(ts.isPropertyAccessExpression(n)&&ts.isIdentifier(n.expression)&&modules.has(n.expression.text)){const from=modules.get(n.expression.text)!;if(from.startsWith(".")){const target=resolve(dirname(file),from);pairs++;if(!existsSync(target))absent.push(`${file} -> ${from}: ${n.name.text}`);else if(!exportsOf(target).has(n.name.text))unresolved.push(`${file} -> ${from}: ${n.name.text}`)}}ts.forEachChild(n,member)};member(source);
}
console.log(JSON.stringify({pairs,missingFiles:absent,candidateNames:unresolved},null,2));
