import {open} from "node:fs/promises";
import {readBuildOwnerRegistryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {streamJsonObjectV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🌊️json-stream/🟦️.ts";
import * as producer from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs";
import {captureObservedSourceInputsV1,withObservationRoundV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs";
import {heapStats} from "bun:jsc";
const root=process.cwd(),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root))),byName=new Map(registry.owners.map(o=>[o.name,o]));
const f=await open(process.argv[2]!,"r"),entries:{suffix:string;rows:number}[]=[];
for await(const e of streamJsonObjectV1(f,new Set(["owners"])))if("element" in e&&e.key==="owners"){const x=e.element as any;entries.push({suffix:x.suffix,rows:x.rows.length});}
await f.close();entries.sort((a,b)=>b.rows-a.rows);
const top=(o:any)=>Object.entries(o??{}).sort((a:any,b:any)=>b[1]-a[1]).slice(0,25).map(([k,v])=>k+"="+v).join(" ");
const report=(label:string)=>{Bun.gc(true);const s=heapStats() as any,m=process.memoryUsage();console.log("[DEBUG]",label,"heapSize",Math.round(s.heapSize/1048576),"MB extra",Math.round(s.extraMemorySize/1048576),"MB rss",Math.round(m.rss/1048576),"MB objects",s.objectCount);console.log("[DEBUG] types",top(s.objectTypeCounts));console.log("[DEBUG] protected",top(s.protectedObjectTypeCounts));};
const tick=setInterval(()=>{const s=heapStats() as any,m=process.memoryUsage();console.log("[DEBUG] tick heapSize",Math.round(s.heapSize/1048576),"MB extra",Math.round(s.extraMemorySize/1048576),"MB rss",Math.round(m.rss/1048576),"MB objects",s.objectCount);console.log("[DEBUG] tick types",top(s.objectTypeCounts));},20000);tick.unref?.();
await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();report("boot");
const nativeCache=new Map(),nativeClosures=new Map(),kept:unknown[]=[];let done=0;
for(const entry of entries.slice(Number(process.argv[4]??0),Number(process.argv[4]??0)+Number(process.argv[3]??3))){
 const [name,rest]=entry.suffix.split("\0"),[targets,inputs]=JSON.parse(rest!),t=performance.now();
 try{const run=()=>captureObservedSourceInputsV1(()=>producer.discoverBuildOwnerAdmissionFactsV1(byName.get(name!),targets,registry,{workspaceRoot:root,selection:{kind:"all"},nativeCache,nativeClosures,preparationControl:{advance:async()=>{}}},inputs),undefined,false);const result=process.env.INROUND?await withObservationRoundV1(run):await run();kept.push(result);console.log("[DEBUG] owner",name,"memoRows",entry.rows,"rows",result.observations.length,"seconds",((performance.now()-t)/1000).toFixed(1));}catch(e){console.log("[DEBUG] fail",name,String((e as Error).message).slice(0,120));}
 report("after "+(++done)+" owners");
}
if(process.env.SNAP){const {summarizeHeapSnapshotV1}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/📸️heap-snapshot/🟨️.mjs");const summary=summarizeHeapSnapshotV1(Bun.generateHeapSnapshot() as any);console.log("[DEBUG] snapshot total MB",Math.round(summary.totalBytes/1e6));for(const c of summary.classes.slice(0,8))console.log("[DEBUG] class",JSON.stringify(c).slice(0,200));for(const p of ((summary as any).largestObjects??[]).slice(0,6))console.log("[DEBUG] largest",JSON.stringify(p).slice(0,420));console.log("[DEBUG] keys",Object.keys(summary).join(","));for(const p of ((summary as any).retainerPaths??[]).slice(0,14))console.log("[DEBUG] path",JSON.stringify(p).slice(0,420));for(const r of summary.retainers.slice(0,0))console.log("[DEBUG] retainer",r.retainer,r.count,Math.round(r.bytes/1e6)+"MB");}
process.exit(0);
