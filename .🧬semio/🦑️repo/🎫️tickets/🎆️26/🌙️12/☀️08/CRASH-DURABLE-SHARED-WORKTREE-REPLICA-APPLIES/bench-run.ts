import {openReplicaV1,followOnceV1,applyQueue,persist,checkpointReplicaV1,applyPhaseOf} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const events:Record<string,number>={};
const t0=performance.now();
const replica=await openReplicaV1({worktree:"C:/t/rpb/wt",storeRoot:process.env.STORE??"C:/t/rpb/store",originId:"g1-m05",groupId:"g1",lock:false,watch:false,concurrency:Number(process.env.CONC??8),applyMilliseconds:Number(process.env.BUDGET??15000)},e=>{const k=String((e as any).event)+":"+String((e as any).reason??"");events[k]=(events[k]??0)+1;});
console.log("open ms",Math.round(performance.now()-t0),"queue",replica.queue.size,"heapMB",Math.round(process.memoryUsage().heapUsed/1048576));
const phase=applyPhaseOf(replica) as any,wall:Record<string,{n:number;ms:number;max:number}>={},orig=phase.enter.bind(phase);
phase.enter=(label:string)=>{const s=performance.now(),leave=orig(label);return()=>{leave();const d=performance.now()-s,w=(wall[label]??={n:0,ms:0,max:0});w.n++;w.ms+=d;w.max=Math.max(w.max,d);};};
for(let turn=0;turn<Number(process.env.TURNS??1);turn++){
 const t1=performance.now(),q0=replica.queue.size;
 const r:any=process.env.FOLLOW?await followOnceV1(replica,undefined,false,false):await applyQueue(replica,undefined);
 const t2=performance.now();
 await persist(replica,true);
 {const {book,queue,manifest}=replica;const s=performance.now();const found=new Map<string,unknown>();for(const id of book.stageIds())if(queue.hasId(id))found.set(book.name(id),manifest.entryAt(id));console.log("pending-like ms",Math.round(performance.now()-s));}
 console.log(JSON.stringify({turn,applyMs:Math.round(t2-t1),persistMs:Math.round(performance.now()-t2),applied:r.applied,dropped:r.dropped,kept:r.kept?.length??r.kept,events:r.events,queueBefore:q0,queueAfter:replica.queue.size,heapMB:Math.round(process.memoryUsage().heapUsed/1048576),rssMB:Math.round(process.memoryUsage().rss/1048576)}));
}
console.log(JSON.stringify(events));for(const [k,v] of Object.entries(wall).sort((a,b)=>b[1].ms-a[1].ms))console.log(k.padEnd(28),"n",v.n,"total",Math.round(v.ms),"max",Math.round(v.max));
process.exit(0);
