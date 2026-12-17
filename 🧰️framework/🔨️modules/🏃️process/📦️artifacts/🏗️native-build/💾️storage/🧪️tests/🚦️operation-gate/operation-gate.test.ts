import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {createOperationGateV1} from "../../🚦️operation-gate/🟦️.ts";
import {renderRepoErrorV1,type RepoErrorV1} from "../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import fixture from "./🔣️.json";

/** 🚦️ Contract: an operation issued from inside an admitted operation never queues behind the limit, a queue that cannot drain refuses bilingually naming the holders, and a signal cancels it; equal to an independent Python model.
 * @see ../../🚦️operation-gate/🟦️.ts */
type Row=typeof fixture.cases[number];
async function scenario(row:Row){
 const lines:string[]=[],gate=createOperationGateV1({stage:"reservation",maximum:row.limit,deadlineMilliseconds:150,progressMilliseconds:40,say:(key,values)=>lines.push(key+" "+JSON.stringify(values))}),controller=new AbortController();
 const nested=async(depth:number):Promise<void>=>{if(depth===0)return;await gate.run("nested-"+depth,undefined,async()=>{await Promise.resolve();await nested(depth-1);});};
 const forever=new Promise<void>(()=>{});
 const work=Array.from({length:row.tops},(_,at)=>gate.run("top-"+at,at<row.limit?undefined:controller.signal,async()=>{if(row.hold)await forever;await nested(row.depth);}));
 if(row.cancel)setTimeout(()=>controller.abort(new Error("cancelled by caller")),60);
 const settled=await Promise.race([Promise.allSettled(work.slice(row.limit)),new Promise<"timeout">(done=>setTimeout(()=>done("timeout"),2000))]);
 if(settled==="timeout")return{outcome:"deadlock",lines,error:undefined as RepoErrorV1|undefined};
 const rest=row.hold?settled:await Promise.allSettled(work);
 const failure=(rest as PromiseSettledResult<unknown>[]).find(item=>item.status==="rejected") as PromiseRejectedResult|undefined;
 if(!failure)return{outcome:"completed",lines,error:undefined};
 return{outcome:row.cancel?"cancelled":"stalled",lines,error:failure.reason as RepoErrorV1};
}
test("a nested operation never queues, a stalled queue refuses bilingually naming the holders, a signal cancels it, equal to Python",async()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify(fixture)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout);
 for(const [at,row] of fixture.cases.entries()){
  const result=await scenario(row);
  expect(result.outcome,row.name).toBe(row.expected);
  expect(model[at].outcome,row.name).toBe(row.expected);
  if(row.expected==="stalled"){
   const en=renderRepoErrorV1(result.error!,"en"),de=renderRepoErrorV1(result.error!,"de");
   expect(en,row.name).toContain("top-0");expect(en,row.name).toContain("top-1");expect(en,row.name).toContain("limit of "+row.limit);expect(de,row.name).toContain("Grenze von "+row.limit);
   expect(result.lines.some(line=>line.startsWith("wait.operation-queue-waiting")),row.name).toBe(true);
  }
  if(row.expected==="cancelled")expect((result.error as unknown as Error).message,row.name).toBe("cancelled by caller");
 }
});
