import assert from "node:assert/strict";
import {resolve} from "node:path";
import {acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";

const directory=resolve(process.argv[2]);
const resource="native-fixed-image:"+resolve(directory,"probe");
const signal=AbortSignal.timeout(6000);
const input={directory,resource,signal,timeoutMs:2000};
if(process.argv[3]==="reader"){
 const loan=await acquireQueuedResourceLease({...input,mode:"shared",sharedCohort:true});
 loan.release();
 process.exit(0);
}
const initial=await acquireQueuedResourceLease({...input,mode:"shared",sharedCohort:true});
try{
 const reader=Bun.spawn([process.execPath,import.meta.filename,directory,"reader"],{stdio:["ignore","inherit","inherit"]});
 assert.equal(await reader.exited,0);
 await assert.rejects(acquireQueuedResourceLease({...input,mode:"exclusive",timeoutMs:100}));
 console.log("The later reader acquired while the earlier reader held. The writer waited.");
}finally{initial.release();}
const writer=await acquireQueuedResourceLease({...input,mode:"exclusive"});
writer.release();
console.log("The writer acquired after the shared reader released.");
