/** 🔁️ Counts what the tick of the local cache store does in ten minutes while nothing can be freed, with free space above and below its reserve: throwaway stores, a made-up partition, live's code. Start with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` from the checkout root. */
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const D=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/";
const {casEnforceTickV1}=await import(D+"🚦️guard/🟦️.ts"),{CAS_POLICY_V1:P}=await import(D+"🧬️schema/🟦️.ts");
const GI=2**30,totalBytes=245107195904;
for(const free of [40,14]){
 const root=mkdtempSync(join(tmpdir(),"store-loop-"));let now=Date.now(),sweeps=0,steps=0;
 const sweeper=async(options:any)=>{if(options.unreferencedOnly===true)options.unreferencedStepBytes===Number.POSITIVE_INFINITY?sweeps++:steps++;return{status:"collected",freedBytes:0,evicted:0,partial:false,usedBytes:0};};
 const ticks=600_000/P.enforceTickMilliseconds,before=process.cpuUsage();let failed="";
 for(let tick=0;tick<ticks;tick++){try{await casEnforceTickV1({root,policy:P,now:()=>now,partition:()=>({partition:"/",totalBytes,freeBytes:free*GI,role:"worker"}),sweeper} as any);}catch(error){failed=String(error).slice(0,160);}now+=P.enforceTickMilliseconds;}
 const log=join(root,"v1","guard-collections.jsonl"),rows=existsSync(log)?readFileSync(log,"utf8").trim().split("\n").map(line=>JSON.parse(line)):[],kinds:Record<string,number>={};
 for(const row of rows){const kind=`${row.trigger}/${row.action}/${row.status}`;kinds[kind]=(kinds[kind]??0)+1;}
 console.log(`RESULT ${free} GiB free, ${ticks} ticks: unbounded sweeps ${sweeps}, bounded sweeps ${steps}, recorded collections ${JSON.stringify(kinds)}, cpu ${Math.round(process.cpuUsage(before).user/1000)} ms ${failed}`);
 rmSync(root,{recursive:true,force:true});
}
process.exit(0);
