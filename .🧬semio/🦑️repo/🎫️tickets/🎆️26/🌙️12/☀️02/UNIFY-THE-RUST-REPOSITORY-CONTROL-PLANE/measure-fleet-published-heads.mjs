import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {isDeepStrictEqual} from "node:util";

const [candidate,providedStore,roundsRaw,mode]=process.argv.slice(2);
const batched=mode==="batched";
const root=process.cwd(),tree=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const load=path=>import(pathToFileURL(join(tree,path)).href);
const [{listOriginsV1,readCurrentHeadV1,CURRENT_HEAD_POLICY_V1},{fleetStoreOfReaderV1}]=await Promise.all([
 load("🤝️shared-worktree/📒️journal/🟦️.ts"),load("📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts")
]);
const store=await fleetStoreOfReaderV1({root,environment:{...process.env,...providedStore?{SEMIO_FLEET_STORE_ROOT:providedStore}:{}},language:"en",now:Date.now,signal:AbortSignal.timeout(5500)});
if(!store)throw Error("Physical Fleet Store is unavailable");
const origins=await listOriginsV1(store);
if(!origins.length)throw Error("No observed origins");
const native=async()=>{
 const child=Bun.spawn([candidate,"--read-fleet",batched?"workers":"replica-heads",store,"1",...batched?["--published-heads"]:[]],{stdin:new Blob([JSON.stringify(origins)]),stdout:"pipe",stderr:"pipe"});
 const [status,out,err]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 if(status!==0)throw Error(`native reader: ${status} ${err}`);
 const frames=out.trim().split("\n").map(row=>JSON.parse(row));
 const observation=frames.find(row=>row.type==="heads");
 if(observation===undefined||frames.at(-1)?.complete!==true)throw Error("No native physical verdict");
 return observation.heads;
};
const retained=async()=>{
 const result={},state={at:0},signal=AbortSignal.timeout(5500);
 await Promise.all(Array.from({length:Math.min(origins.length,CURRENT_HEAD_POLICY_V1.parallelOrigins)},async()=>{
  for(let origin;(origin=origins[state.at++])!==undefined;){
   const head=await readCurrentHeadV1(store,origin,signal);
   if(head!==undefined)result[origin]=head;
  }
 }));
 return result;
};
let rows=[];
for(let pair=0;pair<Number(roundsRaw??5);pair++){
 const data={pair};
 for(const [key,read] of (pair%2===0?[["retained",retained],["native",native]]:[["native",native],["retained",retained]])){
  const start=performance.now(),heads=await read();
  data[key]={milliseconds:performance.now()-start,heads};
 }
 const same=Object.keys(data.retained.heads).sort().join()===Object.keys(data.native.heads).sort().join();
 if(!same)throw Error("Different actual origin census");
 const matching=origins.filter(origin=>isDeepStrictEqual(data.retained.heads[origin],data.native.heads[origin])).length;
 rows.push({pair,retainedMs:data.retained.milliseconds,nativeMs:data.native.milliseconds,matching,origins:origins.length});
}
console.log(JSON.stringify({store,rows},null,2));
