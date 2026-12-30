/** ⚖️ Law: \`repo\` runs from a sealed image whose loader answers \`readFileSync\`, \`readFile\` and \`fs.promises.readFile\` of its own files with the captured bytes, so no source of the landing reads through them: every read goes by descriptor (\`landLiveBytesV1\`, \`landLiveTextV1\`). The land image is the one loader that captures bytes itself.
 * @see ../../🟦️.ts
 * @see ../../../🧊️image/🟦️.ts */
import {expect,test} from "bun:test";
import {readdirSync,readFileSync} from "node:fs";
import {join,relative,sep} from "node:path";
import ts from "typescript";

const LAND=join(import.meta.dir,"../../.."),LOADER="🧊️image/🟦️.ts",READS=new Set(["readFileSync","readFile","createReadStream"]),MODULES=/^(?:node:)?fs(?:\/promises)?$/u;
const sources=(folder:string):string[]=>readdirSync(folder,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?entry.name==="🧪️tests"||entry.name==="node_modules"?[]:sources(join(folder,entry.name)):/\.(?:[cm]?ts|[cm]?js)$/u.test(entry.name)&&!/\.test\./u.test(entry.name)?[join(folder,entry.name)]:[]);
const violations=(text:string):string[]=>{
 const found:string[]=[],file=ts.createSourceFile("source.ts",text,ts.ScriptTarget.Latest,true);
 const walk=(node:import("typescript").Node):void=>{
  if(ts.isImportDeclaration(node)&&ts.isStringLiteral(node.moduleSpecifier)&&MODULES.test(node.moduleSpecifier.text)&&!node.importClause?.isTypeOnly){
   const clause=node.importClause,named=clause?.namedBindings;
   if(clause?.name||named&&ts.isNamespaceImport(named))found.push("whole "+node.moduleSpecifier.text);
   if(named&&ts.isNamedImports(named))for(const element of named.elements)if(!element.isTypeOnly&&(READS.has((element.propertyName??element.name).text)||(element.propertyName??element.name).text==="promises"))found.push((element.propertyName??element.name).text);
  }
  if(ts.isCallExpression(node)&&(node.expression.kind===ts.SyntaxKind.ImportKeyword||node.expression.getText()==="require")&&node.arguments[0]&&ts.isStringLiteral(node.arguments[0])&&MODULES.test(node.arguments[0].text))found.push("dynamic "+node.arguments[0].text);
  if(ts.isPropertyAccessExpression(node)&&node.getText()==="Bun.file")found.push("Bun.file");
  ts.forEachChild(node,walk);
 };
 walk(file);
 return found;
};

test("the law sees every way to read through the runtime",()=>{
 for(const text of ['import {readFileSync} from "node:fs";','import {readFile as read} from "node:fs/promises";','import * as fs from "fs";','import fs from "node:fs";','import {promises} from "node:fs";','await import("node:fs");','require("fs");','Bun.file("x");'])expect([text,violations(text).length>0]).toEqual([text,true]);
 for(const text of ['import {readdirSync,openSync,readSync,type Dirent} from "node:fs";','const note="readFileSync(x)";','import {landLiveTextV1} from "../📖️live-read/🟦️.ts";'])expect([text,violations(text)]).toEqual([text,[]]);
});

test("no source of the landing reads a file through the loader of the sealed image",()=>{
 const found=sources(LAND).map(path=>relative(LAND,path).split(sep).join("/")).filter(path=>path!==LOADER).flatMap(path=>violations(readFileSync(join(LAND,path),"utf8")).map(what=>path+": "+what));
 expect(found).toEqual([]);
 expect(violations(readFileSync(join(LAND,LOADER),"utf8"))).toContain("readFileSync");
});
