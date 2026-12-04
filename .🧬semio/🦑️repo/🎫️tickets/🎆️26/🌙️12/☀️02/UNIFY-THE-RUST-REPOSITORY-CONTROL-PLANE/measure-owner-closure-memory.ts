import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {heapStats} from "bun:jsc";

const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=(name:string)=>import(pathToFileURL(join(root,name)).href);
const {closeBuildOwnerAdmissionV1}=await load("🕸️graph/🚪️admission/🟦️.ts");
const {createStringSharingV1}=await load("🕸️graph/📥️load/🪢️string-sharing/🟦️.ts");
const entries=700,filesPerOwner=3500,targetsPerOwner=18,inputsPerTarget=500;
const paths=Array.from({length:filesPerOwner},(_,index)=>"sources/generator-output/shared/workspace/project/path-"+String(index).padStart(6,"0")+"/🟦️.ts");
const inputNames=Array.from({length:inputsPerTarget},(_,index)=>"{workspaceRoot}/"+paths[index]);
const owners=Array.from({length:entries},(_,index)=>{const label="owner-"+String(index).padStart(6,"0");return{name:"@fixture/"+label,root:"projects/"+label,manifest:"projects/"+label+"/📋️project.json",packages:[]};});
const measured=()=>{const jsc=heapStats();return jsc.heapSize+jsc.extraMemorySize;};
Bun.gc(true);const baseline=measured(),initialRss=process.memoryUsage().rss,t0=performance.now();
let peakRss=initialRss,peak=baseline,retained=0,visited=0;
const sharing=createStringSharingV1();
const selection=await closeBuildOwnerAdmissionV1({kind:"all"},{version:1,owners,catalogProviders:[]},async(owner:any)=>{
 if(++visited%25===0||visited===entries){
  await new Promise(resolve=>setImmediate(resolve));Bun.gc(true);
  retained=Math.max(retained,measured());
 }
 peakRss=Math.max(peakRss,process.memoryUsage().rss);peak=Math.max(peak,measured());
 const fact={project:{name:owner.name,targets:Object.fromEntries(Array.from({length:targetsPerOwner},(_,index)=>["target-"+index,{executor:"repo:script",inputs:inputNames}]))},files:[owner.manifest],observedFiles:paths,dependencies:[]};
 return sharing.share(fact);
});
console.log(JSON.stringify({visited,filesPerOwner,targetsPerOwner,inputsPerTarget,elapsedMs:Math.round(performance.now()-t0),baseline,retained,added:retained-baseline,initialRss,peakRss,peak,digest:createHash("sha256").update(JSON.stringify(selection)).digest("hex"),admittedOwners:selection.owners.length}));
