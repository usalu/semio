import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {rootDevPlaygroundChildCapabilitiesV1} from "../🟦️.ts";
import {rootDevPlaygroundRequestV1,rootDevPlaygroundPreparedChildV1} from "../📨️playground-request/🟦️.ts";
import fixture from "./retained-capabilities.json" with {type:"json"};

test("held playground capability issuance does not plan live generated inputs",async()=>{
 const source=ts.createSourceFile("birth.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="rootDevPlaygroundFreshCapabilitiesV1");if(!fn)throw Error("Actual capability owner required");
 const text=fn.getText(source).replace(/^export /u,"").replace(/\bimport\(/gu,"load(");
 const code=ts.transpileModule(text+";return rootDevPlaygroundFreshCapabilitiesV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ?1=0 then null when ?2=1 or ?3=1 then 0 else 1 end as generated");
  for(const row of fixture.cases){
   let stages=0;
   const load=async(path:string)=>path.includes("📥️caller")?{createNativeBuildCallerCapabilitiesV1:(_root:string,argv:string[])=>({arguments:["repo",...argv],launches:[["repo",...argv]],buildMode:argv[4]})}:path.includes("🧭️invocation")?{parseBuildInvocationV1:()=>({tool:"nx"})}:{runPlaygroundStageV1:async()=>{stages++;return{generated:[["run","fixture:generate"]]};}};
   const run=new Function("rootDevPlaygroundRequestV1","rootDevPlaygroundChildCapabilitiesV1","refuseDevV1","load",code)(rootDevPlaygroundRequestV1,rootDevPlaygroundChildCapabilitiesV1,()=>Error("profile"),load);
   const parsed=rootDevPlaygroundRequestV1(row.argv),result=await run("/workspace",row.argv,{}),expected=oracle.get(Number(parsed!==null),Number(parsed?.serveExisting===true),Number(parsed?.sourceCutDigest!==undefined)) as {generated:number|null};
   expect(expected.generated===null?null:Boolean(expected.generated),row.name).toBe(row.generated);
   expect(result===null?null:stages>0,row.name).toBe(row.generated);
   if(result){const child=rootDevPlaygroundPreparedChildV1(row.argv);expect(result.launches).toEqual([["repo",...row.argv],...(child?[["repo",...child]]:[]),...(row.generated?[["repo","run","fixture:generate"]]:[])]);}
  }
 }finally{db.close();}
});

test("fresh playground keeps validated authored resources and only generated child launches",async()=>{
 const source=ts.createSourceFile("birth.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="rootDevPlaygroundFreshCapabilitiesV1");if(!fn)throw Error("Actual capability owner required");
 const text=fn.getText(source).replace(/^export /u,"").replace(/\bimport\(/gu,"load(");
 const code=ts.transpileModule(text+";return rootDevPlaygroundFreshCapabilitiesV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const caller=await import("../../../../🏗️build/📥️caller/🟦️.ts"),root=process.cwd(),argv=fixture.cases.find(row=>row.name==="fresh")!.argv;
 const original=caller.createNativeBuildCallerCapabilitiesV1(root,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
 const authored={...original,native:{...original.native,child:{...original.native.child,maximumElapsedMilliseconds:43200000}}};
 let stages=0;
 const load=async(path:string)=>path.includes("📥️caller")?caller:path.includes("🧭️invocation")?{parseBuildInvocationV1:()=>({tool:"nx"})}:{runPlaygroundStageV1:async()=>{stages++;return{generated:[["run","fixture:generate"]]};}};
 const run=new Function("rootDevPlaygroundRequestV1","rootDevPlaygroundChildCapabilitiesV1","refuseDevV1","load",code)(rootDevPlaygroundRequestV1,rootDevPlaygroundChildCapabilitiesV1,()=>Error("profile"),load);
 const result=await run(root,argv,{SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(authored)});
 expect(result.native).toEqual(authored.native);expect(stages).toBe(1);expect(result.launches).toEqual([original.arguments,["repo","run","fixture:generate"]]);
});
