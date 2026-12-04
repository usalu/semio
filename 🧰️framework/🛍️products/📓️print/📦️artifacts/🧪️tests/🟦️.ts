import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {posix,win32,resolve} from "node:path";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {printArtifactLayoutV1,runPrintWorkersV1,printScratchOwnerV1} from "../🟦️.ts";
import { readInferenceSourceV1 } from "@semio-tech/repo-lib/test-values";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};

test("Print fixed artifact layouts agree with closed Ajv corpus and SQLite projection",()=>{const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");try{db.exec("create table layout(root text,relative text)");for(const row of corpus.cases){expect(validate(row.request),JSON.stringify(validate.errors)).toBe(true);const actual=printArtifactLayoutV1("/managed",row.request);db.exec("delete from layout");db.query("insert into layout values(?,?)").run("/managed",row.relative);expect(actual.directory).toBe((db.query("select root||'/'||relative as path from layout").get()as{path:string}).path);expect(String(actual.store)).toBe(row.store);expect(actual.directory).toBe(posix.join("/managed",row.relative));expect(printArtifactLayoutV1("C:\\managed",row.request).directory).toBe(win32.join("C:\\managed",...row.relative.split("/")));}for(const row of corpus.invalid){expect(validate(row)).toBe(false);expect(()=>printArtifactLayoutV1("/managed",row)).toThrow();}expect(()=>printArtifactLayoutV1("relative",corpus.cases[0]?.request)).toThrow();expect(()=>printArtifactLayoutV1("/"+"x".repeat(220),corpus.cases[0]?.request)).toThrow();}finally{db.close();}});

test("Print workers bound accepted births and drain exact Error and undefined failures",async()=>{for(const reason of[new Error("worker failure"),undefined]){const events:string[]=[],controller=new AbortController();let active=0,maximum=0,completed=0;let release:()=>void=()=>{};const gate=new Promise<void>(done=>{release=done;});const work=runPrintWorkersV1(Array.from({length:12},(_,i)=>i),controller.signal,async value=>{active++;maximum=Math.max(maximum,active);events.push("start:"+value);try{if(value===0)throw reason;await gate;completed++;}finally{active--;}});const observed=work.then(()=>({failed:false,reason:null}),reason=>({failed:true,reason}));await Promise.resolve();await Promise.resolve();expect(active).toBeGreaterThan(0);expect(maximum).toBeLessThanOrEqual(4);let settled=false;void observed.then(()=>{settled=true;});await Promise.resolve();expect(settled).toBe(false);release();const result=await observed;expect(result.failed).toBe(true);expect(result.reason).toBe(reason);expect(active).toBe(0);expect(completed).toBeLessThanOrEqual(3);expect(events.length).toBeLessThanOrEqual(4);}let effects=0;const stopped=new AbortController();stopped.abort(new Error("pre-cancelled"));await expect(runPrintWorkersV1([1],stopped.signal,async()=>{effects++;})).rejects.toThrow("pre-cancelled");expect(effects).toBe(0);});

test("actual Print bundle preparation uses bounded joined workers before publication",()=>{
 const path=resolve(import.meta.dir,"../📥️material/📤️producer/🟦️.ts"),source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.ES2022,true),calls:ts.CallExpression[]=[];const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="runPrintWorkersV1")calls.push(node);node.forEachChild(visit);};visit(source);expect(calls).toHaveLength(1);const call=calls[0];if(!call)throw Error("Actual Print bundle worker owner missing");expect(call.arguments[0]?.getText(source)).toBe("bundle.files");expect(call.arguments[1]?.getText(source)).toBe("sink.control.signal");expect(call.arguments[2]?.getText(source)).toContain("readPrintBundleRangeV1(response,file,bundle.archiveBytes,sink.control)");expect(source.text.includes("failure ??= error")).toBe(false);
});

test("Print worker success processes every captured item exactly once and preserves cancellation reason",async()=>{
 const input=Array.from({length:17},(_,i)=>i),seen:number[]=[];let active=0,maximum=0;await runPrintWorkersV1(input,new AbortController().signal,async value=>{active++;maximum=Math.max(maximum,active);await Promise.resolve();seen.push(value);active--;});expect(seen.sort((a,b)=>a-b)).toEqual(input);expect(new Set(seen).size).toBe(input.length);expect(maximum).toBeLessThanOrEqual(4);expect(active).toBe(0);const controller=new AbortController(),reason=new Error("accepted worker cancelled");let failed=false,actual:unknown;try{await runPrintWorkersV1([1,2,3,4,5],controller.signal,async(_,signal)=>{controller.abort(reason);signal.throwIfAborted();});}catch(error){failed=true;actual=error;}expect(failed).toBe(true);expect(actual).toBe(reason);
});


