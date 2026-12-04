import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {heapStats} from "bun:jsc";

const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=(name:string)=>import(pathToFileURL(join(root,name)).href);
const {createClosureGraphV1}=await load("🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs");
const {observationWitnessV1}=await load("👁️observation/🟨️.mjs");
const rows=Array.from({length:40000},(_,index)=>({kind:"exists",path:"/checkout/tree/owner-"+Math.floor(index/100)+"/module/"+index+"/📜️source.ts",fact:index%7!==0}));
const mode=process.argv[2]??"before",graph=createClosureGraphV1(),nodes=6500,perNode=300;
const measured=()=>{const jsc=heapStats();return jsc.heapSize+jsc.extraMemorySize;};
Bun.gc(true);const baseline=measured(),initialRss=process.memoryUsage().rss,t0=performance.now();
let peakRss=initialRss,peak=baseline;
const sha=createHash("sha256");
for(let node=0;node<nodes;node++){
 const observed=Array.from({length:perNode},(_,index)=>rows[(node*5+index*17)%rows.length]!);
 const witness=observationWitnessV1(observed,mode==="after"?{typedRow:graph.witnessTuple}:undefined);
 sha.update(JSON.stringify(witness));
 graph.update([{key:"node"+node,name:"node"+node,kind:"module",digest:"a".repeat(64),edges:[],extra:{witness}}]);
 if(node%64===0){peakRss=Math.max(peakRss,process.memoryUsage().rss);peak=Math.max(peak,measured());}
}
const elapsedMs=Math.round(performance.now()-t0);
Bun.gc(true);Bun.gc(true);const retained=measured();
console.log(JSON.stringify({mode,nodes,perNode,observations:nodes*perNode,distinctPaths:rows.length,elapsedMs,baseline,retained,added:retained-baseline,initialRss,peakRss,peak,digest:sha.digest("hex"),nodesHeld:graph.stats().nodes}));
