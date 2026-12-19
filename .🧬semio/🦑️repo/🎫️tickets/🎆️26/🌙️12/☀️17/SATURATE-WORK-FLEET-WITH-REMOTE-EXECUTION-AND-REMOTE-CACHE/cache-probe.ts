import {remoteCacheFetchV1,resolveRemoteCacheV1,fleetCacheRootV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const workspace="/Users/ueli/Documents/semio",environment={...process.env,SEMIO_WORKSPACE_ROOT:workspace} as Record<string,string|undefined>;
const cache=resolveRemoteCacheV1(environment as never,{root:workspace});
const fetcher=remoteCacheFetchV1({...environment,...cache!.environment} as never,{retryRefused:false,root:workspace});
const endpoint=cache!.contract.endpoint,count=Number(process.argv[2]??60),counts:Record<string,number>={};
for(let i=0;i<count;i++){
 const t=performance.now();
 try{const r=await fetcher(endpoint+"/healthz");const body=(await r.text()).slice(0,80).replace(/\n/g," ");const key=r.status+" ra="+r.headers.get("retry-after")+" "+body;counts[key]=(counts[key]??0)+1;if(r.status!==200)console.log(new Date().toISOString(),Math.round(performance.now()-t)+"ms",key);}
 catch(e){counts["throw "+String(e).slice(0,80)]=(counts["throw "+String(e).slice(0,80)]??0)+1;}
 await Bun.sleep(1000);
}
console.log(JSON.stringify(counts,null,1));
