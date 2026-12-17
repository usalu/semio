import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {retainedTwoHumanRootsV1,retainedTwoHumanWitnessV1} from "./retained-roots";
import schema from "./retained-roots.schema.json";
import cases from "./retained-roots.json";

test("retained browser roots separate the original, overlay, held witnesses and artifacts",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"browser-roots-"));
 try{
  for(const name of ["workspace","source/nested","overlay","artifacts"])mkdirSync(join(root,name),{recursive:true});
  writeFileSync(join(root,"source","witness.ts"),"export {};");writeFileSync(join(root,"workspace","live.ts"),"export {};");
  for(const row of cases){const value={workspace:join(root,row.workspace),source:join(root,row.source),renderer:join(root,row.renderer),output:join(root,row.output)};
   const within=(a:string,b:string)=>{const r=relative(a,b);return r===""||r!==".."&&!r.startsWith(".."+sep);};
   const independent=!within(value.source,value.workspace)&&value.workspace!==value.renderer&&!within(value.source,value.renderer)&&!within(value.renderer,value.source)&&!within(value.source,value.output);
   expect(independent).toBe(row.accept);if(row.accept)expect(retainedTwoHumanRootsV1(value).renderer).toBe(realpathSync(value.renderer));else expect(()=>retainedTwoHumanRootsV1(value)).toThrow();
  }
  expect(retainedTwoHumanWitnessV1(realpathSync(join(root,"source")),"witness.ts")).toBe(realpathSync(join(root,"source","witness.ts")));
  expect(()=>retainedTwoHumanWitnessV1(realpathSync(join(root,"source")),"../workspace/live.ts")).toThrow();
  expect(()=>retainedTwoHumanWitnessV1(realpathSync(join(root,"source")),join(root,"source","witness.ts"))).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the retained helper uses the joined listener without starting a second serve",async()=>{
 const text=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("browser.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="runTwoHumanCliWithRootsV1");if(!fn)throw Error("Browser dispatcher missing");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;let launches=0,runs=0,checks=0,prepares=0,refused=false;
 const values=[()=>{},(args:string[],flag:string)=>{const index=args.indexOf(flag);return index<0?undefined:args[index+1];},{edit:{check:"edit"}},async()=>{launches++;throw Error("unexpected serve");},async(root:string,options:any)=>{runs++;expect(prepares).toBe(1);expect(root).toBe("/workspace");expect(options.serves).toEqual(["http://127.0.0.1:6031/","http://127.0.0.1:6031/"]);return {rows:[{pass:true,kindId:"3d.process",checks:{}}],misses:[]};},[{label:"A"},{label:"B"}],resolve,join,()=>({}),()=>{},async(_root:unknown,_check:unknown,body:Function)=>body(),async(inv:unknown,prepare:Function,body:Function)=>{await prepare(inv);return body();},(root:string)=>{expect(root).toBe("/workspace");if(refused)throw Error("browser preparation refused");prepares++;}, {log:()=>{}}];
 const run=new Function("checkScriptInvocation","flagValue","JOURNEYS","withDevServe","runTwoHuman","DEVELOPMENT_HUMANS","resolve","join","acceptanceCheckResult","publishAcceptanceCheckResult","withAcceptanceRecord","withPreparedBrowserV1","prepareRepositoryBrowserV1","console",code+";return runTwoHumanCliWithRootsV1")(...values);
 const signal=new AbortController().signal,joined={origin:"http://127.0.0.1:6031",signal},retained={roots:{source:"/source"},joined,recheck:async()=>{checks++;}};
 await run({control:{signal}},"/workspace","/out",["--hub","http://127.0.0.1:6030","--serve",joined.origin],undefined,true,retained);
 expect(launches).toBe(0);expect(runs).toBe(1);expect(prepares).toBe(1);expect(checks).toBe(3);
 refused=true;await expect(run({control:{signal}},"/workspace","/out",["--hub","http://127.0.0.1:6030","--serve",joined.origin],undefined,true,retained)).rejects.toThrow("browser preparation refused");expect(runs).toBe(1);expect(launches).toBe(0);
});

test("the retained helper binds the original workspace and exact joined listener",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const root=realpathSync(mkdtempSync(join(generated,"browser-entry-")));
 try{
  for(const name of ["workspace","source","overlay","artifacts"])mkdirSync(join(root,name));
  const held={workspace:join(root,"workspace"),sourceRoot:join(root,"source"),overlay:join(root,"overlay"),digest:"a".repeat(64)},custody={},invocation={capabilities:{}},output=join(root,"artifacts");let active=true,original=true,called=false;
  const text=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("browser.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="runRetainedTwoHumanCliV1");if(!fn)throw Error("Retained browser entry missing");
  const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replace("export async function","async function");
  const run=new Function("checkScriptInvocation","requireRetainedHubChildCustodyV1","readNativeCallerAuthorityV1","retainedTwoHumanRootsV1","sameCallerCheckoutV1","flagValue","resolve","retainedTwoHumanWitnessV1","retainedProcessWitnessEntryV1","requireRetainedProcessRuntimeEntryV1","runTwoHumanCliWithRootsV1",code+";return runRetainedTwoHumanCliV1")(()=>{},(value:unknown)=>{if(value!==custody||!active)throw Error("custody revoked");return held;},()=>({original:{}}),retainedTwoHumanRootsV1,()=>original,(args:string[],flag:string)=>{const index=args.indexOf(flag);return index<0?undefined:args[index+1];},resolve,()=>{},()=>"edit",async()=>join(held.overlay,"witness.ts"),async(_inv:unknown,workspace:string,out:string,_segments:unknown,_opened:unknown,local:boolean,execution:any)=>{called=true;expect(workspace).toBe(held.workspace);expect(out).toBe(output);expect(local).toBe(true);expect(execution.roots.source).toBe(held.sourceRoot);expect(execution.roots.renderer).toBe(held.overlay);expect(execution.witness).toBe(join(held.overlay,"witness.ts"));await execution.recheck();active=false;await expect(execution.recheck()).rejects.toThrow("custody revoked");});
  const controller=new AbortController(),joined={origin:"http://127.0.0.1:6031",signal:controller.signal},args=["--serve",joined.origin,"--out",output,"--edit-witness-module","fixture"];
  await run(invocation,custody,output,args,joined);expect(called).toBe(true);active=true;original=false;await expect(run(invocation,custody,output,args,joined)).rejects.toThrow("Original browser workspace required");original=true;await expect(run(invocation,{},output,args,joined)).rejects.toThrow("custody revoked");await expect(run(invocation,custody,output,["--serve",joined.origin,"--out",held.sourceRoot],joined)).rejects.toThrow("Exact retained browser output required");await expect(run(invocation,custody,output,["--serve","http://127.0.0.1:6032"],joined)).rejects.toThrow("Exact joined renderer origin required");controller.abort();await expect(run(invocation,custody,output,args,joined)).rejects.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

