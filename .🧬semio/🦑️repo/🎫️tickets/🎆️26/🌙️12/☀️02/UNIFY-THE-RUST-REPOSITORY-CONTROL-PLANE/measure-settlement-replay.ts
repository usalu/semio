import assert from "node:assert/strict";
import {pathToFileURL} from "node:url";
const {settleObservedComputationV1,registerGlobalFactV1,retainObservedRowsV1,captureObservedSourceInputsV1}=await import(pathToFileURL(process.argv[2]!).href);
let pins=0,meanings=0;
const name="bench-settle",owners=240,width=128,replays=32;
const rows=Array.from({length:owners},(_,owner)=>Array.from({length:width},(_,index)=>({kind:"global",path:JSON.stringify([name,owner,index]),fact:JSON.stringify({owner,index})})));
registerGlobalFactV1(name,()=>true,undefined,(v:unknown)=>{meanings++;return v;});
const start=performance.now();
const result=await captureObservedSourceInputsV1(()=>settleObservedComputationV1(()=>{
 for(let pass=0;pass<replays;pass++)for(const unit of rows)retainObservedRowsV1(unit);
},{pinned:()=>{pins++;return false;}}),undefined,false);
assert.equal(result.observations.length,owners*width);
console.log(JSON.stringify({ms:performance.now()-start,owners,width,replays,distinct:result.observations.length,pins,meanings,maxRssKiB:process.resourceUsage().maxRSS}));
