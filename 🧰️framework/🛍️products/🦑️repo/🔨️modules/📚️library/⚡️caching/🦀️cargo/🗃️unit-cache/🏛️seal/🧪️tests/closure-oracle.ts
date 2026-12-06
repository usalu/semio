/** 🧭️ Independently resolves the compiler-wrapper capture with the TypeScript syntax tree and the seal asset rule. */
import {existsSync,readFileSync} from "node:fs";
import {dirname,extname,resolve} from "node:path";
import {parserTypescriptV1} from "../../../../../🏗️build/🚀️bootstrap/📦️parsers/🟨️.mjs";

const ts=parserTypescriptV1(),files=new Set<string>(),pending=process.argv.slice(2).map(path=>resolve(path));
const code=new Set([".ts",".mts",".cts",".tsx",".js",".mjs",".cjs",".jsx"]);
const literal=/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu;
while(pending.length){
 const path=pending.pop()!;if(files.has(path))continue;files.add(path);
 const text=readFileSync(path,"utf8");if(!code.has(extname(path)))continue;
 const tree=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,/\.tsx$/u.test(path)?ts.ScriptKind.TSX:/\.jsx$/u.test(path)?ts.ScriptKind.JSX:/\.[cm]?js$/u.test(path)?ts.ScriptKind.JS:ts.ScriptKind.TS);
 for(const node of tree.statements){
  if(ts.isImportDeclaration(node)){
   const clause=node.importClause,bindings=clause?.namedBindings;
   if(clause?.isTypeOnly||!clause?.name&&bindings&&ts.isNamedImports(bindings)&&bindings.elements.length>0&&bindings.elements.every(item=>item.isTypeOnly))continue;
  }else if(ts.isExportDeclaration(node)){
   if(node.isTypeOnly||node.exportClause&&ts.isNamedExports(node.exportClause)&&node.exportClause.elements.length>0&&node.exportClause.elements.every(item=>item.isTypeOnly))continue;
  }else continue;
  const specifier=node.moduleSpecifier;
  if(specifier&&ts.isStringLiteral(specifier)&&/^\.\.?\//u.test(specifier.text))pending.push(resolve(dirname(path),specifier.text));
 }
 for(const match of text.matchAll(literal)){
  const target=resolve(dirname(path),match[2]!);
  if(!/\.d\.[cm]?ts$/u.test(target)&&existsSync(target))pending.push(target);
 }
}
console.log(JSON.stringify([...files].sort()));
