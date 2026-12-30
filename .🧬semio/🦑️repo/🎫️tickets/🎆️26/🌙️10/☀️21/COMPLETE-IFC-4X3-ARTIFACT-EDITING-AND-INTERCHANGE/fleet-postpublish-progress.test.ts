import assert from "node:assert/strict";
import cases from "./fleet-postpublish-cases.json";
import { postPublish } from "./fleet-postpublish-progress.ts";
for(const row of cases){
 let cancelled=false, announced=0,pruned=0;const observed:string[]=[];
 const owner={check:()=>{if(cancelled)throw Error("cancelled")},progress:(phase:string)=>{observed.push(phase);if(phase===row.cancelAt)cancelled=true;}};
 const job=postPublish(owner,async()=>{announced++},async()=>{pruned++});
 if(row.cancelAt==="none")await job;else await assert.rejects(job,/cancelled/);
 assert.deepEqual(observed,row.expected,row.id);
 assert.equal(announced,Number(!["announce-start"].includes(row.cancelAt)),row.id);
 assert.equal(pruned,Number(["none","prune-done"].includes(row.cancelAt)),row.id);
}
let failed=false;const failurePhases:string[]=[];await postPublish({check:()=>{},progress:phase=>{failurePhases.push(phase)}},async()=>{},async()=>{failed=true;throw Error("ordinary prune error")});assert.equal(failed,true);assert.equal(failurePhases.at(-1),"prune-skipped");
await assert.rejects(postPublish({check:()=>{}},async()=>{throw Error("announce error")},async()=>{}),/announce error/);
console.log("post-publication boundary and cancellation laws passed");
