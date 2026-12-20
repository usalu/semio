/** ⏱️ Renews the sync pause of one paused worker: restarts its replica and rewrites the switch within the first second, while the new daemon still boots, then proves that nothing was published. */
import {call} from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/mesh-call.mjs";
import {readFileSync} from "node:fs";
const peer=process.argv[2],head=()=>readFileSync(`/Users/Shared/semio-store/v1/origins/${peer}/head.json`,"utf8"),before=head(),boot=async()=>(await call(peer,"status",undefined,20)).answer?.result?.boot;
const old=(await boot())?.daemon?.pid,r=await call(peer,"restart-replica",undefined,60),after=r.answer?.result?.after??null,t0=Date.now();
console.log(peer,"restart",r.answer?.ok,"old",old,"after",after,JSON.stringify(r.answer?.ok===true?"":r.answer??r.error).slice(0,300));
if(r.answer?.ok!==true||after===null||after===old){console.log("not switched");process.exit(1);}
const b=await boot(),beat=b?.facts?.beat;
if(beat?.phase==="run"&&beat.pid===b.daemon?.pid){console.log("already running, not switched");process.exit(1);}
const t1=Date.now();await call(peer,"sync-on",undefined,20);let off;do off=await call(peer,"sync-off",undefined,20);while(off.answer?.ok!==true);
const t2=Date.now(),c=await boot();
console.log("switched",t1-t0,"ms after the restart, gap",t2-t1,"ms, phase before",beat?.phase??"none","phase after",c?.facts?.beat?.phase,"turns",c?.facts?.beat?.turns,"sync",JSON.stringify(c?.facts?.sync));
await new Promise(d=>setTimeout(d,45000));
console.log("published nothing:",head()===before);
