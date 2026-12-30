import assert from "node:assert/strict";
import {join} from "node:path";
import {proveFinalRowsV1} from "./o1-final-proof";
import pins from "./core2-steady-pins.json";
import {requireSingleLandedBatchV1} from "./release-run-cut";

const truncate=(value:string)=>new TextDecoder().decode(Buffer.from(value).subarray(0,200),{stream:true});
const runId=/^\d{8}T\d{9}Z-[1-9]\d{0,9}-[a-z0-9]{6}$/u,hex=/^[a-f0-9]{64}$/u;
export const steady2StageShaV1="35fadbba2c990d21c5ddc55dfffa04df771396b81d8f68c65195afa166d196b1";
const marker="[jack-core-steady2-landing] ";
type Rows=Readonly<{files:readonly Readonly<{path:string;sha:string}>[];deletes:readonly string[]}>;
type Snapshot=Readonly<{read:(path:string)=>Promise<string|null>;require:(paths:readonly string[])=>Promise<void>;prove:(rows:readonly Readonly<{path:string;sha:string}>[])=>Promise<void>}>;
type RecordV1=Readonly<{id:string;command:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>;
type Entry=Readonly<{path:string;op:string;base:string|null;after:string|null}>;
type Ports=Readonly<{priorEntries:()=>Promise<readonly Entry[]>;readRecord:(id:string)=>Promise<RecordV1>;readLog:(id:string)=>Promise<string>;checkStage:()=>Promise<string>;publicationRows:(phase:"before"|"after")=>Promise<Rows>;withSnapshot:<T>(digest:string,body:(snapshot:Snapshot)=>Promise<T>)=>Promise<T>}>;
type Request=Readonly<{ticket:string;producerRun:string;priorRun:string;descriptorDigest:string}>;
export const steady2BatchCommandV1=(ticket:string,stage:"o12"|"pw2")=>truncate(["repo","land","batch","--json","--no-rebase",join(ticket,"🗑️generated",stage)].join(" "));
export const steady2ProducerCommandV1=(ticket:string,priorRun:string)=>truncate(["repo","tools","exec","--light","bun","--",join(ticket,"land-core-steady2.ts"),priorRun].join(" "));
function requireRecord(row:RecordV1,id:string,command:string){
 assert.equal(row.id,id);assert.equal(row.command,command);assert.equal(row.state,"finished");assert.equal(row.exitCode,0);assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs);
}
function batchResult(log:string,stage:"o12"|"pw2",expected:readonly Entry[]){
 const result=requireSingleLandedBatchV1(log,stage);assert.equal((result as {mode?:string}).mode,"land");assert(expected.length>0&&new Set(expected.map(row=>row.path)).size===expected.length,"Distinct expected native entries required");
 const shape=(rows:readonly Entry[])=>rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
 assert.deepEqual(shape(result.entries),shape(expected),"Native batch content differs: "+stage);
}
function parseReceipt(log:string,prior:string){
 const lines=log.split(/\r?\n/u).filter(line=>line.startsWith(marker));assert.equal(lines.length,1,"Expected one producer receipt");
 const value=JSON.parse(lines[0]!.slice(marker.length));assert.deepEqual(Object.keys(value).sort(),["schema","priorRun","batchRun","stageSha256","beforeSnapshotDigest","afterSnapshotDigest"].sort());
 assert.equal(value.schema,"semio.jack.core-steady-landing/v2");assert.equal(value.priorRun,prior);assert.match(value.batchRun,runId);assert.equal(value.stageSha256,steady2StageShaV1);assert.match(value.beforeSnapshotDigest,hex);assert.match(value.afterSnapshotDigest,hex);assert.notEqual(value.beforeSnapshotDigest,value.afterSnapshotDigest);return value as Readonly<{schema:string;priorRun:string;batchRun:string;stageSha256:string;beforeSnapshotDigest:string;afterSnapshotDigest:string}>;
}
/** 🧪 Evaluates supplied ports; only the real managed consumer can establish their authority. */
export async function evaluateCoreSteady2V1(request:Request,ports:Ports){
 assert.match(request.producerRun,runId);assert.match(request.priorRun,runId);assert.match(request.descriptorDigest,hex);assert.notEqual(request.producerRun,request.priorRun);
 const producer=await ports.readRecord(request.producerRun),producerLog=await ports.readLog(request.producerRun);
 requireRecord(producer,request.producerRun,steady2ProducerCommandV1(request.ticket,request.priorRun));const receipt=parseReceipt(producerLog,request.priorRun);
 assert.notEqual(receipt.batchRun,request.priorRun);assert.notEqual(receipt.batchRun,request.producerRun);
 const prior=await ports.readRecord(request.priorRun),batch=await ports.readRecord(receipt.batchRun),priorLog=await ports.readLog(request.priorRun),batchLog=await ports.readLog(receipt.batchRun);
 requireRecord(prior,request.priorRun,steady2BatchCommandV1(request.ticket,"o12"));requireRecord(batch,receipt.batchRun,steady2BatchCommandV1(request.ticket,"pw2"));
 assert(prior.finishedAtMs<=batch.startedAtMs&&producer.startedAtMs<=batch.startedAtMs&&batch.finishedAtMs<=producer.finishedAtMs,"Invalid producer/batch order");
 const priorEntries=await ports.priorEntries();batchResult(priorLog,"o12",priorEntries);batchResult(batchLog,"pw2",pins.candidate.map(row=>({...row,op:"write"})));assert.equal(await ports.checkStage(),receipt.stageSha256);
 const before=await ports.publicationRows("before"),after=await ports.publicationRows("after"),digests=[...new Set([receipt.beforeSnapshotDigest,receipt.afterSnapshotDigest,request.descriptorDigest])],held=new Map<string,Snapshot>();
 const verify=async(scope:Snapshot,rows:Rows)=>{assert(rows.files.length>0);await scope.require(rows.files.map(row=>row.path));await proveFinalRowsV1(rows.files,rows.deletes,scope.read);await scope.prove(rows.files)};
 const hold=async(index:number):Promise<void>=>{
  if(index===digests.length){
   await verify(held.get(receipt.beforeSnapshotDigest)!,before);await verify(held.get(receipt.afterSnapshotDigest)!,after);await verify(held.get(request.descriptorDigest)!,after);
   assert.equal(await ports.checkStage(),receipt.stageSha256);assert.deepEqual(await ports.priorEntries(),priorEntries,"Prior native transition changed");
   assert.deepEqual(await ports.publicationRows("before"),before,"Before source policy changed");assert.deepEqual(await ports.publicationRows("after"),after,"After source policy changed");
   for(const [id,record,log] of [[request.producerRun,producer,producerLog],[request.priorRun,prior,priorLog],[receipt.batchRun,batch,batchLog]] as const){assert.deepEqual(await ports.readRecord(id),record,"Repo record changed");assert.equal(await ports.readLog(id),log,"Repo log changed")}
   return
  }
  const digest=digests[index]!;await ports.withSnapshot(digest,async snapshot=>{held.set(digest,snapshot);await hold(index+1);held.delete(digest)});
 };
 await hold(0);
 return Object.freeze({receipt,descriptorDigest:request.descriptorDigest});
}
