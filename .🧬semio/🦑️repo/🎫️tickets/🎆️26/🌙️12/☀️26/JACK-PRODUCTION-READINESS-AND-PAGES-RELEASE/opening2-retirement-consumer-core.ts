import assert from "node:assert/strict";
import {join} from "node:path";
import {proveFinalRowsV1} from "./o1-final-proof";
import {requireSingleLandedBatchV1} from "./release-run-cut";
import pins from "./opening2-retirement-pins.json";

const runId=/^\d{8}T\d{9}Z-[1-9]\d{0,9}-[a-z0-9]{6}$/u,hex=/^[a-f0-9]{64}$/u,marker="[jack-opening-retirement2-landing] ";
const truncate=(value:string)=>new TextDecoder().decode(Buffer.from(value).subarray(0,200),{stream:true});
type Rows=Readonly<{files:readonly Readonly<{path:string;sha:string}>[];deletes:readonly string[]}>;
type Snapshot=Readonly<{read:(path:string)=>Promise<string|null>;require:(paths:readonly string[])=>Promise<void>;prove:(rows:readonly Readonly<{path:string;sha:string}>[])=>Promise<void>}>;
type RecordV1=Readonly<{id:string;command:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>;
type Core=Readonly<{value:Readonly<{receipt:Readonly<{afterSnapshotDigest:string;priorRun:string}>;descriptorDigest:string}>;record:Readonly<{id:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>}>;
type Ports=Readonly<{readRecord:(id:string)=>Promise<RecordV1>;readLog:(id:string)=>Promise<string>;coreBaseline:()=>Promise<Core>;checkStage:()=>Promise<string>;publicationRows:(phase:"before"|"after")=>Promise<Rows>;withSnapshot:<T>(digest:string,body:(snapshot:Snapshot)=>Promise<T>)=>Promise<T>}>;
type Request=Readonly<{ticket:string;producerRun:string;coreRun:string;o12Run:string;descriptorDigest:string}>;
export const opening2BatchCommandV1=(ticket:string)=>truncate(["repo","land","batch","--json","--no-rebase",join(ticket,"🗑️generated",pins.stage)].join(" "));
export const opening2ProducerCommandV1=(ticket:string,coreRun:string,o12Run:string)=>truncate(["repo","tools","exec","--light","bun","--",join(ticket,"land-opening-retirement2.ts"),coreRun,o12Run].join(" "));
function requireRecord(row:RecordV1,id:string,command:string){assert.equal(row.id,id);assert.equal(row.command,command);assert.equal(row.state,"finished");assert.equal(row.exitCode,0);assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs)}
function parseReceipt(log:string,coreRun:string,o12Run:string){
 const lines=log.split(/\r?\n/u).filter(line=>line.startsWith(marker));assert.equal(lines.length,1,"Expected one opening-retirement receipt");
 const value=JSON.parse(lines[0]!.slice(marker.length));assert.deepEqual(Object.keys(value).sort(),["schema","coreRun","o12Run","batchRun","stageSha256","beforeSnapshotDigest","afterSnapshotDigest"].sort());
 assert.equal(value.schema,"semio.jack.opening-retirement-landing/v2");assert.equal(value.coreRun,coreRun);assert.equal(value.o12Run,o12Run);assert.match(value.batchRun,runId);assert.equal(value.stageSha256,pins.stageSha256);assert.match(value.beforeSnapshotDigest,hex);assert.match(value.afterSnapshotDigest,hex);assert.notEqual(value.beforeSnapshotDigest,value.afterSnapshotDigest);
 return value as Readonly<{schema:string;coreRun:string;o12Run:string;batchRun:string;stageSha256:string;beforeSnapshotDigest:string;afterSnapshotDigest:string}>;
}
/** 🧪 Evaluates supplied ports; only the managed adapter authenticates their source and run identities. */
export async function evaluateOpeningRetirement2V1(request:Request,ports:Ports){
 for(const id of [request.producerRun,request.coreRun,request.o12Run])assert.match(id,runId);assert.equal(new Set([request.producerRun,request.coreRun,request.o12Run]).size,3);assert.match(request.descriptorDigest,hex);
 const producer=await ports.readRecord(request.producerRun),producerLog=await ports.readLog(request.producerRun);requireRecord(producer,request.producerRun,opening2ProducerCommandV1(request.ticket,request.coreRun,request.o12Run));
 const receipt=parseReceipt(producerLog,request.coreRun,request.o12Run);assert(![request.producerRun,request.coreRun,request.o12Run].includes(receipt.batchRun));
 const core=await ports.coreBaseline();assert.equal(core.record.id,request.coreRun);assert.equal(core.record.state,"finished");assert.equal(core.record.exitCode,0);assert.equal(core.value.receipt.priorRun,request.o12Run);assert.match(core.value.receipt.afterSnapshotDigest,hex);assert.equal(core.value.descriptorDigest,core.value.receipt.afterSnapshotDigest);
 const batch=await ports.readRecord(receipt.batchRun),batchLog=await ports.readLog(receipt.batchRun);requireRecord(batch,receipt.batchRun,opening2BatchCommandV1(request.ticket));
 assert(core.record.finishedAtMs<=producer.startedAtMs&&producer.startedAtMs<=batch.startedAtMs&&batch.finishedAtMs<=producer.finishedAtMs,"Invalid core/producer/batch order");
 const result=requireSingleLandedBatchV1(batchLog,pins.stage),sorted=(rows:readonly Readonly<{path:string;op:string;base:string|null;after:string|null}>[])=>rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
 assert.deepEqual(sorted(result.entries),sorted(pins.entries.map(row=>({...row,op:"write"}))),"Batch content differs from the opening stage");assert.equal(await ports.checkStage(),receipt.stageSha256);
 const before=await ports.publicationRows("before"),after=await ports.publicationRows("after"),digests=[...new Set([receipt.beforeSnapshotDigest,receipt.afterSnapshotDigest,request.descriptorDigest])],held=new Map<string,Snapshot>();
 const verify=async(scope:Snapshot,rows:Rows)=>{assert(rows.files.length>0);await scope.require(rows.files.map(row=>row.path));await proveFinalRowsV1(rows.files,rows.deletes,scope.read);await scope.prove(rows.files)};
 const hold=async(index:number):Promise<void>=>{
  if(index===digests.length){
   await verify(held.get(receipt.beforeSnapshotDigest)!,before);await verify(held.get(receipt.afterSnapshotDigest)!,after);await verify(held.get(request.descriptorDigest)!,after);
   assert.equal(await ports.checkStage(),receipt.stageSha256);assert.deepEqual(await ports.publicationRows("before"),before);assert.deepEqual(await ports.publicationRows("after"),after);
   for(const [id,record,log] of [[request.producerRun,producer,producerLog],[receipt.batchRun,batch,batchLog]] as const){assert.deepEqual(await ports.readRecord(id),record,"Repo record changed");assert.equal(await ports.readLog(id),log,"Repo log changed")}
   return;
  }
  const digest=digests[index]!;await ports.withSnapshot(digest,async snapshot=>{held.set(digest,snapshot);await hold(index+1);held.delete(digest)});
 };
 await hold(0);assert.deepEqual(await ports.coreBaseline(),core,"Core baseline evidence changed");
 return Object.freeze({coreEvidence:core.value,receipt,descriptorDigest:request.descriptorDigest});
}
