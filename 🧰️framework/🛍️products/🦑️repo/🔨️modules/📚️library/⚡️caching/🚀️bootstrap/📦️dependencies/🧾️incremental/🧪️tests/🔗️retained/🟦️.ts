import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};

test("scoped retained generations preserve exact proof and live maintenance",async()=>{
 expect(new Ajv().compile(fixture.schema)(fixture.cases)).toBe(true);
 const source=readFileSync(new URL("../../💾️storage/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("gate.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="verifyJavascriptDependencySyncCurrentV1");
 expect(node).toBeDefined();
 const producer=readFileSync(new URL("../../../💾️storage/🟦️.ts",import.meta.url),"utf8"),outer=producer.slice(producer.indexOf("async function runJavascriptDependencyStoreGenerationsV1"),producer.indexOf("async function pinJavascriptDependencyGenerationsV1"));
 const db=new Database(":memory:");
 try{
  const oracle=db.query(`SELECT CASE WHEN ?='missing-scope' THEN 'scopes' WHEN ?='runtime' THEN 'runtime' WHEN ?='maintenance' AND ? THEN 'obsolete-generations' WHEN ? IN ('generation','pointer','read') THEN 'generation:.' WHEN ?='installed' THEN 'installed:.' WHEN ?='providers' THEN 'providers:.' ELSE 'current' END AS result`);
  for(const row of fixture.cases){
   const generation="a".repeat(64),read="b".repeat(64),installed="c".repeat(64),scope={scope:".",generation,read,installed};
   const ports={readJavascriptDependencySyncReceiptV1:()=>({runtimeSha256:row.proof==="runtime"?"wrong":"runtime",scopes:[scope]}),syncRequestRowsV1:()=>row.proof==="missing-scope"?"incomplete":[scope],javascriptDependencySourceOwnerRuntimeV1:()=>"runtime",readdirSync:()=>row.obsolete?["old"]:[],join,javascriptDependencyGenerationDirectoryV1:"j",selectObsoleteJavascriptDependencyGenerationsV1:(names:string[])=>names,controlOf:()=>({check:()=>{}}),verifyJavascriptDependencyGenerationReceiptV1:async()=>row.proof==="generation"?{status:"stale"}:{status:"match",sha256:row.proof==="read"?"wrong":read,receipts:[{scope:".",generation:row.proof==="pointer"?"wrong":generation}]},generationCauseV1:()=>({class:"changed"}),requireNativeStoragePathV1:(_root:string,path:string)=>path,verifyJavascriptDependencyInstalledReceiptV1:async()=>row.proof==="installed"?undefined:{sha256:installed},javascriptDependencyMissingMemberProvidersOfDirectoryV1:()=>row.proof==="providers"?["@semio-tech/print"]:[]};
   const code=ts.transpileModule(node!.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,gate=new Function(...Object.keys(ports),code+";return verifyJavascriptDependencySyncCurrentV1;")(...Object.values(ports));
   const actual=await gate("/held",{root:"/store"},{},{kind:"scopes",owners:["."]},false,row.mode),result=actual.status==="current"?"current":actual.reason;
   if(row.proof==="valid"&&row.mode==="scoped-read"){await expect(gate("/held",{root:"/store"},{},{kind:"scopes",owners:["."]},true,"scoped-read")).rejects.toThrow("Read-only scoped dependency proof required");await expect(gate("/held",{root:"/store"},{},{kind:"all"},false,"scoped-read")).rejects.toThrow("Read-only scoped dependency proof required");}
   expect(result).toBe(row.expected);
   expect(result).toBe((oracle.get(row.proof,row.proof,row.mode,Number(row.obsolete),row.proof,row.proof,row.proof) as {result:string}).result);
  }
  expect(outer).toContain('requested,false,requested.kind==="scopes"?"scoped-read":"maintenance"');
 }finally{db.close();}
});
