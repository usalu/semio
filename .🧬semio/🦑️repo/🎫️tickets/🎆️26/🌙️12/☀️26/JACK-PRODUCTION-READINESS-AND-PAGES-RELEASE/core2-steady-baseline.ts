import assert from "node:assert/strict";
import {join,relative} from "node:path";
import {readCompletedRepoRunV1} from "./repo-recorded-child";
import {verifyCoreSteady2LandingV1} from "./steady2-consumer";

/** 🧷 Revalidates the core change on its own captured result before a named successor changes it. */
export async function verifyCoreSteady2BaselineV1(request:Readonly<{workspace:string;producerRun:string;o12Run:string;signal:AbortSignal}>){
 const {workspace,o12Run,producerRun,signal}=request;
 signal.throwIfAborted();
 const args=["tools","exec","--light","bun","--",relative(workspace,join(import.meta.dirname,"land-core-steady2.ts")),o12Run];
 const producer=await readCompletedRepoRunV1(workspace,producerRun,args);
 const mark="[jack-core-steady2-landing] ";
 const lines=producer.log.split(/\r?\n/u).filter(line=>line.startsWith(mark));
 assert.equal(lines.length,1,"Expected one core baseline receipt");
 const {afterSnapshotDigest}=JSON.parse(lines[0]!.slice(mark.length));
 assert.match(afterSnapshotDigest,/^[a-f0-9]{64}$/u);
 const value=await verifyCoreSteady2LandingV1({...request,descriptorDigest:afterSnapshotDigest});
 assert.equal(value.receipt.afterSnapshotDigest,afterSnapshotDigest);
 const current=await readCompletedRepoRunV1(workspace,producerRun,args);
 assert.deepEqual(current,producer,"Core producer evidence changed");
 return {value,record:producer.record};
}
