import {Database} from "bun:sqlite";
import {isCompileProgramV1} from "../../../../../../../../🔨️modules/🏃️process/🪜️priority/🟦️.ts";
import activeBudget from "./active-budget.json" with {type:"json"};
import refreshOutcomeRows from "./refresh-outcomes.json" with {type:"json"};
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import {readUsedRecordV1,USED_RECORD_ENVIRONMENT_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import {nativeLocalTypecheckV1} from "../🟦️.ts";
import {resolveTypecheckPathsV1,runTypecheckV1,typecheckStatusV1,typecheckArgumentsV1,typecheckCacheDirectoryV1} from "../../🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import compiler from "../../⚙️compiler/🔣️.json" with {type:"json"};
import contract from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import routing from "./🚏️routing.json" with {type:"json"};
import {runTypecheckCliV1} from "../../⌨️command/🟦️.ts";
import {typecheckViaFleetV1} from "../../../🛰️fleet-run/🟦️.ts";

const native=process.env.SEMIO_TEST_NATIVE_TYPECHECK,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return realpathSync(directory);})();

test.skipIf(!native||!artifacts)("local Rust workflow uses the generated owner and records the actual compiler files",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "tl-")),output=join(area,fixture.output),source=join(area,"entry.ts"),record=join(area,"used");
 const rel=(path:string)=>relative(root,path).split(sep).join("/");
 const saved={...process.env};
 try{
  Object.assign(process.env,{SEMIO_TOOL_REPO:native,[contract.definitions.Port.const.environment]:native,[compiler.definitions.Port.const.environment]:native,[USED_RECORD_ENVIRONMENT_V1]:record});
  const options=typecheckArgumentsV1(["--local","--no-importers",source]);
  for(const [index,text] of [fixture.source,fixture.invalid,fixture.source,fixture.invalid].entries()){
   writeFileSync(source,text);
   const touched=resolveTypecheckPathsV1(root,root,[source]);
   const calls:string[][]=[];
   const resetOutput=()=>{
    rmSync(output,{force:true,recursive:true});
    if(index<2)return;
    mkdirSync(output,{recursive:true});
    const old=join(output,"amount.ts");
    writeFileSync(old,fixture.outdated);
    utimesSync(old,1,1);
   };
   const ports={producerIndex:{contracts:[{target:fixture.target,roots:[rel(output)]}],wasm:new Map(),sourcesOf:()=>[source]},produceInputs:async(targets:readonly string[],_signal?:AbortSignal,settled?:(target:string)=>void)=>{
    calls.push([...targets]);
    mkdirSync(output,{recursive:true});
    writeFileSync(join(output,"amount.ts"),fixture.generated);
    for(const target of targets)settled?.(target);
   }};
   resetOutput();
   rmSync(record,{force:true,recursive:true});
   process.env[policy.cache.variable]=join(area,"native"+index);
   const obtained=await nativeLocalTypecheckV1(root,root,options,"en",{...ports,cacheDirectory:typecheckCacheDirectoryV1(root,process.env)});
   expect(obtained,obtained&&"refusal" in obtained?obtained.refusal:`Local workflow case ${index+1}`).toHaveProperty("result");
   expect(calls.splice(0)).toEqual([[fixture.target]]);
   expect(readUsedRecordV1(record)).toContain(rel(source));
   expect(readUsedRecordV1(record)).toContain(rel(join(output,"amount.ts")));
   resetOutput();
   const expected=await runTypecheckV1(root,touched,options,"en",{...ports,cacheDirectory:join(area,"oracle"+index)});
   expect(calls).toEqual([[fixture.target]]);
   expect(obtained&&"result" in obtained?{...obtained.result,seconds:0}:obtained).toEqual({...expected,seconds:0});
   expect(expected.status).toBe(index%2===0?"passed":"failed");
   if(index%2!==0)expect(expected.diagnostics[0]?.code).toBe(fixture.error);
  }
 }finally{
  for(const name of ["SEMIO_TOOL_REPO",contract.definitions.Port.const.environment,compiler.definitions.Port.const.environment,USED_RECORD_ENVIRONMENT_V1,policy.cache.variable]){
   if(saved[name]===undefined)delete process.env[name];
   else process.env[name]=saved[name];
  }
  rmSync(area,{force:true,recursive:true});
 }
},60000);

