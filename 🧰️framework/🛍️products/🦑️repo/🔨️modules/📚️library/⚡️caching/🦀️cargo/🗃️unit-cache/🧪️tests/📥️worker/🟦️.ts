import {acquireSlotV1,acquireUnitClaimV1,sleepV1} from "../../🔒️lock/🟦️.ts";

/** 🧑‍🏭️ A separate OS process for the lock tests and the slow compiler shim of the scenario tests. */
const [mode,...rest]=process.argv.slice(2);
const print=(row:object)=>console.log(JSON.stringify(row));
if(mode==="claim"){
 const [directory,name,hold]=rest,asked=Date.now(),claim=await acquireUnitClaimV1(directory!,name!,{maximumWaitMs:60000});
 const acquired=Date.now();await sleepV1(Number(hold));const released=Date.now();claim?.release();
 print({role:"claim",pid:process.pid,asked,acquired,released,held:claim!==undefined});
}else if(mode==="die"){
 const [directory,name]=rest,claim=await acquireUnitClaimV1(directory!,name!,{});print({role:"die",pid:process.pid,held:claim!==undefined});
 await sleepV1(600000);
}else if(mode==="slot-held"){
 const [root,count]=rest,claim=await acquireSlotV1(root!,Number(count));
 print({role:"slot-held",pid:process.pid,path:claim.path});
 await new Promise(done=>process.stdin.once("data",done));claim.release();process.stdin.destroy();
}else if(mode==="slot-cpu"){
 const [root,count,window]=rest;let base=process.cpuUsage(),started=Date.now();
 const settled=setTimeout(()=>{base=process.cpuUsage();started=Date.now();},Number(window)/2);
 const timer=setTimeout(()=>{const used=process.cpuUsage(base);print({role:"slot-cpu",pid:process.pid,cpuMicroseconds:used.user+used.system,windowMilliseconds:Date.now()-started});},Number(window));
 const claim=await acquireSlotV1(root!,Number(count));clearTimeout(settled);clearTimeout(timer);claim.release();
}else throw Error("Unknown worker mode");
