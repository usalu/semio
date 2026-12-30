import assert from "node:assert/strict";
import {join} from "node:path";
import {proveFinalRowsV1} from "./o1-final-proof";
import pins from "./core-steady-pins.json";
import {requireSingleLandedBatchV1} from "./release-run-cut";

const runId=/^\d{8}T\d{9}Z-[1-9]\d{0,9}-[a-z0-9]{6}$/u,hex=/^[a-f0-9]{64}$/u;
export const steadyStageShaV1="f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556";
const marker="[jack-core-steady-landing] ";
type Rows=Readonly<{files:readonly Readonly<{path:string;sha:string}>[];deletes:readonly string[]}>;
type Snapshot=Readonly<{read:(path:string)=>Promise<string|null>;require:(paths:readonly string[])=>Promise<void>;prove:(rows:readonly Readonly<{path:string;sha:string}>[])=>Promise<void>}>;
type RecordV1=Readonly<{id:string;command:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>;
type Ports=Readonly<{readRecord:(id:string)=>Promise<RecordV1>;readLog:(id:string)=>Promise<string>;checkStage:()=>Promise<string>;publicationRows:(phase:"before"|"after")=>Promise<Rows>;withSnapshot:<T>(digest:string,body:(snapshot:Snapshot)=>Promise<T>)=>Promise<T>}>;
type Request=Readonly<{ticket:string;producerRun:string;priorRun:string;descriptorDigest:string}>;
export const steadyBatchCommandV1=(ticket:string,stage:"o1"|"pw")=>["repo","land","batch","--json",...stage==="pw"?["--no-rebase"]:[],join(ticket,"🗑️generated",stage)].join(" ");
export const steadyProducerCommandV1=(ticket:string,priorRun:string)=>["repo","tools","exec","--light","bun","--",join(ticket,"land-core-steady.ts"),priorRun].join(" ");
function requireRecord(row:RecordV1,id:string,command:string){
 assert.equal(row.id,id);assert.equal(row.command,command);assert.equal(row.state,"finished");assert.equal(row.exitCode,0);assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs);
}
function batchResult(log:string,stage:"o1"|"pw"){
 const result=requireSingleLandedBatchV1(log,stage);assert.equal((result as {mode?:string}).mode,"land");
 if(stage==="pw"){
  assert(Array.isArray(result.entries));const rows=result.entries.map(({path,op,base,after}:any)=>({path,op,base,after})).sort((a:any,b:any)=>a.path<b.path?-1:a.path>b.path?1:0);
  const expected=pins.candidate.map(({path,base,after})=>({path,op:"write",base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);assert.deepEqual(rows,expected,"Batch content differs from core-steady");
 }
}
function parseReceipt(log:string,prior:string){
 const lines=log.split(/\r?\n/u).filter(line=>line.startsWith(marker));assert.equal(lines.length,1,"Expected one producer receipt");
 const value=JSON.parse(lines[0]!.slice(marker.length));assert.deepEqual(Object.keys(value).sort(),["schema","priorRun","batchRun","stageSha256","beforeSnapshotDigest","afterSnapshotDigest"].sort());
 assert.equal(value.schema,"semio.jack.core-steady-landing/v1");assert.equal(value.priorRun,prior);assert.match(value.batchRun,runId);assert.equal(value.stageSha256,steadyStageShaV1);assert.match(value.beforeSnapshotDigest,hex);assert.match(value.afterSnapshotDigest,hex);assert.notEqual(value.beforeSnapshotDigest,value.afterSnapshotDigest);return value as Readonly<{schema:string;priorRun:string;batchRun:string;stageSha256:string;beforeSnapshotDigest:string;afterSnapshotDigest:string}>;
}
/** 🧪 Evaluates supplied ports; only the real managed consumer can establish their authority. */
export async function evaluateCoreSteadyV1(request:Request,ports:Ports){
 assert.match(request.producerRun,runId);assert.match(request.priorRun,runId);assert.match(request.descriptorDigest,hex);assert.notEqual(request.producerRun,request.priorRun);
 const producer=await ports.readRecord(request.producerRun),producerLog=await ports.readLog(request.producerRun);
 requireRecord(producer,request.producerRun,steadyProducerCommandV1(request.ticket,request.priorRun));const receipt=parseReceipt(producerLog,request.priorRun);
 assert.notEqual(receipt.batchRun,request.priorRun);assert.notEqual(receipt.batchRun,request.producerRun);
 const prior=await ports.readRecord(request.priorRun),batch=await ports.readRecord(receipt.batchRun),priorLog=await ports.readLog(request.priorRun),batchLog=await ports.readLog(receipt.batchRun);
 requireRecord(prior,request.priorRun,steadyBatchCommandV1(request.ticket,"o1"));requireRecord(batch,receipt.batchRun,steadyBatchCommandV1(request.ticket,"pw"));
 assert(prior.finishedAtMs<=batch.startedAtMs&&producer.startedAtMs<=batch.startedAtMs&&batch.finishedAtMs<=producer.finishedAtMs,"Invalid producer/batch order");
 batchResult(priorLog,"o1");batchResult(batchLog,"pw");assert.equal(await ports.checkStage(),receipt.stageSha256);
 const before=await ports.publicationRows("before"),after=await ports.publicationRows("after"),digests=[...new Set([receipt.beforeSnapshotDigest,receipt.afterSnapshotDigest,request.descriptorDigest])],held=new Map<string,Snapshot>();
 const verify=async(scope:Snapshot,rows:Rows)=>{assert(rows.files.length>0);await scope.require(rows.files.map(row=>row.path));await proveFinalRowsV1(rows.files,rows.deletes,scope.read);await scope.prove(rows.files)};
 const hold=async(index:number):Promise<void>=>{
  if(index===digests.length){
   await verify(held.get(receipt.beforeSnapshotDigest)!,before);await verify(held.get(receipt.afterSnapshotDigest)!,after);await verify(held.get(request.descriptorDigest)!,after);
   assert.equal(await ports.checkStage(),receipt.stageSha256);
   assert.deepEqual(await ports.publicationRows("before"),before,"Before source policy changed");assert.deepEqual(await ports.publicationRows("after"),after,"After source policy changed");
   for(const [id,record,log] of [[request.producerRun,producer,producerLog],[request.priorRun,prior,priorLog],[receipt.batchRun,batch,batchLog]] as const){assert.deepEqual(await ports.readRecord(id),record,"Repo record changed");assert.equal(await ports.readLog(id),log,"Repo log changed")}
   return
  }
  const digest=digests[index]!;await ports.withSnapshot(digest,async snapshot=>{held.set(digest,snapshot);await hold(index+1);held.delete(digest)});
 };
 await hold(0);
 return Object.freeze({receipt,descriptorDigest:request.descriptorDigest});
}
