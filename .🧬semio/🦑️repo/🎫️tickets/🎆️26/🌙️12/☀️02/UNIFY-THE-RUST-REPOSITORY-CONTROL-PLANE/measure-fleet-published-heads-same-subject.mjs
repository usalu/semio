import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [candidate,store,roundsRaw,reference]=process.argv.slice(2);
const live=reference==="live";
const root=process.cwd(),base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=path=>import(pathToFileURL(join(base,path)).href);
const [{readFleetWorkersV1},{resetRepoProfileV1,repoProfileV1}]=await Promise.all([load("🚢️fleet-status/📥️readers/🟦️.ts"),load("⏱️profile/🟨️.mjs")]);
const now=Date.now();
const phases=["tool.fleet.workers.trees","tool.fleet.workers.trees.plan.heads","tool.fleet.workers.native-enrichment"];
const output=[];
const rounds=Number(roundsRaw??7);
for(let pair=-1;pair<rounds;pair++){
 const observed={};
 for(const native of (pair%2===0?[false,true]:[true,false])){
  resetRepoProfileV1();
  const environment={...process.env,SEMIO_FLEET_STORE_ROOT:store,...live?{}:{SEMIO_FLEET_ORIGIN:reference??"a"},SEMIO_FLEET_NATIVE_READER:candidate,
   SEMIO_FLEET_NATIVE_ENRICHMENT:"2",SEMIO_FLEET_NATIVE_GAPS:"1",SEMIO_FLEET_JOURNAL_WITNESSES:"1",
   SEMIO_FLEET_NATIVE_REPLICA_HEADS:native?"1":undefined};
  const started=performance.now();
  let facts,error;
  try{facts=await readFleetWorkersV1({root,environment,language:pair%2===0?"en":"de",now:()=>now,signal:AbortSignal.timeout(5500)});}
  catch(cause){if(!live)throw cause;error=String(cause);}
  const milliseconds=performance.now()-started,profile=repoProfileV1().summary().rows;
  const accepted=profile.some(row=>row.phase==="tool.fleet.workers.trees.heads.native");
  if(!live||error===undefined)assert.equal(accepted,native);
  const trees=Object.fromEntries((facts?.workers?.rows??[]).flatMap(row=>row.tree==null?[]:[[row.origin,row.tree]]));
  if(!live)assert.ok(Object.keys(trees).length>0);
  const reading={pair,native,milliseconds,phase:Object.fromEntries(profile.filter(row=>phases.includes(row.phase)).map(row=>[row.phase,row.duration]))};
  observed[native?"native":"retained"]={...reading,trees};
  if(pair>=0){if(live)console.log(JSON.stringify({...reading,error,accepted,treeCount:Object.keys(trees).length}));else output.push({...reading,trees});}
 }
 if(!live)assert.deepEqual(observed.native.trees,observed.retained.trees);
}
if(!live)console.log(JSON.stringify(output));
