/** 📮️ Contract: a `local` outcome of a remote checkout test always says whether the call handed a request to the scheduler (`false`: no worker can have seen it), and an upload that runs out of time names its stage, the number of blobs when it is known and the seconds it took, in both languages.
 * @see ../../🔌️client/🟦️.ts
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1,type CheckoutTestOutcomeV1,type CheckoutTestPortsV1} from "../../🔌️client/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestBothV1} from "../../📐️policy/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";
import type {OffloadUploadStageV1} from "../../../📜️action/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

type Attempt=Readonly<{upload:string;execute?:string}>;
type Case=Readonly<{name:string;cut?:"throws"|"none";digest?:"none";peers?:string[];session?:string;cancel?:"before"|"upload"|"execute"|"pause";attempts?:readonly Attempt[];expect:Readonly<{kind:string;reason?:string;submitted?:boolean;stage?:OffloadUploadStageV1}>}>;

const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const stages:readonly OffloadUploadStageV1[]=["prepare","missing","write"];
const blobs:Readonly<Partial<Record<OffloadUploadStageV1,number>>>=vectors.blobs;

async function run(row:Case,directory:string):Promise<Readonly<{outcome:CheckoutTestOutcomeV1;limits:number[]}>>{
 const controller=new AbortController(),limits:number[]=[];
 if(row.cancel==="before")controller.abort();
 let clock=1_000_000,calls=0,attempt:Attempt={upload:"ok"};
 const ship=(async(input:{onStage?:(stage:OffloadUploadStageV1,blobs?:number)=>void})=>{
  attempt=row.attempts![Math.min(calls++,row.attempts!.length-1)]!;
  if(attempt.upload.startsWith("timeout-")){
   for(const stage of stages){input.onStage?.(stage,blobs[stage]);if(attempt.upload===`timeout-${stage}`)break;}
   return new Promise<never>(()=>{});
  }
  if(attempt.upload==="declined")return {declined:"inputs-too-large",detail:"too much"};
  if(attempt.upload==="cancel"||(row.cancel==="upload"&&attempt.execute===undefined))controller.abort();
  return {digest:{hash:"b".repeat(64),size_bytes:1},release:async()=>undefined,repair:async()=>undefined};
 }) as never;
 const phase=(async(work:(signal:AbortSignal)=>Promise<unknown>,input:{cancelled:AbortSignal;milliseconds:number})=>{
  limits.push(input.milliseconds);
  const pending=work(input.cancelled);
  if(attempt.upload.startsWith("timeout-")){clock+=vectors.uploadSeconds*1000;return {kind:"timeout"};}
  const value=await pending;
  return input.cancelled.aborted?{kind:"cancelled"}:{kind:"done",value};
 }) as never;
 const execute=(async(input:{onStage?:(stage:string)=>void})=>{
  const answer=attempt.execute!;
  if(answer==="throws")throw Error("connection reset");
  if(answer==="cancel"){controller.abort();return {kind:"declined",reason:"cancelled",detail:""};}
  if(answer==="lost"){input.onStage?.("QUEUED");input.onStage?.("EXECUTING");return {kind:"declined",reason:"infrastructure",detail:"the server stayed away"};}
  if(answer==="done"||answer==="exit"||answer==="unreadable")return {kind:"done",actionResult:{},origin:"fleet"};
  return {kind:"declined",reason:answer,detail:answer};
 }) as never;
 const read=(async()=>{
  if(attempt.execute==="unreadable")throw Error("the output is gone");
  return {exitCode:attempt.execute==="exit"?2:0,stderr:Buffer.from(""),stdout:Buffer.from(JSON.stringify({version:1,origin:vectors.peer,cut:{},result:{}}))};
 }) as never;
 const replica={origin:"g1-server",cut:async()=>{if(row.cut==="throws")throw Error("the replica cannot be observed");return row.cut==="none"?undefined:{"g1-server":{segment:1,bytes:1}};},ready:async()=>({ready:true,detail:"ready"}),digest:()=>row.digest==="none"?undefined:"a".repeat(64),peers:async()=>row.peers??[vectors.peer]} as never;
 const ports:CheckoutTestPortsV1={replica,openSession:(async()=>row.session===undefined?session:{decline:row.session,detail:"declined"}) as never,ship,phase,execute,read,now:()=>clock,sleep:async()=>{if(row.cancel==="pause")controller.abort();else clock+=CHECKOUT_TEST_POLICY_V1.wait.pauseMilliseconds;}};
 const outcome=await offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.test.ts",budgetSeconds:60,language:"en",retryMilliseconds:row.cancel==="pause"?600_000:0,signal:controller.signal,ports});
 return {outcome,limits};
}

test("every exit of the client says whether the request was handed over, as the Python model does",async()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(python.stderr).toBe("");
 const model=JSON.parse(python.stdout) as Record<string,Case["expect"]>;
 for(const row of vectors.cases as unknown as readonly Case[]){
  const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-submitted-")));
  try{
   const {outcome,limits}=await run(row,directory),{stage,...want}=row.expect;
   expect({name:row.name,model:model[row.name]}).toEqual({name:row.name,model:row.expect});
   expect<Readonly<{name:string;kind:string;reason?:string;submitted?:boolean}>>({name:row.name,kind:outcome.kind,...outcome.kind==="local"?{reason:outcome.reason,submitted:outcome.submitted}:{}}).toEqual({name:row.name,...want});
   expect("submitted" in outcome).toBe(outcome.kind==="local");
   for(const limit of limits)expect(limit).toBe(vectors.uploadSeconds*1000);
   if(stage!==undefined)expect({name:row.name,detail:(outcome as {detail:string}).detail}).toEqual({name:row.name,detail:checkoutTestBothV1(`detail.upload-${stage}`,{seconds:vectors.uploadSeconds,...stage==="prepare"?{}:{blobs:blobs[stage]!}})});
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
},60000);
