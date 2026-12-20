import ts from "typescript";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import assert from "node:assert/strict";

const root=process.cwd(),here=dirname(fileURLToPath(import.meta.url));
const boot=await import(pathToFileURL(process.env.BOOT_IMPORT_PROGRAM??resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs")).href);
const data=JSON.parse(readFileSync(process.env.BOOT_IMPORT_CASES??resolve(here,"boot-import-cases.json"),"utf8"));
const cases=Array.isArray(data)?data:data.relativeImports;
for(const row of cases){
 const file=ts.createSourceFile("fixture.ts",row.text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 assert.equal(file.parseDiagnostics.length,0,row.name);
 const found=[];
 for(const node of file.statements){
  if((ts.isImportDeclaration(node)||ts.isExportDeclaration(node))&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)&&!node.importClause?.isTypeOnly&&!node.isTypeOnly){
   const path=node.moduleSpecifier.text;
   if(path.startsWith("./")||path.startsWith("../"))found.push({path,static:true});
  }
 }
 const walk=node=>{if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&node.arguments.length===1&&ts.isStringLiteral(node.arguments[0])){const path=node.arguments[0].text;if(path.startsWith("./")||path.startsWith("../"))found.push({path,static:false});}ts.forEachChild(node,walk);};
 walk(file);
 assert.deepEqual(found,row.expected,row.name+" TypeScript");
 assert.deepEqual(boot.relativeImportsV1(row.text),row.expected,row.name+" boot");
}
console.log(`${cases.length} boot import cases agree with TypeScript`);
