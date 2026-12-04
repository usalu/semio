import {readLocalFleetCacheFactsV1,remoteCacheFetchV1,resolveRemoteCacheV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {readRemoteExecutionFleetLoadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";

const root=process.cwd(),environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
const copy=readLocalFleetCacheFactsV1(root),resolution=resolveRemoteCacheV1(environment,{root});
const fetch=remoteCacheFetchV1(environment,{root});
if(copy===undefined||resolution===undefined)throw Error("no cache facts");
const load=await readRemoteExecutionFleetLoadV1({root,environment}),refs=new Set(load?.table.machines.flatMap(machine=>machine.counters.keySamples===undefined?[]:[machine.counters.keySamples.blob]));
const endpoints=[...new Set([resolution.contract.endpoint,...copy.candidates])],blob=[...refs][0];
console.log(JSON.stringify({declaredCandidates:copy.candidates.length,selected:copy.selectedEndpoint===resolution.contract.endpoint,credential:resolution.tokenFrom,endpointFrom:resolution.endpointFrom,transport:copy.facts.cache.transport,referencedBlobs:refs.size}));
for(const [index,endpoint] of endpoints.entries()){
 for(const [name,path] of [["health","/healthz"],["fleet","/status?view=fleet"],...blob===undefined?[]:[["sample",`/${resolution.contract.instance}/cas/${blob}`]]]){
  const start=performance.now();
  try{
   const response=await fetch(endpoint.replace(/\/+$/u,"")+path,{signal:AbortSignal.timeout(3500)}),headers=Math.round(performance.now()-start);
   const bytes=(await response.arrayBuffer()).byteLength;
   console.log(JSON.stringify({index,name,status:response.status,headers,bytes,total:Math.round(performance.now()-start)}));
  }catch(error){
   const failure=error as {name?:string;code?:string;cause?:{code?:string}};
   console.log(JSON.stringify({index,name,nameOfFailure:failure.name,code:failure.code??failure.cause?.code,total:Math.round(performance.now()-start)}));
  }
 }
}
const endpoint=resolution.contract.endpoint.replace(/\/+$/u,""),scope=`${endpoint}/${resolution.contract.instance}/cas/`;
for(const width of [14,4,8,2]){
 const clock=performance.now(),signal=AbortSignal.timeout(3500),codes:Record<string,number>={};
 const status=(async()=>{try{const answer=await fetch(endpoint+"/status?view=fleet",{signal});await answer.arrayBuffer();return {code:answer.status,ms:Math.round(performance.now()-clock)};}catch{return {code:null,ms:Math.round(performance.now()-clock)};}})();
 const remaining=[...refs];
 await Promise.all(Array.from({length:Math.min(width,remaining.length)},async()=>{
  let blob:string|undefined;
  while(!signal.aborted&&(blob=remaining.shift())!==undefined){
   let code:string;
   try{const answer=await fetch(scope+blob,{signal});await answer.arrayBuffer();code=String(answer.status);}catch{code="elapsed";}
   codes[code]=(codes[code]??0)+1;
  }
 }));
 console.log(JSON.stringify({width,status:await status,codes,unasked:remaining.length,total:Math.round(performance.now()-clock)}));
}
