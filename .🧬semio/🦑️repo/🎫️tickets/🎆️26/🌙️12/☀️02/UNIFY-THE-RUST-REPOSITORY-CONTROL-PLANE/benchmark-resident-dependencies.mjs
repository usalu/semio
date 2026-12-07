import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import {performance} from "node:perf_hooks";
const {stateConfigurationFromBuildGraphV1:project}=await import(pathToFileURL(process.argv[2]));
const owners=Array.from({length:4096},(_,i)=>"owner-"+i);
const projects=Object.fromEntries(["app",...owners].map(name=>[name,{name,root:name,targets:{build:{dependsOn:name==="app"?["^build"]:[]}}}]));
const graph={projects,dependencies:Array.from({length:4},()=>owners.map(target=>({source:"app",target}))).flat()};
const elapsed=[];
let digest;
for(let i=0;i<9;i++){
 const begin=performance.now(),result=project(graph);
 elapsed.push(performance.now()-begin);
 const hash=createHash("sha256").update(JSON.stringify(result)).digest("hex");
 if(digest!==undefined&&digest!==hash)throw Error("Inconsistent projection");
 digest=hash;
}
console.log(JSON.stringify({owners:owners.length,edges:graph.dependencies.length,digest,milliseconds:elapsed,median:elapsed.toSorted((a,b)=>a-b)[4]}));
