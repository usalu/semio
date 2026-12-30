import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {isAbsolute,join,relative,sep} from "node:path";
import {withVerifiedCheckoutSnapshotV1,checkoutSnapshotProvesV1,readCheckoutSnapshotRowsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {verifyCoreSteadyBaselineV1} from "./core-steady-baseline";
import {snapshotPhysicalHashV1} from "./steady-consumer";
import {openingRetirementEntriesV1,openingRetirementRowsV1} from "./opening-retirement-rows";
import {evaluateOpeningRetirementV1} from "./opening-retirement-consumer-core";
import pins from "./opening-retirement-pins.json";

const producerSha="af41922e5a1e85304f8094e46057f5b5b0f91ef7812ee2c8f822864d0159d23b";
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function regular(path:string){const info=await lstat(path);assert(info.isFile()&&!info.isSymbolicLink(),"Physical file required: "+path);return readFile(path)}
/** 🔏 Requires real core and actor-opening Repo records and verifies their full release rows in retained checkouts. */
export async function verifyOpeningRetirementLandingV1(request:Readonly<{workspace:string;producerRun:string;coreRun:string;o1Run:string;descriptorDigest:string;signal:AbortSignal}>){
 const workspace=await realpath(request.workspace),ticket=await realpath(import.meta.dirname),generated=await realpath(join(ticket,"🗑️generated")),scoped=relative(workspace,ticket);
 assert(scoped&&!isAbsolute(scoped)&&scoped!==".."&&!scoped.startsWith(".."+sep),"Ticket must belong to workspace");
 const readRun=async(id:string,name:string)=>{request.signal.throwIfAborted();return regular(join(workspace,".cache","f","runs",id,name))};
 const checkStage=async()=>{request.signal.throwIfAborted();assert.equal(sha(await regular(join(ticket,"land-opening-retirement.ts"))),producerSha,"Producer source changed");await openingRetirementEntriesV1(generated);return pins.stageSha256};
 return evaluateOpeningRetirementV1({ticket:scoped,producerRun:request.producerRun,coreRun:request.coreRun,o1Run:request.o1Run,descriptorDigest:request.descriptorDigest},{
  readRecord:async id=>JSON.parse((await readRun(id,"run.json")).toString("utf8")),
  readLog:async id=>(await readRun(id,"output.log")).toString("utf8"),
  coreBaseline:()=>verifyCoreSteadyBaselineV1({workspace,producerRun:request.coreRun,o1Run:request.o1Run,signal:request.signal}),
  checkStage,
  publicationRows:phase=>openingRetirementRowsV1(generated,phase),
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