test("Print workers honour a smaller requested worker count, a result slot per index and reject a non-positive count",async()=>{
 const input=Array.from({length:9},(_,i)=>i),results:number[]=[];let active=0,maximum=0;await runPrintWorkersV1(input,new AbortController().signal,async(value,_signal,index)=>{active++;maximum=Math.max(maximum,active);await new Promise(resolve=>setTimeout(resolve,9-value));results[index]=value*2;active--;},2);
 expect(maximum).toBe(2);expect(results).toEqual(input.map(value=>value*2));
 let refused=false;try{await runPrintWorkersV1(input,new AbortController().signal,async()=>{},0);}catch{refused=true;}expect(refused).toBe(true);
});

test("Print scratch identities are canonical portable DATA distinct from receipt owners",()=>{const db=new Database(":memory:");try{db.exec("create table scopes(name text)");for(const name of["material/tectonic","material/tex","material/fonts","compiler","verify-tectonic","native/chart-grammar"]){db.exec("delete from scopes");db.query("insert into scopes values(?)").run(name);const expected=db.query<{owner:string},[]>("select 'print/'||name owner from scopes").get();if(!expected)throw Error("Independent scratch owner row required");expect(printScratchOwnerV1(name)).toBe(expected.owner);}for(const name of["@semio-tech/print:compiler","../escape","", "native\\escape"])expect(()=>printScratchOwnerV1(name)).toThrow();}finally{db.close();}});

import{printArtifactNxOutputV1}from"../🟦️.ts";
import { enforcementBudgetPolicy as cachePolicy } from "@semio-tech/repo-lib/storage";
import { nativeBuildStorageSchema as nativeSchema } from "@semio-tech/process/artifacts/native-build/storage/schema";
test("Print Nx DATA output templates select the same bounded producer slot in either actual mode",()=>{const db=new Database(":memory:"),workspace=resolve(import.meta.dir,"../../../../..");try{db.exec("create table outputs(root text,mount text,relative text)");for(const row of corpus.cases){if(row.store!=="products"){expect(()=>printArtifactNxOutputV1(workspace,row.request)).toThrow();continue;}db.exec("delete from outputs");db.query("insert into outputs values(?,?,?)").run(cachePolicy.partitions.products.directory,nativeSchema.definitions.ImageProtocol.const.mountDirectory,row.relative);const actual=printArtifactNxOutputV1(workspace,row.request),expected=db.query<{output:string},[]>("select '{workspaceRoot}/'||root||'/'||mount||'/'||relative output from outputs").get()?.output;if(!expected)throw Error("Independent output projection required");expect(actual.replaceAll("{options.env.SEMIO_BUILD_MODE}",row.request.mode)).toBe(expected);expect(actual).not.toContain("dist/");}const source=ts.createSourceFile("component-targets.mjs",readInferenceSourceV1("component-targets"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="printDocumentTargets");if(!owner)throw Error("Actual inferred Print owner required");expect(owner.getText(source)).toContain("printArtifactNxOutputV1(workspaceRoot");expect(owner.getText(source)).not.toContain("dist/documents");const project=JSON.parse(readFileSync(resolve(import.meta.dir,"../../📦️packages/🟦️typescript/📋️project.json"),"utf8"));expect(project.targets.fonts.outputs).toEqual([printArtifactNxOutputV1(workspace,{version:1,kind:"fonts",mode:"prototype"})]);}finally{db.close();}});

import toolchain from "../../🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🔣️.json" with {type:"json"};
import {tectonicDistributionV1} from "../📥️material/🟦️.ts";
test("every authored Tectonic host has a portable fixed artifact slot",()=>{const validate=new Ajv({strict:true}).compile(schema);for(const host of toolchain.platforms){const distribution=tectonicDistributionV1(host.platform,host.architecture),request={version:1,kind:"tectonic",mode:"prototype",target:distribution.target};expect(validate(request),host.platform+"/"+host.architecture).toBe(true);const vector=corpus.cases.find(row=>row.request.kind==="tectonic"&&"target"in row.request&&row.request.target===distribution.target);expect(vector,distribution.target).toBeDefined();expect(printArtifactLayoutV1("/managed",request).directory).toBe(posix.join("/managed","print","tectonic",distribution.target));}});

test("Print graph output remains workspace-relative while the artifact store belongs to the live machine",()=>{
 const checkout=resolve(import.meta.dir,"../../../../.."),snapshot=resolve(checkout,"snapshot","selected");
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 process.env.SEMIO_MACHINE_STATE_DIRECTORY=resolve(checkout,".cache");
 const db=new Database(":memory:");
 try{
  db.exec("create table output(directory text,mount text,relative text)");
  for(const row of corpus.cases){
   if(row.store!=="products")continue;
   db.exec("delete from output");
   db.query("insert into output values(?,?,?)").run(cachePolicy.partitions.products.directory,nativeSchema.definitions.ImageProtocol.const.mountDirectory,row.relative);
   const expected=db.query<{path:string},[]>("select '{workspaceRoot}/'||directory||'/'||mount||'/'||relative path from output").get()?.path;
   expect(expected).toBeDefined();
   expect(printArtifactNxOutputV1(snapshot,row.request).replace("{options.env.SEMIO_BUILD_MODE}",row.request.mode)).toBe(expected);
  }
 }finally{
  db.close();
  if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;
 }
});
