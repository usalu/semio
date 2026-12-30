import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {isAbsolute,join,relative,sep} from "node:path";
import {withVerifiedCheckoutSnapshotV1,checkoutSnapshotProvesV1,readCheckoutSnapshotRowsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {publicationRowsForCoreV1} from "./core-publication-rows";
import {evaluateCoreSteadyV1,steadyStageShaV1} from "./steady-consumer-core";
import pins from "./core-steady-pins.json";

const producerSha="1d1ba190709d42d0c56cf76a984276e8fa8b2ea65404e65f6c1b9d89674a80ad";
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const missing=(error:unknown)=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error};
async function regular(path:string){const info=await lstat(path);assert(info.isFile()&&!info.isSymbolicLink(),"Physical file required: "+path);return readFile(path)}
/** 🔍 Verifies the physical snapshot path against its retained ledger. */
export async function snapshotPhysicalHashV1(root:string,path:string,ledger:ReadonlyMap<string,string>){
 assert(path!==""&&!path.startsWith("/")&&path.split("/").every(x=>x!==""&&x!=="."&&x!==".."));
 let current=root;
 for(const [index,part] of path.split("/").entries()){
  current=join(current,part);const info=await lstat(current).catch(missing);if(info===null){assert(!ledger.has(path),"Missing physical ledger file: "+path);return null}
  assert(!info.isSymbolicLink(),"Snapshot link is not a physical source: "+path);
  if(index<path.split("/").length-1)assert(info.isDirectory(),path);else{assert(info.isFile(),path);const digest=sha(await readFile(current));assert.equal(ledger.get(path),digest,"Snapshot ledger differs: "+path);return digest}
 }
 return null;
}
async function checkStage(generated:string,ticket:string,signal:AbortSignal){
 signal.throwIfAborted();
 assert.equal(sha(await regular(join(ticket,"land-core-steady.ts"))),producerSha,"Producer source changed");
 const dir=join(generated,"pw"),stageBytes=await regular(join(dir,"stage.json"));assert.equal(sha(stageBytes),steadyStageShaV1,"Stage manifest changed");
 const stage=JSON.parse(stageBytes.toString("utf8"));assert.equal(stage.id,"pw");assert.deepEqual(stage.deletes,[]);
 const expectedBases=Object.fromEntries(pins.candidate.map(row=>[row.path,row.base])),expectedBlobs=Object.fromEntries(pins.candidate.map(row=>[row.path,row.after]));
 assert.deepEqual(stage.bases,expectedBases);assert.deepEqual(stage.blobs,expectedBlobs);
 for(const row of pins.candidate){
  signal.throwIfAborted();
  assert.equal(sha(await regular(join(dir,"blob",row.after))),row.after,"Stage blob changed: "+row.path);
  if(row.base!==null)assert.equal(sha(await regular(join(dir,"base",row.base))),row.base,"Stage base changed: "+row.path);
 }
 return sha(stageBytes);
}
/** 🔏 Requires actual completed Repo records and verifies all release rows in three retained checkout scopes. */
export async function verifyCoreSteadyLandingV1(request:Readonly<{workspace:string;producerRun:string;o1Run:string;descriptorDigest:string;signal:AbortSignal}>){
 const workspace=await realpath(request.workspace),ticket=await realpath(import.meta.dirname),generated=await realpath(join(ticket,"🗑️generated")),scoped=relative(workspace,ticket);
 assert(scoped&&!isAbsolute(scoped)&&scoped!==".."&&!scoped.startsWith(".."+sep),"Ticket must belong to workspace");
 const readRun=async(id:string,name:string)=>{request.signal.throwIfAborted();return regular(join(workspace,".cache","f","runs",id,name))};
 return evaluateCoreSteadyV1({ticket:scoped,producerRun:request.producerRun,priorRun:request.o1Run,descriptorDigest:request.descriptorDigest},{
  readRecord:async id=>JSON.parse((await readRun(id,"run.json")).toString("utf8")),
  readLog:async id=>(await readRun(id,"output.log")).toString("utf8"),
  checkStage:()=>checkStage(generated,ticket,request.signal),
  publicationRows:phase=>publicationRowsForCoreV1(generated,phase),
  withSnapshot:async(digest,body)=>withVerifiedCheckoutSnapshotV1({workspace,digest,signal:request.signal},async snapshot=>{
   const ledger=await readCheckoutSnapshotRowsV1(snapshot.root);
   return body({
    read:path=>{request.signal.throwIfAborted();return snapshotPhysicalHashV1(snapshot.root,path,ledger)},
    require:paths=>{request.signal.throwIfAborted();return snapshot.requireFiles(paths)},
    prove:async rows=>{request.signal.throwIfAborted();const proof=await checkoutSnapshotProvesV1(snapshot.root,rows.map(row=>[row.path,row.sha] as const));assert.equal(proof.proved,rows.length);assert.deepEqual(proof.missing,[]);assert.deepEqual(proof.differing,[])},
   });
  }),
 });
}
