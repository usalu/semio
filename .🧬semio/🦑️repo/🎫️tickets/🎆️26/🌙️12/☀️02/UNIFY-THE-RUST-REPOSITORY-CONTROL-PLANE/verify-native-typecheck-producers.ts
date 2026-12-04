/** 🧪 Compares generated-input owner dispatch through the real compiler and public typecheck command library. */
import assert from "node:assert/strict";
import {test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=realpathSync(process.cwd()),native=realpathSync(process.env.SEMIO_TYPECHECK_VERIFY_BINARY!);
const work=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck");
const load=async(relative:string)=>import(pathToFileURL(resolve(work,relative)).href);
const {runTypecheckCliV1}=await load("⌨️command/🟦️.ts");
const {typecheckCacheDirectoryV1}=await load("🟦️.ts");
const {readAskedOwnersV1}=await load("🏭️generated-inputs/🟦️.ts");
const channel=await Bun.file(join(work,"🏃️local/🔣️.json")).json();
const key=channel.definitions.Port.const.environment as string;
const generated=join(import.meta.dir,"🗑️generated"),target="fixture:build";
const temp=mkdtempSync(join(generated,"tco-"));

test("real compiler producer dispatch agrees with the independent reference",async()=>{
 try{
 for(const mode of ["stale","changed","unchanged"] as const){
  const outputs=[];
  for(const candidate of [false,true]){
   const fixture=join(temp,mode+(candidate?"-native":"-reference")),source=join(fixture,"check.ts"),out=join(fixture,"out/value.ts");
   mkdirSync(join(fixture,"out"),{recursive:true});
   writeFileSync(source,'import {value} from "./out/value";export const consumer:boolean=value;\n');
   writeFileSync(out,'export const value="outdated";\n');
   utimesSync(out,1,1);utimesSync(source,2,2);utimesSync(fixture,1,1);
   process.env.SEMIO_TOOL_REPO=native;
   process.env.SEMIO_TYPECHECK_CACHE=fixture+"-cache";
   if(candidate)process.env[key]=native;else delete process.env[key];
   const options=["--lang=en","--local","--json","--no-importers",source];
   const lines:string[]=[],diagnostics:string[]=[],asked:string[]=[];
   const code=await runTypecheckCliV1(root,options,process.env,(line:string)=>lines.push(line),{
    directory:root,notice:(line:string)=>diagnostics.push(line),
    run:{
     producerIndex:{contracts:[{target,roots:[relative(root,join(fixture,"out")).split("\\").join("/")],
      inputs:mode==="stale"?[relative(root,source).split("\\").join("/")]:[]}],wasm:new Map()},
     produceInputs:async(targets:readonly string[],signal:AbortSignal|undefined,settle?:(target:string)=>void)=>{
      assert(!signal?.aborted);assert.deepEqual(targets,[target]);asked.push(...targets);
      if(mode!=="unchanged")writeFileSync(out,"export const value=true;\n");
      if(mode==="stale"){assert(settle);settle(target);}
     },
    },
   });
   assert.equal(code,mode==="unchanged"?1:0,diagnostics.join("\n"));
   assert.deepEqual(asked,[target]);
   const cache=typecheckCacheDirectoryV1(root,process.env),ledger=readAskedOwnersV1(cache);
   assert.deepEqual(ledger,mode==="stale"?{[target]:2000}:{});
   const report=JSON.parse(lines[0]!);
   assert.equal(report.status,mode==="unchanged"?"failed":"passed");
   if(mode==="unchanged")assert(report.diagnostics.some((row:{code:string})=>row.code==="TS2322"));
   outputs.push(report);
  }
  assert.deepEqual(outputs.map(({status,errors,files,importers})=>({status,errors,files,importers})),
   Array(2).fill({status:mode==="unchanged"?"failed":"passed",errors:mode==="unchanged"?1:0,files:1,importers:0}));
  console.log(mode,"matched actual TypeScript and generated owner ledger");
 }
 }finally{rmSync(temp,{recursive:true,force:true});}
},600_000);
