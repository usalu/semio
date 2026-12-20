import type{ResourceLeaseControl}from"../../../../🔒️leases/🟦️.ts";
/** 🧭️ Publishes best-effort journal phases without delaying or changing custody. */
export function nativeJournalProgressV1(control:Pick<ResourceLeaseControl,"publish">,now=()=>performance.now()):(phase:string)=>void{const start=now();return phase=>{try{void Promise.resolve(control.publish({resource:"native-journal:"+phase,mode:"exclusive",elapsedMs:Math.max(0,now()-start)})).catch(()=>{});}catch{}};}