test.skipIf(!native||!artifacts)("default placement keeps delegated stats and routes only actual local work through Rust",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "tr-")),source=join(area,"entry.ts"),record=join(area,"used");
 const saved={...process.env};
 try{
  Object.assign(process.env,{SEMIO_TOOL_REPO:native,[contract.definitions.Port.const.environment]:native,[compiler.definitions.Port.const.environment]:native,[USED_RECORD_ENVIRONMENT_V1]:record});
  writeFileSync(source,routing.source);
  for(const entry of routing.rows){
   const out:string[]=[],notices:string[]=[],asked:string[]=[];
   rmSync(record,{force:true,recursive:true});
   const environment={...process.env,SEMIO_LANGUAGE:"en",[policy.cache.variable]:join(area,entry.name)};
   delete environment.SEMIO_TEST_FILE_OFFLOAD;
   if("mode" in entry)environment.SEMIO_TEST_FILE_OFFLOAD=entry.mode;
   process.env[policy.cache.variable]=environment[policy.cache.variable];
   const status=await runTypecheckCliV1(root,["--json",...entry.flags,source],environment,line=>out.push(line),{
    directory:root,notice:line=>notices.push(line),fleet:(input,ports,limits)=>typecheckViaFleetV1(input,{...ports,remote:async request=>{
     asked.push(...request.gate.paths);
     const verdict={kind:"verdict" as const,worker:routing.remote.worker,seconds:routing.remote.seconds,passed:true,lines:[routing.remote.result],tail:routing.remote.result};
     if(entry.name==="delegated")return verdict;
     if(entry.name==="unreadable")return {...verdict,tail:"unreadable"};
     return {kind:"unavailable",reason:entry.name==="cancelled"?"cancelled":"no-idle-machine",detail:"fixture"};
    }},limits),
   });
   expect(status,[entry.name,...notices].join("\n")).toBe(entry.status);
   expect(asked.length,entry.name).toBe(entry.asked);
   expect(existsSync(record),entry.name).toBe(entry.status===1);
   if(entry.status===2){expect(out,entry.name).toEqual([]);continue;}
   const result=JSON.parse(out.join("\n"));
   if(entry.placement==="plan"){expect(result).toHaveProperty("importers",[]);expect(result.ran).toBeUndefined();continue;}
   expect(result.ran.reason,entry.name).toBe(entry.placement);
   if(entry.name==="delegated"){
    expect(result).toMatchObject({status:"passed",seconds:1.25,files:7,importers:3,elsewhere:5,ran:{where:"fleet",worker:routing.remote.worker,seconds:routing.remote.seconds}});
   }else{
    expect(result).toMatchObject({status:"failed",files:1,importers:0,errors:1,diagnostics:[{code:routing.diagnostic,checked:true}],ran:{where:"local"}});
   }
  }
 }finally{
  for(const name of ["SEMIO_TOOL_REPO",contract.definitions.Port.const.environment,compiler.definitions.Port.const.environment,USED_RECORD_ENVIRONMENT_V1,policy.cache.variable]){
   if(saved[name]===undefined)delete process.env[name];
   else process.env[name]=saved[name];
  }
  rmSync(area,{force:true,recursive:true});
 }
},60000);

test("local planning budget counts active cpu work and reports waiting separately",()=>{
 const db=new Database(":memory:");
 try{
  const row=db.query("SELECT CASE WHEN ?3 IS NULL THEN max(0,?1-?2) ELSE ?3 END AS active, CASE WHEN ?3 IS NULL THEN 0 ELSE max(0,?1-?2-?3) END AS waiting");
  for(const v of activeBudget){
   const got=row.get(v.wall,v.service,v.cpu) as {active:number;waiting:number};
   expect(Math.round(got.active/1000),v.name).toBe(v.activeSeconds);
   expect(Math.round(got.waiting/1000),v.name).toBe(v.waitingSeconds);
   expect(got.active>=v.limit,v.name).toBe(v.expired);
  }
 }finally{db.close();}
});

test("the closure reader and the compiler host keep the class of their parent while cargo and rustc run in the background class",()=>{
 const planner=process.env[contract.definitions.Port.const.environment]??"/usr/local/bin/repo";
 for(const command of [planner,process.execPath,"bun","node","tsc","repo"])expect(isCompileProgramV1(command),command).toBe(false);
 for(const command of ["cargo","rustc","/x/.cargo/bin/cargo","link.exe"])expect(isCompileProgramV1(command),command).toBe(true);
});

type RefreshOutcomeV1={name:string;answers:{unrefreshed:string[]}[];errors:number;drift:number;unrefreshed:string[];status:"passed"|"failed"};
/** 🧪️ Reads the shared vectors into their type; a row that does not have the shape fails here, at the loader, not in an assertion. */
const readRefreshOutcomesV1=(rows:unknown):RefreshOutcomeV1[]=>{
 if(!Array.isArray(rows))throw new TypeError("refresh outcome vectors must be an array");
 return rows.map((row:unknown,index)=>{
  const value=row as Partial<Record<keyof RefreshOutcomeV1,unknown>>,strings=(item:unknown):item is string[]=>Array.isArray(item)&&item.every(entry=>typeof entry==="string");
  if(typeof value.name!=="string"||!Array.isArray(value.answers)||value.answers.some(answer=>!strings((answer as {unrefreshed?:unknown}).unrefreshed))||!Number.isInteger(value.errors)||!Number.isInteger(value.drift)||!strings(value.unrefreshed)||(value.status!=="passed"&&value.status!=="failed"))throw new TypeError("refresh outcome vector "+index+" has the wrong shape");
  return value as unknown as RefreshOutcomeV1;
 });
};
test("a refresh outcome is judged by the vectors shared with the Rust twin",()=>{
  const refreshOutcomes=readRefreshOutcomesV1(refreshOutcomeRows);
  for(const row of refreshOutcomes){
    const unrefreshed=row.answers.flatMap(answer=>answer.unrefreshed);
    expect(unrefreshed,row.name).toEqual(row.unrefreshed);
    expect(typecheckStatusV1(row.errors,row.drift,unrefreshed),row.name).toBe(row.status);
  }
});
