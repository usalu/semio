import {remoteCacheFetchV1,resolveRemoteCacheV1,fleetCacheRootV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {createHash} from "node:crypto";
const workspace="/Users/ueli/Documents/semio",environment={...process.env,SEMIO_WORKSPACE_ROOT:workspace} as Record<string,string|undefined>;
const cache=resolveRemoteCacheV1(environment as never,{root:workspace});
const fetcher=remoteCacheFetchV1({...environment,...cache!.environment} as never,{retryRefused:false,root:workspace});
const endpoint=cache!.contract.endpoint,out:string[]=[];
for(let i=0;i<2;i++){
 const bytes=Buffer.concat([Buffer.from("disk-durable-probe "+Date.now()+" "+i),Buffer.alloc(1048576,i+1)]),hash=createHash("sha256").update(bytes).digest("hex");
 const r=await fetcher(endpoint+"/cas/"+hash,{method:"PUT",body:bytes});out.push(r.status+" "+(await r.text()).slice(0,100));
}
console.log(out.join("\n"));
