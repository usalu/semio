/** 🔏️ Observe signed fleet-cache headers and the bounded health reason without writes. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {readLocalFleetCacheFactsV1,resolveRemoteCacheV1,remoteCacheFetchV1}=await import(pathToFileURL(join(build,"🌐️remote-cache/🛰️fleet/🟦️.ts")).href);
const copy=readLocalFleetCacheFactsV1(root),resolved=resolveRemoteCacheV1(process.env,{root});
if(!copy||!resolved?.contract.endpoint)throw Error("Configured enrolled cache required");
const published=copy.candidates.some((candidate:string)=>new URL(candidate).origin===new URL(resolved.contract.endpoint).origin);
if(!published)throw Error("The resolved endpoint is outside the authorized cache catalogue");
let signed=false;
const base=async (input:RequestInfo|URL,init?:RequestInit)=>{
 signed=new Headers(init?.headers).get("authorization")?.startsWith("Semio-Fleet ")===true;
 return fetch(input,init);
};
const send=remoteCacheFetchV1({...process.env,...resolved.environment,SEMIO_WORKSPACE_ROOT:root},{root,base});
const results=[];
const cas=[resolved.contract.instance,"cas","0".repeat(64)].filter(Boolean).join("/");
for(const path of ["healthz","status",cas,"healthz"]){
 signed=false;
 const begin=performance.now();
 const signal=AbortSignal.timeout(4500);
 const result:{path:string;atMs:number;status?:number;retryAfter?:string|null;cause?:string;signed?:boolean;headersMs?:number}= {path,atMs:Date.now()};
 try{
  const response=await send(new URL(path,resolved.contract.endpoint.replace(/\/+$/u,"")+"/"),{signal});
  result.status=response.status;result.retryAfter=response.headers.get("retry-after");result.headersMs=Math.round(performance.now()-begin);
  if(path!=="status"&&response.body){
   const reader=response.body.getReader();
   try{
    const {value}=await reader.read();
    const text=value&&value.byteLength<=80?new TextDecoder().decode(value):undefined;
    if(text==="Busy\n")result.cause="request-ceiling-busy";
    if(text==='{"status":"ok"}\n')result.cause="healthy";
   }finally{await reader.cancel();}
  }else await response.body?.cancel();
 }catch(error){result.cause=(result.status===undefined?"headers-":"body-")+(error instanceof Error?error.name:"unknown");}
 result.signed=signed;
 results.push(result);
}
console.log(JSON.stringify({publisher:copy.facts.publisher.origin,generation:copy.facts.generation,transport:copy.facts.cache.transport,results},null,2));
