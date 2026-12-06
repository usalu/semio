import "./scheduler-writer-spawns.ts";
import {cpSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {SCHEDULER_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";
import {createFileSchedulerStoreV1,defaultSchedulerHostV1,schedulerDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts";
const copy=mkdtempSync(join(tmpdir(),"sched-measure-"));
cpSync(schedulerDirectoryV1(),copy,{recursive:true});rmSync(join(copy,"queue"),{recursive:true,force:true});rmSync(join(copy,"holder.json"),{force:true});
let hostMs=0;
const store=createFileSchedulerStoreV1(copy,SCHEDULER_POLICY_V1,{host:()=>{const t=performance.now();const h=defaultSchedulerHostV1();hostMs+=performance.now()-t;return h;}});
const rounds=Number(process.argv[2]??10),rows:number[]=[];let bodyMs=0;
for(let i=0;i<rounds;i++){const t=performance.now();await store.transact((s,at)=>{const b=performance.now();bodyMs+=0;return{events:[],result:0};},undefined,"heartbeat");rows.push(performance.now()-t);}
rows.sort((a,b)=>a-b);
console.log(JSON.stringify({spawns:(globalThis as any).__spawns(),rounds,medianMs:rows[rows.length>>1],maxMs:rows.at(-1),hostMsPerTx:hostMs/rounds}));
const t=performance.now();await store.snapshot();console.log("snapshot ms",performance.now()-t);
rmSync(copy,{recursive:true,force:true});
