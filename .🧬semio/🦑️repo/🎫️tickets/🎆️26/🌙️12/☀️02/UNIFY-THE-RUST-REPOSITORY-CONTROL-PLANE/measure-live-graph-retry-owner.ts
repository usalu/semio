/** 📏️ Measure bound owner retry sleeps with a private scripted transport. */
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),work=await mkdtemp(join(process.argv[2]!,"graph-retry-"));
const base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const from=(name:string)=>import(pathToFileURL(join(base,name)).href);
const [{graphFleetClientV1},{createProjectFleetPortV1},obs]=await Promise.all([
 from("🪪️graph-state/🛰️exchange/🟦️.ts"),from("🪪️graph-state/📦️project-records/🟦️.ts"),from("👁️observation/🟨️.mjs"),
]);
const count=12,sleeps:number[]=[],settled=process.argv.includes("--settled-baseline");
let metadata=0;
const client=graphFleetClientV1({endpoint:"http://127.0.0.1:9",instance:"main",upload:false,stateDirectory:join(work,"breaker"),token:undefined},{fetch:async()=>{
 metadata++;
 return new Response("Busy\n",{status:503,headers:{"retry-after":"1"}});
}});
const port=createProjectFleetPortV1({root:work,environment:{},client,owner:"measure",random:()=>0,sleep:async(milliseconds:number)=>{sleeps.push(milliseconds);}});
obs.useProjectFleetV1(port);
try{
 const owners=Array.from({length:count},(_,index)=>`owner-${index}`);
 await Promise.all(owners.map(name=>writeFile(join(work,name+".txt"),name)));
 if(settled)await Bun.sleep(obs.OBSERVATION_LIMITS_V1.racyMilliseconds+100);
 const starts=performance.now(),receiptPath=join(work,"np","local-graph.receipt.json");
 const graph=await obs.observeDependencies({receiptPath},async()=>({nodes:Object.fromEntries(await Promise.all(owners.map(async name=>[name,await obs.observeProjectInferenceV1({cachePath:join(work,"np",name+".json"),key:[name],fleet:name,owner:name,deferOffer:true},async()=>({name,text:obs.observedFs.readFileSync(join(work,name+".txt"),"utf8")}))])))}));
 const names=Object.keys(graph.nodes);
 if(names.length!==count||!names.every(name=>graph.nodes[name].name===name&&graph.nodes[name].text===name))throw Error("Local graph mismatch");
 const receipt=settled?JSON.parse(await readFile(receiptPath,"utf8")):undefined;
 if(receipt&&(!Array.isArray(receipt.inference)||receipt.inference.length!==count||receipt.inference.some(([name,digest]:[string,string])=>!name.startsWith(join(work,"np")+"/")||! /^[0-9a-f]{64}$/u.test(digest))))throw Error("Local graph receipt mismatch");
 console.log(JSON.stringify({settledReceiptRecords:receipt?.inference.length,localOwners:names.length,metadataRequests:metadata,ownerRetrySleeps:sleeps.length,modeledBlockedLaneMilliseconds:sleeps.reduce((a,b)=>a+b,0),elapsedMs:Math.round(performance.now()-starts)}));
}finally{
 obs.useProjectFleetV1(undefined);
 await rm(work,{force:true,recursive:true});
}
