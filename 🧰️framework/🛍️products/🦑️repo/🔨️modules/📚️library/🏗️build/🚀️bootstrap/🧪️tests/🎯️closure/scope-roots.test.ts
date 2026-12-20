import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import {evaluateGeneratedSourceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from "./scope-roots.json" with {type:"json"};

test("scope selection reads the cut while dependency publication stays on the issued owner",async()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"scope-roots-")),db=new Database(":memory:");
 try{for(const row of fixture){
  const live=join(base,row.name.replaceAll(" ","-"),"live"),cut=row.frozen?join(base,row.name.replaceAll(" ","-"),"cut"):live;mkdirSync(live,{recursive:true});mkdirSync(cut,{recursive:true});
  const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("bootstrap.ts",source,ts.ScriptTarget.Latest,true),node=ast.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="ensureBuildScopesV1");if(!node)throw Error("Source owner required");
  const code=ts.transpileModule(node.getText(ast).replace(/^export /u,"").replaceAll("import(","fakeImport("),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
  let scopeRoot="",receiptRoot="",producerRoot="";const readmission=Error("fresh lane required");
  const fakeImport=async(path:string)=>path.includes("ledger")?{cacheAreaHomeV1:(root:string)=>{receiptRoot=root;return {directory:root};}}:path.includes("incremental/💾️storage")?{readJavascriptDependencySyncReceiptV1:()=>row.ready?{}:undefined}:path.includes("incremental/🟦️")?{syncRequestRowsV1:()=>"complete"}:path.includes("image-growth")?{withGrowableJavascriptDependencyStorageV1:async(root:string,_inv:unknown,_control:unknown,run:(store:unknown,control:unknown)=>Promise<void>)=>run({}, {})}:path.includes("dependencies/🟦️")?{dependencyReadmissionV1:()=>readmission}:{prepareJavascriptDependencies:async(_mode:string,root:string)=>{producerRoot=root;writeFileSync(join(root,"published"),"ok");}};
  const run=evaluateGeneratedSourceV1(code,"ensureBuildScopesV1",{requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},buildBootstrapRootV1:()=>live,javascriptDeclaredScopesV1:(root:string)=>{scopeRoot=root;return [".","scope"];},javascriptScopeOwnersV1:()=>["scope"],buildPolicy:{javascriptInstallRoots:[]},fakeImport,join,resolve:(await import("node:path")).resolve});
  let result:unknown;try{await run(cut,{}, {},()=>["scope/project"],{});}catch(error){result=error;}
  const oracle=db.query("select (not ?1) as producer, (?2 and not ?1) as readmission").get(Number(row.ready),Number(row.frozen));expect(oracle).toEqual({producer:Number(row.producer),readmission:Number(row.readmission)});
  expect(scopeRoot).toBe(cut);expect(receiptRoot).toBe(live);expect(Boolean(producerRoot)).toBe(row.producer);if(producerRoot)expect(producerRoot).toBe(live);if(row.readmission)expect(result).toBe(readmission);else expect(result).toBeUndefined();if(row.frozen)expect(existsSync(join(cut,"published"))).toBe(false);
 }}finally{db.close();rmSync(base,{recursive:true,force:true});}
});
