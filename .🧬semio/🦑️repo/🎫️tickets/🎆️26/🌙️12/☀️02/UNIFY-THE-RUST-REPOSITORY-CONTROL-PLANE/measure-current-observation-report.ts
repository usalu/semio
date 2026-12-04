import {createHash} from "node:crypto";
import {resolve} from "node:path";
const source=resolve(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs");
const {captureObservedSourceInputsV1,observationCollectionsV1,retainObservedRowsV1,sourceObservationStatsV1}=await import(source);
const method=process.argv[2];
if(method!=="exact"&&method!=="sample")throw Error("Expected exact or sample");
const owners=625,rowsPerOwner=768,sharedCount=422;
function row(index:number){return {kind:"file",path:"/checkout/package-"+index+"/src/index.ts",fact:{size:index,mtimeMs:index,ctimeMs:index,ino:index,sha256:index.toString(16).padStart(64,"0")}};}
const shared=Array.from({length:sharedCount},(_,index)=>row(index));
function inspect(){
 if(method==="exact")return sourceObservationStatsV1().captureObservations;
 const descriptor=observationCollectionsV1().find((item:{name:string})=>item.name.startsWith("observation:scopes"));
 if(!descriptor||descriptor.sample().length===0)throw Error("Active scope absent from diagnostics");
 return descriptor.entries;
}
let samples=0,reportMs=0,maxHeap=0;
const start=performance.now();
const capture=await captureObservedSourceInputsV1(async()=>{
 for(let owner=0;owner<owners;owner++){
  const first=sharedCount+owner*(rowsPerOwner-sharedCount);
  retainObservedRowsV1([...shared,...Array.from({length:rowsPerOwner-sharedCount},(_,index)=>row(first+index))]);
  if((owner+1)%25!==0)continue;
  const before=performance.now(),size=inspect();
  if(size<sharedCount)throw Error("Invalid diagnostic scope");
  reportMs+=performance.now()-before;
  maxHeap=Math.max(maxHeap,process.memoryUsage().heapUsed);
  samples++;
 }
},undefined,false);
const digest=createHash("sha256"), independent=createHash("sha256");
for(const value of capture.observations)digest.update(JSON.stringify(value)+"\n");
const expected=sharedCount+owners*(rowsPerOwner-sharedCount);
for(let index=0;index<expected;index++)independent.update(JSON.stringify(row(index))+"\n");
const exact=digest.digest("hex");
if(capture.observations.length!==expected||exact!==independent.digest("hex"))throw Error("Ordered observation union diverges");
console.log(JSON.stringify({method,owners,rowsPerOwner,samples,distinct:expected,digest:exact,reportMs:Math.round(reportMs),elapsedMs:Math.round(performance.now()-start),sampledPeakHeapBytes:maxHeap}));
